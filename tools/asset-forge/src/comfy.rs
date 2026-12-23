//! ComfyUI over HTTP: start the portable server if it is not up, queue an API-format workflow
//! from `tools/asset-forge/workflows/*.json` with parameters patched in, poll `/history`, and
//! download the outputs through `/view`.
use crate::error::{io_err, tool_err, ForgeError, Result};
use crate::net;
use crate::paths::Paths;
use serde_json::Value;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// A connected ComfyUI.
pub struct Comfy {
    base: String,
    agent: ureq::Agent,
    /// Where master-sized outputs are also written (`--masters`).
    masters: Option<std::path::PathBuf>,
    /// On the cloud lane, this run's tag: the pod's ComfyUI is shared by up to two runs, so the
    /// images this run uploads carry it in their names. `None` on the local lane.
    tag: Option<String>,
}

impl Comfy {
    /// Connects to the run's lane. Locally it refuses a run that holds another lane's lock, waits
    /// for this run's turn at the card ([`crate::turn`]) and starts the portable server when needed
    /// (up to 4 minutes); on the cloud lane it starts the pod when needed and goes through the SSH
    /// forward to the pod's ComfyUI.
    pub fn connect(paths: &Paths) -> Result<Self> {
        paths.may_start("ComfyUI")?;
        let masters = paths.masters.clone();
        if paths.lane == crate::lane::Lane::Cloud {
            let (base, tag) = crate::cloud::comfy_endpoint(paths)?;
            // A 4K image coming back from the pod over a home line can take minutes.
            let agent = loopback_agent(600);
            return Ok(Self {
                base,
                agent,
                masters,
                tag: Some(tag),
            });
        }
        crate::lane::require_card()?;
        crate::turn::wait()?;
        let agent = loopback_agent(120);
        let base = paths.comfy_url.trim_end_matches('/').to_owned();
        let me = Self {
            base,
            agent,
            masters,
            tag: None,
        };
        if me.alive() {
            return Ok(me);
        }
        let py = paths.comfy_dir.join("python_embeded").join("python.exe");
        let main = paths.comfy_dir.join("ComfyUI").join("main.py");
        if !py.is_file() || !main.is_file() {
            return Err(tool_err(
                "comfyui",
                format!("portable install not found in {}", paths.comfy_dir.display()),
            ));
        }
        let log_path = paths.scratch.join("comfyui.log");
        if let Some(p) = log_path.parent() {
            std::fs::create_dir_all(p).map_err(|e| io_err(p, e))?;
        }
        let log = std::fs::File::create(&log_path).map_err(|e| io_err(&log_path, e))?;
        let err = log.try_clone().map_err(|e| io_err(&log_path, e))?;
        Command::new(&py)
            .arg("-s")
            .arg(&main)
            .arg("--windows-standalone-build")
            .arg("--listen")
            .arg("127.0.0.1")
            .arg("--port")
            .arg("8188")
            .current_dir(&paths.comfy_dir)
            .stdin(Stdio::null())
            .stdout(log)
            .stderr(err)
            .spawn()
            .map_err(|e| tool_err("comfyui", e.to_string()))?;
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(240) {
            if me.alive() {
                return Ok(me);
            }
            std::thread::sleep(Duration::from_secs(2));
        }
        Err(tool_err(
            "comfyui",
            format!("server did not come up; see {}", log_path.display()),
        ))
    }

    /// True when `/system_stats` answers.
    pub fn alive(&self) -> bool {
        net::get_bytes(&self.agent, &format!("{}/system_stats", self.base)).is_ok()
    }

    /// `/system_stats` as JSON.
    pub fn stats(&self) -> Result<Value> {
        net::get_json(&self.agent, &format!("{}/system_stats", self.base))
    }

    /// Queues `workflow` and waits for it; returns every output image's bytes. On this PC the
    /// Blender of this run closes first, so the models get the card.
    pub fn run(&self, workflow: &Value, timeout: Duration) -> Result<Vec<Vec<u8>>> {
        if self.tag.is_none() {
            crate::blender::close();
        }
        let body = serde_json::json!({ "prompt": workflow, "client_id": "asset-forge" });
        let resp = net::post_json(&self.agent, &format!("{}/prompt", self.base), &body)?;
        let id = resp
            .get("prompt_id")
            .and_then(Value::as_str)
            .ok_or_else(|| tool_err("comfyui", format!("no prompt_id in {resp}")))?
            .to_owned();
        let start = Instant::now();
        loop {
            if start.elapsed() > timeout {
                return Err(tool_err("comfyui", format!("prompt {id} timed out")));
            }
            std::thread::sleep(Duration::from_millis(1500));
            let hist = patient(READS, || {
                net::get_json(&self.agent, &format!("{}/history/{id}", self.base))
            })?;
            let Some(entry) = hist.get(&id) else { continue };
            if let Some(status) = entry.get("status") {
                if status.get("status_str").and_then(Value::as_str) == Some("error") {
                    return Err(tool_err("comfyui", format!("prompt {id} failed: {status}")));
                }
            }
            let Some(outputs) = entry.get("outputs").and_then(Value::as_object) else {
                continue;
            };
            let mut images = Vec::new();
            let mut names = Vec::new();
            for node in outputs.values() {
                for img in node.get("images").and_then(Value::as_array).into_iter().flatten() {
                    let filename = img.get("filename").and_then(Value::as_str).unwrap_or_default();
                    let sub = img.get("subfolder").and_then(Value::as_str).unwrap_or_default();
                    let kind = img.get("type").and_then(Value::as_str).unwrap_or("output");
                    let url = format!(
                        "{}/view?filename={}&subfolder={}&type={}",
                        self.base,
                        net::encode(filename),
                        net::encode(sub),
                        net::encode(kind)
                    );
                    images.push(patient(READS, || net::get_bytes(&self.agent, &url))?);
                    names.push(filename.to_owned());
                }
            }
            if images.is_empty() {
                return Err(ForgeError::Tool {
                    tool: "comfyui".into(),
                    message: format!("prompt {id} finished without images"),
                });
            }
            if let Some(masters) = &self.masters {
                let written = crate::lane::sink_images(masters, &names, &images)?;
                if written > 0 {
                    println!("  masters: {written} image(s) copied to {}", masters.display());
                }
            }
            return Ok(images);
        }
    }

    /// Uploads PNG bytes to ComfyUI's `input/` folder (multipart `/upload/image`, overwrite) and
    /// returns the name to give `LoadImage`.
    pub fn upload_image(&self, name: &str, png: &[u8]) -> Result<String> {
        let tagged = upload_name(self.tag.as_deref(), name);
        let name = tagged.as_str();
        let url = format!("{}/upload/image", self.base);
        let boundary = "forge-boundary-7c1e0b3a";
        let mut body = Vec::with_capacity(png.len() + 512);
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"image\"; filename=\"{name}\"\r\nContent-Type: image/png\r\n\r\n"
            )
            .as_bytes(),
        );
        body.extend_from_slice(png);
        body.extend_from_slice(
            format!("\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"overwrite\"\r\n\r\ntrue\r\n--{boundary}--\r\n")
                .as_bytes(),
        );
        let mut resp = self
            .agent
            .post(&url)
            .header("Content-Type", &format!("multipart/form-data; boundary={boundary}"))
            .send(&body[..])
            .map_err(|e| tool_err("comfyui", format!("upload {name}: {e}")))?;
        let v: Value = resp
            .body_mut()
            .read_json()
            .map_err(|e| tool_err("comfyui", format!("upload {name}: {e}")))?;
        v.get("name")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| tool_err("comfyui", format!("upload {name}: no name in {v}")))
    }

    /// Asks ComfyUI to unload models and free VRAM before the GPU goes back to Blender. On the
    /// cloud lane this does nothing: the pod's ComfyUI keeps 6 GB of its 24 free for Blender by
    /// itself, and the other run sharing it would have to load its models again.
    pub fn free(&self) {
        if self.tag.is_none() {
            self.free_now();
        }
    }

    /// Asks ComfyUI to unload models and free VRAM now, on either lane (after an out-of-memory
    /// error).
    fn free_now(&self) {
        let url = format!("{}/free", self.base);
        let _ = self
            .agent
            .post(&url)
            .send_json(serde_json::json!({ "unload_models": true, "free_memory": true }));
    }

    /// True when `/queue` answers with nothing running and nothing pending.
    fn queue_idle(&self) -> bool {
        net::get_json(&self.agent, &format!("{}/queue", self.base)).is_ok_and(|q| is_idle(&q))
    }

    /// Model files ComfyUI sees in `folder` (`checkpoints`, `controlnet`, `upscale_models` …).
    pub fn models(&self, folder: &str) -> Vec<String> {
        net::get_json(&self.agent, &format!("{}/models/{folder}", self.base))
            .ok()
            .and_then(|v| v.as_array().cloned())
            .unwrap_or_default()
            .iter()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect()
    }

    /// [`Comfy::run`], retried once after freeing VRAM when the card ran out of memory (the
    /// 8 GB card is shared with Blender and other chats).
    pub fn run_retry(&self, workflow: &Value, timeout: Duration) -> Result<Vec<Vec<u8>>> {
        match self.run(workflow, timeout) {
            Err(e) if e.to_string().to_ascii_lowercase().contains("memory") => {
                eprintln!("  comfyui out of memory; freeing VRAM and retrying once");
                self.free_now();
                std::thread::sleep(Duration::from_secs(15));
                self.run(workflow, timeout)
            }
            other => other,
        }
    }
}

/// A run that ends leaves no models cached on the PC's ComfyUI: left there, they held 12 GB of
/// system memory with an empty queue. Another run's queued work keeps them loaded.
impl Drop for Comfy {
    fn drop(&mut self) {
        if self.tag.is_none() && self.queue_idle() {
            self.free_now();
        }
    }
}

/// How often one read of a job's state or pictures is tried, and the pause between two tries.
const READS: (usize, Duration) = (3, Duration::from_secs(10));

/// `read`, tried again when it fails: under load the server stops answering for a minute or two
/// while its job runs on, and one lost answer must not throw that job away. Never for a submit,
/// which would run the job twice.
fn patient<T>((tries, pause): (usize, Duration), mut read: impl FnMut() -> Result<T>) -> Result<T> {
    for _ in 1..tries {
        match read() {
            Err(e) => eprintln!("  {e}; trying again"),
            done => return done,
        }
        std::thread::sleep(pause);
    }
    read()
}

/// True for a `/queue` answer whose two lists are both there and empty.
fn is_idle(queue: &Value) -> bool {
    ["queue_running", "queue_pending"]
        .iter()
        .all(|key| queue.get(key).and_then(Value::as_array).is_some_and(Vec::is_empty))
}

/// The name an image is uploaded under: as given on the local lane, and with this run's tag in
/// front on the cloud lane, where two runs share the pod's ComfyUI.
fn upload_name(tag: Option<&str>, name: &str) -> String {
    match tag {
        Some(tag) => format!("{tag}_{name}"),
        None => name.to_owned(),
    }
}

/// Before a local Blender job: if this PC's ComfyUI is up, asks it to unload its models, so
/// Cycles gets the 8 GB card (a loaded SDXL keeps about 4.5 GB resident between jobs, and OptiX
/// then runs out of memory on a 4K plate). Never starts ComfyUI, and gives up after 3 s; the
/// next ComfyUI job loads its models again (10 to 20 s).
pub fn free_local_vram(paths: &Paths) {
    let url = format!("{}/free", paths.comfy_url.trim_end_matches('/'));
    let freed = loopback_agent(3)
        .post(&url)
        .send_json(serde_json::json!({ "unload_models": true, "free_memory": true }))
        .is_ok();
    if freed {
        println!("  comfyui: models unloaded so Blender gets the card");
    }
}

/// The agent for a ComfyUI on loopback, with a time limit per request in seconds.
fn loopback_agent(limit_secs: u64) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(limit_secs)))
        .http_status_as_error(true)
        .build()
        .into()
}

/// Loads a workflow and replaces every string value `"{{key}}"` with the parameter (keeping
/// numbers numeric) and every `{{key}}` inside longer strings with its text.
pub fn patch(workflow: &str, params: &serde_json::Map<String, Value>) -> Result<Value> {
    let mut v: Value = serde_json::from_str(workflow).map_err(|source| ForgeError::Json {
        context: "workflow".into(),
        source,
    })?;
    fn walk(v: &mut Value, p: &serde_json::Map<String, Value>) {
        match v {
            Value::String(s) => {
                if let Some(key) = s.strip_prefix("{{").and_then(|r| r.strip_suffix("}}")) {
                    if let Some(rep) = p.get(key) {
                        *v = rep.clone();
                        return;
                    }
                }
                for (k, rep) in p {
                    let token = format!("{{{{{k}}}}}");
                    if s.contains(&token) {
                        let text = match rep {
                            Value::String(t) => t.clone(),
                            other => other.to_string(),
                        };
                        *s = s.replace(&token, &text);
                    }
                }
            }
            Value::Array(a) => a.iter_mut().for_each(|x| walk(x, p)),
            Value::Object(o) => o.values_mut().for_each(|x| walk(x, p)),
            _ => {}
        }
    }
    walk(&mut v, params);
    Ok(v)
}

#[cfg(test)]
mod tests {
    #[test]
    fn patch_keeps_numbers_numeric() {
        let wf = r#"{"3":{"inputs":{"seed":"{{seed}}","text":"a {{subject}} plate"}}}"#;
        let mut p = serde_json::Map::new();
        p.insert("seed".into(), serde_json::json!(42));
        p.insert("subject".into(), serde_json::json!("plasma"));
        let v = super::patch(wf, &p).unwrap_or_default();
        assert_eq!(v["3"]["inputs"]["seed"], serde_json::json!(42));
        assert_eq!(v["3"]["inputs"]["text"], serde_json::json!("a plasma plate"));
    }

    #[test]
    fn a_lost_answer_does_not_throw_the_job_away() {
        let calls = std::cell::Cell::new(0);
        let answers_at = |n: usize| {
            calls.set(0);
            super::patient((3, std::time::Duration::ZERO), || {
                calls.set(calls.get() + 1);
                if calls.get() < n {
                    return Err(super::tool_err("comfyui", format!("no answer {}", calls.get())));
                }
                Ok(calls.get())
            })
            .map_err(|e| e.to_string())
        };
        assert_eq!(answers_at(1), Ok(1));
        assert_eq!(answers_at(3), Ok(3));
        // It gives up in the end, with the last error.
        assert!(answers_at(9).is_err_and(|e| e.contains("no answer 3")));
        assert_eq!(calls.get(), 3);
    }

    #[test]
    fn idle_needs_both_lists_empty() {
        let idle = |v: serde_json::Value| super::is_idle(&v);
        assert!(idle(serde_json::json!({"queue_running": [], "queue_pending": []})));
        assert!(!idle(serde_json::json!({"queue_running": [1], "queue_pending": []})));
        assert!(!idle(serde_json::json!({"queue_running": [], "queue_pending": [1]})));
        assert!(!idle(serde_json::json!({})));
    }

    #[test]
    fn uploads_carry_the_runs_tag_only_on_the_shared_pod() {
        assert_eq!(super::upload_name(None, "plate_rolled.png"), "plate_rolled.png");
        assert_eq!(
            super::upload_name(Some("run4242"), "plate_rolled.png"),
            "run4242_plate_rolled.png"
        );
    }
}

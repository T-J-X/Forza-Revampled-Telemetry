//! `asset-forge cloud cpu`: one CPU pod, for work that needs memory and cores rather than a card.
//! Its first use is the pilot of the Penpot writers' browser on Runpod (TJX, 2026-11-29: "maybe
//! have penpot on there also"), so that the PC's RAM goes to the dash chats.
//!
//! The pod is no member of the GPU pool. It has its own record (`state-cpu.json`) and name
//! (`asset-forge-cpu`), so no `cloud down`, adoption or replacement of the pool ever touches
//! it, and it needs no cloud lock. It is bounded the same way as a GPU pod:
//!
//! - it counts towards the lane's one budget while it is up, and is booked in the same spend
//!   log when it ends (Runpod bills CPU and GPU pods together, so the budget sees it anyway);
//! - its lifetime is `--hours` (2 by default, at most [`MAX_HOURS`]), or less when the rest of
//!   the budget pays for less, and its deadline is in its environment, so its own watchdog
//!   deletes it even if this PC is off;
//! - it deletes itself after [`IDLE_SECS`] with no SSH connection open and no command from here;
//! - it costs at most the lane's price cap per hour.
use super::runpod::{CpuType, Created, Pod, Runpod};
use super::ssh::Ssh;
use super::{
    budget_line, clock, io_err, pod, retire, say, settle, spend, spent_with, state_for, tool_err, Config, ForgeError,
    Home, PoolLock, Result, Spent, State, MIN_POD_SECS, START_WAIT_SECS,
};
use crate::lane::Lock;
use serde_json::{json, Value};

/// The record number of the CPU pod in [`Home`]: outside the GPU pool's members (1 to 3).
pub const MEMBER: u32 = 99;
/// The CPU pod's name on Runpod.
pub const POD_NAME: &str = "asset-forge-cpu";
/// The CPU type when none is given: General Purpose, 4 GB per vCPU.
pub const DEFAULT_FLAVOR: &str = "cpu3g";
/// vCPUs when none are given (with [`DEFAULT_FLAVOR`], 16 GB).
pub const DEFAULT_VCPU: u32 = 4;
/// Lifetime in hours when none is given.
pub const DEFAULT_HOURS: u64 = 2;
/// The longest lifetime `--hours` may ask for.
pub const MAX_HOURS: u64 = 24;
/// The pod deletes itself after this long with no SSH connection and no command from this PC.
pub const IDLE_SECS: u64 = 20 * 60;
/// The container disk in GB: Chrome, its libraries and a browser profile.
pub const DISK_GB: u32 = 30;
/// GB of container disk Runpod allows a CPU pod per vCPU ("Container Disk must be less than or
/// equal to 20" for 2 vCPUs, 2026-11-29).
pub const DISK_GB_PER_VCPU: u32 = 10;

/// Marks the pod as in use while any SSH connection to its sshd is open (port 22 is `0016` in
/// `/proc/net/tcp`, state `01` is established), so a tunnel from this PC keeps it alive and a
/// PC that is gone lets it end.
const SSH_ACTIVITY: &str = r#"forge_ssh_activity() {
  while sleep 30; do
    if awk 'FNR > 1 && $4 == "01" && $2 ~ /:0016$/ { f = 1 } END { exit !f }' /proc/net/tcp /proc/net/tcp6 2>/dev/null; then touch /run/forge/activity; fi
  done
}
forge_ssh_activity > /dev/null 2>&1 &
"#;

/// The container's command: the lane's watchdog (idle time and end of life), the SSH activity
/// mark, then the image's own start script for sshd.
#[must_use]
pub fn start_command() -> String {
    format!("{}{SSH_ACTIVITY}{}", pod::WATCHDOG, pod::HANDOVER)
}

/// What `cloud cpu up` asks for.
#[derive(Debug, Clone, PartialEq)]
pub struct Want {
    /// The CPU type id, such as `cpu3g`.
    pub flavor: String,
    /// vCPUs: a power of two from 2 to 32.
    pub vcpu: u32,
    /// The lifetime asked for, in seconds.
    pub life_secs: u64,
    /// Who it is for, for the spend log.
    pub thread: String,
    /// What it is for, for the spend log.
    pub job: String,
    /// Whether to mount the lane's network volume (`--no-volume` leaves it off).
    pub volume: bool,
    /// The data centre to start in (`--data-center`), when it is not the lane's own. A CPU type
    /// can be out of stock in the lane's data centre and in stock elsewhere (2026-12-01: 4 vCPU
    /// pods only in EUR-IS-1, US-CA-2 and US-MD-1). The network volume lives in the lane's data
    /// centre, so a pod elsewhere starts without it.
    pub data_center: Option<String>,
}

impl Want {
    /// Reads `--flavor`, `--vcpu`, `--hours`, `--thread`, `--job`, `--no-volume` and
    /// `--data-center`.
    pub fn from_args(args: &[String]) -> Result<Self> {
        let vcpu = super::number::<u32>(args, "--vcpu")?.unwrap_or(DEFAULT_VCPU);
        if !(2..=32).contains(&vcpu) || !vcpu.is_power_of_two() {
            return Err(ForgeError::Usage(format!(
                "--vcpu must be 2, 4, 8, 16 or 32, not {vcpu}"
            )));
        }
        let hours = super::number::<u64>(args, "--hours")?.unwrap_or(DEFAULT_HOURS);
        if hours == 0 || hours > MAX_HOURS {
            return Err(ForgeError::Usage(format!(
                "--hours must be 1 to {MAX_HOURS}, not {hours}"
            )));
        }
        Ok(Self {
            flavor: super::flag_value(args, "--flavor").unwrap_or(DEFAULT_FLAVOR).to_owned(),
            vcpu,
            life_secs: hours * 3600,
            thread: super::flag_value(args, "--thread").unwrap_or("cloud cpu").to_owned(),
            job: super::flag_value(args, "--job").unwrap_or("CPU pod").to_owned(),
            volume: !args.iter().any(|a| a == "--no-volume"),
            data_center: super::flag_value(args, "--data-center")
                .map(str::trim)
                .filter(|d| !d.is_empty())
                .map(str::to_owned),
        })
    }

    /// The data centre the pod starts in: `--data-center`, or the lane's own.
    #[must_use]
    pub fn data_center<'a>(&'a self, config: &'a Config) -> &'a str {
        self.data_center.as_deref().unwrap_or(&config.data_center)
    }

    /// Whether the pod mounts the lane's network volume: asked for, and in the volume's own data
    /// centre.
    #[must_use]
    pub fn mounts_volume(&self, config: &Config) -> bool {
        self.volume && self.data_center(config) == config.data_center
    }

    /// The label booked as the pod's "GPU" in the record and the spend log.
    #[must_use]
    pub fn label(&self) -> String {
        format!("CPU {} x{} vCPU", self.flavor, self.vcpu)
    }
}

/// The hourly price of `vcpu` vCPUs of `flavor`, from the catalog; `None` when the catalog has
/// no such type or no secure price for it.
#[must_use]
pub fn price(catalog: &[CpuType], flavor: &str, vcpu: u32) -> Option<f64> {
    let per = catalog.iter().find(|c| c.id == flavor)?.price.secure_per_vcpu;
    (per.is_finite() && per > 0.0).then(|| per * f64::from(vcpu))
}

/// True when the catalog lists `flavor` with stock in `data_center`.
#[must_use]
pub fn in_stock(catalog: &[CpuType], flavor: &str, data_center: &str) -> bool {
    catalog.iter().filter(|c| c.id == flavor).any(|c| {
        c.data_centers
            .iter()
            .any(|d| d.id == data_center && !d.availability.eq_ignore_ascii_case("NONE"))
    })
}

/// How long the pod may live at `usd_per_hour` when `spent` is gone: the lifetime asked for, or
/// what the rest of the budget pays for when that is shorter, allowing the watchdog's last look
/// and delete. `None` when the rest pays for less than [`MIN_POD_SECS`].
#[must_use]
pub fn life_secs(config: &Config, spent: &Spent, usd_per_hour: f64, asked: u64) -> Option<u64> {
    let gone = spent.counted(config) + spent.committed;
    if config.budget(gone) == super::Budget::Spent || !usd_per_hour.is_finite() || usd_per_hour <= 0.0 {
        return None;
    }
    let tail = pod::WATCHDOG_POLL_SECS + 90;
    let paid_for = ((config.budget_usd - gone) / usd_per_hour * 3600.0).floor() - tail as f64;
    let secs = if paid_for >= asked as f64 {
        asked
    } else if paid_for > 0.0 {
        paid_for as u64
    } else {
        0
    };
    (secs >= MIN_POD_SECS).then_some(secs)
}

/// The `POST /v2/pods` body for the CPU pod.
#[must_use]
pub fn body(config: &Config, want: &Want, public_key: &str, life: u64, now: u64) -> Value {
    let mut body = json!({
        "name": POD_NAME,
        "image": config.image,
        "cloud": config.cloud,
        "cpu": { "id": want.flavor, "vcpuCount": want.vcpu },
        "dataCenterIds": [want.data_center(config)],
        "disk": DISK_GB.min(DISK_GB_PER_VCPU * want.vcpu),
        "ports": ["22/tcp"],
        "cmd": ["bash", "-c", start_command()],
        "env": {
            "PUBLIC_KEY": public_key.trim(),
            "FORGE_IDLE_SECS": IDLE_SECS.to_string(),
            "FORGE_MAX_SECS": life.to_string(),
            "FORGE_DEADLINE": (now + life).to_string(),
        },
    });
    if let Some(volume) = config.volume_id.as_ref().filter(|_| want.mounts_volume(config)) {
        body["mounts"] = json!({ "network": [{ "volumeId": volume, "path": pod::WORKSPACE }] });
    }
    body
}

/// `cloud cpu up|down|status|ssh`.
pub fn cli(root: &Home, args: &[String]) -> Result<()> {
    let home = root.cpu();
    let config = root.config()?;
    let api = Runpod::new(&root.api_key()?);
    match args.first().map(String::as_str) {
        Some("up") => up(&api, root, &home, &config, &Want::from_args(&args[1..])?),
        Some("down") => down(&api, &home, &config),
        Some("status") => status(&api, root, &home, &config),
        Some("ssh") => ssh(&api, &home, &config, &args[1..]),
        _ => Err(ForgeError::Usage(USAGE.to_owned())),
    }
}

const USAGE: &str = "asset-forge cloud cpu up [--flavor cpu3g] [--vcpu 4] [--hours 2] [--thread <name>] [--job <what>] [--no-volume] [--data-center <id>] | down | status | ssh [ssh options...] [-- remote command...]";

/// Starts the CPU pod, unless it is up already, and waits until its sshd answers.
fn up(api: &Runpod, root: &Home, home: &Home, config: &Config, want: &Want) -> Result<()> {
    if let Some((state, pod)) = settle(api, home, config)? {
        say(&format!("the CPU pod {} is already up ({})", pod.id, state.gpu));
        return print_ssh(api, home, &state);
    }
    let catalog = api.cpus()?;
    let rate = price(&catalog, &want.flavor, want.vcpu).ok_or_else(|| {
        tool_err(
            "cloud",
            format!("the catalog has no secure price for CPU type {}", want.flavor),
        )
    })?;
    if rate > config.max_usd_per_hour + 1e-6 {
        return Err(tool_err(
            "cloud",
            format!(
                "{} costs ${rate:.2} an hour, over the ${:.2} limit in lane.json",
                want.label(),
                config.max_usd_per_hour
            ),
        ));
    }
    let data_center = want.data_center(config);
    if !in_stock(&catalog, &want.flavor, data_center) {
        return Err(tool_err(
            "cloud",
            format!("{} has no stock in {data_center} right now", want.flavor),
        ));
    }
    if want.volume && !want.mounts_volume(config) {
        say(&format!(
            "the network volume is in {}, so the pod in {data_center} starts without it",
            config.data_center
        ));
    }
    // One pod is created at a time across the lane, and the budget is counted under that lock,
    // so a GPU pod that starts at the same moment sizes itself with this one counted.
    let _create = PoolLock::take(root, "create.lock", START_WAIT_SECS)?;
    let spent = spent_with(api, root, config, None, None, clock::now());
    if spent.damaged > 0 {
        return Err(tool_err(
            "cloud",
            format!(
                "{} has {} line(s) that are not a session, so the budget cannot be counted",
                root.spend_log().display(),
                spent.damaged
            ),
        ));
    }
    let life = life_secs(config, &spent, rate, want.life_secs).ok_or_else(|| {
        tool_err(
            "cloud",
            format!(
                "too little of the budget is left to start the CPU pod: {}",
                budget_line(config, &spent)
            ),
        )
    })?;
    if life < want.life_secs {
        say(&format!(
            "the rest of the budget pays for {} of this pod; it deletes itself at that age",
            clock::span(life)
        ));
    }
    let public_key_file = root.ssh_key().with_extension("pub");
    let public_key = std::fs::read_to_string(&public_key_file).map_err(|e| io_err(&public_key_file, e))?;
    let created = api.create_pod_from(&body(config, want, &public_key, life, clock::now()))?;
    let pod = match created {
        Created::Pod(pod) => *pod,
        Created::Unavailable(why) => {
            return Err(tool_err(
                "cloud",
                format!("no {} pod could be started in {data_center} ({why})", want.label()),
            ))
        }
    };
    let lock = Lock {
        thread: want.thread.clone(),
        job: want.job.clone(),
        ..Lock::default()
    };
    let mut state = state_for(&pod, &lock, clock::now(), life, rate.max(pod.cost));
    state.gpu = want.label();
    if pod.cost > config.max_usd_per_hour + 1e-6 {
        retire(api, home, &state, "deleted at once: over the price cap")?;
        return Err(tool_err(
            "cloud",
            format!(
                "the CPU pod came back at ${:.2} an hour, over the cap; it was deleted",
                pod.cost
            ),
        ));
    }
    if let Err(e) = home.save_state(Some(&state)) {
        // A pod with no record would run unbooked; delete it before giving up.
        let _ = api.terminate(&pod.id);
        return Err(e);
    }
    drop(_create);
    say(&format!(
        "started CPU pod {} ({}) in {} at ${:.3} an hour; it deletes itself after {} or {} idle",
        pod.id,
        state.gpu,
        data_center,
        state.usd_per_hour,
        clock::span(life),
        clock::span(IDLE_SECS)
    ));
    super::wait_for_ssh(api, home, &state, pod)?;
    print_ssh(api, home, &state)
}

/// Deletes the CPU pod and books it, plus any other pod with its name that is up.
fn down(api: &Runpod, home: &Home, config: &Config) -> Result<()> {
    let mut deleted = 0;
    let mut skip = None;
    if let Some((state, _)) = settle(api, home, config)? {
        super::print_retired(&retire(api, home, &state, "cloud cpu down")?);
        skip = Some(state.pod_id);
        deleted += 1;
    }
    for listed in api
        .pods()?
        .into_iter()
        .filter(|p| p.name == POD_NAME && Some(&p.id) != skip.as_ref())
    {
        let Some(pod) = api.pod(&listed.id)? else { continue };
        if !pod.is_alive() {
            api.terminate(&pod.id)?;
            continue;
        }
        let started = clock::parse_rfc3339(&pod.created_at).unwrap_or_else(clock::now);
        let mut state = state_for(
            &pod,
            &super::no_record(),
            started,
            super::life_of(&pod, config),
            super::rate_of(&pod, config),
        );
        state.gpu = "CPU (no record on this PC)".to_owned();
        super::print_retired(&retire(
            api,
            home,
            &state,
            "cloud cpu down (a pod with no record on this PC)",
        )?);
        deleted += 1;
    }
    if deleted == 0 {
        println!("cloud: no CPU pod was up");
    }
    Ok(())
}

/// The CPU pod, its cost so far, its time left, how to reach it, and the budget.
fn status(api: &Runpod, root: &Home, home: &Home, config: &Config) -> Result<()> {
    match settle(api, home, config)? {
        None => println!("cpu pod: none up"),
        Some((state, pod)) => {
            let now = clock::now();
            let age = now.saturating_sub(state.started);
            println!(
                "cpu pod: {} {} ({}) in {}, up {}, about ${:.3} so far at ${:.3} an hour; ends in {} at the latest",
                pod.id,
                pod.status,
                state.gpu,
                state.data_center,
                clock::span(age),
                spend::cost(state.usd_per_hour, age),
                state.usd_per_hour,
                clock::span(state.max_secs.saturating_sub(age))
            );
            println!("     started for: {} / {}", state.thread, state.job);
            print_ssh(api, home, &state)?;
        }
    }
    super::print_budget(config, &super::pool_spent(api, root, config, clock::now()));
    Ok(())
}

/// The pod's direct SSH address, or an error while it has none.
fn endpoint(api: &Runpod, home: &Home, state: &State) -> Result<Ssh> {
    let pod: Pod = api
        .pod(&state.pod_id)?
        .ok_or_else(|| tool_err("cloud", "the CPU pod is gone"))?;
    let direct = pod.ssh.direct.ok_or_else(|| {
        tool_err(
            "cloud",
            format!("the CPU pod has no SSH address yet (status {})", pod.status),
        )
    })?;
    Ok(Ssh {
        host: direct.host,
        port: direct.port,
        user: direct.username,
        key: home.ssh_key(),
        known_hosts: home.known_hosts(&state.pod_id),
    })
}

fn print_ssh(api: &Runpod, home: &Home, state: &State) -> Result<()> {
    let ssh = endpoint(api, home, state)?;
    println!(
        "     ssh: {}@{} port {} (use `asset-forge cloud cpu ssh`, which brings the key)",
        ssh.user, ssh.host, ssh.port
    );
    Ok(())
}

/// Runs OpenSSH to the CPU pod with the lane's key: everything before `--` is an ssh option,
/// everything after it the command for the pod.
fn ssh(api: &Runpod, home: &Home, config: &Config, args: &[String]) -> Result<()> {
    let (state, _) =
        settle(api, home, config)?.ok_or_else(|| tool_err("cloud", "no CPU pod is up; run `cloud cpu up` first"))?;
    let (options, remote) = match args.iter().position(|a| a == "--") {
        Some(at) => (&args[..at], &args[at + 1..]),
        None => (args, &args[args.len()..]),
    };
    let code = endpoint(api, home, &state)?.attached(options, remote)?;
    if code == 0 {
        Ok(())
    } else {
        Err(tool_err("ssh", format!("ssh ended with exit code {code}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cloud::runpod::{CpuPrice, DcStock};

    fn catalog() -> Vec<CpuType> {
        vec![CpuType {
            id: "cpu3g".into(),
            name: "General Purpose".into(),
            ram_gb_per_vcpu: 4,
            price: CpuPrice { secure_per_vcpu: 0.04 },
            data_centers: vec![DcStock {
                id: "EU-RO-1".into(),
                availability: "HIGH".into(),
            }],
        }]
    }

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn the_price_is_per_vcpu_and_unknown_types_have_none() {
        let c = catalog();
        assert!((price(&c, "cpu3g", 4).unwrap() - 0.16).abs() < 1e-9);
        assert!(price(&c, "cpu5m", 4).is_none());
        assert!(in_stock(&c, "cpu3g", "EU-RO-1"));
        assert!(!in_stock(&c, "cpu3g", "US-GA-2"));
    }

    #[test]
    fn the_arguments_are_checked() {
        let want = Want::from_args(&args(&["--vcpu", "8", "--hours", "3", "--thread", "pilot"])).unwrap();
        assert_eq!(
            (want.vcpu, want.life_secs, want.thread.as_str()),
            (8, 3 * 3600, "pilot")
        );
        assert_eq!(want.flavor, DEFAULT_FLAVOR);
        assert_eq!(want.label(), "CPU cpu3g x8 vCPU");
        assert!(Want::from_args(&args(&["--vcpu", "6"])).is_err());
        assert!(Want::from_args(&args(&["--vcpu", "64"])).is_err());
        assert!(Want::from_args(&args(&["--hours", "0"])).is_err());
        assert!(Want::from_args(&args(&["--hours", "25"])).is_err());
    }

    #[test]
    fn the_lifetime_is_what_was_asked_or_what_the_budget_pays_for() {
        let config = Config::default();
        let fresh = Spent::from_parts(10.0, 0.0, 0.0, 0.0);
        assert_eq!(life_secs(&config, &fresh, 0.16, 7200), Some(7200));
        // $0.10 left at $0.16 an hour pays for 37.5 minutes, less the watchdog's tail.
        let nearly = Spent::from_parts(49.90, 0.0, 0.0, 0.0);
        assert_eq!(life_secs(&config, &nearly, 0.16, 7200), Some(2250 - 120));
        let gone = Spent::from_parts(50.0, 0.0, 0.0, 0.0);
        assert_eq!(life_secs(&config, &gone, 0.16, 7200), None);
        // What the GPU pods that are up can still cost comes off the rest first.
        let mut committed = Spent::from_parts(10.0, 0.0, 0.0, 0.0);
        committed.committed = 39.99;
        assert_eq!(life_secs(&config, &committed, 0.16, 7200), None);
    }

    #[test]
    fn the_body_is_a_cpu_pod_with_ssh_the_volume_and_its_deadline() {
        let config = Config {
            data_center: "EU-RO-1".into(),
            volume_id: Some("vol1".into()),
            ..Config::default()
        };
        let want = Want::from_args(&[]).unwrap();
        let body = body(&config, &want, "ssh-ed25519 AAAA key\n", 7200, 1000);
        assert_eq!(body["name"], POD_NAME);
        assert_eq!(body["cpu"], json!({ "id": "cpu3g", "vcpuCount": 4 }));
        assert!(body.get("gpu").is_none());
        assert_eq!(body["ports"], json!(["22/tcp"]));
        assert_eq!(body["dataCenterIds"], json!(["EU-RO-1"]));
        assert_eq!(body["mounts"]["network"][0]["volumeId"], "vol1");
        assert_eq!(body["env"]["PUBLIC_KEY"], "ssh-ed25519 AAAA key");
        assert_eq!(body["env"]["FORGE_DEADLINE"], "8200");
        assert_eq!(body["env"]["FORGE_IDLE_SECS"], IDLE_SECS.to_string());
        let no_volume = super::body(&Config::default(), &want, "k", 60, 0);
        assert!(
            no_volume.get("mounts").is_none(),
            "a CPU pod may not have a persistent mount"
        );
        assert_eq!(body["disk"], 30);
        let small = Want::from_args(&args(&["--vcpu", "2", "--no-volume"])).unwrap();
        let small_body = super::body(&config, &small, "k", 60, 0);
        assert_eq!(small_body["disk"], 20, "10 GB per vCPU");
        assert!(small_body.get("mounts").is_none(), "--no-volume leaves the volume off");
    }

    #[test]
    fn another_data_center_starts_there_without_the_volume() {
        let config = Config {
            data_center: "EU-RO-1".into(),
            volume_id: Some("vol1".into()),
            ..Config::default()
        };
        let away = Want::from_args(&args(&["--data-center", "EUR-IS-1", "--flavor", "cpu3m"])).unwrap();
        assert_eq!(away.data_center(&config), "EUR-IS-1");
        assert!(!away.mounts_volume(&config), "the volume lives in EU-RO-1");
        let body = body(&config, &away, "k", 60, 0);
        assert_eq!(body["dataCenterIds"], json!(["EUR-IS-1"]));
        assert!(body.get("mounts").is_none());
        let home = Want::from_args(&args(&["--data-center", "EU-RO-1"])).unwrap();
        assert!(
            home.mounts_volume(&config),
            "the lane's own data centre keeps the volume"
        );
        let plain = Want::from_args(&[]).unwrap();
        assert_eq!(plain.data_center(&config), "EU-RO-1");
        assert_eq!(plain.data_center, None);
        let blank = Want::from_args(&args(&["--data-center", " "])).unwrap();
        assert_eq!(blank.data_center, None, "a blank --data-center means the lane's own");
    }

    #[test]
    fn the_start_command_guards_the_pod_and_marks_ssh_use() {
        let start = start_command();
        assert!(start.contains("forge_backstop"), "the end-of-life backstop is there");
        assert!(start.contains("FORGE_IDLE_SECS"), "the idle shut-off is there");
        assert!(start.contains("/proc/net/tcp"), "an open SSH connection counts as use");
        assert!(start.ends_with("exec sleep infinity\n"), "sshd comes up last");
        assert!(!start.contains('\r'));
    }

    #[test]
    fn the_cpu_pod_has_a_record_and_name_of_its_own() {
        let home = Home {
            dir: std::path::PathBuf::from("x"),
            member: 1,
        };
        let cpu = home.cpu();
        assert_eq!(cpu.pod_name(), POD_NAME);
        assert!(cpu.state_file().ends_with("state-cpu.json"));
        assert!(home.every_member().iter().all(|m| m.pod_name() != POD_NAME));
    }

    #[test]
    fn the_budget_counts_the_cpu_pod_that_is_up() {
        let dir = std::env::temp_dir().join(format!("asset-forge-cpu-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let home = Home {
            dir: dir.clone(),
            member: 1,
        };
        let config = Config::default();
        let state = State {
            pod_id: "c1".into(),
            gpu: "CPU cpu3g x4 vCPU".into(),
            data_center: "EU-RO-1".into(),
            usd_per_hour: 0.16,
            started: 1000,
            touched: 1000,
            thread: "pilot".into(),
            job: "writers".into(),
            max_secs: 7200,
        };
        home.cpu().save_state(Some(&state)).unwrap();
        // Up one hour: $0.16 so far; at most one more hour plus the watchdog's tail to come.
        let (so_far, still) = super::super::elsewhere(&home, &config, 1000 + 3600, Some(1));
        assert!((so_far - 0.16).abs() < 1e-9, "{so_far}");
        assert!(
            (still - spend::cost(0.16, 3600 + pod::WATCHDOG_POLL_SECS + 90)).abs() < 1e-9,
            "{still}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}

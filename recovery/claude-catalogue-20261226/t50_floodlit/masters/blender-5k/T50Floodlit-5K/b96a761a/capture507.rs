#[test]
fn capture_floodlit_scene_for_offline_comparison() {
    let ctx=Ctx::new(crate::paths::Paths::discover(),false,None).unwrap();
    let dest=PathBuf::from(std::env::var_os("FH6_CAPTURE_507").unwrap());
    let base=ctx.scratch("t50_floodlit").unwrap();
    let nap=&base.join("comfyui/t50_suede_neutral_b23eb84829f4.png");
    assert!(nap.is_file());

    let [x, y, w, h] = COCKPIT;
    let mut parts = plate::pod();
    parts.extend(plate::lamp_window(false));
    parts.push(plate::shroud());
    parts.extend(plate::wings(nap));
    let sc = scene("t50_housing", Frame::rect(x, y, w, h), MASTER, parts);

    let mut cfg=sc.to_json(&base.join("t50_housing"));
    cfg["rigs"]=Value::Array(studio(&sc));
    let target=dest.join("hero_t50_housing.json");
    assert!(!target.exists());
    std::fs::write(target,cfg.to_string()).unwrap();
}

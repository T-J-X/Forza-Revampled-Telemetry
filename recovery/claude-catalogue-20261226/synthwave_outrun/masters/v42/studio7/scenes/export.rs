
#[cfg(test)]
#[test]
fn export_wheeldash_studio_settings_63() {
    let root = std::path::PathBuf::from(std::env::var_os("DASH_STUDIO_ROOT").unwrap());
    let stock = std::path::PathBuf::from(std::env::var_os("DASH_STUDIO_STOCK").unwrap());
    for p in ["abs_stipple","p22_powder"] {
        for ext in [".png","_base.png",".vet"] { assert!(stock.join(format!("{p}{ext}")).is_file()); }
    }
    let stock = materials::relief(&stock).unwrap();
    std::fs::write(root.join("surface.txt"),stock.to_string_lossy().as_bytes()).unwrap();
    for view in VIEWS {
        for r in [true, false] {
        let mut sc = if r { view.rim(&stock) } else { view.scene(&stock) };
        let stem = format!("{}{}", view.label(), if r { "_rim" } else { "" });
        sc.passes = crate::hero::Passes::BEAUTY;
        sc.samples = 40;
        let j = sc.to_json(&root.join(&stem));
        let file = std::fs::File::create_new(root.join(format!("{stem}.json"))).unwrap();
        let bytes=serde_json::to_vec(&j).unwrap();
        std::io::Write::write_all(&mut &file,&bytes).unwrap();
        }
    }
}

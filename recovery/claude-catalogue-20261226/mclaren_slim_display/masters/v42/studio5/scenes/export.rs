
#[cfg(test)]
#[test]
fn export_wheeldash_studio_settings_63() {
    let root = std::path::PathBuf::from(std::env::var_os("DASH_STUDIO_ROOT").unwrap());
    let stock = std::path::PathBuf::from(std::env::var_os("DASH_STUDIO_STOCK").unwrap());
    let tile = stock.join("alcantara_black.png");
    assert!(tile.is_file());
    for piece in plan(&tile) {
        let mut sc = piece.scene;
        let stem = piece.stem;
        sc.passes = crate::hero::Passes::BEAUTY;
        sc.samples = 40;
        let j = sc.to_json(&root.join(&stem));
        let file = std::fs::File::create_new(root.join(format!("{stem}.json"))).unwrap();
        let bytes=serde_json::to_vec(&j).unwrap();
        std::io::Write::write_all(&mut &file,&bytes).unwrap();
    }
}

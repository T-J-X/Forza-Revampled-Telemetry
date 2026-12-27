
#[cfg(test)]
#[test]
fn export_wheeldash_studio_settings_63() {
    let root = std::path::PathBuf::from(std::env::var_os("DASH_STUDIO_ROOT").unwrap());
    let stock = std::path::PathBuf::from(std::env::var_os("DASH_STUDIO_STOCK").unwrap());
    let tile = stock.join("alcantara_black.png");
    assert!(tile.is_file());
    // The long softbox and the lower fill run along the reflected
    // directions of the two shoulders, well above the polariser.
    // Work with a unit direction so the pole and seam are continuous.
    let box_map = root.join("strip-room.png");
    let light = img::Img::from_fn(1024,512,3,|i,j| {
        let lon=((i as f32+0.5)/1024.-0.5)*std::f32::consts::TAU;
        let lat=(0.5-(j as f32+0.5)/512.)*std::f32::consts::PI;
        let (s,c)=lat.sin_cos();
        let q=|a:f32,e:f32,w:f32,h:f32,twist:f32| {
            let (sa,ca)=(lon-a.to_radians()).sin_cos();
            let (se,ce)=e.to_radians().sin_cos();
            let z=s*se+c*ce*ca;
            if z<=0. {return 0.;}
            let (st,ct)=twist.to_radians().sin_cos();
            let (u,v)=(c*sa,s*ce-c*ca*se);
            let x=(u*ct+v*st)/(z*w.to_radians().tan());
            let y=(v*ct-u*st)/(z*h.to_radians().tan());
            (-(x.powi(4)+y*y)).exp()
        };
        let k=0.0008+0.74*q(17.,61.,17.,6.,-18.)
            +0.88*q(-23.,46.,19.,5.,-39.)
            +0.34*q(-83.,57.,14.,5.,-8.)
            +0.24*q(38.,36.,15.,3.,-6.);
        [k*0.98,k*0.99,k,1.]
    });
    img::save_png(&light,&box_map,true,true).unwrap();
    for piece in plan(&tile) {
        let mut sc = piece.scene;
        let stem = piece.stem;
        if matches!(stem,"cowl"|"cowl_rim") {sc.rig=sc.rig.with_env(&box_map);}
        sc.passes = crate::hero::Passes::BEAUTY;
        sc.samples = 40;
        let j = sc.to_json(&root.join(&stem));
        let file = std::fs::File::create_new(root.join(format!("{stem}.json"))).unwrap();
        let bytes=serde_json::to_vec(&j).unwrap();
        std::io::Write::write_all(&mut &file,&bytes).unwrap();
    }
}


#[test]
fn cadence_witness_r4s() {
    use std::io::Write as _;
    let folder=std::path::PathBuf::from(std::env::var_os("DASH_CADENCE_PROOF").unwrap());
    let mut csv=std::fs::File::create_new(folder.join("cadence.csv")).unwrap();
    writeln!(csv,"layout,speed,frame,ms,dt,before,after,distance,before_peak,after_peak,delta").unwrap();
    for hood in [false,true] {
        for velocity in [60.0_f32,-60.,45.,72.,120.] {
            let mut clock=Cadence::default();
            let bottom=Window::new(hood).bottom;
            let name=if hood{"hood"}else{"cockpit"};
            let mut time=0.;
            let mut distance=0.;
            let mut means=None;
            for i in 0..60 {
                let dt=if (6..36).contains(&i) && i%2==0 {1./30.}else{1./60.};
                let old=moving_contrast(velocity,dt);
                let new=clock.contrast(velocity,dt);
                distance+=velocity*dt;
                let a=road_scans(distance,old,bottom);
                let b=road_scans(distance,new,bottom);
                let peak=|v:&[f32;ROWS]|v.iter().copied().fold(0.0_f32,f32::max);
                let delta=a.iter().zip(&b).map(|(x,y)|(x-y).abs()).fold(0.0_f32,f32::max);
                if velocity.abs()==60. && (6..36).contains(&i) {
                    assert_eq!(old,(i%2) as f32);
                    assert_eq!(new,0.);
                    assert_eq!(*means.get_or_insert(b),b);
                }
                assert!(new<=old);
                writeln!(csv,"{name},{velocity},{i},{:.4},{:.5},{old:.7},{new:.7},{distance:.4},{:.5},{:.5},{delta:.5}",time*1000.,dt*1000.,peak(&a),peak(&b)).unwrap();
                time+=dt;
            }
        }
    }
}

// A CPU check of the measured dial extents, using the project's own
// placement, camera zoom, calibration, soft edge and cover opacity.
// Compile against the work-profile objects from the same worktree.
use fh6_core::{AppConfig, ClusterTheme, ScrimFit};
use fh6_core::config::ScrimStyle;
use fh6_core::fit::{FitView,speed_zoom,SCREEN_CENTRE};
use fh6_core::stencil::{MEASURED_CARS, Stencil, fill_half,ref_to_target};
use fh6_kit::{vec2,View,Tokens};
use fh6_kit::scrim::{pinned,soft_plate};
use fh6_clusters::{binnacle,placement};
use std::io::{Write,BufWriter};
use std::fs::File;
fn srgb(v:f32)->f32{
    255. * if v<=0.0031308 { 12.92*v } else { 1.055*v.powf(1./2.4)-0.055 }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let theme=ClusterTheme::MclarenSlimDisplay;
    let tokens=Tokens::load(std::path::Path::new("data/design_tokens.json"))?;
    let out=std::path::PathBuf::from(std::env::args().nth(1).unwrap());
    let mut csv=BufWriter::new(File::create(out.join("measure.csv"))?);
    writeln!(csv,"car,pct,margin,width,height,mph,whole_coverage,min_alpha,white_to_srgb_255,inner_min,inner_white,points,inner_points,x,y")?;
    for (car,dials,recess) in MEASURED_CARS{
      let learned=Stencil::from_shapes(&dials[..1]).binnacle_fill(fill_half(car),recess).unwrap();
      let mut n=0usize;
      let mut worst=1_f32;
      let mut interior=1_f32;
      for margin in [0.,12.,24.,60.] {
       for pct in [1,73,99] {
        let cfg=AppConfig {
            oem_dash_style:ScrimStyle::SoftShadow, oem_dash_opaque_pct:pct,
            oem_gauge_shapes:learned, oem_gauge_margin_px:margin, ..AppConfig::default()
        };
        for target in [(3840,2160),(1920,1080),(5120,2160)] {
          let own=placement::layout(theme,&cfg,&tokens,View::Cockpit,target);
          let place=binnacle::place(theme,&cfg,own);
          assert!(place.seat.is_some());
          assert_eq!(own,place.layout);
          let (px,dx)=ref_to_target(target);
          for mph in [0.,60.,130.,261.] {
            let fit=place.scrim(pinned(ScrimFit::from_config(&cfg,FitView::Cockpit),&own).at_speed(mph,&cfg));
            let pool=soft_plate(&fit,&own).expect("black backing");
            let zoom=speed_zoom(mph,cfg.wheel_less_cockpit_fov);
            let omit=|(x,y):(f32,f32),z:f32|{
                let (cx,cy)=SCREEN_CENTRE;
                let (x,y)=(cx+(x-cx)/z,cy+(y-cy)/z);
                car.contains("Skyline") && x>2637.+0.45*(y-1675.)
            };
            let mut low=1_f32; let mut inner=1_f32; let mut few=0; let mut seen=0;
            let mut where_at=(0.,0.);
            for (dial,z) in dials.iter().flat_map(|d|[(d,1.),(d,zoom)]) {
                let at=dial.transformed(SCREEN_CENTRE,(z,z),(0.,0.));
                let (x0,y0,x1,y1)=at.bounds();
                for i in 0..=32 { for j in 0..=32{
                    let x=x0+(x1-x0)*i as f32/32.;
                    let y=y0+(y1-y0)*j as f32/32.;
                    let distance=at.distance(x,y);
                    if distance>0. || omit((x,y),1.) || omit((x,y),zoom){continue}
                    let alpha=pool.alpha_at(vec2(x*px+dx,y*px));
                    if alpha<low {low=alpha;where_at=(x,y);}
                    seen+=1;
                    if distance<=-6.{inner=inner.min(alpha);few+=1;}
                }}
            }
            assert!(few>0 && seen>=few);
            let whole=low/fit.opacity;
            writeln!(csv,"{car},{pct},{margin},{},{},{mph},{whole:.8},{low:.8},{:.3},{inner:.8},{:.3},{seen},{few},{:.1},{:.1}",target.0,target.1,srgb(1.-low),srgb(1.-inner),where_at.0,where_at.1)?;
            n+=seen;
            worst=worst.min(whole);interior=interior.min(inner);
            if target==(3840,2160) && pct==73 && margin==12. && mph==0. &&
                (car.starts_with("Alpine")||car.starts_with("Subaru")) {
                let mut raw=BufWriter::new(File::create(out.join(format!("{}.bin",car.split_whitespace().next().unwrap())))?);
                for y in 1390..2125 {for x in 1152..2688 {
                    let alpha=pool.alpha_at(vec2(x as f32+0.5,y as f32+0.5));
                    raw.write_all(&((alpha*65535.).round() as u16).to_le_bytes())?;
                }}
                raw.flush()?;
            }
          }
        }
       }
      }
      println!("{car} {n} samples, worst coverage {worst:.7}, brightest inner white {:.3}/255",srgb(1.-interior));
    }
    csv.flush()?;
    Ok(())
}

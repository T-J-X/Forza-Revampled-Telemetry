#![allow(dead_code)]
#[path = "fold.rs"] mod fold;
#[path = "projection.rs"] mod projection;
use fold::{Fold,MOTOR_S,WELCOME_S};
use projection::{Primary,Turn};

#[test]
fn plate_endpoints_and_readout_transfer() {
    let mut csv = String::from("fps,mode,frame,seconds,theta_deg,primary,front_top,strip_bottom,strip_top,face_height,strip_height,apparent_width\n");
    let mut count = 0;
    for fps in [24,25,30,48,50,60,75,90,100,120,144,165,240] {
        for (mode, from, to, secs) in [("fold",1.,0.,MOTOR_S),("unfold",0.,1.,MOTOR_S),("welcome",0.,1.,WELCOME_S)] {
            let mut f=Fold::at(from);
            if mode=="welcome" { f.welcome() } else { f.go(to) }
            let mut prev=Turn::at(f.theta()).primary;
            let mut n=0;
            let mut last=f.theta();
            let mut switch=0;
            let mut i=0;
            let hz=fps as f32;
            loop {
                let a=f.theta();
                let t=Turn::at(a);
                let fa=t.front_y(-199.);
                let sb=t.strip_y(199.);
                let st=t.strip_y(56.);
                let fh=t.front_y(199.)-fa;
                assert_eq!(fa,sb);
                assert!(st >= -199.002 && st <= sb+0.002 && fh>=-0.002);
                assert!((a-last)*(from-to)>=-0.001);
                assert_eq!(t.primary==Primary::Strip,a>=60.);
                if t.primary==Primary::Front {assert!(fh>=199.-0.002)} else {assert!(sb-st>=123.83)}
                if t.primary!=prev { n+=1; switch=i; prev=t.primary; }
                csv.push_str(&format!("{fps},{mode},{i},{:.6},{a:.6},{:?},{fa:.6},{sb:.6},{st:.6},{fh:.6},{:.6},{:.6}\n",i as f32/hz,t.primary,sb-st,t.width(398.)));
                count+=1; last=a;
                if !f.moving(){break}
                f.update(1./hz); i+=1;
                assert!((i as f32) <= secs*hz+1.01);
            }
            assert_eq!(n,1);
            assert_eq!(f.position(),to);
            assert!((i as f32/hz-secs).abs()<=1.001/hz);
            println!("{fps} Hz {mode} transfer frame {switch}, reached stop after {i} intervals");
        }
    }
    println!("39 passes, {count} samples, one handover per pass");
    std::fs::write(std::env::var("FOLD_CSV").unwrap(),csv).unwrap();
}

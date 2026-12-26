#!/bin/sh
# board and stage sheets (v3.1, R0 fixes)
VR=/c/Users/Terry/Documents/Dash_Tools/bin/visual-review.exe
R=../../research/references; E=1200,1480,1440,600
$VR sheet $R/ref_01_corsa_screen_lamborghini_teaser.jpg@340,250,1260,470 frames/corsa_01_idle.png@$E frames/corsa_02_mid_cruise.png@$E frames/corsa_03_redline_strobe.png@$E frames/corsa_04_drift_braking.png@$E frames/corsa_s4_shift.png@$E \
  --labels "real Corsa (ref_01)|01 idle|02 mid cruise|03 limiter strobe (on)|04 drift + braking|shift (9,215 rpm)" --cols 2 --width 2400 --title "RevueltoCorsa board v3.1 · Corsa (R0 fixes)" --out board_v3_corsa.png
$VR sheet $R/ref_02_strada_screen_round_0.jpg@340,250,1260,470 frames/strada_01_idle.png@$E frames/strada_02_mid_cruise.png@$E frames/strada_03_redline_strobe.png@$E frames/strada_04_drift_braking.png@$E frames/strada_s4_shift.png@$E \
  --labels "real Strada (ref_02)|01 idle|02 mid cruise|03 limiter strobe (on)|04 drift + braking|shift (9,215 rpm)" --cols 2 --width 2400 --title "RevueltoCorsa board v3.1 · Strada (R0 fixes)" --out board_v3_strada.png
for look in corsa strada; do
$VR sheet frames/${look}_s0_rest.png@$E frames/${look}_s1_stage1.png@$E frames/${look}_s2_stage2.png@$E frames/${look}_s3_stage3.png@$E frames/${look}_s4_shift.png@$E frames/${look}_s5_limiter_on.png@$E frames/${look}_s6_limiter_off.png@$E \
  --labels "rest 6,400|stage 1 · 6,911|stage 2 · 7,833|stage 3 · 8,570|SHIFT 9,215 (brightest)|limiter on|limiter off" --cols 2 --width 2400 --title "RevueltoCorsa v3.1 · $look rev stages" --out stages_v3_$look.png
done

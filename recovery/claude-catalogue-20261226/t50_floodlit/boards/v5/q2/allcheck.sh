#!/bin/bash
# allcheck.sh: every state through the glance gate; ranges, then the misses
cd "$(dirname "$0")"; for s in 01_idle 02_mid_cruise 03_build_up 04_shift 05_limiter 06_drift_braking 07_t50_scale; do bash glance.sh $s | grep "^zone" | sed "s/^/$s /"; done > check/glance_all.txt
awk '{n=$3; for(i=1;i<=NF;i++) if($i=="contrast"){v=$(i+1); sub(/:1/,"",v); v+=0; if(!(n in a)||v<a[n])a[n]=v; if(v>b[n])b[n]=v}} END{for(k in a)print k, a[k], "to", b[k]}' check/glance_all.txt | sort | paste -sd';' ; echo "misses:"; grep "no$" check/glance_all.txt

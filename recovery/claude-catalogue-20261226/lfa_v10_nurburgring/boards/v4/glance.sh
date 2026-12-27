# usage: glance.sh PNG OUTDIR [sport|auto|dark]   a numeral's zone is its drawn height with its edge plus 11 px on every side (Dark draws them at cap 39 with a 13 px edge on red)   zones measured from gen_v4.mjs (dial centre 1920,1795)
VR="$USERPROFILE/Documents/Dash_Tools/bin/visual-review.exe"
Z="--zone gear:1878,1757,84,84:7 --zone speed:1845,1682,150,50:4.5 --zone unit:1884,1727,72,35:2.5 --zone mode:1874,1826,92,38:2.5 --zone lap:1830,1852,180,40:4.5"
Z="$Z --zone t130:1648,1571,88,37:2.5 --zone t100:1604,1635,58,35:2.5 --zone t70:1571,1706,46,35:2.5 --zone t40:1565,1734,50,37:2.5 --zone lapw:1539,1778,54,36:2.5 --zone lapn:1577,1774,42,44:4.5"
Z="$Z --zone clock:2178,1774,124,44:4.5 --zone f11:1562,1821,64,42:2.5 --zone fE:1663,1982,34,37:2.5 --zone unitNm:2096,2000,82,34:2.5 --zone icAxle:1600,1662,80,60:2.5 --zone icPump:1594,1872,82,64:2.5"
if [ "$3" = auto ]; then Z="$Z --zone n6:1900,1597,40,44:2.5 --zone n3:1724,1773,40,44:2.5 --zone n10:2050,1861,48,44:2.5"; elif [ "$3" = dark ]; then Z="$Z --zone n8:1887,1582,66,68:2.5 --zone n5:1707,1761,66,68:2.5 --zone n10:2036,1671,78,68:2.5 --zone n0:1886,1940,66,68:2.5"; else Z="$Z --zone n8:1893,1590,54,52:2.5 --zone n5:1713,1769,54,52:2.5 --zone n10:2042,1679,66,52:2.5 --zone n0:1893,1948,52,52:2.5"; fi
"$VR" glance "$1" $Z --out "$2"

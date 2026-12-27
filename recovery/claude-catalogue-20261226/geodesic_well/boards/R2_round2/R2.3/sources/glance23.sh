VR=~/Documents/Dash_Tools/bin/visual-review.exe; DIR=$1; OUT=gl23; mkdir -p $OUT
g(){ echo "$1: $("$VR" glance "$DIR/png/$1.png" --anchor "$2" ${@:3} --out $OUT 2>&1 | grep '^zone' | sed -e 's/^zone //' -e 's/ at.*contrast/ /' -e 's/, needs / (/' -e 's/:1: /) /' | tr '\n' '|' | sed 's/|zones.*//')"; }
echo "# the road, ball to horizon"
g R22_C_I_corner_100 cockpit --zone far:-145,-205,75,50:2.5 --zone mid:-70,-150,40,55:2.5 --zone near:-25,-90,30,40:2.5
g R22_C_H_hairpin cockpit --zone near:25,-85,60,50:2.5 --zone mid:130,-140,100,35:2.5 --zone far:430,-195,150,30:2.5
g R22_C_A_rest_cruise cockpit --zone near:-18,-105,40,46:2.5
g R22_C_F_grip_tear cockpit --zone near:20,-120,90,60:2.5 --zone far:60,-215,40,60:2.5
g R22_C_D1_limiter_on cockpit --zone near:-18,-105,40,46:2.5
g R22_H_H_hairpin hood --zone near:25,-66,70,40:2.5 --zone mid:120,-112,120,30:2.5
g R22_H_I_corner_100 hood --zone far:-170,-128,70,30:2.5 --zone near:-60,-90,45,50:2.5
g R22_H_A_rest_cruise hood --zone near:-16,-70,34,36:2.5
g R22_H_F_grip_tear hood --zone far:50,-122,50,60:2.5
g R22_K_H_hairpin cockpit --zone near:30,-50,60,50:2.5 --zone mid:130,-105,120,40:2.5 --zone far:380,-155,150,30:2.5
g R22_K_A_rest_cruise cockpit --zone near:-18,-68,40,44:2.5
g R22_K_I_corner_100 cockpit --zone far:-115,-165,60,45:2.5

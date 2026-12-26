# compact set again after the wider maker's plate, then its measures
cd "$1"; export HD_REPO="$(cygpath -m "$PWD")"; R=D:/FH6/dashes/harmonograph_drive/boards; O=$R/r3/final
python -I $R/gen/hd_r3.py $O compact > "$(cygpath -u $R)/r3/log_c.txt" 2>&1; tail -n 7 "$(cygpath -u $R)/r3/log_c.txt"

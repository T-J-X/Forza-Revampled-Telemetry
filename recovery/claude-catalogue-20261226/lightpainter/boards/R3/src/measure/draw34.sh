export PYTHONIOENCODING=utf-8 OMP_NUM_THREADS=2 OPENBLAS_NUM_THREADS=2 PYTHONDONTWRITEBYTECODE=1; cd D:/FH6/dashes/lightpainter/boards/R3/src; O=${2:-../out34/frame}; mkdir -p $O/logs $O/cache; cp -n ../out34/cache/* $O/cache/ 2>/dev/null
R="C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-lightpainter-049a6f"
for v in ${1:-cockpit hood compact}; do for k in A_rest B_buildup B_last C_shift D_limiter D_limiter_off E_drift G_straight; do echo "$v:$k"; done; done | xargs -P 5 -I{} sh -c 'n=$(echo {} | tr : _); python r3_board.py "'"$R"'" "'"$O"'" {} 2 > "'"$O"'/logs/$n.txt" 2>&1 || echo "FAILED {}"'
grep -l Traceback $O/logs/*.txt; ls $O/*_env.png | wc -l; date -u +%H:%M:%S

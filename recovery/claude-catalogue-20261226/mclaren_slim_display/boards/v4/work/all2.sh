cd D:/FH6/dashes/mclaren_slim_display/boards/v4/work
python compose.py ck:idle ck:cruise ck:build ck:shift ck:limiter ck:limiter_off ck:brake hd:idle hd:cruise hd:build hd:shift hd:limiter hd:limiter_off hd:brake cp:idle cp:cruise cp:build cp:shift cp:limiter cp:limiter_off
BAND=0.45 SUFFIX=_capped python compose.py ck:cruise hd:cruise
echo done

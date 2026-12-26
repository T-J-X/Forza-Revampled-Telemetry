cd D:/FH6/dashes/mclaren_slim_display/boards/v4/work
python compose.py hd:cruise hd:shift hd:limiter hd:limiter_off hd:idle hd:build hd:brake ck:cruise ck:shift ck:limiter ck:limiter_off ck:idle ck:build ck:brake cp:cruise cp:shift cp:limiter cp:limiter_off cp:idle cp:build
BAND=0.45 SUFFIX=_capped python compose.py ck:cruise hd:cruise
python slim.py cruise shift limiter
echo done

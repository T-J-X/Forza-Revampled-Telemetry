#!/bin/bash
cd D:/FH6/dashes/mclaren_slim_display/boards/v4/work
python pen_layers.py hood:cruise slim:cruise hood:shift slim:shift hood:limiter hood:limiter_off slim:limiter slim:limiter_off hood:idle hood:drift slim:idle > _pen3.log 2>&1
NOCACHE=1 python v41h.py hd:cruise >> _pen3.log 2>&1
python pen_layers.py fold:24 fold:48 fold:70 >> _pen3.log 2>&1
echo finished >> _pen3.log
python v41h.py hd:idle hd:build hd:limiter hd:limiter_off hd:drift hd:brake hd:na sl:cruise sl:idle sl:build sl:shift sl:limiter sl:limiter_off ck:cruise ck:shift ck:limiter cp:cruise fold > _v41_all2.log 2>&1

#!/bin/bash
cd D:/FH6/dashes/mclaren_slim_display/boards/v4/work
python pen_layers.py cockpit:cruise cockpit:idle cockpit:build cockpit:shift cockpit:limiter cockpit:limiter_off cockpit:drift cockpit:brake cockpit:early cockpit:na cockpit:ev hood:cruise hood:idle hood:shift hood:limiter hood:limiter_off hood:drift slim:cruise slim:idle slim:shift slim:limiter slim:limiter_off compact:cruise compact:idle compact:shift compact:limiter compact:limiter_off fold:24 fold:48 fold:70 > _pen2.log 2>&1
echo finished >> _pen2.log

#!/bin/bash
cd D:/FH6/dashes/mclaren_slim_display/boards/v4/work
python pen_layers.py cockpit:cruise cockpit:drift cockpit:ev cockpit:shift cockpit:idle cockpit:build cockpit:limiter cockpit:limiter_off cockpit:brake cockpit:early cockpit:na > _pen4.log 2>&1
echo finished >> _pen4.log

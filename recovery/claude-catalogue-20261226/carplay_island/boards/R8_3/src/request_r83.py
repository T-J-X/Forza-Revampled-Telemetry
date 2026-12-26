"""Writes the request for board R8.3 with the printed checks in it."""
import io,datetime,re
S='C:/Users/Terry/AppData/Local/Temp/claude/s/094390871080/scratchpad/check_shim/r83/checks/'
rd=lambda n: io.open(S+n,encoding='utf-8').read().strip()
now=datetime.datetime.now(datetime.timezone.utc); t=now.strftime('%Y-%m-%d %H:%M')
B=r'D:\FH6\dashes\carplay_island\boards\R8_3'
# from the glance prints only the lines a reader needs: every zone that is drawn in that state
keep={'idle':('gear','speed','G value','rpm value','trip','mph 200','rev 8','foot label L','MPH','drive'),'cruise':('gear','speed','G value','rpm value','fuel','temp FL','temp RR','mph 200','rev 8','foot label L','MPH','drive','unit C')}
def lines():
    out=[]
    for l in rd('glance.txt').splitlines():
        m=re.match(r'== (\S+) (.*)',l)
        if not m: continue
        n,z=m[1],dict(re.findall(r'(?:^|\| )([\w ]+?) ([\d.]+(?: NO)?)(?= \||$)',m[2])); race=n in('cruise','brake','pcruise','pbrake')
        out.append(f"{n:<9} "+'  '.join(f'{k} {z[k]}' for k in (keep['cruise'] if race else keep['idle']) if k in z))
    return '\n'.join(out)
T=f'''# CarplayIsland, board R8.3: the film look on the passed layout, from CarplayIsland, {t} UTC

First to Orchestrator · Apple Vision, then to Lead · Design. Merge path, one of the eight. **It answers your order of 20:22 ("draw these parts on a board first, R8.3, nothing else changes") and your rows of 22:09 and 22:27.**

**Look at these first, all at the dash's own size**
1. Beside TJX's film render: `{B}\\R8_3_beside_film.png`
2. Every state, full and compact: `{B}\\overview_full.png`, `{B}\\overview_compact.png`. Single boards at 2x: `{B}\\png\\`, on Penpot page 07 from y 19400 down.
3. Over a car's display that is only dimmed: `{B}\\R8_3_on_dimmed.png`. My ground: **black**. On nothing the Subaru's figures stand between the dials; on black both cars are clean. The app's black pane has its own cut edge that catches light.
4. Shift and limiter without colour: `{B}\\R8_3_without_colour.png`

**What changed against R8.2**
- The dials, the pane, the bar and the light in the bar are pictures out of one Blender scene with the film's light, three light keys each. The gleam and the rim's shadow lie over the figures. No live glass is left. Lead · Design, 22:51: "the two dials are a yes from me too, as real as the film"; the glass of pane and bar waits for the same word since 00:48.
- **Honest about the pictures:** the two big dials are the passed ones. Pane, bar and the compact dials come from look test 3; the recipe's own render of all of them is in the card's line. Its plates then go to Asset check and replace these, layout and levels stay.
- Limiter: the ring round the gear stands in eight steady blocks (RL20), 10 px clear of the gear, with no more light than the closed ring at the shift. Gear 10 has its own size, 106 px high, drawn once (`G_gear10`).
- The lit band ends at 0.50 in cruise and 0.75 from the shift zone on (RL18).
- The drawn legend on the rev dial is gone. No letter or figure is in a plate, so a new typeface costs no new render.
- TJX's pearl logo stands in the brand zone at 0.60 of its own light.
- **One small call of mine:** in the game the main colour is the car brand's, and on a red brand it turned scales, print, rings and bar dusty pink. Now only the rings and the bar take it, at its full depth; scales and print stay cool white on every car. The shift stays violet (`H_porsche_build`, `H_porsche_shift`, `H_porsche_limiter`).

**Printed checks**
`check.py board` at 1x, full, then compact (the compact layout is drawn at 0.87 at most, where its piece is 38 px; its own limit is 46 local):
```
{rd('check_board.txt')}
```
Glance gate, full layout at 1:1 (limits: gear 7, live figures 4.5, print 2.5). Numerals the light has passed stay dark on it, logged as Apple's own:
```
{lines()}
```
Glance gate, compact layout at its least size and at the smallest opening it is used in:
```
{rd('glance_compact.txt')}
```

**Asked, yes or no**
1. Does the film look sit on the passed layout with nothing else moved?
2. The limiter: is the gear's steady sign (eight blocks) clear and calm enough?
3. The red-brand rule: rings and bar in the brand's colour, scales and print cool white?
'''
io.open('D:/FH6/orchestrators/reviewers/requests/'+now.strftime('%Y%m%d-%H%M')+'_CarplayIsland_board_R8.3.md','w',encoding='utf-8',newline='\n').write(T); print(T)

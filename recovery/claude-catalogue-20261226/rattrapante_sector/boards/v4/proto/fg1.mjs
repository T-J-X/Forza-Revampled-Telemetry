// FG1: our runtime parts beside the real thing and a film still, each row at one scale. node fg1.mjs <board dir> <out.png>
import { execFileSync } from 'node:child_process';
const VR = `${process.env.USERPROFILE}/Documents/Dash_Tools/bin/visual-review.exe`, B = process.argv[2], O = process.argv[3], R = 'D:/FH6/dashes/rattrapante_sector/references', F = 'D:/FH6/shared/references/film-bar_2026-12-21';
const P = `${B}/crop_cockpit_02_mid_cruise.png`;
// [our crop], [real crop], [film crop]: the widths are chosen so that the like parts come out the same size
const rows = [
  ['ours: hand and markers', `${P}@330,110,300,200`, 'ref_06 (Lange Triple Split) x0.5', `${R}/ref_06_triple_split_2021_blue.jpg@760,470,600,400`, 'film: rose gold', `${F}/04-rose-gold-G04894.png@420,60,450,300`],
  ['ours: arm, split wheel, ruby', `${P}@430,420,300,140`, 'ref_12 (Patek CHR 29-535 PS)', `${R}/ref_12_chr_29_535_ps.jpg@60,170,486,189`, 'film: aluminium', `${F}/02-natural-aluminium-G04351.png@420,150,450,175`],
  ['ours: rail, track, stop', `${P}@880,90,300,140`, 'ref_09 (Patek 5370P) case and track', `${R}/ref_09_5370p_dial_close_up.jpg@330,180,300,140`, 'film: housing rings', `${F}/02-natural-aluminium-G04351.png@200,520,900,200`],
  ['ours: carbon plate and arm', `${P}@850,430,240,130`, 'ref_03 (Lange L001.1)', `${R}/ref_03_close_up_movement_l001.jpg@0,20,375,203`, 'film: forged carbon', `${F}/01-forged-carbon-G04083.png@420,30,450,244`],
];
execFileSync(VR, ['sheet', ...rows.flatMap(r => [r[1], r[3], r[5]]), '--labels', rows.flatMap(r => [r[0], r[2], r[4]]).join('|'), '--cols', '3', '--width', '1920', '--title', 'RattrapanteSector board v4.1 beside the real parts and the film', '--out', O], { stdio: ['ignore', 'inherit', 'inherit'] });

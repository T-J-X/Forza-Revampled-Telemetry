// Per-view numbers of board R2.6 (floor units, screen px). slide [ahead, back], lean [deg per g, side, ahead, back limit]
module.exports = {
  cockpit: { anchor: [1920, 1835], env: [-720, -320, 1440, 560], hoop: [26.5, 21.5], H: 1465, f: 835, h: 500, Zc: 1420, s: 330, gearCap: 176, gearY: 1708, speedCap: 84, speedY: 2056, ball: 26, slide: [174, 30], lean: [6, 12, 9, 3.5], cell: 44, tube: 7.4, jewelU: 33, reach: 1500, dissolve: 110, metricDx: 430, rift: -0.82, thread: 2, row: 7.5 },
  hood: { anchor: [1920, 1760], env: [-880, -220, 1760, 400], hoop: [24.5, 20], H: 1579, f: 756, h: 296, Zc: 1560, s: 360, gearCap: 149, gearY: 1700, speedCap: 78, speedY: 1930, ball: 20, slide: [64, 14], lean: [6, 12, 1.5, 1.5], cell: 54, tube: 8.8, jewelU: 37, reach: 1500, dissolve: 90, metricDx: 440, rift: -1.12, thread: 2, row: 5 },
  compact: { anchor: [1920, 1835], env: [-600, -270, 1200, 540], compact: true, hoop: [26.5, 21.5], H: 1507.5, f: 835, h: 500, Zc: 1420, s: 330, gearCap: 168, gearY: 1750, speedCap: 84, speedY: 2095, ball: 28, slide: [174, 28], lean: [6, 12, 9, 3], cell: 54, tube: 9.0, jewelU: 38, reach: 1300, dissolve: 80, metricDx: 330, rift: -0.82, thread: 3, row: 9 },
};

// FaradayMandala Penpot board, state 03_redline_strobe. Run in one execute_code call on YOUR penpot-<n> copy.
const D = {"board": "FaradayMandala · cockpit · 03_redline_strobe", "bx": 0, "by": 2560, "svgs": {"band · unlit": "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"3840\" height=\"2160\" viewBox=\"0 0 3840 2160\"><path d=\"M 1757.37 1997.63 A 230 230 0 1 1 2082.63 1997.63\" fill=\"none\" stroke=\"#16181C\" stroke-width=\"16\" stroke-linecap=\"butt\"/></svg>", "band · lit (rpm)": "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"3840\" height=\"2160\" viewBox=\"0 0 3840 2160\"><path d=\"M 1757.37 1997.63 A 230 230 0 1 1 2084.39 1995.86\" fill=\"none\" stroke=\"#FF5A1F\" stroke-width=\"16\" stroke-linecap=\"butt\"/></svg>"}, "texts": [{"name": "rpm numeral 0", "t": "0", "w": "600", "size": 32, "color": "#8C929C", "cx": 1731.9095962043784, "cy": 2023.0904037956216}, {"name": "rpm numeral 1", "t": "1", "w": "600", "size": 32, "color": "#8C929C", "cx": 1661.8626545646457, "cy": 1899.1958790857216}, {"name": "rpm numeral 2", "t": "2", "w": "600", "size": 32, "color": "#8C929C", "cx": 1665.7167300493513, "cy": 1756.9229955543533}, {"name": "rpm numeral 3", "t": "3", "w": "600", "size": 32, "color": "#8C929C", "cx": 1742.368456162207, "cy": 1637.0024378084363}, {"name": "rpm numeral 4", "t": "4", "w": "600", "size": 32, "color": "#8C929C", "cx": 1869.8735438483675, "cy": 1573.7657403905864}, {"name": "rpm numeral 5", "t": "5", "w": "600", "size": 32, "color": "#8C929C", "cx": 2011.7291164990402, "cy": 1585.316662177258}, {"name": "rpm numeral 6", "t": "6", "w": "600", "size": 32, "color": "#8C929C", "cx": 2127.3239596230633, "cy": 1668.3483400436276}, {"name": "rpm numeral 7", "t": "7", "w": "600", "size": 32, "color": "#8C929C", "cx": 2183.5649286899625, "cy": 1799.0899963150248}, {"name": "rpm numeral 8", "t": "8", "w": "600", "size": 32, "color": "#8C929C", "cx": 2164.3510414451234, "cy": 1940.1121712490212}, {"name": "gear", "t": "5", "w": "800", "size": 275, "color": "#F2F5F8", "cx": 1420, "cy": 1815}, {"name": "speed", "t": "187", "w": "300", "size": 145, "color": "#F2F5F8", "cx": 2420, "cy": 1825}, {"name": "speed unit", "t": "km/h", "w": "500", "size": 35, "color": "#8C929C", "cx": 2420, "cy": 1927}, {"name": "R1 · response frequency", "t": "144.7 Hz · 4 cyl", "w": "500", "size": 29, "color": "#8C929C", "cx": 1420, "cy": 1967}], "lamps": [{"name": "shift lamp 1", "x": 1556, "y": 1515, "c": "#FF5A1F", "lit": true}, {"name": "shift lamp 2", "x": 1626, "y": 1515, "c": "#FF5A1F", "lit": true}, {"name": "shift lamp 3", "x": 1696, "y": 1515, "c": "#FF5A1F", "lit": true}, {"name": "shift lamp 4", "x": 1766, "y": 1515, "c": "#FF5A1F", "lit": true}, {"name": "shift lamp 5", "x": 1836, "y": 1515, "c": "#FF5A1F", "lit": true}, {"name": "shift lamp 6", "x": 1906, "y": 1515, "c": "#FF5A1F", "lit": true}, {"name": "shift lamp 7", "x": 1976, "y": 1515, "c": "#FF5A1F", "lit": true}, {"name": "shift lamp 8", "x": 2046, "y": 1515, "c": "#FF5A1F", "lit": true}, {"name": "shift lamp 9", "x": 2116, "y": 1515, "c": "#FF5A1F", "lit": true}, {"name": "shift lamp 10", "x": 2186, "y": 1515, "c": "#FF5A1F", "lit": true}, {"name": "shift lamp 11", "x": 2256, "y": 1515, "c": "#FF5A1F", "lit": true}], "litc": "#FF5A1F", "note": "Limiter, full throttle: twelve-fold set, 11.3 cells, tilt 12°, phases drifting (chaos). Ring steady shift colour, so the mirrored contours turn shift colour. Only the lamp row strobes.", "dish": {"x": 1700, "y": 1615, "w": 440, "h": 440, "file": "dish_03_redline_strobe.png"}};
if (penpot.currentFile.id !== "e7ca6b81-c0d3-8029-8008-fd87488aab8f") throw new Error("wrong file: " + penpot.currentFile.id);
let page = penpot.currentFile.pages.find(p => p.name === "07 · FaradayMandala");
if (!page) { page = penpot.createPage(); page.name = "07 · FaradayMandala"; }
await penpot.openPage(page);
if (penpot.currentPage.name !== "07 · FaradayMandala") throw new Error("not on own page");
const old = penpot.currentPage.findShapes().find(s => s.name === D.board && s.type === "board");
if (old) old.remove();
const b = penpot.createBoard(); b.name = D.board; b.resize(3840, 2160); b.x = D.bx; b.y = D.by;
b.fills = [{ fillColor: "#000000", fillOpacity: 1 }];
const put = (s, x, y) => { b.appendChild(s); s.x = D.bx + x; s.y = D.by + y; return s; };
// binnacle guide (cockpit envelope 1440x560 from (1200,1515), anchor (1920,1835))
const g = penpot.createRectangle(); g.name = "guide · cockpit envelope 1440×560"; g.resize(1440, 560);
g.fills = []; g.strokes = [{ strokeColor: "#3A3F47", strokeOpacity: 0.6, strokeWidth: 2, strokeStyle: "dashed", strokeAlignment: "inner" }];
put(g, 1200, 1515); g.blocked = true;
for (const [name, svg] of Object.entries(D.svgs)) {
  const s = penpot.createShapeFromSvg(svg); s.name = name; put(s, 0, 0);
  if (name.includes("lit (rpm)")) s.shadows = [{ style: "drop-shadow", offsetX: 0, offsetY: 0, blur: 26, spread: 0, hidden: false, color: { color: D.litc, opacity: 0.55 } }];
}
for (const l of D.lamps) {
  const e = penpot.createEllipse(); e.name = l.name; e.resize(28, 28); e.fills = [{ fillColor: l.c, fillOpacity: 1 }]; e.strokes = [];
  put(e, l.x, l.y);
  if (l.lit) e.shadows = [{ style: "drop-shadow", offsetX: 0, offsetY: 0, blur: 18, spread: 0, hidden: false, color: { color: l.c, opacity: 0.6 } }];
}
const made = [];
for (const t of D.texts) {
  const tx = penpot.createText(t.t); tx.name = t.name; tx.growType = "auto-width";
  tx.fontFamily = "Exo 2"; tx.fontId = "gfont-exo-2"; tx.fontWeight = t.w; tx.fontSize = String(t.size);
  tx.fills = [{ fillColor: t.color, fillOpacity: 1 }];
  b.appendChild(tx); made.push([tx, t]);
}
await penpot.waitForLayoutUpdate?.();
for (const [tx, t] of made) { tx.x = D.bx + t.cx - tx.width / 2; tx.y = D.by + t.cy - tx.height / 2; }
const n = penpot.createText(D.note); n.name = "state note"; n.growType = "auto-height"; n.resize(1300, 60);
n.fontFamily = "Exo 2"; n.fontId = "gfont-exo-2"; n.fontWeight = "400"; n.fontSize = "30"; n.fills = [{ fillColor: "#8C929C", fillOpacity: 1 }];
put(n, 1270, 120);
return { board: b.id, page: page.id, dish: D.dish };

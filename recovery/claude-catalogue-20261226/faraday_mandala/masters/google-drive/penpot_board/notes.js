// FaradayMandala notes board. One execute_code call on YOUR penpot-<n> copy.
const S = [["FaradayMandala · cockpit · motion and notes", null], ["Layout (local 4K px, anchor (0,0) = (1920,1835))", "Dish: liquid metal Ø406 at (0,0) with a chrome lip to R 216. Rev ring: frosted continuous lamp band R 222–238, 270° from 7:30 clockwise, numerals 0–8 (×1000) at R 266. Shift lamps: 11 × Ø28 on a straight line, pitch 70, y −306, outside-in. Gear: Exo 2 800 cap 190 at (−500, −20). Speed: Exo 2 300 cap 100 at (500, −10), unit under it. R1: response frequency micro-label under the gear. No housing: the dish floats on black."], ["Departures from the brief", "1. Dish Ø406, not Ø760: Ø760 at (0,−20) overruns the 560 px cockpit envelope by 200 px. 2. The gear leaves the dish centre: a 1.6 × cap still zone would cover two thirds of a dish this size, so the gear and speed flank the dish. No centre post. 3. The rev ring is the lamp ring (L1): the metal mirrors only its lit arc. 4. Wavelength cap 36 px holds, so 11.3 cells cross the dish at max rpm (brief: 21 on Ø760); M3 zoom sets the field of view per car. 5. Band order squares → hexagons → twelve-fold is the dash's own (lab order differs, RESEARCH.md §2)."], ["Motion", "• Strobed: drawn at the wave crest, never at the wave's own 13–150 Hz. • Wavelength follows rpm every frame, no smoothing; M3 zoom set once per car. • Wave tilt follows throttle: 12° × √((throttle − 5%)/95%); the ring at 10° lights 5° facets, so light grows out of black from about 20% throttle. • Growth about 120 ms, decay about 250 ms. • Band crossfades 300 rpm wide inside the same six waves. • Gear change: the new wavelength regrows from the rim (G2) with an 80 ms sign flip as the clutch bites (G1); the dish passes a flat-mirror moment. • Braking: strobe beat capped at 1 Hz (K1). • Limiter: phases drift ≤ 0.6 rad/s (halved under reduced flash), the band holds steady shift colour, only the lamp row strobes. • Lateral G turns the key light (L2); longitudinal G tilts the mean level slowly (fluidSlosh)."], ["Lit share (OLED)", "Computed from these renders: 0% idle, 6.8% mid cruise, 7.8% drift braking, 13.2% limiter of the dish area lit. Contours are thin lines on black."], ["Source", "Physics, figures and states: crates/fh6-clusters/src/clusters/faraday_mandala/RESEARCH.md. Dish images are an optics study rendered from the brief's maths with the pre-build mercury and chrome matcaps; the shipped render uses the kit's live standing waves and RingLight."]];
if (penpot.currentFile.id !== "e7ca6b81-c0d3-8029-8008-fd87488aab8f") throw new Error("wrong file");
let page = penpot.currentFile.pages.find(p => p.name === "07 · FaradayMandala");
if (!page) { page = penpot.createPage(); page.name = "07 · FaradayMandala"; }
await penpot.openPage(page);
if (penpot.currentPage.name !== "07 · FaradayMandala") throw new Error("not on own page");
const NAME = "FaradayMandala · notes";
const old = penpot.currentPage.findShapes().find(s => s.name === NAME && s.type === "board"); if (old) old.remove();
const b = penpot.createBoard(); b.name = NAME; b.resize(2400, 4720); b.x = 8480; b.y = 0;
b.fills = [{ fillColor: "#0B0C0E", fillOpacity: 1 }];
let y = 120;
for (const [head, body] of S) {
  const h = penpot.createText(head); h.growType = "auto-height"; b.appendChild(h); h.resize(2160, 80);
  h.fontFamily = "Exo 2"; h.fontId = "gfont-exo-2"; h.fontWeight = body ? "600" : "800"; h.fontSize = body ? "48" : "72";
  h.fills = [{ fillColor: "#F2F5F8", fillOpacity: 1 }]; h.x = b.x + 120; h.y = b.y + y; h.name = "heading · " + head;
  await penpot.waitForLayoutUpdate?.(); y += h.height + 30;
  if (body) {
    const t = penpot.createText(body); t.growType = "auto-height"; b.appendChild(t); t.resize(2160, 80);
    t.fontFamily = "Exo 2"; t.fontId = "gfont-exo-2"; t.fontWeight = "400"; t.fontSize = "36"; t.lineHeight = "1.4";
    t.fills = [{ fillColor: "#AEB4BE", fillOpacity: 1 }]; t.x = b.x + 120; t.y = b.y + y; t.name = "text · " + head;
    await penpot.waitForLayoutUpdate?.(); y += t.height + 90;
  }
}
return { board: b.id, height_used: y };

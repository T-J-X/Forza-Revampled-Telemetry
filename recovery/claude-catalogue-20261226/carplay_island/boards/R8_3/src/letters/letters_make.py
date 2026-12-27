import io,re
D='proto_letters/'
def rd(f): return io.open(D+f,encoding='utf-8',newline='').read().replace('\r\n','\n')
def wr(f,s): io.open(D+f,'w',encoding='utf-8',newline='').write(s)
def sub(s,a,b,n=1):
    assert s.count(a)==n,(s.count(a),a); return s.replace(a,b)
g=rd('geom.rs')
a=g.index('const FOUR: ['); b=g.index('/// The height of that face')
g=g[:a]+'''const FOUR: [(f32, f32); 11] = [
    (67.2, 276.4),
    (67.2, 490.8),
    (699.6, 1490.0),
    (1035.2, 1490.0),
    (1035.2, 498.0),
    (1226.4, 498.0),
    (1226.4, 276.4),
    (1035.2, 276.4),
    (1035.2, 0.0),
    (776.8, 0.0),
    (776.8, 276.4),
];
const FOUR_COUNTER: [(f32, f32); 5] = [
    (342.8, 498.0),
    (342.8, 510.0),
    (768.8, 1184.0),
    (780.8, 1184.0),
    (780.8, 498.0),
];
'''+g[b:]
g=sub(g,'const FOUR_ADVANCE: f32 = 1321.0;','const FOUR_ADVANCE: f32 = 1287.0;')
g=sub(g,'The "4" of Inter Tight Bold','The "4" of Inter Tight SemiBold')
g=sub(g,'    unit: Line { cap: 22.0, y: 66.0 },','    unit: Line { cap: 24.0, y: 66.0 },')
wr('geom.rs',g)
m=rd('mod.rs')
m=sub(m,'gear: face(700),','gear: face(600),'); m=sub(m,'value: face(700),','value: face(600),'); m=sub(m,'own_gear: own(700).is_some(),','own_gear: own(600).is_some(),')
wr('mod.rs',m)
d=rd('draw.rs')
d=sub(d,'self.draw_foot(p, g.foot, c + vec2(-4.0, 0.0), "FUEL", (buf.as_str(), ""));','self.draw_foot(p, g.foot, c + vec2(2.0, 0.0), buf.as_str(), "fuel");')
d=sub(d,'let _ = write!(buf, "{}%", (fuel * 100.0).round() as i64);','let _ = write!(buf, "{}%", (fuel * 100.0).round() as i64);')
d=sub(d,'self.draw_foot(p, g.foot, c + vec2(-23.0, 0.0), "TRIP", (buf.as_str(), unit));','self.draw_foot(p, g.foot, c + vec2(10.0, 0.0), buf.as_str(), unit);')
d=sub(d,'self.draw_foot(p, g.foot, c + vec2(-23.0, 0.0), "RPM", (buf.as_str(), ""));','self.draw_foot(p, g.foot, c + vec2(24.0, 0.0), buf.as_str(), "rpm");')
d=sub(d,'''        let _ = write!(buf, "{}", self.speed.value().clamp(0, 999));
''','')
d=sub(d,'''        p.text(
            c + vec2(0.0, g.speed.y),
            buf.as_str(),
            &figure.tabular().tracking(-0.012),
        );
''','''        let speed = self.speed.value().clamp(0, 999);
        p.number(c + vec2(0.0, g.speed.y), i64::from(speed), 3, &figure.set_figures(), None);
''')
d=sub(d,'''        p.text(c + vec2(0.0, g.unit.y), self.sig.unit.label(), &label.tracking(0.03));
''','''        let word = match self.sig.unit {
            SpeedUnit::Mph => "mph",
            SpeedUnit::Kmh => "km/h",
        };
        p.text(c + vec2(0.0, g.unit.y), word, &label);
''')
a=d.index('    /// The readout at the foot of a dial, on one baseline'); b=d.index('    /// Text centred on its cap height.')
d=d[:a]+'''    /// The readout at the foot of a dial, on one baseline: `value` ends and its unit starts at
    /// `at`, so its last digit and the unit never move. The compact layout has none.
    fn draw_foot(&self, p: &mut Painter<'_>, foot: Option<Foot>, at: Vec2, value: &str, unit: &str) {
        let Some(Foot {
            value: cap,
            label: small,
            baseline,
        }) = foot
        else {
            return;
        };
        let at = |x: f32| at + vec2(x, baseline);
        let figure = self
            .text(self.faces.value, cap, self.inks.foot)
            .align(Align::Right, VAlign::Baseline);
        let tight = p.fonts().tabular_tight(self.faces.value);
        p.text(at(-FOOT_SPLIT), value, &figure.tabular().tracking(tight));
        let word = self
            .text(self.faces.label, small, self.inks.label_lit)
            .align(Align::Left, VAlign::Baseline);
        p.text(at(FOOT_SPLIT), unit, &word);
    }

'''+d[b:]
wr('draw.rs',d); print('ok')

//! The channel report: a live figure and a held maximum for each channel.
//!
//! The figures step at most ten times a second, and the live ones not at all for a change too
//! small to matter, so a digit never flickers. A maximum is a value that three samples in a row
//! reached, so one bad packet cannot set it, and it is never a digit under the live figure beside
//! it. The rail's PEAK is the report's POWER MAX, read from the same figure ([`Table::peak`]).
use super::gg::{Maxima, Side};
use fh6_kit::{PowerUnit, SpeedUnit, Vec2};

/// Watts in one mechanical horsepower.
const W_PER_HP: f32 = 745.699_87;
/// Metres per second in one mile and one kilometre per hour.
const MS_PER_MPH: f32 = 0.447_04;
const MS_PER_KMH: f32 = 1.0 / 3.6;
/// Pounds per square inch in one bar.
const PSI_PER_BAR: f32 = 14.503_774;
/// The live figures may change this often (s).
const REFRESH_S: f32 = 0.1;
/// Samples in a row that must reach a value before it counts.
const HELD_SAMPLES: usize = 3;
/// More than these is a bad packet, not a car.
const MAX_SPEED_MS: f32 = 250.0;
const MAX_WATTS: f32 = 4.0e6;
const MAX_BOOST_PSI: f32 = 100.0;
/// A car that has made this much boost has a turbo or a blower (psi).
const BOOSTED_PSI: f32 = 0.5;
/// The smallest changes the figures show: G, power and boost, in steps of their last digit.
const G_STEP: f32 = 2.0;
const POWER_STEP: f32 = 3.0;
const POWER_SHARE: f32 = 0.01;
const BOOST_STEP: f32 = 2.0;
/// A maximum shows its nearest digit.
const MAX_STEP: f32 = 0.5;
/// The rpm of the power record is shown in these.
const PEAK_RPM_STEP: f32 = 100.0;

/// `v`, or 0 when it is not finite.
fn finite(v: f32) -> f32 {
    if v.is_finite() {
        v
    } else {
        0.0
    }
}

/// The largest speed, power and boost the car has reached.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Records {
    pub speed_ms: f32,
    pub watts: f32,
    /// The revs that power came at.
    pub watts_rpm: f32,
    pub boost_psi: f32,
}

impl Records {
    /// True for a car that makes boost, which has a row of its own.
    pub fn boosted(&self) -> bool {
        self.boost_psi >= BOOSTED_PSI
    }
}

/// One sample of the channels that set a record.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Reading {
    pub speed_ms: f32,
    pub watts: f32,
    pub rpm: f32,
    pub boost_psi: f32,
}

/// The last samples of the channels that set a record.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct RecordGate {
    last: [Reading; HELD_SAMPLES],
    filled: usize,
}

impl RecordGate {
    /// Forgets the samples: they would belong to another car or another moment.
    pub fn restart(&mut self) {
        *self = Self::default();
    }

    /// Takes one sample.
    pub fn sample(&mut self, reading: Reading, records: &mut Records) {
        let clean = |v: f32| finite(v).max(0.0);
        self.last.rotate_right(1);
        self.last[0] = Reading {
            speed_ms: clean(reading.speed_ms),
            watts: clean(reading.watts),
            rpm: clean(reading.rpm),
            boost_psi: clean(reading.boost_psi),
        };
        self.filled = (self.filled + 1).min(HELD_SAMPLES);
        if self.filled < HELD_SAMPLES {
            return;
        }
        // What every one of the samples reached; 0 beats no record.
        let held = |of: fn(&Reading) -> f32, most: f32| {
            let low = self.last.iter().map(of).fold(f32::MAX, f32::min);
            if low <= most {
                low
            } else {
                0.0
            }
        };
        records.speed_ms = records.speed_ms.max(held(|r| r.speed_ms, MAX_SPEED_MS));
        records.boost_psi = records.boost_psi.max(held(|r| r.boost_psi, MAX_BOOST_PSI));
        let watts = held(|r| r.watts, MAX_WATTS);
        if watts > records.watts {
            records.watts = watts;
            // The samples stand on both sides of the peak, so its revs are the middle one's.
            records.watts_rpm = self.last[HELD_SAMPLES / 2].rpm;
        }
    }
}

/// One figure on show, in steps of its last digit.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Figure {
    shown: i64,
    since: f32,
}

impl Figure {
    /// The number on show, in last digits.
    pub fn shown(&self) -> i64 {
        self.shown
    }

    /// Feeds a value counted in last digits. It shows once it has moved by `step` of them.
    pub fn update(&mut self, value: f32, step: f32, dt: f32, snap: bool) {
        self.since += dt;
        let value = finite(value).clamp(-1.0e6, 1.0e6);
        let moved = (value - self.shown as f32).abs() >= step;
        if snap || (moved && self.since >= REFRESH_S) {
            self.shown = value.round() as i64;
            self.since = 0.0;
        }
    }
}

/// A row of the table as it is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Row {
    pub label: &'static str,
    pub unit: &'static str,
    /// The live figure and the held maximum, in steps of the last digit.
    pub live: i64,
    pub max: i64,
    /// Digits after the point.
    pub decimals: u8,
}

/// The rows of the table, boost last.
pub(super) const ROWS: usize = 7;

/// The largest power so far, as the rail prints it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Peak {
    pub power: i64,
    pub unit: PowerUnit,
    pub rpm: i64,
}

/// The table's two columns.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Table {
    g: [Figure; Side::ALL.len()],
    power: Figure,
    boost: Figure,
    /// The maxima in the order of the rows.
    max: [Figure; ROWS],
    peak_rpm: Figure,
    units: Option<(SpeedUnit, PowerUnit)>,
}

/// The places of these three among the rows, after the four G rows.
const SPEED: usize = 4;
const POWER: usize = 5;
const BOOST: usize = 6;

/// The labels of the four G rows, in the order of [`Side::ALL`].
const G_LABELS: [&str; Side::ALL.len()] = ["LAT G L", "LAT G R", "BRK G", "ACC G"];

/// Metres per second in one of the unit on show, and its name.
fn speed_unit(unit: SpeedUnit) -> (f32, &'static str) {
    match unit {
        SpeedUnit::Mph => (MS_PER_MPH, "mph"),
        SpeedUnit::Kmh => (MS_PER_KMH, "km/h"),
    }
}

/// Watts in one of the unit on show, and its name.
fn power_unit(unit: PowerUnit) -> (f32, &'static str) {
    match unit {
        PowerUnit::Hp => (W_PER_HP, "hp"),
        PowerUnit::Kw => (1000.0, "kW"),
    }
}

/// `watts` in the unit on show, and the unit's name.
pub(super) fn power_in(watts: f32, unit: PowerUnit) -> (f32, &'static str) {
    let (per, name) = power_unit(unit);
    (watts / per, name)
}

/// Boost in the last digits of the unit on show, with its name and decimals: bar go with km/h.
fn boost_in(psi: f32, unit: SpeedUnit) -> (f32, &'static str, u8) {
    match unit {
        SpeedUnit::Mph => (psi * 10.0, "psi", 1),
        SpeedUnit::Kmh => (psi / PSI_PER_BAR * 100.0, "bar", 2),
    }
}

/// What the live column reads on one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Live {
    /// The g-g pen (g).
    pub pen: Vec2,
    /// The power on the readout (W).
    pub watts: f32,
    pub boost_psi: f32,
    pub speed_unit: SpeedUnit,
    pub power_unit: PowerUnit,
}

impl Table {
    /// Advances both columns by one frame.
    pub fn update(&mut self, live: Live, maxima: &Maxima, records: &Records, dt: f32, snap: bool) {
        let dt = finite(dt).max(0.0);
        let units = Some((live.speed_unit, live.power_unit));
        // Another unit is another number, not a change of the reading.
        let snap = snap || self.units != units;
        self.units = units;
        for (figure, side) in self.g.iter_mut().zip(Side::ALL) {
            figure.update(side.part(live.pen) * 100.0, G_STEP, dt, snap);
        }
        let (power, _) = power_in(live.watts, live.power_unit);
        self.power.update(power, POWER_STEP.max(power * POWER_SHARE), dt, snap);
        let boost = |psi| boost_in(psi, live.speed_unit).0;
        self.boost.update(boost(live.boost_psi.max(0.0)), BOOST_STEP, dt, snap);

        let g = Side::ALL.map(|side| maxima.of(side) * 100.0);
        let tops = [
            g[0],
            g[1],
            g[2],
            g[3],
            records.speed_ms / speed_unit(live.speed_unit).0,
            power_in(records.watts, live.power_unit).0,
            boost(records.boost_psi),
        ];
        for (figure, top) in self.max.iter_mut().zip(tops) {
            figure.update(top, MAX_STEP, dt, snap);
        }
        self.peak_rpm
            .update(records.watts_rpm / PEAK_RPM_STEP, MAX_STEP, dt, snap);
    }

    /// The largest power so far, or `None` while the engine has made none.
    pub fn peak(&self) -> Option<Peak> {
        let (_, unit) = self.units?;
        let power = self.max[POWER].shown.max(self.power.shown);
        (power > 0).then_some(Peak {
            power,
            unit,
            rpm: self.peak_rpm.shown * PEAK_RPM_STEP as i64,
        })
    }

    /// The rows as drawn. `speed` is the big speed readout's own figure, so the two never
    /// disagree. The boost row is `None` for a car that has made no boost.
    pub fn rows(&self, records: &Records, speed: i64) -> [Option<Row>; ROWS] {
        let Some((speed_as, power_as)) = self.units else {
            return [None; ROWS];
        };
        // A crash reads on the live figure and is no maximum, so these two may cross.
        let g = |i: usize| {
            Some(Row {
                label: G_LABELS[i],
                unit: "g",
                live: self.g[i].shown,
                max: self.max[i].shown,
                decimals: 2,
            })
        };
        let row = |i: usize, label, unit, live: i64, decimals| Row {
            label,
            unit,
            live,
            max: self.max[i].shown.max(live),
            decimals,
        };
        let (_, boost_name, boost_decimals) = boost_in(0.0, speed_as);
        [
            g(0),
            g(1),
            g(2),
            g(3),
            Some(row(SPEED, "SPEED", speed_unit(speed_as).1, speed, 0)),
            Some(row(POWER, "POWER", power_unit(power_as).1, self.power.shown, 0)),
            records
                .boosted()
                .then(|| row(BOOST, "BOOST", boost_name, self.boost.shown, boost_decimals)),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::vec2;

    const DT: f32 = 1.0 / 60.0;

    fn live(watts: f32) -> Live {
        Live {
            pen: Vec2::ZERO,
            watts,
            boost_psi: 0.0,
            speed_unit: SpeedUnit::Mph,
            power_unit: PowerUnit::Hp,
        }
    }

    /// Samples of speed, power and boost, all at 6,000 rpm.
    fn feed(gate: &mut RecordGate, records: &mut Records, values: &[[f32; 3]]) {
        for &[speed_ms, watts, boost_psi] in values {
            let reading = Reading {
                speed_ms,
                watts,
                rpm: 6000.0,
                boost_psi,
            };
            gate.sample(reading, records);
        }
    }

    /// A frame that shows `records` as they are.
    fn show(table: &mut Table, live: Live, records: &Records) {
        table.update(live, &Maxima::default(), records, DT, true);
    }

    #[test]
    fn a_record_needs_three_samples_and_one_bad_packet_sets_none() {
        let (mut gate, mut records) = (RecordGate::default(), Records::default());
        feed(&mut gate, &mut records, &[[40.0, 2.0e5, 4.0]; 2]);
        assert_eq!(records, Records::default());
        feed(&mut gate, &mut records, &[[40.0, 2.0e5, 4.0]]);
        let steady = records;
        assert_eq!((steady.speed_ms, steady.watts, steady.boost_psi), (40.0, 2.0e5, 4.0));
        // One packet lasts at most two samples.
        feed(&mut gate, &mut records, &[[90.0, 9.0e5, 30.0]; 2]);
        feed(&mut gate, &mut records, &[[40.0, 2.0e5, 4.0]; 5]);
        assert_eq!(records, steady);
        for bad in [f32::NAN, f32::INFINITY, -5.0, 1.0e9] {
            feed(&mut gate, &mut records, &[[bad; 3]; 6]);
            assert_eq!(records, steady, "{bad}");
        }
        gate.restart();
        feed(&mut gate, &mut records, &[[90.0, 9.0e5, 30.0]; 2]);
        assert_eq!(records, steady, "samples from before the restart counted");
    }

    #[test]
    fn the_power_record_keeps_the_revs_it_came_at() {
        let (mut gate, mut records) = (RecordGate::default(), Records::default());
        // 314 kW at 6,000 rpm, and less on both sides of it.
        let watts = |rpm: f32| 314_159.0 - ((rpm - 6000.0) * 0.3).powi(2);
        for rpm in (2000..8000).step_by(35) {
            let rpm = rpm as f32;
            let reading = Reading {
                watts: watts(rpm),
                rpm,
                ..Reading::default()
            };
            gate.sample(reading, &mut records);
        }
        assert!((records.watts_rpm - 6000.0).abs() <= 35.0, "{}", records.watts_rpm);
        // More revs later with less power leave it alone.
        let before = records;
        feed(&mut gate, &mut records, &[[0.0, 300_000.0, 0.0]; 5]);
        assert_eq!(records, before);
    }

    #[test]
    fn a_maximum_is_never_under_the_live_figure() {
        let (mut gate, mut records) = (RecordGate::default(), Records::default());
        let mut table = Table::default();
        for i in 0..240 {
            let watts = 330_000.0 * (i as f32 / 76.0).sin().abs();
            feed(&mut gate, &mut records, &[[0.0, watts, 0.0]]);
            table.update(live(watts), &Maxima::default(), &records, DT, i == 0);
            let rows = table.rows(&records, 118);
            for row in rows.into_iter().flatten() {
                assert!(row.max >= row.live, "frame {i}: {row:?}");
            }
        }
    }

    #[test]
    fn the_rail_and_the_report_name_one_peak() {
        let (mut gate, mut records) = (RecordGate::default(), Records::default());
        let mut table = Table::default();
        assert_eq!(table.peak(), None);
        show(&mut table, live(0.0), &records);
        assert_eq!(table.peak(), None, "an engine that has made no power has no peak");
        for i in 0..200 {
            let watts = 1500.0 * i as f32;
            feed(&mut gate, &mut records, &[[0.0, watts, 0.0]]);
            table.update(live(watts), &Maxima::default(), &records, DT, false);
            let report = table.rows(&records, 0)[POWER].map(|r| r.max);
            assert_eq!(table.peak().map_or(0, |p| p.power), report.unwrap_or(0), "frame {i}");
        }
        // Standing still it shows the record's nearest digit and hundred.
        for _ in 0..30 {
            table.update(live(0.0), &Maxima::default(), &records, DT, false);
        }
        let want = (records.watts / W_PER_HP).round() as i64;
        let peak = table.peak().expect("a peak");
        assert_eq!((peak.power, peak.rpm), (want, 6000));
    }

    #[test]
    fn digits_change_at_most_ten_times_a_second() {
        let mut table = Table::default();
        let mut changes = (0, 0);
        let mut last = (0, 0);
        for i in 0..60 {
            let watts = 100_000.0 + i as f32 * 4000.0;
            let records = Records {
                watts,
                ..Records::default()
            };
            table.update(live(watts), &Maxima::default(), &records, DT, i == 0);
            let shown = (table.power.shown, table.max[POWER].shown);
            changes.0 += u32::from(shown.0 != last.0);
            changes.1 += u32::from(shown.1 != last.1);
            last = shown;
        }
        for (column, n) in [("live", changes.0), ("max", changes.1)] {
            assert!((8..=11).contains(&n), "{n} changes of {column} in a second of pulling");
        }
        // A reading that wobbles by less than the step stands still.
        let still = table.power.shown;
        for i in 0..120 {
            let wobble = if i % 2 == 0 { 1.0 } else { -1.0 };
            let watts = still as f32 * W_PER_HP * (1.0 + 0.004 * wobble);
            table.update(live(watts), &Maxima::default(), &Records::default(), DT, false);
            assert_eq!(table.power.shown, still, "frame {i}");
        }
    }

    #[test]
    fn each_side_of_the_pen_reads_on_its_own_row() {
        let mut table = Table::default();
        let read = |table: &mut Table, pen| {
            show(table, Live { pen, ..live(0.0) }, &Records::default());
            table.g.map(|f| f.shown)
        };
        assert_eq!(read(&mut table, vec2(-0.96, -0.58)), [96, 0, 58, 0]);
        assert_eq!(read(&mut table, vec2(0.18, 0.08)), [0, 18, 0, 8]);
    }

    #[test]
    fn units_follow_the_drivers_settings() {
        let records = Records {
            speed_ms: 72.87,
            watts: 313_940.0,
            watts_rpm: 6012.0,
            boost_psi: 14.2,
        };
        let mut table = Table::default();
        // The figures change with the unit on the same frame, whatever the refresh says.
        let mut figures = |(speed_unit, power_unit)| {
            let live = Live {
                speed_unit,
                power_unit,
                ..live(0.0)
            };
            table.update(live, &Maxima::default(), &records, 0.0, false);
            assert_eq!(table.peak().map(|p| (p.unit, p.rpm)), Some((power_unit, 6000)));
            table
                .rows(&records, 0)
                .map(|r| r.map(|r| (r.label, r.unit, r.max, r.decimals)))
        };
        let imperial = figures((SpeedUnit::Mph, PowerUnit::Hp));
        assert_eq!(imperial[4], Some(("SPEED", "mph", 163, 0)));
        assert_eq!(imperial[5], Some(("POWER", "hp", 421, 0)));
        assert_eq!(imperial[6], Some(("BOOST", "psi", 142, 1)));
        let metric = figures((SpeedUnit::Kmh, PowerUnit::Kw));
        assert_eq!(metric[4], Some(("SPEED", "km/h", 262, 0)));
        assert_eq!(metric[5], Some(("POWER", "kW", 314, 0)));
        assert_eq!(metric[6], Some(("BOOST", "bar", 98, 2)));
    }

    #[test]
    fn a_car_without_boost_has_no_boost_row() {
        let mut table = Table::default();
        let mut records = Records::default();
        assert_eq!(table.rows(&records, 0), [None; ROWS], "no unit is known yet");
        show(&mut table, live(0.0), &records);
        assert_eq!(table.rows(&records, 0)[BOOST], None);
        records.boost_psi = 0.8;
        assert!(table.rows(&records, 0)[BOOST].is_some());
    }
}

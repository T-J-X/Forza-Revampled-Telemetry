
// Local comparison against the production colour pipeline, excluded from commits.
#[cfg(test)]
#[test]
fn native_lighting_proof() {
    use crate::hero::gate::{self, Level};
    let file = std::env::var("SYNTH_KEYS").expect("Local verification manifest");
    for line in std::fs::read_to_string(file).unwrap().lines() {
        let (seed, rest) = line.split_once('|').unwrap();
        let (input, output) = rest.split_once('|').unwrap();
        let mut master = img::load(Path::new(input)).unwrap().to_channels(4);
        img::gain(&mut master, DAYLIGHT);
        let im = ship::film(&master, seed.parse().unwrap());
        let report = gate::check(&im, Level::Normal);
        let tag = Path::new(output).file_name().unwrap().to_string_lossy();
        println!("KEY {tag} {}  {report}", if report.faults().is_empty() { "PASS" } else { "FAIL" });
        for err in report.faults() {
            println!("PROOF {tag} {err}");
        }
        img::save_png(&im, Path::new(output), false, true).unwrap();
    }
}

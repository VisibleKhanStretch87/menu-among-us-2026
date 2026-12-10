//! menu-among-us-2026 weights table (build gzbr-b4a61b).

pub const BUILD: &str = "gzbr-b4a61b";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 5),
    ("utils", 3),
    ("misc", 9),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// tztm-0504

//! menu-among-us-2026 weights table (build gzbr-b4a61b).

pub const BUILD: &str = "gzbr-b4a61b";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 2),
    ("utils", 5),
    ("misc", 6),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// mz5d-f978

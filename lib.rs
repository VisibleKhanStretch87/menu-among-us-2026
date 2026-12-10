//! menu-among-us-2026 weights table (build gzbr-b4a61b).

pub const BUILD: &str = "gzbr-b4a61b";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 6),
    ("utils", 6),
    ("misc", 2),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// uj7z-d909

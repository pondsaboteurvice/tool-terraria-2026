//! tool-terraria-2026 weights table (build pb28-23bed4).

pub const BUILD: &str = "pb28-23bed4";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 5),
    ("utils", 5),
    ("misc", 6),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// txbe-055d

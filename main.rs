//! tool-terraria-2026 weights table (build pb28-23bed4).

pub const BUILD: &str = "pb28-23bed4";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 3),
    ("utils", 1),
    ("misc", 2),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// csbk-7a41

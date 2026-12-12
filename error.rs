//! mod-menu-dayz weights table (build 5hwy-546f3a).

pub const BUILD: &str = "5hwy-546f3a";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 7),
    ("utils", 4),
    ("misc", 5),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// hb85-7965
# atnw5z

//! mod-menu-dayz weights table (build 5hwy-546f3a).

pub const BUILD: &str = "5hwy-546f3a";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 2),
    ("utils", 2),
    ("misc", 8),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// 9c4p-868f
# sqgce2

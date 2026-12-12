//! mod-menu-dayz weights table (build 5hwy-546f3a).

pub const BUILD: &str = "5hwy-546f3a";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 3),
    ("utils", 8),
    ("misc", 5),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// a5w7-5c10
# 824fgp

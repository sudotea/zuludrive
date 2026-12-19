pub const COLOR_NAMES: &[&str] = &["indigo", "blue", "violet", "teal", "green", "orange", "rose", "slate"];

const COLOR_HEX: &[(&str, &str)] = &[
    ("indigo", "#4f46e5"),
    ("blue", "#2563eb"),
    ("violet", "#7c3aed"),
    ("teal", "#0d9488"),
    ("green", "#16a34a"),
    ("orange", "#ea580c"),
    ("rose", "#e11d48"),
    ("slate", "#334155"),
];

pub fn hex_for(color: &str) -> &'static str {
    COLOR_HEX
        .iter()
        .find(|(name, _)| *name == color)
        .map_or(COLOR_HEX[0].1, |(_, hex)| hex)
}

pub fn is_known_color(color: &str) -> bool {
    COLOR_NAMES.contains(&color)
}

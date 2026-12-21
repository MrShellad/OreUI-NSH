//! Gate test: components must not contain hardcoded color literals.
//! Every color must be sourced from the 3-layer Design Token system (`src/theme`).

use std::{fs, path::Path};

const LITERALS: &[&str] = &[
    "rgb(",
    "rgba(",
    "hsl(",
    "hsla(",
    "oklch(",
    "oklab(",
    "lab(",
    "lch(",
    "Hsla {",
    "Rgba {",
    "Color::parse",
    "Color(0x",
];

fn has_hex_literal(line: &str) -> bool {
    line.match_indices('#').any(|(i, _)| {
        let digits = line[i + 1..]
            .chars()
            .take_while(char::is_ascii_hexdigit)
            .count();
        matches!(digits, 3 | 4 | 6 | 8)
            && !line[i + 1 + digits..]
                .chars()
                .next()
                .is_some_and(|c| c.is_alphanumeric() || c == '_')
    })
}

fn scan_dir(dir: &Path, found: &mut Vec<String>) {
    if !dir.exists() {
        return;
    }
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            scan_dir(&path, found);
            continue;
        }
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let source = fs::read_to_string(&path).unwrap();
        for (idx, line) in source.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            if LITERALS.iter().any(|lit| code.contains(lit)) || has_hex_literal(code) {
                found.push(format!("{}:{}: {}", path.display(), idx + 1, line.trim()));
            }
        }
    }
}

#[test]
fn components_have_no_color_literals() {
    let mut found = Vec::new();
    scan_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src/components"),
        &mut found,
    );
    assert!(
        found.is_empty(),
        "Hardcoded color literals found in src/components:\n{}",
        found.join("\n")
    );
}

#[test]
fn literal_detector_sanity_check() {
    assert!(has_hex_literal(r##"bg("#3c8527")"##));
    assert!(has_hex_literal("#fff"));
    assert!(!has_hex_literal("#[component]"));
    assert!(!has_hex_literal("issue #12345"));
}

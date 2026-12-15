//! Shared, bundled UI strings. No network or document content is involved.
use std::{collections::HashMap, sync::LazyLock};

pub const LANGUAGES: [(&str, &str); 9] = [
    ("en", "English"),
    ("fa", "فارسی"),
    ("zh", "简体中文"),
    ("ru", "Русский"),
    ("hi", "हिन्दी"),
    ("de", "Deutsch"),
    ("fr", "Français"),
    ("es", "Español"),
    ("ar", "العربية"),
];
pub fn index(code: &str) -> usize {
    LANGUAGES.iter().position(|v| v.0 == code).unwrap_or(0)
}
pub fn valid(code: &str) -> &'static str {
    LANGUAGES[index(code)].0
}

type Catalog = HashMap<String, HashMap<String, String>>;
static TEXT: LazyLock<Catalog> = LazyLock::new(|| {
    let source = include_str!("../ui/locales.js").trim();
    serde_json::from_str(
        source
            .strip_prefix("export default ")
            .and_then(|v| v.strip_suffix(';'))
            .unwrap_or("{}"),
    )
    .unwrap_or_default()
});
pub fn get<'a>(code: &str, en: &'a str, fa: &'a str) -> &'a str {
    match code {
        "en" => en,
        "fa" => fa,
        _ => TEXT
            .get(code)
            .and_then(|table| table.get(en))
            .map_or(en, String::as_str),
    }
}
#[test]
fn locale_keys_and_fallback() {
    assert_eq!(TEXT.len(), LANGUAGES.len() - 2);
    for &(code, _) in &LANGUAGES[2..] {
        let table = &TEXT[code];
        assert!(table.len() > 530);
        assert!(TEXT["zh"]
            .keys()
            .all(|key| table.get(key).is_some_and(|s| !s.trim().is_empty())));
        assert_ne!(get(code, "Open", ""), "Open");
    }
    assert_eq!(valid("xx"), "en");
    assert_eq!(get("ar", "unknown", ""), "unknown");
}

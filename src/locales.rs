use crate::types::Language;
use std::collections::HashMap;
use std::sync::OnceLock;

static LOCALE_MAPS: OnceLock<HashMap<&'static str, HashMap<String, String>>> = OnceLock::new();

fn load_maps() -> &'static HashMap<&'static str, HashMap<String, String>> {
    LOCALE_MAPS.get_or_init(|| {
        let mut m = HashMap::new();
        let pairs: [(&str, &str); 10] = [
            ("en", include_str!("../assets/locales/en.json")),
            ("id", include_str!("../assets/locales/id.json")),
            ("es", include_str!("../assets/locales/es.json")),
            ("fr", include_str!("../assets/locales/fr.json")),
            ("ch", include_str!("../assets/locales/ch.json")),
            ("de", include_str!("../assets/locales/de.json")),
            ("tr", include_str!("../assets/locales/tr.json")),
            ("ru", include_str!("../assets/locales/ru.json")),
            ("ua", include_str!("../assets/locales/ua.json")),
            ("ko", include_str!("../assets/locales/ko.json")),
        ];
        for (code, raw) in pairs {
            let parsed: HashMap<String, String> = serde_json::from_str(raw).unwrap_or_default();
            m.insert(code, parsed);
        }
        m
    })
}

pub fn tr<'a>(lang: Language, id: &str, fallback: &'a str) -> String {
    if lang == Language::En {
        return fallback.to_string();
    }
    let maps = load_maps();
    if let Some(map) = maps.get(lang.code()) {
        if let Some(val) = map.get(id) {
            if !val.is_empty() {
                return val.clone();
            }
        }
    }
    fallback.to_string()
}

pub fn tr_vars(lang: Language, id: &str, fallback: &str, vars: &[(&str, &str)]) -> String {
    let mut s = tr(lang, id, fallback);
    for (k, v) in vars {
        s = s.replace(&format!("{{{k}}}"), v);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_indonesian_locale_loaded() {
        assert_eq!(tr(Language::Id, "sceneSelector.settingsTitle", "Settings"), "Pengaturan");
        assert_eq!(tr(Language::Id, "ryzenAdjBottomBar.apply", "Apply"), "Terapkan");
        assert_eq!(tr(Language::En, "sceneSelector.settingsTitle", "Settings"), "Settings");
    }
}

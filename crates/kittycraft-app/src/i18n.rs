//! Embedded 7-locale (+ 2 pseudolocale) TSV translation engine for KittyCraft.
//!
//! Loads all 9 catalogs (`en`, `de`, `fr`, `es`, `ja`, `ko`, `zh`, `en-XA`, `ar-XB`)
//! into fast in-memory lookup maps once at startup. Every user-visible UI string
//! and `kittycraft-core` catalog prose field passes through [`t`] or [`t_fmt`],
//! so switching locales immediately translates 100% of the application --
//! including `en` when the Rust source keys are German.

use std::collections::HashMap;
use std::sync::{OnceLock, RwLock};

#[cfg(test)]
pub const LOCALE_CODES: [&str; 9] = ["en", "de", "fr", "es", "ja", "ko", "zh", "en-XA", "ar-XB"];

const TSV_EN: &str = include_str!("../../../i18n/en.tsv");
const TSV_DE: &str = include_str!("../../../i18n/de.tsv");
const TSV_FR: &str = include_str!("../../../i18n/fr.tsv");
const TSV_ES: &str = include_str!("../../../i18n/es.tsv");
const TSV_JA: &str = include_str!("../../../i18n/ja.tsv");
const TSV_KO: &str = include_str!("../../../i18n/ko.tsv");
const TSV_ZH: &str = include_str!("../../../i18n/zh.tsv");
const TSV_EN_XA: &str = include_str!("../../../i18n/en-XA.tsv");
const TSV_AR_XB: &str = include_str!("../../../i18n/ar-XB.tsv");

struct Catalogs {
    by_locale: HashMap<String, HashMap<String, String>>,
}

static CATALOGS: OnceLock<Catalogs> = OnceLock::new();
static ACTIVE_LOCALE: OnceLock<RwLock<String>> = OnceLock::new();

fn unescape_tsv(raw: &str) -> String {
    raw.replace("\\n", "\n").replace("\\t", "\t")
}

fn parse_tsv_map(raw: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut parts = line.split('\t');
        let Some(first) = parts.next() else {
            continue;
        };
        let Some(second) = parts.next() else {
            continue;
        };
        let third = parts.next();
        if first == "@id" || first == "@plural" {
            if let Some(val) = third {
                map.insert(second.to_string(), unescape_tsv(val));
            }
        } else if let Some(val) = third {
            map.insert(unescape_tsv(second), unescape_tsv(val));
        } else {
            map.insert(unescape_tsv(first), unescape_tsv(second));
        }
    }
    map
}

fn catalogs() -> &'static Catalogs {
    CATALOGS.get_or_init(|| {
        let pairs: [(&str, &str); 9] = [
            ("en", TSV_EN),
            ("de", TSV_DE),
            ("fr", TSV_FR),
            ("es", TSV_ES),
            ("ja", TSV_JA),
            ("ko", TSV_KO),
            ("zh", TSV_ZH),
            ("en-XA", TSV_EN_XA),
            ("ar-XB", TSV_AR_XB),
        ];
        let mut by_locale = HashMap::with_capacity(pairs.len());
        for (code, raw) in pairs {
            by_locale.insert(code.to_ascii_lowercase(), parse_tsv_map(raw));
        }
        Catalogs { by_locale }
    })
}

fn active_lock() -> &'static RwLock<String> {
    ACTIVE_LOCALE.get_or_init(|| RwLock::new("en".to_string()))
}

/// Set the active locale code for the current frame (e.g. `"en"`, `"de"`, `"ja"`).
pub fn set_active(code: &str) {
    let norm = code.trim().to_ascii_lowercase();
    if let Ok(mut guard) = active_lock().write() {
        if *guard != norm {
            *guard = norm;
        }
    }
}

/// Return the currently active locale code (lowercase).
#[allow(dead_code)]
pub fn active_code() -> String {
    active_lock()
        .read()
        .map(|g| g.clone())
        .unwrap_or_else(|_| "en".to_string())
}

/// Translate `source` for an explicit locale code.
pub fn t_for(locale: &str, source: &str) -> String {
    let norm = locale.trim().to_ascii_lowercase();
    let cats = catalogs();
    if let Some(map) = cats.by_locale.get(&norm) {
        if let Some(val) = map.get(source) {
            return val.clone();
        }
    }
    if norm != "en" {
        if let Some(en_map) = cats.by_locale.get("en") {
            if let Some(val) = en_map.get(source) {
                return val.clone();
            }
        }
    }
    source.to_string()
}

/// Translate `source` using the currently active locale.
pub fn t(source: &str) -> String {
    let code = active_code();
    t_for(&code, source)
}

/// Translate a parameterized template string and substitute `{key}` placeholders.
pub fn t_fmt(source: &str, vars: &[(&str, &str)]) -> String {
    let mut out = t(source);
    for (k, v) in vars {
        let needle = format!("{{{k}}}");
        out = out.replace(&needle, v);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn extract_placeholders(s: &str) -> Vec<String> {
        let mut out = Vec::new();
        let bytes = s.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'{' {
                if let Some(end) = s[i + 1..].find('}') {
                    let name = &s[i + 1..i + 1 + end];
                    if !name.is_empty()
                        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                    {
                        out.push(name.to_string());
                    }
                    i += end + 2;
                    continue;
                }
            }
            i += 1;
        }
        out.sort();
        out
    }

    fn raw_catalogs() -> [(&'static str, &'static str); 9] {
        [
            ("en", TSV_EN),
            ("de", TSV_DE),
            ("fr", TSV_FR),
            ("es", TSV_ES),
            ("ja", TSV_JA),
            ("ko", TSV_KO),
            ("zh", TSV_ZH),
            ("en-XA", TSV_EN_XA),
            ("ar-XB", TSV_AR_XB),
        ]
    }

    fn has_japanese(s: &str) -> bool {
        s.chars().any(|c| {
            ('\u{3040}'..='\u{309F}').contains(&c)
                || ('\u{30A0}'..='\u{30FF}').contains(&c)
                || ('\u{4E00}'..='\u{9FFF}').contains(&c)
        })
    }

    fn has_korean(s: &str) -> bool {
        s.chars().any(|c| ('\u{AC00}'..='\u{D7AF}').contains(&c))
    }

    fn has_chinese(s: &str) -> bool {
        s.chars().any(|c| ('\u{4E00}'..='\u{9FFF}').contains(&c))
    }

    #[test]
    fn all_en_keys_exist_in_every_catalog_and_placeholders_match() {
        let cats = catalogs();
        let en_opt = cats.by_locale.get("en");
        assert!(en_opt.is_some(), "en catalog must be loaded");
        let Some(en) = en_opt else {
            return;
        };
        assert!(
            en.len() >= 250,
            "expected full catalog coverage (>=250 keys), got {}",
            en.len()
        );

        let en_keys: BTreeSet<&String> = en.keys().collect();
        for code in LOCALE_CODES {
            let norm = code.to_ascii_lowercase();
            let map_opt = cats.by_locale.get(&norm);
            assert!(map_opt.is_some(), "missing catalog for locale {code}");
            let Some(map) = map_opt else {
                return;
            };
            let missing: Vec<&String> = en_keys
                .iter()
                .copied()
                .filter(|k| !map.contains_key(*k))
                .collect();
            assert!(
                missing.is_empty(),
                "locale {code} is missing {} keys, first 5: {:?}",
                missing.len(),
                &missing[..missing.len().min(5)]
            );
            for (k, v) in map {
                if let Some(en_v) = en.get(k) {
                    assert_eq!(
                        extract_placeholders(en_v),
                        extract_placeholders(v),
                        "placeholder mismatch in {code} for key '{k}'"
                    );
                }
            }
        }
    }

    #[test]
    fn en_actually_translates_german_sources() {
        let cats = catalogs();
        let en_opt = cats.by_locale.get("en");
        let de_opt = cats.by_locale.get("de");
        assert!(
            en_opt.is_some() && de_opt.is_some(),
            "en and de catalogs must exist"
        );
        let (Some(en), Some(de)) = (en_opt, de_opt) else {
            return;
        };
        let mut diff_count = 0usize;
        for (k, en_v) in en {
            if let Some(de_v) = de.get(k) {
                if en_v != de_v {
                    diff_count += 1;
                }
            }
        }
        assert!(
            diff_count * 10 >= en.len() * 7,
            "en.tsv must genuinely translate German sources (only {diff_count}/{} differ from de.tsv)",
            en.len()
        );
        assert_eq!(t_for("en", "Berater & Match"), "Advisor & Match");
        assert_eq!(t_for("de", "Berater & Match"), "Berater & Match");
    }

    #[test]
    fn cjk_and_romance_catalogs_are_genuinely_translated() {
        let cats = catalogs();
        let all_opt = (
            cats.by_locale.get("en"),
            cats.by_locale.get("de"),
            cats.by_locale.get("fr"),
            cats.by_locale.get("es"),
            cats.by_locale.get("ja"),
            cats.by_locale.get("ko"),
            cats.by_locale.get("zh"),
        );
        assert!(
            matches!(
                all_opt,
                (
                    Some(_),
                    Some(_),
                    Some(_),
                    Some(_),
                    Some(_),
                    Some(_),
                    Some(_)
                )
            ),
            "all 7 primary catalogs must exist"
        );
        let (Some(en), Some(de), Some(fr), Some(es), Some(ja), Some(ko), Some(zh)) = all_opt else {
            return;
        };

        let ja_hits = ja.values().filter(|v| has_japanese(v)).count();
        let ko_hits = ko.values().filter(|v| has_korean(v)).count();
        let zh_hits = zh.values().filter(|v| has_chinese(v)).count();
        assert!(
            ja_hits * 10 >= ja.len() * 8,
            "ja.tsv should contain Japanese script in >=80% of entries ({ja_hits}/{})",
            ja.len()
        );
        assert!(
            ko_hits * 10 >= ko.len() * 8,
            "ko.tsv should contain Hangul script in >=80% of entries ({ko_hits}/{})",
            ko.len()
        );
        assert!(
            zh_hits * 10 >= zh.len() * 8,
            "zh.tsv should contain Han script in >=80% of entries ({zh_hits}/{})",
            zh.len()
        );

        let fr_distinct = fr
            .iter()
            .filter(|(k, v)| {
                en.get(*k).map(String::as_str) != Some(v.as_str())
                    && de.get(*k).map(String::as_str) != Some(v.as_str())
            })
            .count();
        let es_distinct = es
            .iter()
            .filter(|(k, v)| {
                en.get(*k).map(String::as_str) != Some(v.as_str())
                    && de.get(*k).map(String::as_str) != Some(v.as_str())
            })
            .count();
        assert!(
            fr_distinct * 10 >= fr.len() * 7,
            "fr.tsv must be genuinely translated ({fr_distinct}/{} distinct from en and de)",
            fr.len()
        );
        assert!(
            es_distinct * 10 >= es.len() * 7,
            "es.tsv must be genuinely translated ({es_distinct}/{} distinct from en and de)",
            es.len()
        );
    }

    #[test]
    fn no_em_dashes_in_any_catalog() {
        for (code, raw) in raw_catalogs() {
            assert!(
                !raw.contains('\u{2014}'),
                "em dash (U+2014) found in i18n/{code}.tsv"
            );
        }
    }
}

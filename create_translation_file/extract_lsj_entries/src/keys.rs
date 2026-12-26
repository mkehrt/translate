//! The key list given with `--keys`, and matching LSJ entry keys against it.
//!
//! The key list is a JSON list of lemmas. Each lemma is a list of alternate
//! Beta Code forms (`["ou(/tw", "ou(/tws"]`), or a single string for a lemma
//! with one form. A lemma matches an entry if any of its forms does.
//!
//! In loose matching (the default), forms and entry keys are compared after
//! [`normalize`]: the homograph number and vowel-length marks are dropped, so
//! `ei)mi/` matches `ei)mi/1` and `ei)mi/2`, and `me/xri` matches `me/xri^`.
//! A capitalized form also matches the lowercase key (`*xristo/s` matches
//! `xristo/s`). A lowercase form matches a capitalized key only as a
//! fallback, when none of the lemma's forms matches any other key: LSJ
//! capitalizes some words that sources write in lowercase (`*sa/bbaton`,
//! `*ma/gos`), but where both exist the capital usually marks a different
//! word (Στέφανος, στέφανος).
//!
//! In exact matching, a form must equal the entry key.

use std::collections::HashMap;
use std::error::Error;

#[derive(serde::Deserialize)]
#[serde(untagged)]
enum Lemma {
    One(String),
    Forms(Vec<String>),
}

/// The key list: lemmas in input order, and indexes from the string an
/// entry key must have (after normalization, in loose mode) to the lemmas
/// it matches.
pub struct Keys {
    pub lemmas: Vec<Vec<String>>,
    loose: bool,
    index: HashMap<String, Vec<usize>>,
    /// Lowercase forms, for matching capitalized keys as a fallback.
    fallback: HashMap<String, Vec<usize>>,
}

fn add(index: &mut HashMap<String, Vec<usize>>, key: String, lemma: usize) {
    let lemmas = index.entry(key).or_default();
    if !lemmas.contains(&lemma) {
        lemmas.push(lemma);
    }
}

impl Keys {
    /// Reads a key list from a JSON file.
    pub fn read(path: &str, loose: bool) -> Result<Keys, Box<dyn Error>> {
        let text =
            std::fs::read_to_string(path).map_err(|e| format!("{path}: cannot read: {e}"))?;
        Keys::parse(&text, loose).map_err(|e| format!("{path}: {e}").into())
    }

    fn parse(text: &str, loose: bool) -> Result<Keys, String> {
        let lemmas: Vec<Lemma> = serde_json::from_str(text)
            .map_err(|e| format!("expected a JSON list of strings or lists of strings: {e}"))?;
        let lemmas: Vec<Vec<String>> = lemmas
            .into_iter()
            .map(|l| match l {
                Lemma::One(form) => vec![form],
                Lemma::Forms(forms) => forms,
            })
            .collect();
        if let Some(i) = lemmas.iter().position(Vec::is_empty) {
            return Err(format!("lemma {i} has no forms"));
        }

        let mut index = HashMap::new();
        let mut fallback = HashMap::new();
        for (i, forms) in lemmas.iter().enumerate() {
            for form in forms {
                if !loose {
                    add(&mut index, form.clone(), i);
                    continue;
                }
                let n = normalize(form);
                if n.contains('*') {
                    add(&mut index, lowercase(&n), i);
                } else {
                    add(&mut fallback, n.clone(), i);
                }
                add(&mut index, n, i);
            }
        }
        Ok(Keys {
            lemmas,
            loose,
            index,
            fallback,
        })
    }

    /// The lemmas (indexes into `lemmas`) that an entry with this key matches.
    pub fn lemmas_for(&self, key: &str) -> &[usize] {
        let found = if self.loose {
            self.index.get(&normalize(key))
        } else {
            self.index.get(key)
        };
        found.map_or(&[], Vec::as_slice)
    }

    /// The lemmas that an entry with this key matches only as a fallback:
    /// the key is capitalized and a lemma has the lowercase form. Use these
    /// for a lemma only if [`Keys::lemmas_for`] gave it no entry.
    pub fn fallback_lemmas_for(&self, key: &str) -> &[usize] {
        if !self.loose || !key.contains('*') {
            return &[];
        }
        self.fallback
            .get(&lowercase(&normalize(key)))
            .map_or(&[], Vec::as_slice)
    }
}

/// All LSJ entry keys, for resolving cross-references.
#[derive(Default)]
pub struct KeyIndex {
    by_normalized: HashMap<String, Vec<String>>,
}

impl KeyIndex {
    pub fn add(&mut self, key: &str) {
        self.by_normalized
            .entry(normalize(key))
            .or_default()
            .push(key.to_string());
    }

    /// The one key a cross-reference target names, if there is exactly one.
    /// The target is compared like a lemma form in loose matching, and a
    /// capitalized target also matches a lowercase key (`*ei)/dw` finds
    /// `ei)/dw`). Targets that are a stem (`gign-`), several words or a
    /// list (`o)belo/s, o)bolo/s`), or that match several keys, give None.
    pub fn resolve(&self, target: &str) -> Option<&str> {
        let t = target.trim().trim_end_matches(['.', ',', ';', ':']);
        if t.is_empty() || t.ends_with('-') || t.contains([' ', ',']) {
            return None;
        }
        let n = normalize(t);
        let mut found = self.by_normalized.get(&n);
        if found.is_none() && n.contains('*') {
            found = self.by_normalized.get(&lowercase(&n));
        }
        match found.map(Vec::as_slice) {
            Some([one]) => Some(one),
            _ => None,
        }
    }
}

/// Drops a trailing homograph number and the vowel-length marks `^` and `_`.
pub fn normalize(key: &str) -> String {
    key.trim_end_matches(|c: char| c.is_ascii_digit())
        .chars()
        .filter(|&c| c != '^' && c != '_')
        .collect()
}

/// Rewrites capitals as lowercase letters: `*)iwa/nnhs` -> `i)wa/nnhs`.
/// A capital is `*`, then its diacritics, then the letter; the lowercase
/// letter has its diacritics after it.
pub fn lowercase(key: &str) -> String {
    let mut out = String::with_capacity(key.len());
    let mut chars = key.chars();
    while let Some(c) = chars.next() {
        if c != '*' {
            out.push(c);
            continue;
        }
        let mut marks = String::new();
        for d in chars.by_ref() {
            if d.is_ascii_alphabetic() {
                out.push(d);
                break;
            }
            marks.push(d);
        }
        out.push_str(&marks);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes() {
        assert_eq!(normalize("ei)mi/1"), "ei)mi/");
        assert_eq!(normalize("ou)18"), "ou)");
        assert_eq!(normalize("me/xri^"), "me/xri");
        assert_eq!(normalize("pe/ru^si"), "pe/rusi");
        assert_eq!(normalize("lo/gos"), "lo/gos");
    }

    #[test]
    fn lowercases() {
        assert_eq!(lowercase("*)iwa/nnhs"), "i)wa/nnhs");
        assert_eq!(lowercase("*xristo/s"), "xristo/s");
        assert_eq!(lowercase("*(/annas"), "a(/nnas");
        assert_eq!(lowercase("lo/gos"), "lo/gos");
    }

    #[test]
    fn matches_loosely() {
        let k = Keys::parse(
            r#"[["ei)mi/"], "*xristo/s", ["ou(/tw", "ou(/tws"], "lo/gos"]"#,
            true,
        )
        .unwrap();
        assert_eq!(k.lemmas_for("ei)mi/1"), [0]);
        assert_eq!(k.lemmas_for("ei)mi/2"), [0]);
        assert_eq!(k.lemmas_for("xristo/s"), [1]);
        assert_eq!(k.lemmas_for("*xristo/s"), [1]);
        assert_eq!(k.lemmas_for("ou(/tws"), [2]);
        assert!(k.lemmas_for("*lo/gos").is_empty());
        assert_eq!(k.fallback_lemmas_for("*lo/gos"), [3]);
        assert!(k.fallback_lemmas_for("lo/gos").is_empty());
        assert!(k.fallback_lemmas_for("*xristo/s").is_empty());
        assert!(k.lemmas_for("lo/gos2").len() == 1);
    }

    #[test]
    fn matches_exactly() {
        let k = Keys::parse(r#"["ei)mi/", "*xristo/s"]"#, false).unwrap();
        assert!(k.lemmas_for("ei)mi/1").is_empty());
        assert!(k.lemmas_for("xristo/s").is_empty());
        assert_eq!(k.lemmas_for("*xristo/s"), [1]);
        assert!(k.fallback_lemmas_for("*ei)mi/").is_empty());
    }

    #[test]
    fn resolves_cross_references() {
        let mut k = KeyIndex::default();
        for key in ["e)qe/lw", "ei)/dw", "pa=s1", "pa=s2", "de/ka"] {
            k.add(key);
        }
        assert_eq!(k.resolve("e)qe/lw"), Some("e)qe/lw"));
        assert_eq!(k.resolve("*ei)/dw"), Some("ei)/dw"));
        assert_eq!(k.resolve("de/ka."), Some("de/ka"));
        assert_eq!(k.resolve("pa=s"), None);
        assert_eq!(k.resolve("gign-"), None);
        assert_eq!(k.resolve("de/ka, e)qe/lw"), None);
        assert_eq!(k.resolve("no/such"), None);
    }

    #[test]
    fn rejects_empty_lemma() {
        assert!(Keys::parse(r#"["a", []]"#, true).is_err());
    }
}

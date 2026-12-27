//! Matching lemmas against LSJ entry keys.
//!
//! A lemma is a set of alternate Beta Code forms (`["ou(/tw", "ou(/tws"]`,
//! usually one). Forms and keys are compared after [`normalize`], which
//! drops the homograph number and the vowel-length marks, so `ei)mi/`
//! matches `ei)mi/1` and `ei)mi/2`, and `me/xri` matches `me/xri^`. Each
//! match has a [`Step`]; the caller uses a lemma's matches of the first
//! step that has any:
//!
//!   1. [`Step::Direct`]: form and key are the same.
//!   2. [`Step::Case`]: a capitalized form matches the lowercase key
//!      (`*sa/rdeis`, `sa/rdeis`), or a lowercase form the capitalized key
//!      (`sa/bbaton`, `*sa/bbaton`). LSJ capitalizes some words that the
//!      text writes in lowercase, and the reverse; where both exist they
//!      are usually different words (Ῥώμη, ῥώμη "strength"), so this step
//!      is only used when no key matches directly.
//!   3. [`Step::Alias`]: the alias table maps the form to the key the word
//!      is listed under when the spelling differs: Koine to Attic
//!      (`ginw/skw` to `gignw/skw`), a middle verb to its active
//!      (`fobe/omai` to `fobe/w`). Alias keys are also compared loosely,
//!      except that an alias with a homograph number (`xra/w2`) names only
//!      that entry.

use std::collections::HashMap;

/// One alias: a lemma form and the LSJ key it is listed under.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Alias {
    pub lemma: String,
    pub lsj: String,
}

/// Reads an alias table: a JSON list of `{"lemma": form, "lsj": key}`.
/// A form listed more than once matches each key.
pub fn read_aliases(path: &str) -> Result<Vec<Alias>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: cannot read: {e}"))?;
    parse_aliases(&text).map_err(|e| format!("{path}: {e}"))
}

fn parse_aliases(text: &str) -> Result<Vec<Alias>, String> {
    serde_json::from_str(text).map_err(|e| {
        format!(r#"expected a JSON list of {{"lemma": ..., "lsj": ...}} objects: {e}"#)
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Step {
    Direct,
    Case,
    Alias,
}

/// A lemma form that an entry key matches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Match {
    /// Index of the lemma.
    pub lemma: usize,
    /// Index of the form within the lemma.
    pub form: usize,
    pub step: Step,
}

/// Lemma forms, indexed by the normalized key they match at each step.
pub struct Matcher {
    direct: HashMap<String, Vec<(usize, usize)>>,
    /// Capitalized forms, lowercased.
    lowered: HashMap<String, Vec<(usize, usize)>>,
    aliased: HashMap<String, Vec<(usize, usize)>>,
}

fn add(index: &mut HashMap<String, Vec<(usize, usize)>>, key: String, at: (usize, usize)) {
    let v = index.entry(key).or_default();
    if !v.contains(&at) {
        v.push(at);
    }
}

impl Matcher {
    /// Indexes the forms of each lemma, and the aliases of those forms.
    /// Aliases for forms no lemma has are ignored.
    pub fn new(lemmas: &[Vec<String>], aliases: &[Alias]) -> Matcher {
        let mut by_form: HashMap<&str, Vec<&str>> = HashMap::new();
        for alias in aliases {
            by_form.entry(&alias.lemma).or_default().push(&alias.lsj);
        }
        let mut m = Matcher {
            direct: HashMap::new(),
            lowered: HashMap::new(),
            aliased: HashMap::new(),
        };
        for (i, forms) in lemmas.iter().enumerate() {
            for (j, form) in forms.iter().enumerate() {
                let n = normalize(form);
                if n.contains('*') {
                    add(&mut m.lowered, lowercase(&n), (i, j));
                }
                add(&mut m.direct, n, (i, j));
                for key in by_form.get(form.as_str()).into_iter().flatten() {
                    add(&mut m.aliased, alias_key(key), (i, j));
                }
            }
        }
        m
    }

    /// The lemma forms an entry with this key matches, at every step.
    pub fn matches(&self, key: &str) -> Vec<Match> {
        let n = normalize(key);
        let mut out = Vec::new();
        let mut push = |found: Option<&Vec<(usize, usize)>>, step| {
            for &(lemma, form) in found.into_iter().flatten() {
                let m = Match { lemma, form, step };
                if !out.contains(&m) {
                    out.push(m);
                }
            }
        };
        push(self.direct.get(&n), Step::Direct);
        if n.contains('*') {
            // A lowercase form; a capitalized form lowercases to a string
            // with no '*', so `direct` holds only lowercase forms here.
            push(self.direct.get(&lowercase(&n)), Step::Case);
        } else {
            push(self.lowered.get(&n), Step::Case);
        }
        push(self.aliased.get(&n), Step::Alias);
        push(self.aliased.get(&alias_key(key)), Step::Alias);
        out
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
    /// The target is compared like a lemma form, and a capitalized target
    /// also matches a lowercase key (`*ei)/dw` finds `ei)/dw`). Targets that
    /// are a stem (`gign-`), several words or a list (`o)belo/s,
    /// o)bolo/s`), or that match several keys, give None.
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
    strip_homograph(key)
        .chars()
        .filter(|&c| c != '^' && c != '_')
        .collect()
}

/// Drops a trailing homograph number: `ei)mi/1` -> `ei)mi/`.
pub fn strip_homograph(key: &str) -> &str {
    key.trim_end_matches(|c: char| c.is_ascii_digit())
}

/// Drops the vowel-length marks, keeping any homograph number.
fn alias_key(key: &str) -> String {
    key.chars().filter(|&c| c != '^' && c != '_').collect()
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

    fn lemmas(l: &[&[&str]]) -> Vec<Vec<String>> {
        l.iter()
            .map(|forms| forms.iter().map(|f| f.to_string()).collect())
            .collect()
    }

    fn found(m: &Matcher, key: &str) -> Vec<(usize, usize, Step)> {
        m.matches(key)
            .into_iter()
            .map(|m| (m.lemma, m.form, m.step))
            .collect()
    }

    #[test]
    fn normalizes() {
        assert_eq!(normalize("ei)mi/1"), "ei)mi/");
        assert_eq!(normalize("ou)18"), "ou)");
        assert_eq!(normalize("me/xri^"), "me/xri");
        assert_eq!(normalize("pe/ru^si"), "pe/rusi");
        assert_eq!(normalize("lo/gos"), "lo/gos");
        assert_eq!(strip_homograph("me/xri^2"), "me/xri^");
    }

    #[test]
    fn lowercases() {
        assert_eq!(lowercase("*)iwa/nnhs"), "i)wa/nnhs");
        assert_eq!(lowercase("*xristo/s"), "xristo/s");
        assert_eq!(lowercase("*(/annas"), "a(/nnas");
        assert_eq!(lowercase("lo/gos"), "lo/gos");
    }

    #[test]
    fn matches_by_step() {
        use Step::*;
        let m = Matcher::new(
            &lemmas(&[
                &["ei)mi/"],
                &["*(rw/mh"],
                &["ou(/tw", "ou(/tws"],
                &["lo/gos"],
            ]),
            &[],
        );
        assert_eq!(found(&m, "ei)mi/1"), [(0, 0, Direct)]);
        assert_eq!(found(&m, "ei)mi/2"), [(0, 0, Direct)]);
        assert_eq!(found(&m, "*(rw/mh"), [(1, 0, Direct)]);
        assert_eq!(found(&m, "r(w/mh"), [(1, 0, Case)]);
        assert_eq!(found(&m, "ou(/tws"), [(2, 1, Direct)]);
        assert_eq!(found(&m, "*lo/gos"), [(3, 0, Case)]);
        assert_eq!(found(&m, "lo/gos2"), [(3, 0, Direct)]);
        assert!(found(&m, "a)/llos").is_empty());
    }

    #[test]
    fn matches_aliases() {
        let aliases = parse_aliases(
            r#"[{"lemma": "ginw/skw", "lsj": "gignw/skw"},
                {"lemma": "xra/omai", "lsj": "xra/w2"},
                {"lemma": "a)/llo", "lsj": "x"}]"#,
        )
        .unwrap();
        let m = Matcher::new(&lemmas(&[&["ginw/skw"], &["xra/omai"]]), &aliases);
        assert_eq!(found(&m, "gignw/skw"), [(0, 0, Step::Alias)]);
        assert_eq!(found(&m, "gi^gnw/skw2"), [(0, 0, Step::Alias)]);
        assert_eq!(found(&m, "xra/w2"), [(1, 0, Step::Alias)]);
        assert!(found(&m, "xra/w1").is_empty());
        assert!(found(&m, "x").is_empty());
    }

    #[test]
    fn rejects_bad_aliases() {
        assert!(parse_aliases(r#"{"a": "b"}"#).is_err());
        assert!(parse_aliases(r#"[{"lemma": "a", "lsj": "b", "x": 1}]"#).is_err());
        assert!(parse_aliases(r#"[{"lemma": "a"}]"#).is_err());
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
}

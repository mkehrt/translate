//! Looking up lemmas in LSJ: from each lemma to its key, and from each key
//! to the summaries of the entries it names.
//!
//! A lemma's entries are its matches at the first [`Step`] that has any
//! (see [`crate::matching`]), except that its alias matches replace them if
//! none of them has glosses (gi/nomai is only "v. gign-"). Then, for each
//! lemma none of whose entries has glosses, each entry whose first
//! cross-reference names exactly one key (qe/lw: "v. e)qe/lw") takes that
//! entry's glosses, and gets `see` naming it; only one step is followed.
//!
//! A lemma's key is its entries' key without the homograph number:
//! `ei)mi/` for ei)mi/1 and ei)mi/2. The lookup fails if
//!   - a lemma's entries were matched by more than one of its forms,
//!   - a lemma's entries have different keys without the homograph number,
//!   - or two lemmas have the same key but different entries (possible
//!     through an alias with a homograph number).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::error::Error;
use std::path::PathBuf;

use crate::entry::Entry;
use crate::lsj;
use crate::matching::{Alias, KeyIndex, Matcher, Step, strip_homograph};
use crate::summary::{self, See, Summary};

pub struct Lookup {
    /// For each lemma, its key, or None if it matched no entry.
    pub keys: Vec<Option<String>>,
    /// The summaries of each key's entries, in file order.
    pub glosses: HashMap<String, Vec<Summary>>,
}

/// Looks up each lemma (a list of alternate forms) in the LSJ files.
/// Reports counts, and the lemmas that matched nothing, on stderr.
pub fn lookup(
    lemmas: &[Vec<String>],
    files: &[PathBuf],
    aliases: &[Alias],
) -> Result<Lookup, Box<dyn Error>> {
    let matcher = Matcher::new(lemmas, aliases);

    // Matched entries, and for each lemma its (entry, form, step) matches,
    // in file order.
    let mut entries: Vec<Entry> = Vec::new();
    let mut hits: Vec<Vec<(usize, usize, Step)>> = vec![Vec::new(); lemmas.len()];
    let mut all_keys = KeyIndex::default();
    let mut total = 0;
    for path in files {
        total += lsj::for_each_entry(
            path,
            |k| {
                all_keys.add(k);
                !matcher.matches(k).is_empty()
            },
            |entry| {
                for m in matcher.matches(&entry.key) {
                    hits[m.lemma].push((entries.len(), m.form, m.step));
                }
                entries.push(entry);
                Ok(())
            },
        )?;
    }
    let mut summaries: Vec<Summary> = entries.iter().map(summary::summarize).collect();

    // Each lemma's entries, by the first step with matches.
    let mut by_lemma: Vec<Vec<usize>> = Vec::with_capacity(lemmas.len());
    let mut by_step: HashMap<Step, usize> = HashMap::new();
    for (forms, hits) in lemmas.iter().zip(&hits) {
        let at = |step| -> Vec<(usize, usize)> {
            hits.iter()
                .filter(|h| h.2 == step)
                .map(|h| (h.0, h.1))
                .collect()
        };
        let (mut step, mut chosen) = (Step::Direct, at(Step::Direct));
        if chosen.is_empty() {
            (step, chosen) = (Step::Case, at(Step::Case));
        }
        let alias = at(Step::Alias);
        if !alias.is_empty() && chosen.iter().all(|&(e, _)| summaries[e].glosses.is_empty()) {
            (step, chosen) = (Step::Alias, alias);
        }
        if !chosen.is_empty() {
            *by_step.entry(step).or_default() += 1;
        }

        let matched_forms: BTreeSet<&str> =
            chosen.iter().map(|&(_, f)| forms[f].as_str()).collect();
        let mut indexes: Vec<usize> = chosen.iter().map(|&(e, _)| e).collect();
        indexes.sort_unstable();
        indexes.dedup();
        if matched_forms.len() > 1 {
            return Err(format!(
                "lemma {forms:?} matches by more than one form, {matched_forms:?}: {:?}",
                keys_of(&entries, &indexes)
            )
            .into());
        }
        by_lemma.push(indexes);
    }

    let followed = follow_cross_references(files, &entries, &mut summaries, &by_lemma, &all_keys)?;

    // Keys, checking each lemma has one and each key names one set of entries.
    let mut keys = Vec::with_capacity(lemmas.len());
    let mut key_entries: HashMap<&str, (usize, &[usize])> = HashMap::new();
    let mut glosses = HashMap::new();
    for (i, indexes) in by_lemma.iter().enumerate() {
        let stripped: BTreeSet<&str> = indexes
            .iter()
            .map(|&e| strip_homograph(&entries[e].key))
            .collect();
        let key = match stripped.len() {
            0 => None,
            1 => stripped.first().copied(),
            _ => {
                return Err(format!(
                    "lemma {:?} matches entries with different keys: {:?}",
                    lemmas[i],
                    keys_of(&entries, indexes)
                )
                .into());
            }
        };
        if let Some(key) = key {
            match key_entries.get(key) {
                Some(&(other, theirs)) if theirs != indexes.as_slice() => {
                    return Err(format!(
                        "lemmas {:?} and {:?} both have key {key:?} but different entries: {:?} and {:?}",
                        lemmas[other],
                        lemmas[i],
                        keys_of(&entries, theirs),
                        keys_of(&entries, indexes)
                    )
                    .into());
                }
                Some(_) => {}
                None => {
                    key_entries.insert(key, (i, indexes));
                    let summaries = indexes.iter().map(|&e| summaries[e].clone()).collect();
                    glosses.insert(key.to_string(), summaries);
                }
            }
        }
        keys.push(key.map(str::to_string));
    }

    let missing: Vec<String> = lemmas
        .iter()
        .zip(&keys)
        .filter(|(_, key)| key.is_none())
        .map(|(forms, _)| match forms.as_slice() {
            [one] => format!("{one:?}"),
            _ => format!("{forms:?}"),
        })
        .collect();
    if !missing.is_empty() {
        eprintln!(
            "{} lemma(s) matched no entry: [{}]",
            missing.len(),
            missing.join(", ")
        );
    }
    let count = |step| by_step.get(&step).copied().unwrap_or(0);
    eprintln!(
        "LSJ: {total} entries in {} file(s); {} of {} lemma(s) found ({} by case, {} by alias), \
         {} with more than one entry; {followed} given glosses by following a cross-reference",
        files.len(),
        lemmas.len() - missing.len(),
        lemmas.len(),
        count(Step::Case),
        count(Step::Alias),
        by_lemma.iter().filter(|e| e.len() > 1).count(),
    );
    Ok(Lookup { keys, glosses })
}

fn keys_of<'a>(entries: &'a [Entry], indexes: &[usize]) -> Vec<&'a str> {
    indexes.iter().map(|&e| entries[e].key.as_str()).collect()
}

/// For each lemma none of whose entries has glosses, gives each of its
/// entries the glosses of the entry its first cross-reference names, if
/// that is exactly one key, and sets `see`. Only one step is taken: a
/// target that is itself a cross-reference gives no glosses. The targets
/// are read in a second pass over the files. Returns the number of lemmas
/// that got glosses this way.
fn follow_cross_references(
    files: &[PathBuf],
    entries: &[Entry],
    summaries: &mut [Summary],
    by_lemma: &[Vec<usize>],
    all_keys: &KeyIndex,
) -> Result<usize, Box<dyn Error>> {
    // Entry index -> target key.
    let mut targets: HashMap<usize, String> = HashMap::new();
    let mut lemmas = Vec::new();
    for indexes in by_lemma {
        if indexes.is_empty() || indexes.iter().any(|&i| !summaries[i].glosses.is_empty()) {
            continue;
        }
        let mut any = false;
        for &i in indexes {
            if let Some(key) =
                summary::cross_reference(&entries[i]).and_then(|t| all_keys.resolve(t))
            {
                targets.insert(i, key.to_string());
                any = true;
            }
        }
        if any {
            lemmas.push(indexes);
        }
    }
    if targets.is_empty() {
        return Ok(0);
    }

    let wanted: HashSet<&str> = targets.values().map(String::as_str).collect();
    let mut glosses: HashMap<String, Vec<String>> = HashMap::new();
    for path in files {
        lsj::for_each_entry(
            path,
            |k| wanted.contains(k),
            |entry| {
                let summary = summary::summarize(&entry);
                glosses.insert(summary.key, summary.glosses);
                Ok(())
            },
        )?;
    }

    for (&i, key) in &targets {
        summaries[i].glosses = glosses.get(key).cloned().unwrap_or_default();
        summaries[i].see = Some(See::new(key));
    }
    Ok(lemmas
        .iter()
        .filter(|indexes| indexes.iter().any(|&i| !summaries[i].glosses.is_empty()))
        .count())
}

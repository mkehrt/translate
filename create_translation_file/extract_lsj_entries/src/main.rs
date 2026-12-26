//! Stream Perseus TEI P4 lexicon XML files and parse their `<entryFree>` entries.
//!
//! Each entry is deserialized into an [`entry::Entry`].
//!
//! Usage:
//!   extract_lsj_entries FILE.xml [FILE.xml ...]
//!       Print the key of every entry, one per line.
//!   extract_lsj_entries --keys KEYS.json [--aliases ALIASES.json] [--exact] [--full] FILE.xml [FILE.xml ...]
//!       Print the entries matching each lemma of KEYS.json. KEYS.json is a
//!       JSON list of lemmas; each lemma is a list of alternate Beta Code
//!       forms, or a single string for a lemma with one form:
//!       [["lo/gos"], ["ou(/tw", "ou(/tws"], "a)/qeos"].
//!
//!       Matching ignores homograph numbers and vowel-length marks, lets a
//!       capitalized form match a lowercase key, and falls back to
//!       capitalized keys for lowercase forms; see [`keys`]. With
//!       --exact, a form must equal the key.
//!
//!       ALIASES.json maps lemma forms to the LSJ key they are listed under
//!       when the spelling differs:
//!       [{"lemma": "ginw/skw", "lsj": "gignw/skw"}, ...]. A lemma uses
//!       its alias only if it matched nothing else, or if none of the
//!       entries it matched has glosses (gi/nomai is only "v. gign-"); the
//!       alias's entries then replace the others.
//!
//!       Output is a JSON array with one record per lemma that matched, in
//!       KEYS.json order: {"forms": [...], "entries": [...]}, the entries in
//!       file order. One entry can appear under several lemmas. Each entry is
//!       {"key", "url", "glosses": [...]}: the entry's Perseus page (not
//!       checked to exist) and the first English gloss of each top-level
//!       sense (A, B, ...; see [`summary`]); with --full, the
//!       whole parsed entry. Lemmas that matched nothing are listed on stderr.
//!
//!       When none of a lemma's entries has glosses, each entry whose first
//!       cross-reference names exactly one key (qe/lw: "v. e)qe/lw") takes
//!       that entry's glosses instead, and gets "see": {"key", "url"} naming
//!       it. Only one step is followed.
//!
//! Counts of entries per file and in total are reported on stderr.

#[allow(dead_code)] // Most fields aren't read until entries are rendered.
mod entry;
mod keys;
mod summary;

use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::io::{self, BufWriter, Write};
use std::path::Path;
use std::process::ExitCode;

use quick_xml::XmlVersion;
use quick_xml::events::Event;
use quick_xml::reader::Reader;

use entry::Entry;
use keys::{KeyIndex, Keys};
use summary::{See, Summary};

const ENTRY_TAG: &str = "entryFree";
const USAGE: &str =
    "usage: extract_lsj_entries [--keys KEYS.json [--aliases ALIASES.json] [--exact] [--full]] \
     FILE.xml [FILE.xml ...]";

/// Calls `f` on every entry of the file whose key satisfies `want`, in
/// document order. Returns (entries in the file, entries passed to `f`).
///
/// The file is read into memory (the largest LSJ file is 43 MB) and scanned
/// with the event reader. Each wanted `<entryFree>...</entryFree>` span is cut
/// out and deserialized on its own, so only one parsed entry exists at a time,
/// and entries that aren't wanted are never deserialized.
fn for_each_entry(
    path: &Path,
    mut want: impl FnMut(&str) -> bool,
    mut f: impl FnMut(Entry) -> Result<(), Box<dyn Error>>,
) -> Result<(u64, u64), Box<dyn Error>> {
    let xml = std::fs::read_to_string(path)
        .map_err(|e| format!("{}: cannot read: {e}", path.display()))?;
    let mut reader = Reader::from_str(&xml);
    let (mut seen, mut used) = (0u64, 0u64);

    loop {
        let start = reader.buffer_position() as usize;
        match reader.read_event()? {
            Event::Start(e) if e.local_name().as_ref() == ENTRY_TAG => {
                seen += 1;
                let key = match e.try_get_attribute("key")? {
                    Some(attr) => attr.normalized_value(XmlVersion::Explicit1_0)?.into_owned(),
                    None => String::new(),
                };
                let end_tag = e.to_end().into_owned();
                reader.read_to_end(end_tag.name())?;
                if !want(&key) {
                    continue;
                }
                let end = reader.buffer_position() as usize;
                let entry: Entry = quick_xml::de::from_str(&xml[start..end]).map_err(|err| {
                    format!("{}: entry {key:?} at byte {start}: {err}", path.display())
                })?;
                used += 1;
                f(entry)?;
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok((seen, used))
}

/// One output record: a lemma and the entries it matched.
#[derive(serde::Serialize)]
struct Matched<'a, T> {
    forms: &'a [String],
    entries: Vec<T>,
}

fn is_broken_pipe(e: &(dyn Error + 'static)) -> bool {
    if let Some(io_err) = e.downcast_ref::<io::Error>() {
        return io_err.kind() == io::ErrorKind::BrokenPipe;
    }
    if let Some(json_err) = e.downcast_ref::<serde_json::Error>() {
        return json_err.io_error_kind() == Some(io::ErrorKind::BrokenPipe);
    }
    false
}

/// Prints every entry's key. Returns false if a file failed.
fn list_keys(paths: &[String], out: &mut impl Write) -> Result<bool, Box<dyn Error>> {
    let mut total = 0u64;
    let mut ok = true;
    for path in paths {
        match for_each_entry(
            Path::new(path),
            |_| true,
            |entry| {
                writeln!(out, "{}", entry.key)?;
                Ok(())
            },
        ) {
            Ok((seen, _)) => {
                eprintln!("{path}: {seen} entries");
                total += seen;
            }
            Err(e) if is_broken_pipe(e.as_ref()) => return Err(e),
            Err(e) => {
                eprintln!("{e}");
                ok = false;
            }
        }
    }
    eprintln!("total: {total} entries in {} file(s)", paths.len());
    Ok(ok)
}

/// Prints the entries matching each lemma. Returns false if a file failed.
fn extract(
    paths: &[String],
    keys: &Keys,
    full: bool,
    out: &mut impl Write,
) -> Result<bool, Box<dyn Error>> {
    // Matched entries are kept until the end, since output is grouped by
    // lemma and a lemma's entries can be in different files.
    let mut entries: Vec<Entry> = Vec::new();
    let mut by_lemma: Vec<Vec<usize>> = vec![Vec::new(); keys.lemmas.len()];
    let mut fallback_by_lemma: Vec<Vec<usize>> = vec![Vec::new(); keys.lemmas.len()];
    let mut alias_by_lemma: Vec<Vec<usize>> = vec![Vec::new(); keys.lemmas.len()];
    let mut all_keys = KeyIndex::default();
    let mut total = 0u64;
    let mut ok = true;
    for path in paths {
        let result = for_each_entry(
            Path::new(path),
            |k| {
                all_keys.add(k);
                !keys.lemmas_for(k).is_empty()
                    || !keys.fallback_lemmas_for(k).is_empty()
                    || !keys.alias_lemmas_for(k).is_empty()
            },
            |entry| {
                for &lemma in keys.lemmas_for(&entry.key) {
                    by_lemma[lemma].push(entries.len());
                }
                for &lemma in keys.fallback_lemmas_for(&entry.key) {
                    fallback_by_lemma[lemma].push(entries.len());
                }
                for lemma in keys.alias_lemmas_for(&entry.key) {
                    alias_by_lemma[lemma].push(entries.len());
                }
                entries.push(entry);
                Ok(())
            },
        );
        match result {
            Ok((seen, used)) => {
                eprintln!("{path}: {seen} entries, {used} matched");
                total += seen;
            }
            Err(e) => {
                eprintln!("{e}");
                ok = false;
            }
        }
    }

    // A lemma with no other match takes its fallback matches.
    let mut fallbacks = 0;
    for (primary, fallback) in by_lemma.iter_mut().zip(fallback_by_lemma) {
        if primary.is_empty() && !fallback.is_empty() {
            *primary = fallback;
            fallbacks += 1;
        }
    }

    // A lemma with no glosses takes its alias matches. Summaries are made
    // even with --full, to decide this.
    let mut summaries: Vec<Summary> = entries.iter().map(summary::summarize).collect();
    let mut aliased = 0;
    for (primary, alias) in by_lemma.iter_mut().zip(alias_by_lemma) {
        if !alias.is_empty() && primary.iter().all(|&i| summaries[i].glosses.is_empty()) {
            *primary = alias;
            aliased += 1;
        }
    }

    let mut followed = 0;
    if !full {
        followed = follow_cross_references(paths, &entries, &mut summaries, &by_lemma, &all_keys)?;
    }

    writeln!(out, "[")?;
    let mut first = true;
    let mut missing = Vec::new();
    for (forms, indexes) in keys.lemmas.iter().zip(&by_lemma) {
        if indexes.is_empty() {
            missing.push(forms);
            continue;
        }
        if !first {
            writeln!(out, ",")?;
        }
        first = false;
        if full {
            let record = Matched {
                forms,
                entries: indexes.iter().map(|&i| &entries[i]).collect(),
            };
            serde_json::to_writer_pretty(&mut *out, &record)?;
        } else {
            let record = Matched {
                forms,
                entries: indexes.iter().map(|&i| &summaries[i]).collect(),
            };
            serde_json::to_writer_pretty(&mut *out, &record)?;
        }
    }
    writeln!(out, "{}", if first { "]" } else { "\n]" })?;
    out.flush()?;

    if !missing.is_empty() {
        let shown: Vec<String> = missing
            .iter()
            .map(|forms| match forms.as_slice() {
                [one] => format!("{one:?}"),
                _ => format!("{forms:?}"),
            })
            .collect();
        eprintln!(
            "{} lemma(s) matched no entry: [{}]",
            missing.len(),
            shown.join(", ")
        );
    }
    let multiple = by_lemma.iter().filter(|e| e.len() > 1).count();
    eprintln!(
        "total: {total} entries in {} file(s); {} of {} lemma(s) found \
         ({fallbacks} only as a capitalized key, {aliased} by alias), \
         {multiple} with more than one entry",
        paths.len(),
        keys.lemmas.len() - missing.len(),
        keys.lemmas.len()
    );
    if !full {
        eprintln!("{followed} lemma(s) given glosses by following a cross-reference");
    }
    Ok(ok)
}

/// For each lemma none of whose entries has glosses, gives each of its
/// entries the glosses of the entry its first cross-reference names, if
/// that is exactly one key, and sets `see`. Only one step is taken: a
/// target that is itself a cross-reference gives no glosses. The targets
/// are read in a second pass over the files. Returns the number of lemmas
/// that got glosses this way.
fn follow_cross_references(
    paths: &[String],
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
            if let Some(key) = summary::cross_reference(&entries[i]).and_then(|t| all_keys.resolve(t)) {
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
    for path in paths {
        for_each_entry(Path::new(path), |k| wanted.contains(k), |entry| {
            let summary = summary::summarize(&entry);
            glosses.insert(summary.key, summary.glosses);
            Ok(())
        })?;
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

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut keys_path: Option<String> = None;
    let mut aliases_path: Option<String> = None;
    let mut exact = false;
    let mut full = false;
    while let Some(arg) = args.first().cloned() {
        match arg.as_str() {
            "--keys" if args.len() >= 2 => {
                keys_path = Some(args[1].clone());
                args.drain(..2);
            }
            "--aliases" if args.len() >= 2 => {
                aliases_path = Some(args[1].clone());
                args.drain(..2);
            }
            "--exact" => {
                exact = true;
                args.remove(0);
            }
            "--full" => {
                full = true;
                args.remove(0);
            }
            _ => break,
        }
    }
    let paths = args;
    if paths.is_empty()
        || paths.iter().any(|p| p.starts_with("--"))
        || ((exact || full || aliases_path.is_some()) && keys_path.is_none())
    {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }

    let mut out = BufWriter::new(io::stdout().lock());
    let result = match keys_path {
        None => list_keys(&paths, &mut out).and_then(|ok| {
            out.flush()?;
            Ok(ok)
        }),
        Some(path) => match Keys::read(&path, aliases_path.as_deref(), !exact) {
            Ok(keys) => extract(&paths, &keys, full, &mut out),
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::from(2);
            }
        },
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        // A closed pipe (e.g. `| head`) is not an error worth reporting.
        Err(e) if is_broken_pipe(e.as_ref()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error writing output: {e}");
            ExitCode::FAILURE
        }
    }
}

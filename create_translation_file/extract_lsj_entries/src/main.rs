//! Stream Perseus TEI P4 lexicon XML files and parse their `<entryFree>` entries.
//!
//! Each entry is deserialized into an [`entry::Entry`].
//!
//! Usage:
//!   extract_lsj_entries FILE.xml [FILE.xml ...]
//!       Print the key of every entry, one per line.
//!   extract_lsj_entries --keys KEYS.json [--exact] [--full] FILE.xml [FILE.xml ...]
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
//!       Output is a JSON array with one record per lemma that matched, in
//!       KEYS.json order: {"forms": [...], "entries": [...]}, the entries in
//!       file order. One entry can appear under several lemmas. Each entry is
//!       {"key", "url", "glosses": [[...], ...]}: the entry's Perseus page
//!       (not checked to exist) and the English glosses of each main
//!       sense (A, B, ... and I, II, ...; see [`summary`]); with --full, the
//!       whole parsed entry. Lemmas that matched nothing are listed on stderr.
//!
//! Counts of entries per file and in total are reported on stderr.

#[allow(dead_code)] // Most fields aren't read until entries are rendered.
mod entry;
mod keys;
mod summary;

use std::error::Error;
use std::io::{self, BufWriter, Write};
use std::path::Path;
use std::process::ExitCode;

use quick_xml::XmlVersion;
use quick_xml::events::Event;
use quick_xml::reader::Reader;

use entry::Entry;
use keys::Keys;

const ENTRY_TAG: &str = "entryFree";
const USAGE: &str =
    "usage: extract_lsj_entries [--keys KEYS.json [--exact] [--full]] FILE.xml [FILE.xml ...]";

/// Calls `f` on every entry of the file whose key satisfies `want`, in
/// document order. Returns (entries in the file, entries passed to `f`).
///
/// The file is read into memory (the largest LSJ file is 43 MB) and scanned
/// with the event reader. Each wanted `<entryFree>...</entryFree>` span is cut
/// out and deserialized on its own, so only one parsed entry exists at a time,
/// and entries that aren't wanted are never deserialized.
fn for_each_entry(
    path: &Path,
    want: impl Fn(&str) -> bool,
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
    let mut total = 0u64;
    let mut ok = true;
    for path in paths {
        let result = for_each_entry(
            Path::new(path),
            |k| !keys.lemmas_for(k).is_empty() || !keys.fallback_lemmas_for(k).is_empty(),
            |entry| {
                for &lemma in keys.lemmas_for(&entry.key) {
                    by_lemma[lemma].push(entries.len());
                }
                for &lemma in keys.fallback_lemmas_for(&entry.key) {
                    fallback_by_lemma[lemma].push(entries.len());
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
        let matched = indexes.iter().map(|&i| &entries[i]);
        if full {
            let record = Matched {
                forms,
                entries: matched.collect(),
            };
            serde_json::to_writer_pretty(&mut *out, &record)?;
        } else {
            let record = Matched {
                forms,
                entries: matched.map(summary::summarize).collect(),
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
         ({fallbacks} only as a capitalized key), {multiple} with more than one entry",
        paths.len(),
        keys.lemmas.len() - missing.len(),
        keys.lemmas.len()
    );
    Ok(ok)
}

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut keys_path: Option<String> = None;
    let mut exact = false;
    let mut full = false;
    while let Some(arg) = args.first().cloned() {
        match arg.as_str() {
            "--keys" if args.len() >= 2 => {
                keys_path = Some(args[1].clone());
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
        || ((exact || full) && keys_path.is_none())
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
        Some(path) => match Keys::read(&path, !exact) {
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

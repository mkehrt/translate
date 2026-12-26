//! Stream Perseus TEI P4 lexicon XML files and parse their `<entryFree>` entries.
//!
//! Each entry is deserialized into an [`entry::Entry`].
//!
//! Usage:
//!   extract_lsj_entries FILE.xml [FILE.xml ...]
//!       Print the key of every entry, one per line.
//!   extract_lsj_entries --keys KEYS.json FILE.xml [FILE.xml ...]
//!       Print a JSON array of the entries whose key is in KEYS.json. KEYS.json
//!       is a JSON list of lemmas; each lemma is a list of alternate Beta Code
//!       forms, or a single string for a lemma with one form:
//!       [["lo/gos"], ["ou(/tw", "ou(/tws"], "a)/qeos1"]. Keys must match
//!       exactly, including any homograph number. Every form that matches is
//!       printed. Lemmas none of whose forms match an entry are reported on
//!       stderr.
//!
//! Counts of entries per file and in total are reported on stderr.

#[allow(dead_code)] // Most fields aren't read until entries are rendered.
mod entry;

use std::collections::HashSet;
use std::error::Error;
use std::io::{self, BufWriter, Write};
use std::path::Path;
use std::process::ExitCode;

use quick_xml::XmlVersion;
use quick_xml::events::Event;
use quick_xml::reader::Reader;

use entry::Entry;

const ENTRY_TAG: &str = "entryFree";
const USAGE: &str = "usage: extract_lsj_entries [--keys KEYS.json] FILE.xml [FILE.xml ...]";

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

/// One lemma of the key list: its alternate forms, or a single form.
#[derive(serde::Deserialize)]
#[serde(untagged)]
enum Lemma {
    One(String),
    Forms(Vec<String>),
}

/// The lemmas of a key list, each as a list of alternate forms.
struct Keys {
    lemmas: Vec<Vec<String>>,
    all: HashSet<String>,
}

/// Reads a JSON list whose elements are strings or lists of strings.
fn read_keys(path: &str) -> Result<Keys, Box<dyn Error>> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: cannot read: {e}"))?;
    let lemmas: Vec<Lemma> = serde_json::from_str(&text).map_err(|e| {
        format!("{path}: expected a JSON list of strings or lists of strings: {e}")
    })?;
    let lemmas: Vec<Vec<String>> = lemmas
        .into_iter()
        .map(|l| match l {
            Lemma::One(form) => vec![form],
            Lemma::Forms(forms) => forms,
        })
        .collect();
    if let Some(i) = lemmas.iter().position(Vec::is_empty) {
        return Err(format!("{path}: lemma {i} has no forms").into());
    }
    let all = lemmas.iter().flatten().cloned().collect();
    Ok(Keys { lemmas, all })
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

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut keys: Option<Keys> = None;
    if args.first().map(String::as_str) == Some("--keys") {
        if args.len() < 2 {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
        match read_keys(&args[1]) {
            Ok(k) => keys = Some(k),
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::from(2);
            }
        }
        args.drain(..2);
    }
    let paths = args;
    if paths.is_empty() || paths.iter().any(|p| p.starts_with("--")) {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }

    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());
    let mut total = 0u64;
    let mut found: HashSet<String> = HashSet::new();
    let mut failed = false;

    if keys.is_some() && writeln!(out, "[").is_err() {
        return ExitCode::SUCCESS; // stdout already closed
    }

    for path in &paths {
        let result = match &keys {
            None => for_each_entry(Path::new(path), |_| true, |entry| {
                writeln!(out, "{}", entry.key)?;
                Ok(())
            }),
            Some(keys) => for_each_entry(Path::new(path), |k| keys.all.contains(k), |entry| {
                if !found.is_empty() {
                    writeln!(out, ",")?;
                }
                serde_json::to_writer_pretty(&mut out, &entry)?;
                found.insert(entry.key);
                Ok(())
            }),
        };
        match result {
            Ok((seen, used)) => {
                match keys {
                    None => eprintln!("{path}: {seen} entries"),
                    Some(_) => eprintln!("{path}: {seen} entries, {used} matched"),
                }
                total += seen;
            }
            Err(e) => {
                // A closed pipe (e.g. `| head`) is not an error worth reporting.
                if is_broken_pipe(e.as_ref()) {
                    return ExitCode::SUCCESS;
                }
                eprintln!("{e}");
                failed = true;
            }
        }
    }

    if let Some(keys) = &keys {
        let end = if found.is_empty() { "]" } else { "\n]" };
        if writeln!(out, "{end}").is_err() {
            return ExitCode::SUCCESS;
        }
        let mut missing: Vec<&Vec<String>> = keys
            .lemmas
            .iter()
            .filter(|forms| !forms.iter().any(|f| found.contains(f)))
            .collect();
        missing.sort();
        if !missing.is_empty() {
            let shown: Vec<String> = missing
                .iter()
                .map(|forms| match forms.as_slice() {
                    [one] => format!("{one:?}"),
                    _ => format!("{forms:?}"),
                })
                .collect();
            eprintln!("{} lemma(s) matched no entry: [{}]", missing.len(), shown.join(", "));
        }
    }

    if let Err(e) = out.flush()
        && e.kind() != io::ErrorKind::BrokenPipe
    {
        eprintln!("error writing output: {e}");
        failed = true;
    }
    match &keys {
        None => eprintln!("total: {total} entries in {} file(s)", paths.len()),
        Some(k) => {
            let lemmas_found = k
                .lemmas
                .iter()
                .filter(|forms| forms.iter().any(|f| found.contains(f)))
                .count();
            eprintln!(
                "total: {total} entries in {} file(s), {lemmas_found} of {} lemma(s) found",
                paths.len(),
                k.lemmas.len()
            )
        }
    }

    if failed { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}

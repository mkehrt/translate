//! Stream Perseus TEI P4 lexicon XML files and extract their `<entryFree>` entries.
//!
//! For now this prints the `key` attribute of each entry, one per line, on
//! stdout, and reports the number of entries per file and in total on stderr.
//!
//! Usage: extract_lexemes FILE.xml [FILE.xml ...]

use std::error::Error;
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Write};
use std::path::Path;
use std::process::ExitCode;

use quick_xml::events::{BytesStart, Event};
use quick_xml::XmlVersion;
use quick_xml::reader::Reader;

const ENTRY_TAG: &str = "entryFree";

/// Streams one file, writing the key of every entry to `out`.
/// Returns the number of entries found.
fn process_file(path: &Path, out: &mut impl Write) -> Result<u64, Box<dyn Error>> {
    let file = File::open(path).map_err(|e| format!("{}: cannot open: {e}", path.display()))?;
    let mut reader = Reader::from_reader(BufReader::new(file));
    let mut buf = Vec::new();
    let mut count = 0u64;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) if e.local_name().as_ref() == ENTRY_TAG => {
                count += 1;
                match entry_key(&e)? {
                    Some(key) => writeln!(out, "{key}")?,
                    None => eprintln!(
                        "{}: entry {count} at byte {} has no key attribute",
                        path.display(),
                        reader.buffer_position()
                    ),
                }
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(e) => {
                return Err(format!(
                    "{}: XML error at byte {}: {e}",
                    path.display(),
                    reader.error_position()
                )
                .into());
            }
        }
        buf.clear();
    }
    Ok(count)
}

/// Returns the unescaped value of the entry's `key` attribute, if it has one.
fn entry_key(e: &BytesStart) -> Result<Option<String>, Box<dyn Error>> {
    match e.try_get_attribute("key")? {
        Some(attr) => Ok(Some(attr.normalized_value(XmlVersion::Explicit1_0)?.into_owned())),
        None => Ok(None),
    }
}

fn main() -> ExitCode {
    let paths: Vec<String> = std::env::args().skip(1).collect();
    if paths.is_empty() {
        eprintln!("usage: extract_lexemes FILE.xml [FILE.xml ...]");
        return ExitCode::from(2);
    }

    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());
    let mut total = 0u64;
    let mut failed = false;

    for path in &paths {
        match process_file(Path::new(path), &mut out) {
            Ok(n) => {
                eprintln!("{path}: {n} entries");
                total += n;
            }
            Err(e) => {
                // A closed pipe (e.g. `| head`) is not an error worth reporting.
                if let Some(io_err) = e.downcast_ref::<io::Error>() {
                    if io_err.kind() == io::ErrorKind::BrokenPipe {
                        return ExitCode::SUCCESS;
                    }
                }
                eprintln!("{e}");
                failed = true;
            }
        }
    }

    if let Err(e) = out.flush() {
        if e.kind() != io::ErrorKind::BrokenPipe {
            eprintln!("error writing output: {e}");
            failed = true;
        }
    }
    eprintln!("total: {total} entries in {} file(s)", paths.len());

    if failed { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}

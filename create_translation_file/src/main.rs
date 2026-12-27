//! Read a Greek text and look up its lemmas in LSJ.
//!
//! Usage:
//!   create_translation_file --morphgnt-file FILE [--morphgnt-file FILE ...]
//!       --lsj-dir DIR [--aliases-file FILE ...] > OUT.json
//!
//! The MorphGNT files are read into books of words, each word with its
//! lemma as a set of Beta Code forms ([`morphgnt`]). The distinct lemmas are
//! looked up in the LSJ files in DIR, every `*.xml` there ([`lookup`]),
//! using the alias files' tables ([`matching`]). That gives each lemma an
//! LSJ key, or none, and each key the summaries of its entries: key, Perseus
//! URL and the first gloss of each top-level sense ([`summary`]). The books
//! are then rebuilt with each word's lemma replaced by its key.
//!
//! The result is printed to stdout as a JSON object:
//!
//! ```text
//! {"text": [book, ...], "glosses": {key: [summary, ...], ...}}
//! ```
//!
//! A book is {"name", "chapters": [{"number", "verses": [{"number", "words":
//! [{"text", "lemma", "morphology"}]}]}]}: `text` is the word as printed,
//! `lemma` its LSJ key (null if it matched no entry), and `morphology` a
//! readable parsing ("aorist active indicative, 3rd person singular").
//! `glosses` maps each key, in order of first appearance, to the summaries
//! of its entries, {"key", "url", "glosses", "see"?}. Counts, and the
//! lemmas that matched nothing, are reported on stderr.

mod betacode;
#[allow(dead_code)] // Most fields aren't read until entries are rendered.
mod entry;
mod lookup;
mod lsj;
mod matching;
mod morphgnt;
mod morphology;
mod summary;
mod text;

use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use lookup::Lookup;
use morphgnt::Forms;
use summary::Summary;
use text::Book;

const USAGE: &str = "usage: create_translation_file --morphgnt-file FILE [--morphgnt-file FILE ...] \
     --lsj-dir DIR [--aliases-file FILE ...] > OUT.json";

struct Args {
    morphgnt_files: Vec<String>,
    lsj_dir: String,
    aliases_files: Vec<String>,
}

fn parse_args(mut args: impl Iterator<Item = String>) -> Option<Args> {
    let mut morphgnt_files = Vec::new();
    let mut lsj_dir = None;
    let mut aliases_files = Vec::new();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--morphgnt-file" => morphgnt_files.push(args.next()?),
            "--lsj-dir" if lsj_dir.is_none() => lsj_dir = Some(args.next()?),
            "--aliases-file" => aliases_files.push(args.next()?),
            _ => return None,
        }
    }
    if morphgnt_files.is_empty() {
        return None;
    }
    Some(Args {
        morphgnt_files,
        lsj_dir: lsj_dir?,
        aliases_files,
    })
}

/// The distinct lemmas of the books, in order of first appearance, as
/// lists of forms.
fn distinct_lemmas(books: &[Book<Forms>]) -> Vec<Vec<String>> {
    let mut seen = HashSet::new();
    books
        .iter()
        .flat_map(Book::words)
        .filter(|w| seen.insert(&w.lemma))
        .map(|w| w.lemma.iter().cloned().collect())
        .collect()
}

/// The output: the books, and the gloss map in order of first appearance.
#[derive(serde::Serialize)]
struct Output<'a> {
    text: &'a [Book<Option<String>>],
    glosses: Glosses<'a>,
}

/// Serialized as a JSON object, keeping its order.
struct Glosses<'a>(Vec<(&'a str, &'a [Summary])>);

impl serde::Serialize for Glosses<'_> {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_map(self.0.iter().copied())
    }
}

/// Prints the books and gloss map as JSON.
fn write_output(
    books: &[Book<Option<String>>],
    glosses: &HashMap<String, Vec<Summary>>,
) -> io::Result<()> {
    let mut seen = HashSet::new();
    let glosses = books
        .iter()
        .flat_map(Book::words)
        .filter_map(|w| w.lemma.as_deref())
        .filter(|k| seen.insert(*k))
        .map(|k| (k, glosses[k].as_slice()))
        .collect();
    let output = Output {
        text: books,
        glosses: Glosses(glosses),
    };
    let mut out = BufWriter::new(io::stdout().lock());
    serde_json::to_writer_pretty(&mut out, &output)?;
    writeln!(out)?;
    out.flush()
}

fn run(args: &Args) -> Result<(), Box<dyn Error>> {
    let mut books = Vec::new();
    for path in &args.morphgnt_files {
        let book = morphgnt::read(Path::new(path))?;
        if books.iter().any(|b: &Book<Forms>| b.name == book.name) {
            return Err(format!("{path}: {} is in more than one file", book.name).into());
        }
        books.push(book);
    }
    let mut aliases = Vec::new();
    for path in &args.aliases_files {
        aliases.extend(matching::read_aliases(path)?);
    }
    let files: Vec<PathBuf> = lsj::xml_files(Path::new(&args.lsj_dir))?;

    let lemmas = distinct_lemmas(&books);
    let Lookup { keys, glosses } = lookup::lookup(&lemmas, &files, &aliases)?;
    let key_of: HashMap<Forms, &Option<String>> = lemmas
        .into_iter()
        .map(|forms| forms.into_iter().collect())
        .zip(&keys)
        .collect();
    let books: Vec<Book<Option<String>>> = books
        .iter()
        .map(|b| b.map_lemmas(|forms| key_of[forms].clone()))
        .collect();

    let words = books.iter().flat_map(Book::words);
    let (total, found) = words.fold((0, 0), |(t, f), w| (t + 1, f + w.lemma.is_some() as usize));
    eprintln!(
        "text: {total} words in {} book(s); {found} with an LSJ entry",
        books.len()
    );

    write_output(&books, &glosses)?;
    Ok(())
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
    let Some(args) = parse_args(std::env::args().skip(1)) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        // A closed pipe (e.g. `| head`) is not an error worth reporting.
        Err(e) if is_broken_pipe(e.as_ref()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("create_translation_file: {e}");
            ExitCode::FAILURE
        }
    }
}

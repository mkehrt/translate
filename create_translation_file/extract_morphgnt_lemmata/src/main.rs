//! Write the distinct lemmas of MorphGNT files as a JSON list of Perseus Beta Code.
//!
//! Reads MorphGNT SBLGNT files (<https://github.com/morphgnt/sblgnt>), takes the
//! lemma column (the 7th, space-separated), converts each lemma from Unicode
//! Greek to Perseus-style Beta Code as used in the LSJ entry keys, and prints
//! the distinct results as a JSON list, in order of first appearance. Each
//! element is itself a list: the alternate forms of one lemma, usually just
//! one. The output is meant for `extract_lsj_entries --keys`, which counts a
//! lemma as found if any of its forms is an LSJ key.
//!
//! Conversion, matching the LSJ keys:
//!   - lowercase Latin letters for Greek letters (θ=q, ξ=c, χ=x, ψ=y, ω=w,
//!     η=h, φ=f); both sigmas are "s".
//!   - a capital is "*" followed by its diacritics and then the letter:
//!     Ἀβραάμ -> *)abraa/m.
//!   - diacritics follow the letter in the order: breathing ) (, accent / \ =,
//!     diaeresis +, iota subscript |. So ᾧ -> w(=| and ἀΐδιος -> a)i/+dios.
//!
//! A lemma with an optional movable ending in parentheses, such as οὕτω(ς) or
//! ἔξεστι(ν), gives both forms, short one first: ["ou(/tw", "ou(/tws"]. LSJ
//! uses one of them as the key, but which one varies (ou(/tws, e)/cesti).

use std::collections::HashSet;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::process::ExitCode;

use unicode_normalization::UnicodeNormalization;

const USAGE: &str = "usage: extract_morphgnt_lemmata FILE [FILE ...] > lemmas.json
   e.g. extract_morphgnt_lemmata data/sblgnt/64-Jn-morphgnt.txt > john_lemmas.json";

/// Beta Code for a lowercase Greek letter.
fn letter(c: char) -> Option<char> {
    Some(match c {
        'α' => 'a', 'β' => 'b', 'γ' => 'g', 'δ' => 'd', 'ε' => 'e', 'ζ' => 'z',
        'η' => 'h', 'θ' => 'q', 'ι' => 'i', 'κ' => 'k', 'λ' => 'l', 'μ' => 'm',
        'ν' => 'n', 'ξ' => 'c', 'ο' => 'o', 'π' => 'p', 'ρ' => 'r', 'σ' => 's',
        'ς' => 's', 'τ' => 't', 'υ' => 'u', 'φ' => 'f', 'χ' => 'x', 'ψ' => 'y',
        'ω' => 'w', 'ϝ' => 'v',
        _ => return None,
    })
}

/// Beta Code for a combining mark, with its position in the output order.
fn mark(c: char) -> Option<(char, u8)> {
    Some(match c {
        '\u{0313}' => (')', 0),  // smooth breathing (psili)
        '\u{0314}' => ('(', 0),  // rough breathing (dasia)
        '\u{0301}' => ('/', 1),  // acute
        '\u{0300}' => ('\\', 1), // grave
        '\u{0342}' => ('=', 1),  // circumflex (perispomeni)
        '\u{0308}' => ('+', 2),  // diaeresis
        '\u{0345}' => ('|', 3),  // iota subscript (ypogegrammeni)
        _ => return None,
    })
}

/// One letter and the marks seen after it so far.
struct Letter {
    beta: char,
    capital: bool,
    marks: Vec<(char, u8)>,
}

impl Letter {
    fn write_to(mut self, out: &mut String) {
        // Stable sort, so marks of equal rank keep their input order.
        self.marks.sort_by_key(|&(_, rank)| rank);
        let marks = self.marks.iter().map(|&(m, _)| m);
        if self.capital {
            out.push('*');
            out.extend(marks);
            out.push(self.beta);
        } else {
            out.push(self.beta);
            out.extend(marks);
        }
    }
}

/// Convert one Unicode Greek word to Perseus Beta Code.
fn to_beta(word: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut current: Option<Letter> = None;
    for ch in word.nfd() {
        if let Some(m) = mark(ch) {
            match current.as_mut() {
                Some(l) => l.marks.push(m),
                None => return Err(format!("diacritic with no letter in {word:?}")),
            }
            continue;
        }
        let mut lower = ch.to_lowercase();
        let beta = match (lower.next(), lower.next()) {
            (Some(l), None) => letter(l),
            _ => None,
        }
        .ok_or_else(|| format!("unexpected character {ch:?} (U+{:04X}) in {word:?}", ch as u32))?;
        if let Some(l) = current.take() {
            l.write_to(&mut out);
        }
        current = Some(Letter { beta, capital: !ch.is_lowercase(), marks: Vec::new() });
    }
    if let Some(l) = current {
        l.write_to(&mut out);
    }
    Ok(out)
}

/// οὕτω(ς) -> [οὕτω, οὕτως]; a lemma without parentheses -> [lemma].
fn expand_optional(lemma: &str) -> Vec<String> {
    if let Some((before, rest)) = lemma.split_once('(')
        && let Some((optional, after)) = rest.split_once(')')
        && !before.contains(')')
        && !optional.contains('(')
        && !after.contains(['(', ')'])
    {
        return vec![format!("{before}{after}"), format!("{before}{optional}{after}")];
    }
    vec![lemma.to_string()]
}

fn run(paths: &[String]) -> Result<Vec<Vec<String>>, String> {
    let mut seen = HashSet::new();
    let mut lemmas = Vec::new();
    for path in paths {
        let file = File::open(path).map_err(|e| format!("{path}: {e}"))?;
        for (i, line) in BufReader::new(file).lines().enumerate() {
            let line = line.map_err(|e| format!("{path}: {e}"))?;
            let cols: Vec<&str> = line.split_whitespace().collect();
            if cols.is_empty() {
                continue;
            }
            if cols.len() != 7 {
                return Err(format!("{path}:{}: expected 7 columns, got {}", i + 1, cols.len()));
            }
            let forms = expand_optional(cols[6])
                .iter()
                .map(|lemma| to_beta(lemma).map_err(|e| format!("{path}:{}: {e}", i + 1)))
                .collect::<Result<Vec<_>, _>>()?;
            if seen.insert(forms.clone()) {
                lemmas.push(forms);
            }
        }
    }
    Ok(lemmas)
}

/// Writes the lemmas as a JSON list, one lemma per line.
fn write_lemmas(out: &mut impl Write, lemmas: &[Vec<String>]) -> io::Result<()> {
    writeln!(out, "[")?;
    for (i, forms) in lemmas.iter().enumerate() {
        let sep = if i + 1 < lemmas.len() { "," } else { "" };
        writeln!(out, "  {}{sep}", serde_json::to_string(forms)?)?;
    }
    writeln!(out, "]")
}

fn main() -> ExitCode {
    let paths: Vec<String> = std::env::args().skip(1).collect();
    if paths.is_empty() || paths.iter().any(|p| p == "-h" || p == "--help") {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let lemmas = match run(&paths) {
        Ok(lemmas) => lemmas,
        Err(e) => {
            eprintln!("extract_morphgnt_lemmata: {e}");
            return ExitCode::FAILURE;
        }
    };
    let mut out = io::stdout().lock();
    let result = write_lemmas(&mut out, &lemmas);
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("extract_morphgnt_lemmata: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts() {
        assert_eq!(to_beta("λόγος").unwrap(), "lo/gos");
        assert_eq!(to_beta("Ἀβραάμ").unwrap(), "*)abraa/m");
        assert_eq!(to_beta("ᾧ").unwrap(), "w(=|");
        assert_eq!(to_beta("ἀΐδιος").unwrap(), "a)i/+dios");
        assert!(to_beta("abc").is_err());
    }

    #[test]
    fn expands() {
        assert_eq!(expand_optional("οὕτω(ς)"), ["οὕτω", "οὕτως"]);
        assert_eq!(expand_optional("λόγος"), ["λόγος"]);
    }
}

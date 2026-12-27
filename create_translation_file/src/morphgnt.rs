//! Reading MorphGNT SBLGNT files (<https://github.com/morphgnt/sblgnt>).
//!
//! Each line is one word, in seven space-separated columns:
//!
//! ```text
//! 040101 V- 3IAI-S-- ἦν ἦν ἦν εἰμί
//! ```
//!
//! book, chapter and verse (two digits each); part of speech; parse code;
//! the text with punctuation; the word; the normalized word; and the lemma.
//! The text, the morphology and the lemma are kept. A file holds one book,
//! numbered 1 (Matthew) to 27 (Revelation).

use std::collections::BTreeSet;
use std::path::Path;

use crate::betacode;
use crate::morphology;
use crate::text::{Book, Chapter, Verse, Word};

const BOOK_NAMES: [&str; 27] = [
    "Matthew",
    "Mark",
    "Luke",
    "John",
    "Acts",
    "Romans",
    "1 Corinthians",
    "2 Corinthians",
    "Galatians",
    "Ephesians",
    "Philippians",
    "Colossians",
    "1 Thessalonians",
    "2 Thessalonians",
    "1 Timothy",
    "2 Timothy",
    "Titus",
    "Philemon",
    "Hebrews",
    "James",
    "1 Peter",
    "2 Peter",
    "1 John",
    "2 John",
    "3 John",
    "Jude",
    "Revelation",
];

/// A word's lemma as read: its Beta Code forms (two for a lemma with a
/// movable ending, οὕτω(ς)).
pub type Forms = BTreeSet<String>;

/// Reads one MorphGNT file.
pub fn read(path: &Path) -> Result<Book<Forms>, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("{}: cannot read: {e}", path.display()))?;
    parse(&text).map_err(|e| format!("{}:{e}", path.display()))
}

/// Parses the text of one MorphGNT file. Errors start with the line number.
fn parse(text: &str) -> Result<Book<Forms>, String> {
    let mut book: Option<(u64, Book<Forms>)> = None;
    for (i, line) in text.lines().enumerate() {
        let at = |e: String| format!("{}: {e}", i + 1);
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.is_empty() {
            continue;
        }
        let [reference, pos, code, word_text, _, _, lemma] = cols[..] else {
            return Err(at(format!("expected 7 columns, got {}", cols.len())));
        };
        let (b, c, v) = parse_reference(reference).map_err(at)?;
        let word = Word {
            text: word_text.to_string(),
            lemma: betacode::lemma_forms(lemma)
                .map_err(at)?
                .into_iter()
                .collect(),
            morphology: morphology::parse(pos, code).map_err(at)?,
        };

        if book.is_none() {
            let name = (b as usize)
                .checked_sub(1)
                .and_then(|i| BOOK_NAMES.get(i))
                .ok_or_else(|| at(format!("unknown book number {b}")))?;
            let chapters = Vec::new();
            book = Some((
                b,
                Book {
                    name: name.to_string(),
                    chapters,
                },
            ));
        }
        let (number, book) = book.as_mut().unwrap();
        if b != *number {
            return Err(at(format!("book {b} in a file of book {number}")));
        }
        if book.chapters.last().is_none_or(|last| last.number != c) {
            if book.chapters.last().is_some_and(|last| last.number > c) {
                return Err(at(format!(
                    "chapter {c} after chapter {}",
                    book.chapters.last().unwrap().number
                )));
            }
            book.chapters.push(Chapter {
                number: c,
                verses: Vec::new(),
            });
        }
        let chapter = book.chapters.last_mut().unwrap();
        if chapter.verses.last().is_none_or(|last| last.number != v) {
            if chapter.verses.last().is_some_and(|last| last.number > v) {
                return Err(at(format!(
                    "verse {c}:{v} after verse {c}:{}",
                    chapter.verses.last().unwrap().number
                )));
            }
            chapter.verses.push(Verse {
                number: v,
                words: Vec::new(),
            });
        }
        chapter.verses.last_mut().unwrap().words.push(word);
    }
    book.map(|(_, book)| book)
        .ok_or_else(|| " no words".to_string())
}

/// `040101` -> (4, 1, 1).
fn parse_reference(reference: &str) -> Result<(u64, u64, u64), String> {
    let bad = || format!("bad reference {reference:?}");
    if reference.len() != 6 || !reference.bytes().all(|b| b.is_ascii_digit()) {
        return Err(bad());
    }
    let n = |r: std::ops::Range<usize>| reference[r].parse::<u64>().map_err(|_| bad());
    Ok((n(0..2)?, n(2..4)?, n(4..6)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::morphology::Morphology;

    #[test]
    fn parses_books() {
        let book = parse(
            "040101 P- -------- Ἐν Ἐν ἐν ἐν\n\
             040101 C- -------- καὶ καὶ καί καί\n\
             040102 D- -------- οὕτως, οὕτως οὕτως οὕτω(ς)\n\
             040201 C- -------- καὶ καὶ καί καί\n",
        )
        .unwrap();
        assert_eq!(book.name, "John");
        assert_eq!(book.chapters.len(), 2);
        assert_eq!(book.chapters[0].verses.len(), 2);
        assert_eq!(book.chapters[1].number, 2);
        let word = &book.chapters[0].verses[1].words[0];
        assert_eq!(word.text, "οὕτως,");
        assert_eq!(
            word.lemma,
            Forms::from(["ou(/tw".to_string(), "ou(/tws".to_string()])
        );
        assert_eq!(word.morphology, Morphology::Adverb { degree: None });
        assert_eq!(book.words().count(), 4);
    }

    #[test]
    fn rejects_bad_files() {
        assert!(parse("").unwrap_err().contains("no words"));
        assert!(
            parse("04010 P- -------- Ἐν Ἐν ἐν ἐν")
                .unwrap_err()
                .starts_with("1: bad reference")
        );
        assert!(parse("040101 P- -------- Ἐν Ἐν ἐν").is_err());
        assert!(
            parse("280101 P- -------- Ἐν Ἐν ἐν ἐν")
                .unwrap_err()
                .contains("unknown book")
        );
        assert!(
            parse("040101 P- -------- Ἐν Ἐν ἐν ἐν\n050101 P- -------- Ἐν Ἐν ἐν ἐν")
                .unwrap_err()
                .starts_with("2: book 5")
        );
        assert!(
            parse("040201 P- -------- Ἐν Ἐν ἐν ἐν\n040101 P- -------- Ἐν Ἐν ἐν ἐν")
                .unwrap_err()
                .contains("chapter 1 after chapter 2")
        );
        assert!(parse("040101 N- -------- Ἐν Ἐν ἐν ἐν").is_err());
    }
}

//! A text as books of chapters of verses of words, independent of its
//! source.
//!
//! The lemma type `L` varies by stage: the set of Beta Code forms read from
//! the source, then the LSJ key the lemma matched. [`Book::map_lemmas`]
//! builds the next stage's book from the last.

use crate::morphology::Morphology;

#[derive(Debug, Clone, PartialEq)]
pub struct Book<L> {
    pub name: String,
    pub chapters: Vec<Chapter<L>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Chapter<L> {
    pub number: u64,
    pub verses: Vec<Verse<L>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Verse<L> {
    pub number: u64,
    pub words: Vec<Word<L>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Word<L> {
    /// The word as printed, with any punctuation attached.
    pub text: String,
    pub lemma: L,
    pub morphology: Morphology,
}

impl<L> Book<L> {
    /// The words of the book in order.
    pub fn words(&self) -> impl Iterator<Item = &Word<L>> {
        self.chapters
            .iter()
            .flat_map(|c| &c.verses)
            .flat_map(|v| &v.words)
    }

    /// A copy of the book with each word's lemma replaced by `f(lemma)`.
    pub fn map_lemmas<M>(&self, mut f: impl FnMut(&L) -> M) -> Book<M> {
        Book {
            name: self.name.clone(),
            chapters: self
                .chapters
                .iter()
                .map(|c| Chapter {
                    number: c.number,
                    verses: c
                        .verses
                        .iter()
                        .map(|v| Verse {
                            number: v.number,
                            words: v
                                .words
                                .iter()
                                .map(|w| Word {
                                    text: w.text.clone(),
                                    lemma: f(&w.lemma),
                                    morphology: w.morphology,
                                })
                                .collect(),
                        })
                        .collect(),
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_lemmas() {
        let word = |text: &str, lemma: &str| Word {
            text: text.to_string(),
            lemma: lemma.to_string(),
            morphology: Morphology::Conjunction,
        };
        let book = Book {
            name: "Test".to_string(),
            chapters: vec![Chapter {
                number: 1,
                verses: vec![Verse {
                    number: 2,
                    words: vec![word("καὶ", "kai/"), word("δέ,", "de/")],
                }],
            }],
        };
        let lengths = book.map_lemmas(|l| l.len());
        assert_eq!(lengths.name, "Test");
        assert_eq!(lengths.chapters[0].verses[0].number, 2);
        let words: Vec<(&str, usize)> = lengths
            .words()
            .map(|w| (w.text.as_str(), w.lemma))
            .collect();
        assert_eq!(words, [("καὶ", 4), ("δέ,", 3)]);
    }
}

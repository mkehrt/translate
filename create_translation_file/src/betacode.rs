//! Converting Unicode Greek to Perseus Beta Code, as used in the LSJ keys.
//!
//!   - lowercase Latin letters for Greek letters (θ=q, ξ=c, χ=x, ψ=y, ω=w,
//!     η=h, φ=f); both sigmas are "s".
//!   - a capital is "*" followed by its diacritics and then the letter:
//!     Ἀβραάμ -> *)abraa/m.
//!   - diacritics follow the letter in the order: breathing ) (, accent / \ =,
//!     diaeresis +, iota subscript |. So ᾧ -> w(=| and ἀΐδιος -> a)i/+dios.
//!
//! A lemma with an optional movable ending in parentheses, such as οὕτω(ς) or
//! ἔξεστι(ν), has two forms, short one first: ["ou(/tw", "ou(/tws"]. LSJ
//! uses one of them as the key, but which one varies (ou(/tws, e)/cesti).

use unicode_normalization::UnicodeNormalization;

/// Beta Code for a lowercase Greek letter.
#[rustfmt::skip]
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
pub fn to_beta(word: &str) -> Result<String, String> {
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
        .ok_or_else(|| {
            format!(
                "unexpected character {ch:?} (U+{:04X}) in {word:?}",
                ch as u32
            )
        })?;
        if let Some(l) = current.take() {
            l.write_to(&mut out);
        }
        current = Some(Letter {
            beta,
            capital: !ch.is_lowercase(),
            marks: Vec::new(),
        });
    }
    if let Some(l) = current {
        l.write_to(&mut out);
    }
    Ok(out)
}

/// οὕτω(ς) -> [οὕτω, οὕτως]; a lemma without parentheses -> [lemma].
pub fn expand_optional(lemma: &str) -> Vec<String> {
    if let Some((before, rest)) = lemma.split_once('(')
        && let Some((optional, after)) = rest.split_once(')')
        && !before.contains(')')
        && !optional.contains('(')
        && !after.contains(['(', ')'])
    {
        return vec![
            format!("{before}{after}"),
            format!("{before}{optional}{after}"),
        ];
    }
    vec![lemma.to_string()]
}

/// The Beta Code forms of a Unicode lemma: one, or two for a lemma with a
/// movable ending in parentheses.
pub fn lemma_forms(lemma: &str) -> Result<Vec<String>, String> {
    expand_optional(lemma).iter().map(|l| to_beta(l)).collect()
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
        assert_eq!(lemma_forms("οὕτω(ς)").unwrap(), ["ou(/tw", "ou(/tws"]);
    }
}

//! The morphology of a word: its part of speech, with the inflection that
//! part of speech has.
//!
//! [`parse`] reads MorphGNT's two morphology columns: the part of speech
//! (`V-`, `RA`, ...) and the 8-character parse code, whose positions are
//! person, tense, voice, mood, case, number, gender and degree, `-` where a
//! position doesn't apply (`3IAI-S--`: 3rd person imperfect active
//! indicative singular). Each part of speech allows exactly the positions
//! that MorphGNT fills for it; a code that fills others, or leaves a
//! required one empty, is an error. A position that is sometimes empty in
//! the SBLGNT data (gender of ἐγώ and σύ, degree of adjectives) is an
//! [`Option`].

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Morphology {
    Verb {
        tense: Tense,
        voice: Voice,
        form: VerbForm,
    },
    Noun {
        case: Case,
        number: Number,
        gender: Gender,
    },
    Adjective {
        case: Case,
        number: Number,
        gender: Gender,
        degree: Option<Degree>,
    },
    Article {
        case: Case,
        number: Number,
        gender: Gender,
    },
    Demonstrative {
        case: Case,
        number: Number,
        gender: Gender,
    },
    InterrogativeIndefinite {
        case: Case,
        number: Number,
        gender: Gender,
    },
    Relative {
        case: Case,
        number: Number,
        gender: Gender,
    },
    /// ἐγώ and σύ have no gender; αὐτός does.
    PersonalPronoun {
        case: Case,
        number: Number,
        gender: Option<Gender>,
    },
    Adverb {
        degree: Option<Degree>,
    },
    Conjunction,
    Preposition,
    Particle,
    Interjection,
}

/// The mood-dependent part of a verb's inflection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerbForm {
    Finite {
        mood: Mood,
        person: Person,
        number: Number,
    },
    Infinitive,
    Participle {
        case: Case,
        number: Number,
        gender: Gender,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Person {
    First,
    Second,
    Third,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tense {
    Present,
    Imperfect,
    Future,
    Aorist,
    Perfect,
    Pluperfect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Voice {
    Active,
    Middle,
    Passive,
}

/// The mood of a finite verb.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    Indicative,
    Subjunctive,
    Optative,
    Imperative,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Case {
    Nominative,
    Genitive,
    Dative,
    Accusative,
    Vocative,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Number {
    Singular,
    Plural,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gender {
    Masculine,
    Feminine,
    Neuter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Degree {
    Comparative,
    Superlative,
}

/// The mood position of the parse code, which also tells the verb form.
#[derive(Clone, Copy)]
enum MoodCode {
    Finite(Mood),
    Infinitive,
    Participle,
}

const POSITIONS: [&str; 8] = [
    "person", "tense", "voice", "mood", "case", "number", "gender", "degree",
];

/// The parse code, one position at a time. Each position is taken at most
/// once; [`Code::finish`] fails if a filled position was never taken.
struct Code<'a> {
    chars: [char; 8],
    taken: [bool; 8],
    code: &'a str,
}

impl<'a> Code<'a> {
    fn new(code: &'a str) -> Result<Code<'a>, String> {
        let chars: Vec<char> = code.chars().collect();
        let chars: [char; 8] = chars
            .try_into()
            .map_err(|_| format!("parse code {code:?} is not 8 characters"))?;
        Ok(Code {
            chars,
            taken: [false; 8],
            code,
        })
    }

    /// The value at position `i`, or None if it is `-`.
    fn optional<T>(&mut self, i: usize, value: fn(char) -> Option<T>) -> Result<Option<T>, String> {
        self.taken[i] = true;
        match self.chars[i] {
            '-' => Ok(None),
            c => value(c).map(Some).ok_or_else(|| {
                format!("parse code {:?}: unknown {} {c:?}", self.code, POSITIONS[i])
            }),
        }
    }

    /// The value at position `i`, which must not be `-`.
    fn required<T>(&mut self, i: usize, value: fn(char) -> Option<T>) -> Result<T, String> {
        self.optional(i, value)?
            .ok_or_else(|| format!("parse code {:?}: no {}", self.code, POSITIONS[i]))
    }

    fn person(&mut self) -> Result<Person, String> {
        self.required(0, |c| match c {
            '1' => Some(Person::First),
            '2' => Some(Person::Second),
            '3' => Some(Person::Third),
            _ => None,
        })
    }

    fn tense(&mut self) -> Result<Tense, String> {
        self.required(1, |c| match c {
            'P' => Some(Tense::Present),
            'I' => Some(Tense::Imperfect),
            'F' => Some(Tense::Future),
            'A' => Some(Tense::Aorist),
            'X' => Some(Tense::Perfect),
            'Y' => Some(Tense::Pluperfect),
            _ => None,
        })
    }

    fn voice(&mut self) -> Result<Voice, String> {
        self.required(2, |c| match c {
            'A' => Some(Voice::Active),
            'M' => Some(Voice::Middle),
            'P' => Some(Voice::Passive),
            _ => None,
        })
    }

    fn mood(&mut self) -> Result<MoodCode, String> {
        self.required(3, |c| match c {
            'I' => Some(MoodCode::Finite(Mood::Indicative)),
            'S' => Some(MoodCode::Finite(Mood::Subjunctive)),
            'O' => Some(MoodCode::Finite(Mood::Optative)),
            'D' => Some(MoodCode::Finite(Mood::Imperative)),
            'N' => Some(MoodCode::Infinitive),
            'P' => Some(MoodCode::Participle),
            _ => None,
        })
    }

    fn case(&mut self) -> Result<Case, String> {
        self.required(4, |c| match c {
            'N' => Some(Case::Nominative),
            'G' => Some(Case::Genitive),
            'D' => Some(Case::Dative),
            'A' => Some(Case::Accusative),
            'V' => Some(Case::Vocative),
            _ => None,
        })
    }

    fn number(&mut self) -> Result<Number, String> {
        self.required(5, |c| match c {
            'S' => Some(Number::Singular),
            'P' => Some(Number::Plural),
            _ => None,
        })
    }

    fn gender_value(c: char) -> Option<Gender> {
        match c {
            'M' => Some(Gender::Masculine),
            'F' => Some(Gender::Feminine),
            'N' => Some(Gender::Neuter),
            _ => None,
        }
    }

    fn gender(&mut self) -> Result<Gender, String> {
        self.required(6, Code::gender_value)
    }

    fn optional_gender(&mut self) -> Result<Option<Gender>, String> {
        self.optional(6, Code::gender_value)
    }

    fn degree(&mut self) -> Result<Option<Degree>, String> {
        self.optional(7, |c| match c {
            'C' => Some(Degree::Comparative),
            'S' => Some(Degree::Superlative),
            _ => None,
        })
    }

    /// Fails if a position that wasn't taken is filled.
    fn finish(self, morphology: Morphology) -> Result<Morphology, String> {
        let positions = POSITIONS.iter().zip(self.taken).zip(self.chars);
        if let Some(((name, _), _)) = positions
            .into_iter()
            .find(|&((_, taken), c)| !taken && c != '-')
        {
            return Err(format!(
                "parse code {:?}: unexpected {name} for {morphology:?}",
                self.code
            ));
        }
        Ok(morphology)
    }
}

/// Parses MorphGNT's part of speech and parse code.
pub fn parse(pos: &str, code: &str) -> Result<Morphology, String> {
    let mut c = Code::new(code)?;
    let morphology = match pos {
        "V-" => {
            let tense = c.tense()?;
            let voice = c.voice()?;
            let form = match c.mood()? {
                MoodCode::Finite(mood) => VerbForm::Finite {
                    mood,
                    person: c.person()?,
                    number: c.number()?,
                },
                MoodCode::Infinitive => VerbForm::Infinitive,
                MoodCode::Participle => VerbForm::Participle {
                    case: c.case()?,
                    number: c.number()?,
                    gender: c.gender()?,
                },
            };
            Morphology::Verb { tense, voice, form }
        }
        "N-" => Morphology::Noun {
            case: c.case()?,
            number: c.number()?,
            gender: c.gender()?,
        },
        "A-" => Morphology::Adjective {
            case: c.case()?,
            number: c.number()?,
            gender: c.gender()?,
            degree: c.degree()?,
        },
        "RA" => Morphology::Article {
            case: c.case()?,
            number: c.number()?,
            gender: c.gender()?,
        },
        "RD" => Morphology::Demonstrative {
            case: c.case()?,
            number: c.number()?,
            gender: c.gender()?,
        },
        "RI" => Morphology::InterrogativeIndefinite {
            case: c.case()?,
            number: c.number()?,
            gender: c.gender()?,
        },
        "RR" => Morphology::Relative {
            case: c.case()?,
            number: c.number()?,
            gender: c.gender()?,
        },
        "RP" => Morphology::PersonalPronoun {
            case: c.case()?,
            number: c.number()?,
            gender: c.optional_gender()?,
        },
        "D-" => Morphology::Adverb {
            degree: c.degree()?,
        },
        "C-" => Morphology::Conjunction,
        "P-" => Morphology::Preposition,
        "X-" => Morphology::Particle,
        "I-" => Morphology::Interjection,
        _ => return Err(format!("unknown part of speech {pos:?}")),
    };
    c.finish(morphology)
}

/// Implements Display for a field enum as a fixed name per variant.
macro_rules! names {
    ($t:ty { $($variant:ident => $name:literal),* $(,)? }) => {
        impl fmt::Display for $t {
            fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str(match self {
                    $(<$t>::$variant => $name,)*
                })
            }
        }
    };
}

names!(Person { First => "1st person", Second => "2nd person", Third => "3rd person" });
names!(Tense {
    Present => "present",
    Imperfect => "imperfect",
    Future => "future",
    Aorist => "aorist",
    Perfect => "perfect",
    Pluperfect => "pluperfect",
});
names!(Voice { Active => "active", Middle => "middle", Passive => "passive" });
names!(Mood {
    Indicative => "indicative",
    Subjunctive => "subjunctive",
    Optative => "optative",
    Imperative => "imperative",
});
names!(Case {
    Nominative => "nominative",
    Genitive => "genitive",
    Dative => "dative",
    Accusative => "accusative",
    Vocative => "vocative",
});
names!(Number { Singular => "singular", Plural => "plural" });
names!(Gender { Masculine => "masculine", Feminine => "feminine", Neuter => "neuter" });
names!(Degree { Comparative => "comparative", Superlative => "superlative" });

/// In the usual order of a parsing: "aorist active indicative, 3rd person
/// singular", "perfect passive participle, genitive plural masculine",
/// "noun, dative singular feminine", "adjective, nominative singular
/// masculine, comparative", "conjunction". A verb isn't labeled as one,
/// since its tense, voice and mood say so.
impl fmt::Display for Morphology {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        use Morphology::*;
        let inflected =
            |f: &mut fmt::Formatter, label: &str, case, number, gender: Option<Gender>| {
                write!(f, "{label}, {case} {number}")?;
                match gender {
                    Some(gender) => write!(f, " {gender}"),
                    None => Ok(()),
                }
            };
        match *self {
            Verb { tense, voice, form } => match form {
                VerbForm::Finite {
                    mood,
                    person,
                    number,
                } => {
                    write!(f, "{tense} {voice} {mood}, {person} {number}")
                }
                VerbForm::Infinitive => write!(f, "{tense} {voice} infinitive"),
                VerbForm::Participle {
                    case,
                    number,
                    gender,
                } => {
                    write!(f, "{tense} {voice} participle, {case} {number} {gender}")
                }
            },
            Noun {
                case,
                number,
                gender,
            } => inflected(f, "noun", case, number, Some(gender)),
            Adjective {
                case,
                number,
                gender,
                degree,
            } => {
                inflected(f, "adjective", case, number, Some(gender))?;
                match degree {
                    Some(degree) => write!(f, ", {degree}"),
                    None => Ok(()),
                }
            }
            Article {
                case,
                number,
                gender,
            } => inflected(f, "article", case, number, Some(gender)),
            Demonstrative {
                case,
                number,
                gender,
            } => inflected(f, "demonstrative pronoun", case, number, Some(gender)),
            InterrogativeIndefinite {
                case,
                number,
                gender,
            } => inflected(
                f,
                "interrogative/indefinite pronoun",
                case,
                number,
                Some(gender),
            ),
            Relative {
                case,
                number,
                gender,
            } => inflected(f, "relative pronoun", case, number, Some(gender)),
            PersonalPronoun {
                case,
                number,
                gender,
            } => inflected(f, "personal pronoun", case, number, gender),
            Adverb { degree: None } => f.write_str("adverb"),
            Adverb {
                degree: Some(degree),
            } => write!(f, "adverb, {degree}"),
            Conjunction => f.write_str("conjunction"),
            Preposition => f.write_str("preposition"),
            Particle => f.write_str("particle"),
            Interjection => f.write_str("interjection"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_verbs() {
        assert_eq!(
            parse("V-", "3IAI-S--").unwrap(),
            Morphology::Verb {
                tense: Tense::Imperfect,
                voice: Voice::Active,
                form: VerbForm::Finite {
                    mood: Mood::Indicative,
                    person: Person::Third,
                    number: Number::Singular,
                },
            }
        );
        assert_eq!(
            parse("V-", "-AMN----").unwrap(),
            Morphology::Verb {
                tense: Tense::Aorist,
                voice: Voice::Middle,
                form: VerbForm::Infinitive,
            }
        );
        assert_eq!(
            parse("V-", "-XPPGPM-").unwrap(),
            Morphology::Verb {
                tense: Tense::Perfect,
                voice: Voice::Passive,
                form: VerbForm::Participle {
                    case: Case::Genitive,
                    number: Number::Plural,
                    gender: Gender::Masculine,
                },
            }
        );
    }

    #[test]
    fn parses_nominals() {
        assert_eq!(
            parse("N-", "----DSF-").unwrap(),
            Morphology::Noun {
                case: Case::Dative,
                number: Number::Singular,
                gender: Gender::Feminine,
            }
        );
        assert_eq!(
            parse("A-", "----NSMC").unwrap(),
            Morphology::Adjective {
                case: Case::Nominative,
                number: Number::Singular,
                gender: Gender::Masculine,
                degree: Some(Degree::Comparative),
            }
        );
        assert_eq!(
            parse("RP", "----AS--").unwrap(),
            Morphology::PersonalPronoun {
                case: Case::Accusative,
                number: Number::Singular,
                gender: None,
            }
        );
        assert_eq!(parse("C-", "--------").unwrap(), Morphology::Conjunction);
        assert_eq!(
            parse("D-", "-------S").unwrap(),
            Morphology::Adverb {
                degree: Some(Degree::Superlative)
            }
        );
    }

    #[test]
    fn rejects_bad_codes() {
        // A noun with a tense; a participle without a case; a finite verb
        // without a person; an unknown value; a short code; an unknown part
        // of speech; a noun without gender.
        assert!(parse("N-", "-P--DSF-").is_err());
        assert!(parse("V-", "-PAP-SM-").is_err());
        assert!(parse("V-", "-PAI-S--").is_err());
        assert!(parse("V-", "3QAI-S--").is_err());
        assert!(parse("N-", "----DS").is_err());
        assert!(parse("Z-", "--------").is_err());
        assert!(parse("N-", "----DS--").is_err());
        assert!(parse("C-", "----D---").is_err());
    }

    #[test]
    fn displays() {
        let shown = |pos, code| parse(pos, code).unwrap().to_string();
        assert_eq!(
            shown("V-", "3IAI-S--"),
            "imperfect active indicative, 3rd person singular"
        );
        assert_eq!(
            shown("V-", "2AAD-P--"),
            "aorist active imperative, 2nd person plural"
        );
        assert_eq!(shown("V-", "-AMN----"), "aorist middle infinitive");
        assert_eq!(
            shown("V-", "-XPPGPM-"),
            "perfect passive participle, genitive plural masculine"
        );
        assert_eq!(shown("N-", "----DSF-"), "noun, dative singular feminine");
        assert_eq!(
            shown("A-", "----NSMC"),
            "adjective, nominative singular masculine, comparative"
        );
        assert_eq!(
            shown("RA", "----NSM-"),
            "article, nominative singular masculine"
        );
        assert_eq!(
            shown("RP", "----AS--"),
            "personal pronoun, accusative singular"
        );
        assert_eq!(
            shown("RP", "----GSM-"),
            "personal pronoun, genitive singular masculine"
        );
        assert_eq!(
            shown("RI", "----NSN-"),
            "interrogative/indefinite pronoun, nominative singular neuter"
        );
        assert_eq!(shown("D-", "--------"), "adverb");
        assert_eq!(shown("D-", "-------C"), "adverb, comparative");
        assert_eq!(shown("C-", "--------"), "conjunction");
    }
}

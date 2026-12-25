//! Types for one `<entryFree>` of the Perseus TEI P4 LSJ lexicon.
//!
//! The DTDs (teidict2.dtd plus Perseus's PersTeiExt.dtd) give `entryFree`,
//! `sense`, `cit`, `foreign` and most other containers *mixed content*:
//! `(#PCDATA | many phrase-level elements)*`. So every container's content is
//! a `Vec<Node>`, kept in document order, where [`Node`] is either a run of
//! text or one child element. That keeps the entry renderable: the
//! punctuation and words between tags ("cf.", "(", "), ") stay in place.
//!
//! Elements that only ever hold text (author, quote, gen, ...) are plain
//! structs with a `text` field.
//!
//! [`Node`] covers every element that occurs inside an entry in the 27 LSJ
//! files. The DTD permits more; one of those would fail deserialization with
//! an "unknown variant" error naming the tag.
//!
//! Attributes that carry no information here (`TEIform`, `opt`, `default`,
//! `targOrder`) are not modeled; serde ignores them.
//!
//! Whitespace: text runs that contain anything else keep their spaces
//! ("; cf. " stays as is), but runs that are only whitespace are dropped, such
//! as the space in `</orth> <foreign>`. A renderer has to put a space back
//! between two adjacent elements.
//!
//! JSON: the types also serialize. XML-specific names become plain ones:
//! attributes drop the "@" (`lang`), mixed content is `body`, text is `text`.
//! A [`Node`] serializes as a one-key object named after the element, e.g.
//! `{"orth": {...}}`, or `{"text": "..."}` for a run of text. Absent optional
//! attributes are omitted.

use serde::{Deserialize, Serialize};

/// One dictionary entry: `<entryFree id="n46" key="a)/bakton" type="gloss">`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Entry {
    #[serde(rename(deserialize = "@id", serialize = "id"))]
    pub id: String,
    /// The headword in Beta Code, with a homograph number if needed (`a)/qeos1`).
    #[serde(rename(deserialize = "@key", serialize = "key"))]
    pub key: String,
    #[serde(rename(deserialize = "@type", serialize = "type"))]
    pub kind: EntryKind,
    #[serde(rename(deserialize = "$value", serialize = "body"), default)]
    pub body: Vec<Node>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum EntryKind {
    /// A full entry.
    Main,
    /// A short entry that only glosses or points elsewhere.
    Gloss,
}

/// One item of mixed content: a run of text, or a child element.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub enum Node {
    #[serde(rename(deserialize = "$text", serialize = "text"))]
    Text(String),

    // Structure
    #[serde(rename = "sense")]
    Sense(Sense),
    #[serde(rename = "pb")]
    Pb(Pb),

    // Form of the headword
    #[serde(rename = "orth")]
    Orth(Orth),
    #[serde(rename = "pron")]
    Pron(Pron),
    #[serde(rename = "itype")]
    Itype(LangText),
    #[serde(rename = "gen")]
    Gen(LangText),
    #[serde(rename = "etym")]
    Etym(LangText),

    // Grammar
    #[serde(rename = "gramGrp")]
    GramGrp(GramGrp),
    #[serde(rename = "gram")]
    Gram(Gram),
    #[serde(rename = "pos")]
    Pos(Text),
    #[serde(rename = "tns")]
    Tns(Text),
    #[serde(rename = "mood")]
    Mood(Text),
    #[serde(rename = "per")]
    Per(Text),
    #[serde(rename = "number")]
    Number(Text),
    #[serde(rename = "subc")]
    Subc(Text),

    // Meaning
    #[serde(rename = "tr")]
    Tr(Tr),
    #[serde(rename = "xr")]
    Xr(Xr),
    #[serde(rename = "lbl")]
    Lbl(Text),
    #[serde(rename = "ref")]
    Ref(LangText),

    // Quotations and references to sources
    #[serde(rename = "cit")]
    Cit(Cit),
    #[serde(rename = "quote")]
    Quote(LangText),
    #[serde(rename = "bibl")]
    Bibl(Bibl),
    #[serde(rename = "author")]
    Author(Text),
    #[serde(rename = "title")]
    Title(Title),
    #[serde(rename = "biblScope")]
    BiblScope(BiblScope),

    // Phrase level
    #[serde(rename = "foreign")]
    Foreign(Foreign),
    #[serde(rename = "hi")]
    Hi(Hi),
    #[serde(rename = "abbr")]
    Abbr(Text),
    #[serde(rename = "date")]
    Date(Text),
    #[serde(rename = "placeName")]
    PlaceName(Text),
    #[serde(rename = "name")]
    Name(Text),
    #[serde(rename = "num")]
    Num(Text),
    #[serde(rename = "note")]
    Note(Note),
    #[serde(rename = "sic")]
    Sic(Text),
    #[serde(rename = "corr")]
    Corr(Text),
}

/// A numbered sense. Senses are not nested in the XML: the outline (I, A, 2,
/// ...) is given by `level` and `n`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Sense {
    #[serde(rename(deserialize = "@id", serialize = "id"))]
    pub id: String,
    /// The label printed in the dictionary, e.g. "A", "II", "2", "b".
    #[serde(rename(deserialize = "@n", serialize = "n"))]
    pub n: String,
    /// Depth in the outline: 0 (rare) to 4.
    #[serde(rename(deserialize = "@level", serialize = "level"))]
    pub level: u8,
    #[serde(rename(deserialize = "$value", serialize = "body"), default)]
    pub body: Vec<Node>,
}

/// A page break in the printed dictionary.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Pb {
    #[serde(rename(deserialize = "@n", serialize = "n"), skip_serializing_if = "Option::is_none")]
    pub n: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub enum Lang {
    #[serde(rename = "greek")]
    Greek,
    #[serde(rename = "la")]
    Latin,
}

/// Text-only element with no attributes worth keeping.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Text {
    #[serde(rename(deserialize = "$text", serialize = "text"), default)]
    pub text: String,
}

/// Text-only element with a `lang` attribute (Greek text is in Beta Code).
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LangText {
    #[serde(rename(deserialize = "@lang", serialize = "lang"), skip_serializing_if = "Option::is_none")]
    pub lang: Option<Lang>,
    #[serde(rename(deserialize = "$text", serialize = "text"), default)]
    pub text: String,
}

/// A headword form.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Orth {
    #[serde(rename(deserialize = "@extent", serialize = "extent"), skip_serializing_if = "Option::is_none")]
    pub extent: Option<Extent>,
    #[serde(rename(deserialize = "@lang", serialize = "lang"), skip_serializing_if = "Option::is_none")]
    pub lang: Option<Lang>,
    #[serde(rename(deserialize = "$text", serialize = "text"), default)]
    pub text: String,
}

/// Whether a form is written out in full or only as a prefix or suffix.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Extent {
    Full,
    Pref,
    Suff,
}

/// A pronunciation (here, a form showing quantity or accent).
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Pron {
    #[serde(rename(deserialize = "@extent", serialize = "extent"), skip_serializing_if = "Option::is_none")]
    pub extent: Option<Extent>,
    #[serde(rename(deserialize = "@lang", serialize = "lang"), skip_serializing_if = "Option::is_none")]
    pub lang: Option<Lang>,
    #[serde(rename(deserialize = "$text", serialize = "text"), default)]
    pub text: String,
}

/// A group of grammatical labels. In LSJ it only ever holds `<gram>`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GramGrp {
    #[serde(rename(deserialize = "$value", serialize = "body"), default)]
    pub body: Vec<Node>,
}

/// A grammatical label, e.g. `<gram type="dialect">Dor.</gram>`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Gram {
    #[serde(rename(deserialize = "@type", serialize = "type"))]
    pub kind: GramKind,
    #[serde(rename(deserialize = "$text", serialize = "text"), default)]
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum GramKind {
    Voice,
    Dialect,
    /// Comparison (comparative, superlative).
    Comp,
    /// Diminutive.
    Dim,
    /// Variant form.
    Var,
}

/// A translation or gloss, usually English. May contain `<sic>`/`<corr>`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Tr {
    #[serde(rename(deserialize = "@lang", serialize = "lang"), skip_serializing_if = "Option::is_none")]
    pub lang: Option<Lang>,
    #[serde(rename(deserialize = "$value", serialize = "body"), default)]
    pub body: Vec<Node>,
}

/// A cross-reference: `<xr><lbl>v.</lbl> <ref>a)gaqo/s</ref></xr>`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Xr {
    #[serde(rename(deserialize = "$value", serialize = "body"), default)]
    pub body: Vec<Node>,
}

/// A quotation with its source: `<quote>` and `<bibl>`, sometimes `<tr>`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Cit {
    #[serde(rename(deserialize = "$value", serialize = "body"), default)]
    pub body: Vec<Node>,
}

/// A reference to a source text.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Bibl {
    /// A Perseus canonical reference, e.g. "Perseus:abo:tlg,0012,001:1:1".
    #[serde(rename(deserialize = "@n", serialize = "n"), skip_serializing_if = "Option::is_none")]
    pub n: Option<String>,
    #[serde(rename(deserialize = "$value", serialize = "body"), default)]
    pub body: Vec<Node>,
}

/// A work's title. May contain `<foreign>`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Title {
    #[serde(rename(deserialize = "$value", serialize = "body"), default)]
    pub body: Vec<Node>,
}

/// The passage within a work, e.g. "1.1". May contain `<hi>`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BiblScope {
    #[serde(rename(deserialize = "$value", serialize = "body"), default)]
    pub body: Vec<Node>,
}

/// A run of text in another language, nearly always Greek in Beta Code.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Foreign {
    #[serde(rename(deserialize = "@lang", serialize = "lang"), skip_serializing_if = "Option::is_none")]
    pub lang: Option<Lang>,
    #[serde(rename(deserialize = "$value", serialize = "body"), default)]
    pub body: Vec<Node>,
}

/// Highlighted text, e.g. `<hi rend="ital">`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Hi {
    #[serde(rename(deserialize = "@rend", serialize = "rend"), skip_serializing_if = "Option::is_none")]
    pub rend: Option<String>,
    #[serde(rename(deserialize = "$text", serialize = "text"), default)]
    pub text: String,
}

/// An editorial note.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Note {
    #[serde(rename(deserialize = "@resp", serialize = "resp"), skip_serializing_if = "Option::is_none")]
    pub resp: Option<String>,
    #[serde(rename(deserialize = "$text", serialize = "text"), default)]
    pub text: String,
}

//! A short form of an entry: one English gloss per top-level sense.
//!
//! LSJ senses are flat; `level` gives the outline: 1 for A, B, ...; 2 for
//! I, II, ...; 3 for 1, 2, ...; 4 for a, b, ... (0 for a few unnumbered
//! headings, treated as level 1 here). A sense's subsenses are the senses
//! after it up to the next one at its level or shallower.
//!
//! The top-level senses are found by walking the senses in order, taking a
//! sense and skipping its subsenses. Usually that gives A, B, ...; an entry
//! without lettered senses gives its Roman numerals (lo/gos: I to X), and
//! an irregular outline gives what is at the top (ga/r: I, II, B, C). The
//! next level down is found the same way within each sense's subsenses
//! (for ko/smos, whose only top-level sense is A: 2, 3, 4, II, III, ...).
//!
//! Each sense gives its first gloss: the text of the first `<tr>` element
//! in its own body, not its subsenses', without trailing punctuation. The
//! summary is the first glosses of the top-level senses. If none of them
//! has a gloss (the entry's A is only a heading or principal parts, as in
//! a)gapa/w), it is the first glosses of the next level down, and so on.
//! Below the first level with a gloss, nothing is used, since the full
//! entry is at `url`. An entry without senses gives the first gloss of its
//! body. Repeated glosses are dropped.
//!
//! Entries with no glosses are often cross-references (`gi/nomai`:
//! "v. gign-"; `qe/lw`: "v. e)qe/lw"). [`cross_reference`] gives the target
//! of an entry's first one; `main` may then fill in the target's glosses
//! and set `see`.

use serde::Serialize;

use crate::entry::{Entry, Node, Sense};

#[derive(Debug, Clone, Serialize)]
pub struct Summary {
    pub key: String,
    /// The entry's page on the Perseus website. Not checked: Perseus lacks
    /// pages for some keys.
    pub url: String,
    /// The first gloss of each top-level sense, in entry order, without
    /// duplicates; or, if `see` is set, those of the entry it refers to.
    pub glosses: Vec<String>,
    /// The entry whose glosses these are, when this entry has none of its
    /// own and refers to another.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub see: Option<See>,
}

#[derive(Debug, Clone, Serialize)]
pub struct See {
    pub key: String,
    pub url: String,
}

impl See {
    pub fn new(key: &str) -> See {
        See {
            key: key.to_string(),
            url: perseus_url(key),
        }
    }
}

/// The target of the entry's cross-reference, if the entry is one: the
/// first `<xr>` that opens a sense (nothing before it but punctuation) and
/// is labelled "v." (see), "=", or "f.l. for" / "v.l. for" (a false or
/// variant reading of), as in `qe/lw`: "A. v. e)qe/lw". The text is as
/// written: "gign-", "*ei)/dw", "o)belo/s, o)bolo/s.".
///
/// References elsewhere in an entry are not used: in an entry with content
/// they are usually about something else (`*sa/rdeis` mentions "v. ba/ptw"
/// for dyeing). Nor is "s.v." (mentioned under another entry, which is
/// about a different word).
pub fn cross_reference(entry: &Entry) -> Option<&str> {
    entry.body.iter().find_map(|node| match node {
        Node::Sense(s) => leading_reference(&s.body),
        _ => None,
    })
}

fn leading_reference(nodes: &[Node]) -> Option<&str> {
    let first = nodes.iter().find(|n| match n {
        Node::Text(t) => !t
            .trim_matches(|c: char| c.is_whitespace() || ".,;:()".contains(c))
            .is_empty(),
        _ => true,
    })?;
    let Node::Xr(xr) = first else { return None };
    let mut label = None;
    let mut target = None;
    for n in &xr.body {
        match n {
            Node::Lbl(l) if label.is_none() => label = Some(l.text.trim()),
            Node::Ref(r) if target.is_none() => target = Some(r.text.as_str()),
            _ => {}
        }
    }
    match label {
        Some("v." | "=" | "f.l. for" | "f. l. for" | "v.l. for") => target,
        _ => None,
    }
}

pub fn summarize(entry: &Entry) -> Summary {
    let senses: Vec<&Sense> = entry
        .body
        .iter()
        .filter_map(|n| match n {
            Node::Sense(s) => Some(s),
            _ => None,
        })
        .collect();
    let levels: Vec<u8> = senses.iter().map(|s| s.level.max(1)).collect();

    let firsts: Vec<String> = if senses.is_empty() {
        first_gloss(&entry.body).into_iter().collect()
    } else {
        let mut level = parts(&levels, 0, levels.len());
        loop {
            let firsts: Vec<String> = level
                .iter()
                .filter_map(|&i| first_gloss(&senses[i].body))
                .collect();
            if !firsts.is_empty() || level.is_empty() {
                break firsts;
            }
            level = level
                .iter()
                .flat_map(|&i| parts(&levels, i + 1, subsenses_end(&levels, i)))
                .collect();
        }
    };
    let mut glosses = Vec::new();
    for gloss in firsts {
        if !glosses.contains(&gloss) {
            glosses.push(gloss);
        }
    }
    Summary {
        key: entry.key.clone(),
        url: perseus_url(&entry.key),
        glosses,
        see: None,
    }
}

/// The Perseus Hopper page for the LSJ entry with this key.
pub fn perseus_url(key: &str) -> String {
    const PREFIX: &str =
        "https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=";
    let mut url = String::from(PREFIX);
    for b in key.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            url.push(b as char);
        } else {
            url.push_str(&format!("%{b:02X}"));
        }
    }
    url
}

/// Index after the last subsense of sense `i`.
fn subsenses_end(levels: &[u8], i: usize) -> usize {
    (i + 1..levels.len())
        .find(|&j| levels[j] <= levels[i])
        .unwrap_or(levels.len())
}

/// The highest senses in `start..end`: take a sense, skip its subsenses,
/// repeat. For the whole entry these are the top-level senses.
fn parts(levels: &[u8], start: usize, end: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let mut i = start;
    while i < end {
        out.push(i);
        i = subsenses_end(levels, i).min(end);
    }
    out
}

/// The text of the first `<tr>` element in `nodes`, outside nested senses.
fn first_gloss(nodes: &[Node]) -> Option<String> {
    let mut out = Vec::new();
    collect_glosses(nodes, &mut out);
    out.into_iter().next()
}

fn collect_glosses(nodes: &[Node], out: &mut Vec<String>) {
    for node in nodes {
        match node {
            Node::Tr(tr) => {
                let text = render(&tr.body);
                let text = text.trim_end_matches([',', ';', ':', '.', ' ']);
                if !text.is_empty() {
                    out.push(text.to_string());
                }
            }
            Node::Cit(c) => collect_glosses(&c.body, out),
            Node::Foreign(f) => collect_glosses(&f.body, out),
            _ => {}
        }
    }
}

/// Plain text of `nodes`, tidied.
pub fn render(nodes: &[Node]) -> String {
    let mut pieces = Vec::new();
    collect(nodes, &mut pieces);
    tidy(&join(&pieces))
}

/// Collects the text of each node, leaving out what isn't wanted.
fn collect(nodes: &[Node], out: &mut Vec<String>) {
    for node in nodes {
        match node {
            Node::Text(t) => out.push(t.clone()),
            // Left out: citations, page breaks, editorial notes, and the
            // erroneous reading where a correction is given.
            Node::Bibl(_) | Node::Pb(_) | Node::Note(_) | Node::Sic(_) => {}
            // Senses are summarized separately.
            Node::Sense(_) => {}
            Node::Orth(o) => out.push(o.text.clone()),
            Node::Pron(p) => out.push(p.text.clone()),
            Node::Itype(t) | Node::Gen(t) | Node::Etym(t) | Node::Ref(t) | Node::Quote(t) => {
                out.push(t.text.clone())
            }
            Node::Gram(g) => out.push(g.text.clone()),
            Node::Pos(t)
            | Node::Tns(t)
            | Node::Mood(t)
            | Node::Per(t)
            | Node::Number(t)
            | Node::Subc(t)
            | Node::Lbl(t)
            | Node::Author(t)
            | Node::Abbr(t)
            | Node::Date(t)
            | Node::PlaceName(t)
            | Node::Name(t)
            | Node::Num(t)
            | Node::Corr(t) => out.push(t.text.clone()),
            Node::Hi(h) => out.push(h.text.clone()),
            Node::GramGrp(g) => collect(&g.body, out),
            Node::Tr(t) => collect(&t.body, out),
            Node::Xr(x) => collect(&x.body, out),
            Node::Cit(c) => collect(&c.body, out),
            Node::Title(t) => collect(&t.body, out),
            Node::BiblScope(b) => collect(&b.body, out),
            Node::Foreign(f) => collect(&f.body, out),
        }
    }
}

/// Joins pieces, adding a space between two that would otherwise run
/// together. The parser drops whitespace-only text between elements, so
/// `<foreign>..</foreign> <tr>..</tr>` arrives as two pieces with no space.
fn join(pieces: &[String]) -> String {
    let mut out = String::new();
    for piece in pieces.iter().filter(|p| !p.is_empty()) {
        let left = out.chars().next_back();
        let right = piece.chars().next();
        if let (Some(l), Some(r)) = (left, right)
            && !l.is_whitespace()
            && !r.is_whitespace()
            && !"([".contains(l)
            && !".,;:)]".contains(r)
        {
            out.push(' ');
        }
        out.push_str(piece);
    }
    out
}

/// Cleans up what removing citations leaves: runs of separators, spaces
/// before punctuation, empty parentheses, a dangling "cf.".
fn tidy(text: &str) -> String {
    let mut s: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    loop {
        let before = s.clone();
        for (from, to) in [
            (" ,", ","),
            (" ;", ";"),
            (" :", ":"),
            (" .", "."),
            (" )", ")"),
            ("( ", "("),
            ("()", ""),
            ("(cf.)", ""),
            ("cf.,", ""),
            ("cf.;", ";"),
            ("cf.)", ")"),
            (",,", ","),
            (";;", ";"),
            (",;", ";"),
            (";,", ";"),
            (":;", ";"),
            (",:", ":"),
            ("::", ":"),
            (",.", "."),
            (";.", "."),
            (":.", "."),
            ("  ", " "),
        ] {
            s = s.replace(from, to);
        }
        if s == before {
            break;
        }
    }
    let s = s.trim_start_matches([',', ';', ':', ' ']);
    let s = s.trim_end_matches([',', ';', ':', ' ']);
    let s = s.strip_suffix(" cf.").unwrap_or(s);
    s.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_urls() {
        let prefix =
            "https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=";
        assert_eq!(perseus_url("lo/gos"), format!("{prefix}lo%2Fgos"));
        assert_eq!(perseus_url("*)ihsou=s"), format!("{prefix}%2A%29ihsou%3Ds"));
        assert_eq!(perseus_url("ei)mi/1"), format!("{prefix}ei%29mi%2F1"));
    }

    #[test]
    fn finds_parts() {
        // ko/smos: A, 2, 3, II, 2, III
        let l = [1, 3, 3, 2, 3, 2];
        assert_eq!(parts(&l, 0, l.len()), [0]);
        assert_eq!(parts(&l, 1, subsenses_end(&l, 0)), [1, 2, 3, 5]);
        // lo/gos: I, 1, b, II, 1
        let l = [2, 3, 4, 2, 3];
        assert_eq!(parts(&l, 0, l.len()), [0, 3]);
        // ga/r: I, b, 2, II, 1, B, 2, C
        let l = [2, 4, 3, 2, 3, 1, 3, 1];
        assert_eq!(parts(&l, 0, l.len()), [0, 3, 5, 7]);
    }

    #[test]
    fn tidies() {
        assert_eq!(
            tidy("account of money handled, ; e)di/dosan"),
            "account of money handled; e)di/dosan"
        );
        assert_eq!(
            tidy("beginning, origin,; ; , etc.; opp. te/los,, etc."),
            "beginning, origin; etc.; opp. te/los, etc."
        );
        assert_eq!(
            tidy("end, of a rope, , , , , ; of a pulley, ."),
            "end, of a rope; of a pulley."
        );
        assert_eq!(tidy("value (cf. ), x, cf. , y"), "value, x, y");
    }

    #[test]
    fn joins() {
        let p = |v: &[&str]| join(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(
            p(&["e)poi/hsan", "accounting for"]),
            "e)poi/hsan accounting for"
        );
        assert_eq!(p(&["te/los", ", etc."]), "te/los, etc.");
        assert_eq!(p(&["(cf. ", "le/gw", ")"]), "(cf. le/gw)");
    }
}

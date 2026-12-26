//! A short form of an entry: the English glosses of its main senses.
//!
//! LSJ senses are flat; `level` gives the outline: 1 for A, B, ...; 2 for
//! I, II, ...; 3 for 1, 2, ...; 4 for a, b, ... (0 for a few unnumbered
//! headings, treated as level 1 here). A sense's subsenses are the senses
//! after it up to the next one at its level or shallower. A run of senses
//! splits into parts the same way: its first sense and that sense's
//! subsenses, then the next sense and its subsenses, and so on; the first
//! senses of the parts are the run's children. The outline isn't always
//! regular (ga/r has I and II, then B and C, with no A), so the children of
//! a run need not all be at one level.
//!
//! A sense's own glosses are the texts of the `<tr>` elements in its own
//! body (not its subsenses'), without duplicates and trailing punctuation.
//! Starting from the children of the entry's whole run of senses, each
//! sense gives:
//!   - its own glosses, as one list, if it has any;
//!   - then, for each child that is at level 2 or shallower (I, II, ...),
//!     or for every child if the sense has no glosses of its own, what that
//!     child gives, by the same rule.
//!
//! So `ko/smos` gives its A ("order"; A doubles as I) and then II, III, IV,
//! V; `a)gapa/w`, whose A is only principal parts, gives I, II, III; and
//! numbered subsenses (1, 2, a, b) are only used when the sense above them
//! has no glosses. An entry without senses gives the glosses of its whole
//! body.

use serde::Serialize;

use crate::entry::{Entry, Node, Sense};

#[derive(Debug, Serialize)]
pub struct Summary<'a> {
    pub key: &'a str,
    /// The entry's page on the Perseus website. Not checked: Perseus lacks
    /// pages for some keys.
    pub url: String,
    /// One list of glosses per main sense, in entry order.
    pub glosses: Vec<Vec<String>>,
}

pub fn summarize(entry: &Entry) -> Summary<'_> {
    let senses: Vec<&Sense> = entry
        .body
        .iter()
        .filter_map(|n| match n {
            Node::Sense(s) => Some(s),
            _ => None,
        })
        .collect();
    let levels: Vec<u8> = senses.iter().map(|s| s.level.max(1)).collect();

    let mut groups = Vec::new();
    if senses.is_empty() {
        groups.push(glosses(&entry.body));
    } else {
        for root in children(&levels, 0, senses.len()) {
            emit(&senses, &levels, root, &mut groups);
        }
    }
    groups.retain(|g| !g.is_empty());
    Summary {
        key: &entry.key,
        url: perseus_url(&entry.key),
        glosses: groups,
    }
}

/// The Perseus Hopper page for the LSJ entry with this key.
pub fn perseus_url(key: &str) -> String {
    const PREFIX: &str = "https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=";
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

/// The children of the run of senses `start..end`; see the module docs.
fn children(levels: &[u8], start: usize, end: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let mut i = start;
    while i < end {
        out.push(i);
        i = subsenses_end(levels, i).min(end);
    }
    out
}

/// Adds the glosses of sense `i` and, by the rule in the module docs, of
/// its children.
fn emit(senses: &[&Sense], levels: &[u8], i: usize, out: &mut Vec<Vec<String>>) {
    let own = glosses(&senses[i].body);
    let has_own = !own.is_empty();
    if has_own {
        out.push(own);
    }
    for child in children(levels, i + 1, subsenses_end(levels, i)) {
        if !has_own || levels[child] <= 2 {
            emit(senses, levels, child, out);
        }
    }
}

/// The texts of the `<tr>` elements in `nodes`, without duplicates.
fn glosses(nodes: &[Node]) -> Vec<String> {
    let mut out = Vec::new();
    collect_glosses(nodes, &mut out);
    let mut seen = std::collections::HashSet::new();
    out.retain(|g| seen.insert(g.clone()));
    out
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
        let prefix = "https://www.perseus.tufts.edu/hopper/text?doc=Perseus:text:1999.04.0057:entry=";
        assert_eq!(perseus_url("lo/gos"), format!("{prefix}lo%2Fgos"));
        assert_eq!(perseus_url("*)ihsou=s"), format!("{prefix}%2A%29ihsou%3Ds"));
        assert_eq!(perseus_url("ei)mi/1"), format!("{prefix}ei%29mi%2F1"));
    }

    #[test]
    fn splits_into_children() {
        // ko/smos: A, 2, 3, II, 2, III
        let l = [1, 3, 3, 2, 3, 2];
        assert_eq!(children(&l, 0, l.len()), [0]);
        assert_eq!(children(&l, 1, subsenses_end(&l, 0)), [1, 2, 3, 5]);
        // ga/r: I, b, 2, II, 1, B, 2, C
        let l = [2, 4, 3, 2, 3, 1, 3, 1];
        assert_eq!(children(&l, 0, l.len()), [0, 3, 5, 7]);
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

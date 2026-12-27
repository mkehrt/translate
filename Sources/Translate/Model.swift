import Foundation

/// The file written by create_translation_file: the text, and the LSJ
/// summaries for each lemma key used in it. The app adds a translation to
/// each verse as it is typed and saves the whole file back.
struct Document: Codable {
    var text: [Book]
    var glosses: [String: [Summary]]
}

struct Book: Codable {
    var name: String
    var chapters: [Chapter]
}

struct Chapter: Codable {
    var number: Int
    var verses: [Verse]
}

struct Verse: Codable {
    var number: Int
    var words: [Word]
    /// Absent until a translation is typed.
    var translation: String?
}

struct Word: Codable {
    /// The word as printed, with any punctuation attached.
    var text: String
    /// The LSJ key, which indexes `Document.glosses`; nil if the lemma
    /// matched no LSJ entry.
    var lemma: String?
    /// A readable parsing: "aorist active indicative, 3rd person singular".
    var morphology: String
}

/// One LSJ entry: its key, Perseus page, and the first gloss of each
/// top-level sense.
struct Summary: Codable {
    var key: String
    var url: String
    var glosses: [String]
    /// Set when the glosses came from the entry this one cross-refers to.
    var see: See?
}

struct See: Codable {
    var key: String
    var url: String
}

extension Document {
    /// The LSJ entries of a word's lemma, or nil if it matched none.
    func entries(for word: Word) -> [Summary]? {
        word.lemma.flatMap { glosses[$0] }
    }
}

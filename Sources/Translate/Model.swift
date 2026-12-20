import Foundation

struct Word: Codable {
    var word: String
    var notes: String
}

struct Verse: Codable {
    var original: [Word]
    var translation: String
}

struct Chapter: Codable {
    var verses: [Verse]
}

struct Book: Codable {
    var chapters: [Chapter]
}

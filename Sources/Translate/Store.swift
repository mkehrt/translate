import AppKit
import Foundation

@MainActor
final class Store: ObservableObject {
    @Published var book: Book?
    @Published var chapterIndex = 0
    @Published var errorMessage: String?
    private(set) var fileURL: URL?

    func openWithDialog() {
        let panel = NSOpenPanel()
        panel.allowedContentTypes = [.json]
        panel.allowsMultipleSelection = false
        panel.canChooseDirectories = false
        if panel.runModal() == .OK, let url = panel.url {
            load(url)
        }
    }

    func load(_ url: URL) {
        do {
            let data = try Data(contentsOf: url)
            book = try JSONDecoder().decode(Book.self, from: data)
            fileURL = url
            chapterIndex = 0
            errorMessage = nil
        } catch {
            errorMessage = "Could not open \(url.lastPathComponent): \(error)"
        }
    }

    func setTranslation(_ text: String, verse: Int) {
        guard book != nil, book!.chapters.indices.contains(chapterIndex),
              book!.chapters[chapterIndex].verses.indices.contains(verse) else { return }
        book!.chapters[chapterIndex].verses[verse].translation = text
        save()
    }

    private func save() {
        guard let book, let fileURL else { return }
        do {
            let encoder = JSONEncoder()
            encoder.outputFormatting = [.prettyPrinted, .sortedKeys, .withoutEscapingSlashes]
            try encoder.encode(book).write(to: fileURL, options: .atomic)
            errorMessage = nil
        } catch {
            errorMessage = "Could not save: \(error)"
        }
    }
}

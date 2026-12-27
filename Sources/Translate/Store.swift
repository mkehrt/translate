import AppKit
import Foundation

/// A chapter's position in the document.
struct ChapterRef: Hashable {
    var book: Int
    var chapter: Int
}

@MainActor
final class Store: ObservableObject {
    @Published var document: Document?
    /// Index into `chapters`.
    @Published var position = 0
    @Published var errorMessage: String?
    private(set) var fileURL: URL?

    /// Every chapter of every book, in order, for navigation.
    private(set) var chapters: [ChapterRef] = []

    /// A save waiting for typing to pause. The whole file is rewritten on
    /// save, which for the full NT is tens of megabytes.
    private var pendingSave: Task<Void, Never>?

    init() {
        NotificationCenter.default.addObserver(
            forName: NSApplication.willTerminateNotification, object: nil, queue: .main
        ) { [weak self] _ in
            MainActor.assumeIsolated { self?.flushSave() }
        }
    }

    var current: ChapterRef? {
        chapters.indices.contains(position) ? chapters[position] : nil
    }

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
        flushSave()
        do {
            let data = try Data(contentsOf: url)
            let document = try JSONDecoder().decode(Document.self, from: data)
            chapters = document.text.indices.flatMap { b in
                document.text[b].chapters.indices.map { ChapterRef(book: b, chapter: $0) }
            }
            self.document = document
            fileURL = url
            position = 0
            errorMessage = nil
        } catch {
            errorMessage = "Could not open \(url.lastPathComponent): \(error)"
        }
    }

    /// The current translation of a verse of the current chapter.
    func translation(verse: Int) -> String {
        guard let ref = current, let document,
              document.text[ref.book].chapters[ref.chapter].verses.indices.contains(verse) else { return "" }
        return document.text[ref.book].chapters[ref.chapter].verses[verse].translation ?? ""
    }

    func setTranslation(_ text: String, verse: Int) {
        guard let ref = current, document != nil,
              document!.text[ref.book].chapters[ref.chapter].verses.indices.contains(verse) else { return }
        document!.text[ref.book].chapters[ref.chapter].verses[verse].translation = text
        pendingSave?.cancel()
        pendingSave = Task { [weak self] in
            try? await Task.sleep(for: .seconds(1))
            guard !Task.isCancelled else { return }
            self?.flushSave()
        }
    }

    /// Saves now if a save is pending.
    func flushSave() {
        guard let task = pendingSave else { return }
        task.cancel()
        pendingSave = nil
        save()
    }

    private func save() {
        guard let document, let fileURL else { return }
        do {
            let encoder = JSONEncoder()
            encoder.outputFormatting = [.prettyPrinted, .sortedKeys, .withoutEscapingSlashes]
            try encoder.encode(document).write(to: fileURL, options: .atomic)
            errorMessage = nil
        } catch {
            errorMessage = "Could not save: \(error)"
        }
    }
}

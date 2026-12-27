import SwiftUI

struct ContentView: View {
    @EnvironmentObject var store: Store

    var body: some View {
        VStack(spacing: 0) {
            toolbar
            Divider()
            if let error = store.errorMessage {
                Text(error).foregroundColor(.red).padding(8)
            }
            if let document = store.document, let ref = store.current {
                ChapterView(document: document, chapter: document.text[ref.book].chapters[ref.chapter])
                    .id(ref)
            } else {
                Spacer()
                Text("Open a JSON file to begin.").foregroundColor(.secondary)
                Spacer()
            }
        }
        .frame(minWidth: 500, minHeight: 400)
    }

    private var toolbar: some View {
        HStack {
            Button("Open…") { store.openWithDialog() }
                .keyboardShortcut("o")
            Spacer()
            Button("Previous Chapter") { store.position -= 1 }
                .disabled(store.position <= 0)
            if let document = store.document, let ref = store.current {
                let book = document.text[ref.book]
                Text("\(book.name) \(book.chapters[ref.chapter].number)")
                    .monospacedDigit()
            }
            Button("Next Chapter") { store.position += 1 }
                .disabled(store.position >= store.chapters.count - 1)
        }
        .padding(8)
    }
}

struct ChapterView: View {
    let document: Document
    let chapter: Chapter

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 24) {
                ForEach(chapter.verses.indices, id: \.self) { i in
                    VerseView(document: document, index: i, verse: chapter.verses[i])
                    if i < chapter.verses.count - 1 { Divider() }
                }
            }
            .padding()
            .frame(maxWidth: .infinity, alignment: .leading)
        }
    }
}

struct VerseView: View {
    @EnvironmentObject var store: Store
    let document: Document
    let index: Int
    let verse: Verse

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            Text("Verse \(verse.number)").font(.caption).foregroundColor(.secondary)
            FlowLayout(spacing: 6) {
                ForEach(verse.words.indices, id: \.self) { w in
                    WordView(word: verse.words[w], entries: document.entries(for: verse.words[w]))
                }
            }
            // Read the translation from the store, not from `verse`: this
            // view's copy is stale until it is rebuilt, and handing the
            // editor stale text replaces its contents and moves the cursor
            // to the end.
            TextEditor(text: Binding(
                get: { store.translation(verse: index) },
                set: { store.setTranslation($0, verse: index) }
            ))
            .font(.body)
            .frame(minHeight: 70)
            .overlay(RoundedRectangle(cornerRadius: 4).stroke(Color.secondary.opacity(0.4)))
        }
    }
}

/// A word of the text. Clicking it shows its morphology and LSJ entries in
/// a popover.
struct WordView: View {
    let word: Word
    let entries: [Summary]?
    @State private var showing = false

    var body: some View {
        Button { showing.toggle() } label: {
            Text(word.text)
                .font(.title3)
                .foregroundColor(showing ? .accentColor : .primary)
        }
        .buttonStyle(.plain)
        .popover(isPresented: $showing, arrowEdge: .bottom) {
            WordDetails(word: word, entries: entries)
        }
    }
}

struct WordDetails: View {
    let word: Word
    let entries: [Summary]?

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            Text(word.text).font(.title2)
            Text(word.morphology).foregroundColor(.secondary)
            if let entries {
                ForEach(entries.indices, id: \.self) { i in
                    Divider()
                    EntryDetails(entry: entries[i])
                }
            } else {
                Divider()
                Text("Not in LSJ").foregroundColor(.secondary)
            }
        }
        .textSelection(.enabled)
        .padding()
        .frame(width: 340, alignment: .leading)
    }
}

struct EntryDetails: View {
    let entry: Summary

    var body: some View {
        VStack(alignment: .leading, spacing: 4) {
            Text(entry.key).font(.system(.body, design: .monospaced))
            if entry.glosses.isEmpty {
                Text("No glosses").foregroundColor(.secondary)
            } else {
                ForEach(entry.glosses.indices, id: \.self) { g in
                    Text("• \(entry.glosses[g])")
                        .fixedSize(horizontal: false, vertical: true)
                }
            }
            HStack(spacing: 12) {
                link("LSJ entry", entry.url)
                if let see = entry.see {
                    link("Glosses from \(see.key)", see.url)
                }
            }
            .font(.callout)
        }
    }

    @ViewBuilder
    private func link(_ title: String, _ url: String) -> some View {
        if let destination = URL(string: url) {
            Link(title, destination: destination)
        }
    }
}

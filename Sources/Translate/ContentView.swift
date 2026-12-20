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
            if let book = store.book, book.chapters.indices.contains(store.chapterIndex) {
                ChapterView(chapter: book.chapters[store.chapterIndex])
                    .id(store.chapterIndex)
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
            Button("Previous Chapter") { store.chapterIndex -= 1 }
                .disabled(store.book == nil || store.chapterIndex <= 0)
            if let book = store.book {
                Text("Chapter \(store.chapterIndex + 1) of \(book.chapters.count)")
                    .monospacedDigit()
            }
            Button("Next Chapter") { store.chapterIndex += 1 }
                .disabled(store.book == nil || store.chapterIndex >= (store.book?.chapters.count ?? 0) - 1)
        }
        .padding(8)
    }
}

struct ChapterView: View {
    let chapter: Chapter

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 24) {
                ForEach(chapter.verses.indices, id: \.self) { i in
                    VerseView(index: i, verse: chapter.verses[i])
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
    let index: Int
    let verse: Verse

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            Text("Verse \(index + 1)").font(.caption).foregroundColor(.secondary)
            FlowLayout(spacing: 6) {
                ForEach(verse.original.indices, id: \.self) { w in
                    let word = verse.original[w]
                    Text(word.word)
                        .font(.title3)
                        .help(word.notes)
                }
            }
            TextEditor(text: Binding(
                get: { verse.translation },
                set: { store.setTranslation($0, verse: index) }
            ))
            .font(.body)
            .frame(minHeight: 70)
            .overlay(RoundedRectangle(cornerRadius: 4).stroke(Color.secondary.opacity(0.4)))
        }
    }
}

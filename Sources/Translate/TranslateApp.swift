import AppKit
import SwiftUI

@main
struct TranslateApp: App {
    @StateObject private var store = Store()

    init() {
        NSApplication.shared.setActivationPolicy(.regular)
        NSApplication.shared.activate(ignoringOtherApps: true)
    }

    var body: some Scene {
        WindowGroup("Translate") {
            ContentView()
                .environmentObject(store)
                .onAppear {
                    if let path = CommandLine.arguments.dropFirst().first(where: { $0.hasSuffix(".json") }) {
                        store.load(URL(fileURLWithPath: path))
                    }
                }
        }
    }
}

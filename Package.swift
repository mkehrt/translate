// swift-tools-version:5.9
import PackageDescription

let package = Package(
    name: "Translate",
    platforms: [.macOS(.v13)],
    targets: [
        .executableTarget(name: "Translate", path: "Sources/Translate")
    ]
)

// swift-tools-version: 6.0
import PackageDescription

// Sources/AksaraFFI, Sources/AksaraCore и ресурсы создаёт build-ios.sh.
let package = Package(
    name: "BaliKeyboard",
    platforms: [.iOS(.v16)],
    products: [
        .library(name: "BaliKeyboard", targets: ["BaliKeyboard"]),
        .library(name: "LatinKeyboard", targets: ["LatinKeyboard"]),
        .library(name: "QwertyKeyboard", targets: ["QwertyKeyboard"]),
        // Для проекта Xcode: он собирает приложение и расширения сам, а отсюда берёт общую часть.
        .library(name: "KeyboardUI", targets: ["KeyboardUI", "AksaraCore"]),
    ],
    targets: [
        .target(
            name: "AksaraFFI",
            linkerSettings: [
                .unsafeFlags(["-L\(Context.packageDirectory)/lib"]),
                .linkedLibrary("aksara_ffi"),
            ]
        ),
        .target(name: "AksaraCore", dependencies: ["AksaraFFI"], swiftSettings: [.swiftLanguageMode(.v5)]),
        .target(name: "KeyboardUI", dependencies: ["AksaraCore"], resources: [.copy("Resources")]),
        .target(name: "LatinKeyboard", dependencies: ["KeyboardUI"]),
        .target(name: "QwertyKeyboard", dependencies: ["KeyboardUI"]),
        .target(name: "BaliKeyboard"),
    ]
)

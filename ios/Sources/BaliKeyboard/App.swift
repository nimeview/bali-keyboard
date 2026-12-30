import SwiftUI
import UIKit

@main
struct BaliKeyboardApp: App {
    var body: some Scene { WindowGroup { MainView() } }
}

/// Включение клавиатур, поле для пробы и источники.
struct MainView: View {
    @State private var text = ""
    @Environment(\.openURL) private var openURL

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    Text("Settings → General → Keyboard → Keyboards → Add New Keyboard")
                    Text("Choose Bali Latin, Bali QWERTY or both. Full Access is not needed.")
                    Button("Open Settings") {
                        if let url = URL(string: UIApplication.openSettingsURLString) { openURL(url) }
                    }
                } header: { Text("Turn on") }
                Section {
                    TextField("Try typing here", text: $text, axis: .vertical).lineLimit(3...8)
                } header: { Text("Try") }
                Section {
                    Text("The keyboard works offline and collects nothing.")
                    Text("It remembers the words that you type, on this iPhone only. Touch and hold a suggestion to forget it.")
                    Text("A dotted underline marks a spelling built by rules that nobody has checked yet.")
                    Text("Words: Balinese Wikipedia, Wikisource and Wiktionary (CC BY-SA 4.0), FineWeb-2 (ODC-By), Kamus Bali–Indonesia, Balai Bahasa Bali, 2016 (CC BY-NC 4.0). Emoji list: Unicode 17.0 (Unicode License v3). Font: Noto Sans Balinese (OFL 1.1). The QWERTY layout is based on Aksara Bali by PanLex (MIT).")
                        .font(.footnote)
                } header: { Text("About") }
            }
            .navigationTitle("Bali Keyboard")
        }
    }
}

import Foundation

/// Раскладка из общей с Android папки `layouts`.
struct Layout: Decodable {
    struct Key: Decodable {
        enum Action: String, Decodable { case shift, backspace, enter, space, next, layer, emoji }

        let text: String
        let alternatives: [String]
        let action: Action?
        let target: String
        let weight: CGFloat

        private enum Field: String, CodingKey { case t, l, a, v, w }

        init(from decoder: Decoder) throws {
            let c = try decoder.container(keyedBy: Field.self)
            text = try c.decodeIfPresent(String.self, forKey: .t) ?? ""
            alternatives = try c.decodeIfPresent([String].self, forKey: .l) ?? []
            action = try c.decodeIfPresent(Action.self, forKey: .a)
            target = try c.decodeIfPresent(String.self, forKey: .v) ?? ""
            weight = try c.decodeIfPresent(CGFloat.self, forKey: .w) ?? 1
        }
    }

    let id: String
    let layers: [String: [[Key]]]
}

/// Файлы пакета. Их кладёт сюда build-ios.sh.
enum Assets {
    static func url(_ path: String) -> URL { Bundle.module.bundleURL.appendingPathComponent("Resources/\(path)") }

    static func text(_ path: String) -> String { (try? String(contentsOf: url(path), encoding: .utf8)) ?? "" }

    static func layout(_ id: String) -> Layout {
        guard let data = try? Data(contentsOf: url("layouts/\(id).json")),
              let layout = try? JSONDecoder().decode(Layout.self, from: data)
        else { fatalError("Нет раскладки \(id)") }
        return layout
    }

    static let sounds: [String: String] =
        (try? JSONDecoder().decode([String: String].self, from: Data(contentsOf: url("layouts/sounds.json")))) ?? [:]
}

enum Script {
    static let adeg = "\u{1B44}"

    static func isBalinese(_ s: Unicode.Scalar) -> Bool { (0x1B00...0x1B7F).contains(s.value) }
    static func isBalinese(_ text: String) -> Bool { text.unicodeScalars.contains(where: isBalinese) }

    private static func isMark(_ v: UInt32) -> Bool { (0x1B00...0x1B04).contains(v) || (0x1B34...0x1B44).contains(v) }
    /// Подписная форма есть у согласных, ra repa и la lenga; у остальных гласных её нет и в шрифте.
    private static func canSubjoin(_ v: UInt32) -> Bool {
        (0x1B13...0x1B33).contains(v) || (0x1B45...0x1B4C).contains(v) || (0x1B0B...0x1B0E).contains(v)
    }

    /// Что нарисовать на клавише. После adeg-adeg буквы показывают подписную форму.
    static func face(_ text: String, subjoined: Bool = false) -> String {
        guard let first = text.unicodeScalars.first?.value else { return text }
        if text == "\u{200C}" { return "ZWNJ" }
        if isMark(first) { return "\u{25CC}\(text)" }
        return subjoined && canSubjoin(first) ? "\u{25CC}\(adeg)\(text)" : text
    }

    /// Цифры и пунктуация: у некоторых длинный хвост, поэтому весь ряд рисуем мельче.
    static func isNumber(_ face: String) -> Bool { face.unicodeScalars.contains { (0x1B4E...0x1B7F).contains($0.value) } }

    /// Знак по обе стороны от кружка: ему нужен кегль поменьше.
    static func isWide(_ face: String) -> Bool {
        face.unicodeScalars.contains { [0x1B3D, 0x1B40, 0x1B41, 0x1B43].contains($0.value) }
    }
}

import AksaraCore
import UIKit

/// Особенности поля. Балийский разрешён везде, различается только то, что Bali Latin превращает сама.
/// В паролях iPhone всегда показывает свою клавиатуру.
enum FieldPolicy {
    case text, address, raw

    init(_ type: UIKeyboardType?) {
        switch type {
        case .URL, .emailAddress: self = .address
        case .numberPad, .phonePad, .decimalPad, .asciiCapableNumberPad: self = .raw
        default: self = .text
        }
    }

    var converts: Bool { self != .raw }

    /// Оставить набранную латиницу как есть: `google.com` остаётся собой.
    /// `input` это нажатый знак или nil, если слово завершает ввод или уход из поля.
    func keepsLatin(_ input: String?, before: String) -> Bool {
        guard self == .address else { return false }
        guard let input else {
            let last = before.unicodeScalars.last { !$0.properties.isWhitespace }
            return !(last.map(Script.isBalinese) ?? false)
        }
        return !input.contains(where: \.isLetter)
    }
}

/// Переносит действия ядра в поле ввода.
@MainActor
struct TextDocument {
    let proxy: UITextDocumentProxy

    /// Текст перед курсором без черновика. iOS отдаёт его не весь, а в некоторых полях пустым.
    func before(draft: String) -> String {
        let text = proxy.documentContextBeforeInput ?? ""
        return !draft.isEmpty && text.hasSuffix(draft) ? String(text.dropLast(draft.count)) : text
    }

    /// `composing`: в поле сейчас стоит черновик.
    func apply(_ actions: [EditAction], before: String, composing: Bool) {
        var composing = composing
        for (i, action) in actions.enumerated() {
            switch action {
            case let .compose(text):
                // Пустой черновик перед вставкой не стираем отдельно: вставка заменит его сама.
                if text.isEmpty, i + 1 < actions.count, case .commit = actions[i + 1] { continue }
                mark(text)
                composing = !text.isEmpty
            case let .commit(text):
                commit(text, composing: composing)
                composing = false
            case let .delete(count):
                delete(Int(count), before: before)
            }
        }
    }

    private func mark(_ text: String) {
        proxy.setMarkedText(text, selectedRange: NSRange(location: text.utf16.count, length: 0))
        if text.isEmpty { proxy.unmarkText() }
    }

    private func commit(_ text: String, composing: Bool) {
        // Перевод строки отдельно: в поле с кнопкой «Отправить» он её и нажимает.
        let newline = text.hasSuffix("\n")
        let body = newline ? String(text.dropLast()) : text
        if composing {
            mark(body)
            if !body.isEmpty { proxy.unmarkText() }
        } else if !body.isEmpty {
            proxy.insertText(body)
        }
        if newline { proxy.insertText("\n") }
    }

    /// Ядро считает в code points, а iOS может удалить целый слог. Лишнее возвращаем на место.
    private func delete(_ count: Int, before: String) {
        // Обычный символ удаляет сама система: она знает про эмодзи и составные знаки.
        if count == 1, let last = before.unicodeScalars.last, !Script.isBalinese(last) { return proxy.deleteBackward() }
        let target = Array(before.unicodeScalars.dropLast(count))
        var current = Array(before.unicodeScalars)
        while current.count > target.count {
            proxy.deleteBackward()
            let guess = Array(String(String.UnicodeScalarView(current)).dropLast().unicodeScalars)
            let seen = Array((proxy.documentContextBeforeInput ?? "").unicodeScalars)
            // Поле может ответить старым текстом: верим ему, только если он стал короче.
            let fresh = !seen.isEmpty && seen.count < current.count && current.starts(with: seen)
            current = fresh ? seen : guess
        }
        let lost = target.dropFirst(current.count)
        if !lost.isEmpty { proxy.insertText(String(String.UnicodeScalarView(lost))) }
    }
}

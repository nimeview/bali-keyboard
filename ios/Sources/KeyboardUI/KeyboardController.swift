import AksaraCore
import UIKit

public enum KeyboardStyle {
    /// Буквы латинские, слова превращаются в аксару.
    case latin
    /// Балийские буквы на местах QWERTY.
    case qwerty
}

/// Общая часть двух клавиатур. Каждая живёт в своём расширении и включается отдельно.
open class KeyboardController: UIInputViewController, KeyboardViewDelegate {
    open var style: KeyboardStyle { .latin }

    /// Щелчок клавиш по системной настройке: его разрешает сам корневой вид.
    private final class RootView: UIInputView, UIInputViewAudioFeedback {
        var enableInputClicksWhenVisible: Bool { true }
    }

    private static let learnedKey = "learned"

    private let keys = KeyboardView()
    private let strip = SuggestionStrip()
    private let bubble = BubbleView()
    private var emoji: EmojiView?
    private var stripHeight: NSLayoutConstraint?
    private var keysHeight: NSLayoutConstraint?
    private var layout: Layout?
    private var engine: Engine?
    private var policy = FieldPolicy.text
    private var digits = false
    /// Поле показывает черновик в тексте перед курсором. Без этого уход курсора не определить.
    private var seesDraft = false
    private var check: Timer?

    private var mode: InputMode { style == .latin ? .latin : .aksara }
    private var document: TextDocument { TextDocument(proxy: textDocumentProxy) }

    /// Ядро, если в этом поле оно нужно. Балийские знаки всегда идут через него: оно следит за их порядком.
    private var engineHere: Engine? { policy.converts || style == .qwerty ? engine : nil }

    // MARK: Экран

    open override func viewDidLoad() {
        super.viewDidLoad()
        let root = RootView(frame: .zero, inputViewStyle: .keyboard)
        root.allowsSelfSizing = true
        inputView = root
        for child in [strip, keys, bubble] as [UIView] {
            child.translatesAutoresizingMaskIntoConstraints = false
            root.addSubview(child)
            child.leadingAnchor.constraint(equalTo: root.leadingAnchor).isActive = true
            child.trailingAnchor.constraint(equalTo: root.trailingAnchor).isActive = true
        }
        let stripHeight = strip.heightAnchor.constraint(equalToConstant: 46)
        let keysHeight = keys.heightAnchor.constraint(equalToConstant: 216)
        // Система на мгновение задаёт свою высоту: уступаем ей без ошибок в журнале.
        keysHeight.priority = .init(999)
        NSLayoutConstraint.activate([
            strip.topAnchor.constraint(equalTo: root.topAnchor),
            stripHeight,
            keys.topAnchor.constraint(equalTo: strip.bottomAnchor),
            keysHeight,
            keys.bottomAnchor.constraint(equalTo: root.bottomAnchor),
            bubble.topAnchor.constraint(equalTo: root.topAnchor),
            bubble.bottomAnchor.constraint(equalTo: root.bottomAnchor),
        ])
        self.stripHeight = stripHeight
        self.keysHeight = keysHeight
        keys.delegate = self
        keys.bubble = bubble
        strip.onPick = { [weak self] in self?.pick($0) }
        strip.onForget = { [weak self] in self?.forget($0) }
        layout = Assets.layout(style == .latin ? "latin" : "qwerty")
        startField()
        Task { [weak self] in
            let engine = await Dictionary.engine()
            self?.ready(engine)
        }
    }

    private func ready(_ engine: Engine) {
        engine.importLearned(tsv: UserDefaults.standard.string(forKey: Self.learnedKey) ?? "")
        engine.setOptions(options: options(keepLatin: false))
        _ = engine.setMode(mode: mode, before: "")
        self.engine = engine
        refresh()
    }

    private func options(keepLatin: Bool) -> EngineOptions {
        EngineOptions(keepLatin: keepLatin, acceptGenerated: true, autocorrect: true, learn: policy == .text)
    }

    open override func viewWillAppear(_ animated: Bool) {
        super.viewWillAppear(animated)
        startField()
        refresh()
    }

    open override func viewWillDisappear(_ animated: Bool) {
        super.viewWillDisappear(animated)
        finishField()
    }

    open override func viewWillLayoutSubviews() {
        super.viewWillLayoutSubviews()
        let low = traitCollection.verticalSizeClass == .compact
        stripHeight?.constant = low ? 38 : 46
        keysHeight?.constant = low ? 160 : 216
        keys.showsNext = needsInputModeSwitchKey
    }

    private func startField() {
        // Черновик прежнего поля не должен попасть в новое.
        check?.invalidate()
        showEmoji(false)
        engine?.reset()
        seesDraft = false
        updatePolicy()
        guard let layout else { return }
        // Числовые поля принимают только обычные цифры, поэтому начинаем с них; балийские рядом.
        let numbers = layout.layers["arabic"] == nil ? "num" : "arabic"
        keys.setLayout(layout, layer: digits ? numbers : "base")
    }

    private func updatePolicy() {
        let type = textDocumentProxy.keyboardType
        policy = FieldPolicy(type)
        digits = policy == .raw || type == .numbersAndPunctuation
        engine?.setOptions(options: options(keepLatin: false))
    }

    private func finishField() {
        check?.invalidate()
        if let engine, !engine.draft().isEmpty { edit { self.finishWord(engine, $0) } }
        engine?.reset()
        saveWords()
    }

    private func saveWords() {
        if let engine { UserDefaults.standard.set(engine.exportLearned(), forKey: Self.learnedKey) }
    }

    private func forget(_ word: String) {
        engine?.forgetWord(text: word)
        saveWords()
        refresh()
    }

    // MARK: Смайлики

    private func showEmoji(_ show: Bool) {
        if show, emoji == nil {
            // Создаём при первом открытии: памяти у расширения мало.
            let panel = EmojiView(letters: style == .latin ? "ABC" : "\u{1B33}\u{1B26}")
            panel.bubble = bubble
            panel.onText = { [weak self] in self?.type($0) }
            panel.onDelete = { [weak self] in self?.press(.backspace) }
            panel.onClose = { [weak self] in self?.showEmoji(false) }
            panel.translatesAutoresizingMaskIntoConstraints = false
            bubble.superview?.insertSubview(panel, belowSubview: bubble)
            NSLayoutConstraint.activate([
                panel.topAnchor.constraint(equalTo: strip.topAnchor),
                panel.bottomAnchor.constraint(equalTo: keys.bottomAnchor),
                panel.leadingAnchor.constraint(equalTo: keys.leadingAnchor),
                panel.trailingAnchor.constraint(equalTo: keys.trailingAnchor),
            ])
            emoji = panel
        }
        guard let emoji else { return }
        if show { emoji.open() } else { emoji.stop() }
        emoji.isHidden = !show
        strip.isHidden = show
        keys.isHidden = show
    }

    // MARK: Нажатия

    /// Выполняет шаг ядра над полем ввода.
    private func edit(_ step: (String) -> [EditAction]) {
        guard let engine else { return }
        check?.invalidate()
        let draft = engine.draft()
        let before = document.before(draft: draft)
        document.apply(step(before), before: before, composing: !draft.isEmpty)
    }

    /// Выполняет шаг, при котором латиница остаётся латиницей.
    private func keepingLatin(_ keep: Bool, _ engine: Engine, _ step: () -> [EditAction]) -> [EditAction] {
        guard keep else { return step() }
        engine.setOptions(options: options(keepLatin: true))
        defer { engine.setOptions(options: options(keepLatin: false)) }
        return step()
    }

    private func finishWord(_ engine: Engine, _ before: String) -> [EditAction] {
        keepingLatin(policy.keepsLatin(nil, before: before), engine) { engine.moved(before: before) }
    }

    func keyboard(_ view: KeyboardView, typed text: String) { type(text) }

    func keyboard(_ view: KeyboardView, pressed action: Layout.Key.Action) { press(action) }

    private func type(_ text: String) {
        if let engine = engineHere {
            edit { before in
                keepingLatin(policy.keepsLatin(text, before: before), engine) { engine.input(text: text, before: before) }
            }
        } else {
            // Пока словарь загружается, вводим как есть.
            textDocumentProxy.insertText(text)
        }
        refresh()
    }

    private func press(_ action: Layout.Key.Action) {
        let engine = engineHere
        switch action {
        case .space:
            if let engine { edit { engine.space(before: $0) } } else { textDocumentProxy.insertText(" ") }
        case .backspace: backspace(engine)
        case .enter: enter(engine)
        case .next: advanceToNextInputMode()
        case .emoji:
            if let engine { edit { finishWord(engine, $0) } }
            showEmoji(true)
        case .shift, .layer: break
        }
        refresh()
    }

    func keyboard(_ view: KeyboardView, next event: UIEvent) {
        handleInputModeList(from: view, with: event)
    }

    private func backspace(_ engine: Engine?) {
        let selected = !(textDocumentProxy.selectedText ?? "").isEmpty
        guard let engine, !selected || !engine.draft().isEmpty else { return textDocumentProxy.deleteBackward() }
        let draft = engine.draft()
        if draft.isEmpty, document.before(draft: "").isEmpty { return textDocumentProxy.deleteBackward() }
        edit { engine.backspace(before: $0) }
    }

    private func enter(_ engine: Engine?) {
        guard let engine else { return textDocumentProxy.insertText("\n") }
        if (textDocumentProxy.returnKeyType ?? .default) == .default {
            edit { engine.enter(before: $0) }
        } else {
            // «Отправить» или «Найти»: сначала завершаем слово.
            edit { finishWord(engine, $0) }
            textDocumentProxy.insertText("\n")
        }
    }

    private func pick(_ index: Int) {
        guard let engine else { return }
        edit { engine.pick(index: UInt32(index), before: $0) }
        saveWords()
        refresh()
    }

    // MARK: Изменения в поле

    open override func textDidChange(_ textInput: UITextInput?) {
        super.textDidChange(textInput)
        keys.showsNext = needsInputModeSwitchKey
        updatePolicy()
        // Приходит и после наших правок, иногда с опозданием, поэтому ждём, пока текст устоится.
        check?.invalidate()
        check = .scheduledTimer(withTimeInterval: 0.25, repeats: false) { [weak self] _ in
            MainActor.assumeIsolated { self?.settled() }
        }
    }

    private func settled() {
        if let engine, !engine.draft().isEmpty {
            let here = (textDocumentProxy.documentContextBeforeInput ?? "").hasSuffix(engine.draft())
            if here {
                seesDraft = true
            } else if seesDraft {
                // Курсор переставили или текст отправили: набранное остаётся на месте как есть.
                textDocumentProxy.unmarkText()
                engine.reset()
            }
        }
        refresh()
    }

    private func refresh() {
        guard let engine, policy.converts else {
            keys.subjoined = false
            return strip.show([])
        }
        let before = document.before(draft: engine.draft())
        keys.subjoined = style == .qwerty && before.unicodeScalars.last == Script.adeg.unicodeScalars.first
        strip.show(engine.suggestions(before: before))
    }
}

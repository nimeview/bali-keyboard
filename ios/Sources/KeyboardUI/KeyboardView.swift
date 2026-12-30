import UIKit

@MainActor
protocol KeyboardViewDelegate: AnyObject {
    func keyboard(_ view: KeyboardView, typed text: String)
    func keyboard(_ view: KeyboardView, pressed action: Layout.Key.Action)
    /// Касание 🌐 система разбирает сама: нажатие переключает, удержание открывает список.
    func keyboard(_ view: KeyboardView, next event: UIEvent)
}

/// Рисует раскладку и превращает касания в нажатия. О словах ничего не знает.
final class KeyboardView: UIView {
    weak var delegate: KeyboardViewDelegate?
    weak var bubble: BubbleView?

    /// Текст перед курсором кончается adeg-adeg.
    var subjoined = false { didSet { if subjoined != oldValue { refresh() } } }
    /// На iPhone с Face ID система рисует 🌐 под клавиатурой, и наша клавиша не нужна.
    var showsNext = true { didSet { if showsNext != oldValue { arrange() } } }

    private struct Cell {
        let key: Layout.Key
        let touch: CGRect
        let cap: CGRect
    }

    @MainActor private final class Press {
        var cell: Int
        var x: CGFloat
        /// Нажатие уже сработало: при отпускании ничего не делать.
        var done = false
        var items: [String] = []
        var picked = 0
        var menuX: CGFloat?

        init(cell: Int, x: CGFloat) {
            self.cell = cell
            self.x = x
        }
    }

    private var layout: Layout?
    private var layer_ = "base"
    private var locked = false
    private var lastShift: TimeInterval = 0
    private var cells: [Cell] = []
    private var presses: [UITouch: Press] = [:]
    private var timer: Timer?
    private let hold: TimeInterval = 0.38

    override init(frame: CGRect) {
        super.init(frame: frame)
        isMultipleTouchEnabled = true
        isOpaque = false
        backgroundColor = .clear
        contentMode = .redraw
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { fatalError() }

    func setLayout(_ value: Layout, layer: String = "base") {
        cancel()
        layout = value
        locked = false
        setLayer(layer)
    }

    private func setLayer(_ name: String) {
        layer_ = name
        arrange()
    }

    // MARK: Размеры

    override func layoutSubviews() {
        super.layoutSubviews()
        arrange()
    }

    private func arrange() {
        guard let rows = layout?.layers[layer_], bounds.width > 0 else { return }
        let height = bounds.height / 4
        let side: CGFloat = 3
        let full = min(bounds.width - side * 2, 760)
        let left = (bounds.width - full) / 2
        cells = rows.enumerated().flatMap { y, all -> [Cell] in
            let skipped = showsNext ? 0 : all.filter { $0.action == .next }.reduce(0) { $0 + $1.weight }
            let keys = all.filter { showsNext || $0.action != .next }
            // Место скрытой клавиши отдаём пробелу.
            let weights = keys.map { $0.action == .space ? $0.weight + skipped : $0.weight }
            let sum = weights.reduce(0, +)
            let total = keys.count == 9 && keys[0].action == nil ? max(sum, 10) : sum
            let unit = full / total
            var x = left + (full - unit * sum) / 2
            return keys.indices.map { i in
                let end = x + unit * weights[i]
                let top = CGFloat(y) * height
                // Крайние клавиши ловят касания до самого края экрана.
                let from = i == 0 ? 0 : x
                let to = i == keys.count - 1 ? bounds.width : end
                defer { x = end }
                return Cell(
                    key: keys[i],
                    touch: CGRect(x: from, y: top, width: to - from, height: height),
                    cap: CGRect(x: x, y: top, width: end - x, height: height).insetBy(dx: 3, dy: height > 48 ? 5.5 : 3)
                )
            }
        }
        refresh()
    }

    private func refresh() {
        setNeedsDisplay()
        accessibilityElements = cells.indices.map { KeyElement(container: self, index: $0) }
    }

    // MARK: Рисование

    override func draw(_ rect: CGRect) {
        let active = Set(presses.values.map(\.cell))
        for (i, cell) in cells.enumerated() {
            let key = cell.key
            let shape = UIBezierPath(roundedRect: cell.cap, cornerRadius: 8)
            Theme.shade.setFill()
            UIBezierPath(roundedRect: cell.cap.offsetBy(dx: 0, dy: 1), cornerRadius: 8).fill()
            let plain = key.action == nil || key.action == .space || (key.action == .shift && layer_ == "shift")
            (active.contains(i) && key.action != nil ? Theme.pressed : plain ? Theme.key : Theme.special).setFill()
            shape.fill()
            switch key.action {
            case nil: drawLetter(cell)
            case .space: break
            case .layer: Theme.draw(key.text, in: cell.cap, size: Script.isNumber(key.text) ? 14.5 : 16)
            case .shift: drawIcon(locked ? "capslock.fill" : layer_ == "shift" ? "shift.fill" : "shift", in: cell.cap)
            case .backspace: drawIcon(active.contains(i) ? "delete.left.fill" : "delete.left", in: cell.cap)
            case .enter: drawIcon("return", in: cell.cap)
            case .next: drawIcon("globe", in: cell.cap)
            case .emoji: drawIcon("face.smiling", in: cell.cap)
            }
        }
    }

    private func drawLetter(_ cell: Cell) {
        let face = Script.face(cell.key.text, subjoined: subjoined)
        let low = face.contains(Script.adeg)
        let small = cell.cap.height < 38
        // Подписные формы уходят вниз, поэтому рисуем их мельче и выше.
        let size: CGFloat = !Script.isBalinese(face) ? 25 : low ? 17 : Script.isWide(face) ? 16 : Script.isNumber(face) ? 18 : 21
        Theme.draw(face, in: cell.cap.offsetBy(dx: 0, dy: low ? -7 : 0), size: small ? size * 0.85 : size, within: cell.cap.insetBy(dx: 2, dy: 2))
    }

    private func drawIcon(_ name: String, in box: CGRect) {
        let style = UIImage.SymbolConfiguration(pointSize: 18, weight: .regular)
        guard let icon = UIImage(systemName: name, withConfiguration: style)?.withTintColor(Theme.text) else { return }
        icon.draw(at: CGPoint(x: box.midX - icon.size.width / 2, y: box.midY - icon.size.height / 2))
    }

    // MARK: Касания

    private func index(at p: CGPoint) -> Int? {
        cells.firstIndex { $0.touch.contains(p) } ?? cells.indices.min { distance($0, p) < distance($1, p) }
    }

    private func distance(_ i: Int, _ p: CGPoint) -> CGFloat {
        abs(cells[i].touch.midY - p.y) * 4 + abs(cells[i].touch.midX - p.x)
    }

    private func isNext(_ touch: UITouch) -> Bool {
        presses[touch].map { cells[$0.cell].key.action == .next } ?? false
    }

    override func touchesBegan(_ touches: Set<UITouch>, with event: UIEvent?) {
        for touch in touches {
            // Второй палец завершает первое нажатие: буквы не теряются и не меняются местами.
            for other in Array(presses.keys) where !isNext(other) { finish(other) }
            let p = touch.location(in: self)
            guard let i = index(at: p) else { continue }
            let press = Press(cell: i, x: p.x)
            presses[touch] = press
            UIDevice.current.playInputClick()
            enter(press, i)
            switch cells[i].key.action {
            case .backspace:
                press.done = true
                delegate?.keyboard(self, pressed: .backspace)
                repeatDelete(after: hold)
            case .shift:
                press.done = true
                shift(at: touch.timestamp)
            case .next:
                press.done = true
                if let event { delegate?.keyboard(self, next: event) }
            default: break
            }
        }
    }

    private func repeatDelete(after delay: TimeInterval) {
        timer = .scheduledTimer(withTimeInterval: delay, repeats: false) { [weak self] _ in
            MainActor.assumeIsolated {
                guard let self else { return }
                self.delegate?.keyboard(self, pressed: .backspace)
                self.repeatDelete(after: 0.075)
            }
        }
    }

    private func enter(_ press: Press, _ i: Int) {
        timer?.invalidate()
        press.cell = i
        setNeedsDisplay()
        let key = cells[i].key
        guard key.action == nil else {
            bubble?.hide()
            return
        }
        showBubble(over: i, [Script.face(key.text, subjoined: subjoined)], selected: nil)
        guard !key.alternatives.isEmpty else { return }
        timer = .scheduledTimer(withTimeInterval: hold, repeats: false) { [weak self] _ in
            MainActor.assumeIsolated { self?.openMenu(press) }
        }
    }

    private func openMenu(_ press: Press) {
        let cell = cells[press.cell]
        var items = [cell.key.text] + cell.key.alternatives
        // У правого края меню раскрывается влево, сама буква остаётся над пальцем.
        if cell.cap.midX + CGFloat(items.count) * BubbleView.itemWidth > bounds.width { items.reverse() }
        press.items = items
        press.picked = items.firstIndex(of: cell.key.text) ?? 0
        press.menuX = press.x
        showBubble(over: press.cell, items.map { Script.face($0, subjoined: subjoined) }, selected: press.picked)
    }

    private func showBubble(over i: Int, _ items: [String], selected: Int?) {
        guard let bubble else { return }
        bubble.show(items, over: convert(cells[i].cap, to: bubble), selected: selected)
    }

    override func touchesMoved(_ touches: Set<UITouch>, with event: UIEvent?) {
        for touch in touches {
            guard let press = presses[touch] else { continue }
            let p = touch.location(in: self)
            press.x = p.x
            if isNext(touch) {
                if let event { delegate?.keyboard(self, next: event) }
            } else if !press.items.isEmpty {
                // Дрожание пальца не должно менять выбор.
                if let start = press.menuX, abs(p.x - start) < 8 { continue }
                press.menuX = nil
                guard let bubble, let i = bubble.item(at: convert(p, to: bubble).x), i != press.picked else { continue }
                press.picked = i
                bubble.select(i)
            } else if !press.done, let i = index(at: p), i != press.cell, !cells[press.cell].touch.contains(p),
                      ![.shift, .backspace, .next].contains(cells[i].key.action) {
                enter(press, i)
            }
        }
    }

    override func touchesEnded(_ touches: Set<UITouch>, with event: UIEvent?) {
        for touch in touches {
            if isNext(touch), let event { delegate?.keyboard(self, next: event) }
            finish(touch)
        }
    }

    override func touchesCancelled(_ touches: Set<UITouch>, with event: UIEvent?) {
        for touch in touches where isNext(touch) {
            if let event { delegate?.keyboard(self, next: event) }
        }
        cancel()
    }

    private func finish(_ touch: UITouch) {
        guard let press = presses.removeValue(forKey: touch) else { return }
        timer?.invalidate()
        bubble?.hide()
        setNeedsDisplay()
        guard !press.done, cells.indices.contains(press.cell) else { return }
        let key = cells[press.cell].key
        self.press(key, text: press.items.isEmpty ? key.text : press.items[press.picked])
    }

    private func press(_ key: Layout.Key, text: String) {
        switch key.action {
        case nil:
            delegate?.keyboard(self, typed: text)
            if layer_ == "shift", !locked { setLayer("base") }
        case .layer: setLayer(key.target)
        case .space:
            delegate?.keyboard(self, pressed: .space)
            if layer_ != "base", layer_ != "shift" { setLayer("base") }
        case let action?: delegate?.keyboard(self, pressed: action)
        }
    }

    private func shift(at time: TimeInterval) {
        if layer_ == "shift" {
            locked = !locked && time - lastShift < 0.32
            setLayer(locked ? "shift" : "base")
        } else {
            lastShift = time
            locked = false
            setLayer("shift")
        }
    }

    private func cancel() {
        timer?.invalidate()
        presses.removeAll()
        bubble?.hide()
        setNeedsDisplay()
    }

    // MARK: VoiceOver

    private final class KeyElement: UIAccessibilityElement {
        private weak var board: KeyboardView?
        private let index: Int

        init(container: KeyboardView, index: Int) {
            board = container
            self.index = index
            super.init(accessibilityContainer: container)
            let cell = container.cells[index]
            accessibilityFrameInContainerSpace = cell.touch
            accessibilityTraits = .keyboardKey
            accessibilityLabel = switch cell.key.action {
            case nil: Assets.sounds[cell.key.text].map { "\($0), \(cell.key.text)" } ?? cell.key.text
            case .shift: "Shift"
            case .backspace: "Delete"
            case .enter: "Enter"
            case .space: "Space"
            case .next: "Next keyboard"
            case .layer: "Symbols"
            case .emoji: "Emoji"
            }
        }

        override func accessibilityActivate() -> Bool {
            guard let board, board.cells.indices.contains(index) else { return false }
            let key = board.cells[index].key
            if key.action == .shift { board.shift(at: 0) } else { board.press(key, text: key.text) }
            return true
        }
    }
}

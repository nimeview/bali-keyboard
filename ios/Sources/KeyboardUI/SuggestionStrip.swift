import AksaraCore
import UIKit

/// Строка подсказок. Исходная латиница закреплена справа и видна всегда.
/// Места считаем сами: каждое слово получает свою полную ширину, лишнее делится поровну.
final class SuggestionStrip: UIView {
    var onPick: ((Int) -> Void)?
    /// Пользователь удержал своё слово и согласился его забыть.
    var onForget: ((String) -> Void)?
    private let scroll = UIScrollView()
    private let literal = Item()
    private var items: [Item] = []
    private var shown = 0
    private let question = Question()

    override init(frame: CGRect) {
        super.init(frame: frame)
        scroll.showsHorizontalScrollIndicator = false
        scroll.contentInsetAdjustmentBehavior = .never
        if #available(iOS 26, *) {
            // Иначе система размывает края полосы, и подсказок не видно.
            for edge in [scroll.topEdgeEffect, scroll.leftEdgeEffect, scroll.bottomEdgeEffect, scroll.rightEdgeEffect] {
                edge.isHidden = true
            }
        }
        addSubview(scroll)
        addSubview(literal)
        literal.addTarget(self, action: #selector(picked), for: .touchUpInside)
        question.isHidden = true
        question.onAnswer = { [weak self] word in
            self?.ask(nil)
            if let word { self?.onForget?(word) }
        }
        addSubview(question)
        show([])
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { fatalError() }

    @objc private func picked(_ item: Item) { onPick?(item.tag) }

    /// Вопрос занимает место подсказок, пока на него не ответят или не нажмут клавишу.
    private func ask(_ word: String?) {
        question.word = word
        question.isHidden = word == nil
        scroll.isHidden = word != nil
        literal.alpha = word == nil ? 1 : 0
    }

    func show(_ list: [Suggestion]) {
        ask(nil)
        let pinned = list.firstIndex { $0.kind == .literal }
        let others = list.indices.filter { $0 != pinned }
        while items.count < others.count {
            let item = Item()
            item.addTarget(self, action: #selector(picked), for: .touchUpInside)
            item.onHold = { [weak self] in self?.ask($0) }
            items.append(item)
            scroll.addSubview(item)
        }
        shown = others.count
        for (i, item) in items.enumerated() {
            item.isHidden = i >= shown
            if i < shown { item.bind(list[others[i]], index: others[i], divider: i > 0) }
        }
        literal.isHidden = pinned == nil
        if let pinned { literal.bind(list[pinned], index: pinned, divider: !others.isEmpty) }
        scroll.contentOffset = .zero
        setNeedsLayout()
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        question.frame = bounds
        let pinned = literal.isHidden ? 0 : min(literal.fullWidth, (bounds.width * 0.34).rounded())
        literal.frame = CGRect(x: bounds.width - pinned, y: 0, width: pinned, height: bounds.height)
        scroll.frame = CGRect(x: 0, y: 0, width: bounds.width - pinned, height: bounds.height)

        let widths = items.prefix(shown).map(\.fullWidth)
        let spare = max(0, scroll.bounds.width - widths.reduce(0, +)) / CGFloat(max(1, shown))
        var x: CGFloat = 0
        for (item, width) in zip(items, widths) {
            item.frame = CGRect(x: x, y: 0, width: width + spare, height: bounds.height)
            x += width + spare
        }
        scroll.contentSize = CGSize(width: x, height: bounds.height)
    }

    /// «Забыть слово?» с двумя ответами.
    private final class Question: UIView {
        var onAnswer: ((String?) -> Void)?
        var word: String? {
            didSet {
                guard let word else { return }
                label.text = word
                label.font = Theme.font(for: word, size: Script.isBalinese(word) ? 20 : 17)
            }
        }
        private let label = UILabel()
        private let forget = UIButton(type: .system)
        private let cancel = UIButton(type: .system)

        override init(frame: CGRect) {
            super.init(frame: frame)
            label.textColor = Theme.text
            label.textAlignment = .center
            forget.setTitle("Forget word", for: .normal)
            forget.tintColor = .systemRed
            forget.addAction(UIAction { [weak self] _ in self?.onAnswer?(self?.word) }, for: .touchUpInside)
            cancel.setTitle("Cancel", for: .normal)
            cancel.tintColor = Theme.text
            cancel.addAction(UIAction { [weak self] _ in self?.onAnswer?(nil) }, for: .touchUpInside)
            for button in [forget, cancel] { button.titleLabel?.font = .systemFont(ofSize: 16) }
            [label, forget, cancel].forEach(addSubview)
        }

        @available(*, unavailable)
        required init?(coder: NSCoder) { fatalError() }

        override func layoutSubviews() {
            super.layoutSubviews()
            cancel.frame = CGRect(x: bounds.width - 84, y: 0, width: 84, height: bounds.height)
            forget.frame = CGRect(x: cancel.frame.minX - 120, y: 0, width: 120, height: bounds.height)
            label.frame = CGRect(x: 12, y: 0, width: max(0, forget.frame.minX - 16), height: bounds.height)
        }
    }

    /// Одна подсказка: слово, под ним пунктир у непроверенных. Чтение слышно только в VoiceOver.
    private final class Item: UIControl {
        private static let margin: CGFloat = 12
        /// Удержали слово пользователя.
        var onHold: ((String) -> Void)?
        private var mine = false
        private let word = UILabel()
        private let line = UIView()
        private let dots = CAShapeLayer()

        /// Ширина, при которой слово видно целиком.
        var fullWidth: CGFloat { max(76, textWidth + 2 * Self.margin) }
        private var textWidth: CGFloat { word.intrinsicContentSize.width.rounded(.up) }

        override init(frame: CGRect) {
            super.init(frame: frame)
            word.textColor = Theme.text
            word.textAlignment = .center
            line.backgroundColor = .separator
            dots.lineWidth = 1.5
            dots.lineCap = .round
            dots.lineDashPattern = [0.5, 3.5]
            dots.actions = ["hidden": NSNull(), "path": NSNull()]
            layer.addSublayer(dots)
            addSubview(word)
            addSubview(line)
            addGestureRecognizer(UILongPressGestureRecognizer(target: self, action: #selector(held)))
        }

        @objc private func held(_ gesture: UILongPressGestureRecognizer) {
            if gesture.state == .began, mine, let text = word.text { onHold?(text) }
        }

        @available(*, unavailable)
        required init?(coder: NSCoder) { fatalError() }

        override var isHighlighted: Bool { didSet { alpha = isHighlighted ? 0.45 : 1 } }

        func bind(_ s: Suggestion, index: Int, divider: Bool) {
            tag = index
            mine = s.mine
            word.text = s.text
            word.font = Theme.font(for: s.text, size: Script.isBalinese(s.text) ? 20 : 17)
            line.isHidden = !divider
            dots.isHidden = s.attested
            isAccessibilityElement = true
            accessibilityTraits = .button
            accessibilityLabel = "\(s.reading)\(s.attested ? "" : ", not verified")"
            setNeedsLayout()
        }

        override func layoutSubviews() {
            super.layoutSubviews()
            word.frame = bounds.insetBy(dx: min(Self.margin, bounds.width / 2), dy: 0)
            line.frame = CGRect(x: 0, y: (bounds.height - 26) / 2, width: 1, height: 26)
            let half = min(textWidth, word.frame.width) / 2
            let path = UIBezierPath()
            path.move(to: CGPoint(x: bounds.midX - half, y: bounds.maxY - 5))
            path.addLine(to: CGPoint(x: bounds.midX + half, y: bounds.maxY - 5))
            dots.path = path.cgPath
            dots.strokeColor = Theme.muted.resolvedColor(with: traitCollection).cgColor
        }
    }
}

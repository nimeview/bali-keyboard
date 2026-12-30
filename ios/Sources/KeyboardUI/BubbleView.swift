import UIKit

/// Всплывающая буква и меню долгого нажатия. Лежит поверх всей клавиатуры и касаний не ловит.
final class BubbleView: UIView {
    static let itemWidth: CGFloat = 46
    private static let height: CGFloat = 52
    private var items: [Item] = []
    private let box = UIView()

    override init(frame: CGRect) {
        super.init(frame: frame)
        isUserInteractionEnabled = false
        box.backgroundColor = Theme.bubble
        box.layer.cornerRadius = 10
        box.layer.shadowOpacity = 0.3
        box.layer.shadowRadius = 5
        box.layer.shadowOffset = CGSize(width: 0, height: 1)
        box.isHidden = true
        addSubview(box)
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { fatalError() }

    func show(_ texts: [String], over key: CGRect, selected: Int?) {
        items.forEach { $0.removeFromSuperview() }
        let width = Self.itemWidth * CGFloat(texts.count)
        let start = key.midX - Self.itemWidth * (CGFloat(selected ?? 0) + 0.5)
        let left = min(max(start, 4), max(4, bounds.width - width - 4))
        // Выше своей области клавиатуре рисовать нельзя, верхний ряд показывает букву на строке подсказок.
        box.frame = CGRect(x: left, y: max(2, key.minY - Self.height - 8), width: width, height: Self.height)
        items = texts.enumerated().map { i, text in
            let cell = CGRect(x: CGFloat(i) * Self.itemWidth, y: 0, width: Self.itemWidth, height: Self.height)
            let item = Item(frame: cell.insetBy(dx: 3, dy: 3))
            item.text = text
            box.addSubview(item)
            return item
        }
        select(selected)
        box.isHidden = false
    }

    func select(_ index: Int?) {
        for (i, item) in items.enumerated() { item.isSelected = i == index }
    }

    func item(at x: CGFloat) -> Int? {
        guard !box.isHidden, !items.isEmpty else { return nil }
        return min(max(Int((x - box.frame.minX) / Self.itemWidth), 0), items.count - 1)
    }

    func hide() { box.isHidden = true }

    private final class Item: UIView {
        var text = ""
        var isSelected = false { didSet { setNeedsDisplay() } }

        override init(frame: CGRect) {
            super.init(frame: frame)
            isOpaque = false
            backgroundColor = .clear
            contentMode = .redraw
        }

        @available(*, unavailable)
        required init?(coder: NSCoder) { fatalError() }

        override func draw(_ rect: CGRect) {
            if isSelected {
                UIColor.systemBlue.setFill()
                UIBezierPath(roundedRect: bounds, cornerRadius: 8).fill()
            }
            let size: CGFloat = text == "ZWNJ" ? 13 : text.contains(Script.adeg) ? 21 : Script.isBalinese(text) ? 25 : text.count > 1 ? 24 : 30
            Theme.draw(text, in: bounds, size: size, color: isSelected ? .white : Theme.text, within: bounds.insetBy(dx: 1, dy: 3))
        }
    }
}

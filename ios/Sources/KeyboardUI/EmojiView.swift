import CoreText
import UIKit

struct Emoji {
    let text: String
    /// Тот же смайлик с пятью цветами кожи.
    let tones: [String]

    /// Группы в порядке системной клавиатуры. Новые смайлики, которых этот iPhone не знает, пропускаются.
    @MainActor static let groups: [(name: String, list: [Emoji])] = {
        var groups: [(name: String, list: [Emoji])] = []
        for line in Assets.text("emoji.tsv").split(separator: "\n") {
            let f = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            guard f.count == 4, let version = Double(f[1]), version < 15 || isKnown(f[2]) else { continue }
            if groups.last?.name != f[0] { groups.append((f[0], [])) }
            groups[groups.count - 1].list.append(Emoji(text: f[2], tones: f[3].split(separator: " ").map(String.init)))
        }
        return groups
    }()

    /// Известный смайлик рисуется одним знаком. Незнакомый распадается на несколько или уходит в чужой шрифт.
    private static func isKnown(_ text: String) -> Bool {
        let font = UIFont.systemFont(ofSize: 20)
        func line(_ s: String) -> CTLine { CTLineCreateWithAttributedString(NSAttributedString(string: s, attributes: [.font: font])) }
        let own = line(text)
        for run in CTLineGetGlyphRuns(own) as? [CTRun] ?? [] {
            let attributes = CTRunGetAttributes(run) as NSDictionary
            guard let used = attributes[kCTFontAttributeName as String] as? UIFont, used.fontName.contains("Emoji") else { return false }
        }
        return CTLineGetTypographicBounds(own, nil, nil, nil) < CTLineGetTypographicBounds(line("\u{1F600}"), nil, nil, nil) * 1.3
    }
}

/// Панель смайликов вместо клавиш: листается вбок, как системная. Картинок в пакете нет, их рисует iPhone.
final class EmojiView: UIView, UICollectionViewDataSource, UICollectionViewDelegate {
    var onText: ((String) -> Void)?
    var onDelete: (() -> Void)?
    var onClose: (() -> Void)?
    weak var bubble: BubbleView?

    private static let recentKey = "emoji"
    private static let icons = [
        "recent": "clock", "people": "face.smiling", "nature": "pawprint", "food": "fork.knife", "activity": "basketball",
        "travel": "car", "objects": "lightbulb", "symbols": "heart", "flags": "flag",
    ]
    private static let names = [
        "recent": "Recent", "people": "Smileys and people", "nature": "Animals and nature", "food": "Food and drink",
        "activity": "Activity", "travel": "Travel and places", "objects": "Objects", "symbols": "Symbols", "flags": "Flags",
    ]

    private var groups: [(name: String, list: [Emoji])] = []
    private let flow = UICollectionViewFlowLayout()
    private lazy var grid = UICollectionView(frame: .zero, collectionViewLayout: flow)
    private let letters = UIButton(type: .system)
    private let delete = UIButton(type: .system)
    private var tabs: [UIButton] = []
    private var timer: Timer?
    private var menu: [String] = []
    private var picked = 0

    init(letters title: String) {
        super.init(frame: .zero)
        flow.scrollDirection = .horizontal
        flow.minimumInteritemSpacing = 0
        flow.minimumLineSpacing = 0
        flow.sectionInset = UIEdgeInsets(top: 0, left: 6, bottom: 0, right: 10)
        grid.backgroundColor = .clear
        grid.showsHorizontalScrollIndicator = false
        grid.contentInsetAdjustmentBehavior = .never
        if #available(iOS 26, *) {
            for edge in [grid.topEdgeEffect, grid.leftEdgeEffect, grid.bottomEdgeEffect, grid.rightEdgeEffect] { edge.isHidden = true }
        }
        grid.dataSource = self
        grid.delegate = self
        grid.register(Cell.self, forCellWithReuseIdentifier: "emoji")
        let hold = UILongPressGestureRecognizer(target: self, action: #selector(held))
        hold.minimumPressDuration = 0.35
        grid.addGestureRecognizer(hold)
        addSubview(grid)

        letters.setTitle(title, for: .normal)
        letters.titleLabel?.font = Theme.font(for: title, size: 17)
        letters.tintColor = Theme.text
        letters.accessibilityLabel = "Letters"
        letters.addAction(UIAction { [weak self] _ in self?.onClose?() }, for: .touchUpInside)
        delete.setImage(UIImage(systemName: "delete.left"), for: .normal)
        delete.tintColor = Theme.text
        delete.accessibilityLabel = "Delete"
        delete.addAction(UIAction { [weak self] _ in self?.startDeleting(after: 0.38) }, for: .touchDown)
        for event in [.touchUpInside, .touchUpOutside, .touchCancel] as [UIControl.Event] {
            delete.addAction(UIAction { [weak self] _ in self?.timer?.invalidate() }, for: event)
        }
        addSubview(letters)
        addSubview(delete)
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { fatalError() }

    /// Недавние обновляются при открытии: иначе смайлики прыгали бы под пальцем.
    func open() {
        let known = Swift.Dictionary(uniqueKeysWithValues: Emoji.groups.flatMap(\.list).map { ($0.text, $0.tones) })
        let recent = recents.map { Emoji(text: $0, tones: known[$0] ?? []) }
        groups = (recent.isEmpty ? [] : [("recent", recent)]) + Emoji.groups
        tabs.forEach { $0.removeFromSuperview() }
        tabs = groups.enumerated().map { i, group in
            let tab = UIButton(type: .system)
            let style = UIImage.SymbolConfiguration(pointSize: 15, weight: .regular)
            tab.setImage(UIImage(systemName: Self.icons[group.name] ?? "", withConfiguration: style) ?? UIImage(systemName: "circle", withConfiguration: style), for: .normal)
            tab.accessibilityLabel = Self.names[group.name]
            tab.layer.cornerRadius = 14
            tab.addAction(UIAction { [weak self] _ in self?.jump(to: i) }, for: .touchUpInside)
            addSubview(tab)
            return tab
        }
        grid.reloadData()
        grid.contentOffset = .zero
        mark(0)
        setNeedsLayout()
    }

    private var recents: [String] {
        get { (UserDefaults.standard.string(forKey: Self.recentKey) ?? "").split(separator: " ").map(String.init) }
        set { UserDefaults.standard.set(newValue.prefix(40).joined(separator: " "), forKey: Self.recentKey) }
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        let bar: CGFloat = bounds.height < 220 ? 38 : 44
        let frame = CGRect(x: 0, y: 6, width: bounds.width, height: bounds.height - bar - 6)
        let rows: CGFloat = bounds.height < 220 ? 4 : 5
        let side = (frame.height / rows).rounded(.down)
        if grid.frame != frame || flow.itemSize.height != side {
            grid.frame = frame
            flow.itemSize = CGSize(width: side + 2, height: side)
            flow.invalidateLayout()
        }
        let y = bounds.height - bar
        letters.frame = CGRect(x: 0, y: y, width: 58, height: bar)
        delete.frame = CGRect(x: bounds.width - 54, y: y, width: 54, height: bar)
        let width = min(40, (bounds.width - 112) / CGFloat(max(1, tabs.count)))
        let left = 58 + (bounds.width - 112 - width * CGFloat(tabs.count)) / 2
        for (i, tab) in tabs.enumerated() {
            tab.frame = CGRect(x: left + CGFloat(i) * width, y: y + (bar - 28) / 2, width: width, height: 28)
        }
    }

    private func mark(_ current: Int) {
        for (i, tab) in tabs.enumerated() {
            tab.tintColor = i == current ? Theme.text : Theme.muted
            tab.backgroundColor = i == current ? Theme.special : .clear
            tab.accessibilityTraits = i == current ? [.button, .selected] : .button
        }
    }

    private func jump(to section: Int) {
        guard let first = flow.layoutAttributesForItem(at: IndexPath(item: 0, section: section)) else { return }
        let last = max(0, grid.contentSize.width - grid.bounds.width)
        grid.setContentOffset(CGPoint(x: min(first.frame.minX - flow.sectionInset.left, last), y: 0), animated: false)
        mark(section)
    }

    func scrollViewDidScroll(_ scrollView: UIScrollView) {
        guard scrollView.isDragging || scrollView.isDecelerating else { return }
        let middle = CGPoint(x: grid.contentOffset.x + grid.bounds.width / 2, y: 4)
        if let path = grid.indexPathForItem(at: middle) { mark(path.section) }
    }

    private func startDeleting(after delay: TimeInterval) {
        UIDevice.current.playInputClick()
        onDelete?()
        timer?.invalidate()
        timer = .scheduledTimer(withTimeInterval: delay, repeats: false) { [weak self] _ in
            MainActor.assumeIsolated { self?.startDeleting(after: 0.075) }
        }
    }

    func stop() {
        timer?.invalidate()
        bubble?.hide()
    }

    private func insert(_ text: String) {
        UIDevice.current.playInputClick()
        recents = [text] + recents.filter { $0 != text }
        onText?(text)
    }

    // MARK: Сетка

    func numberOfSections(in collectionView: UICollectionView) -> Int { groups.count }

    func collectionView(_ collectionView: UICollectionView, numberOfItemsInSection section: Int) -> Int { groups[section].list.count }

    func collectionView(_ collectionView: UICollectionView, cellForItemAt path: IndexPath) -> UICollectionViewCell {
        let cell = collectionView.dequeueReusableCell(withReuseIdentifier: "emoji", for: path)
        (cell as? Cell)?.label.text = groups[path.section].list[path.item].text
        return cell
    }

    func collectionView(_ collectionView: UICollectionView, didSelectItemAt path: IndexPath) {
        insert(groups[path.section].list[path.item].text)
    }

    /// Удержание открывает цвета кожи, палец выбирает, отпускание вставляет.
    @objc private func held(_ gesture: UILongPressGestureRecognizer) {
        let point = gesture.location(in: grid)
        switch gesture.state {
        case .began:
            guard let path = grid.indexPathForItem(at: point), let cell = grid.cellForItem(at: path), let bubble else { return }
            let emoji = groups[path.section].list[path.item]
            menu = [emoji.text] + emoji.tones
            picked = 0
            if cell.convert(cell.bounds, to: bubble).midX > bounds.width / 2 {
                menu.reverse()
                picked = menu.count - 1
            }
            bubble.show(menu, over: cell.convert(cell.bounds, to: bubble), selected: picked)
        case .changed:
            guard !menu.isEmpty, let bubble, let i = bubble.item(at: gesture.location(in: bubble).x) else { return }
            picked = i
            bubble.select(i)
        case .ended:
            bubble?.hide()
            if menu.indices.contains(picked) { insert(menu[picked]) }
            menu = []
        default:
            bubble?.hide()
            menu = []
        }
    }

    private final class Cell: UICollectionViewCell {
        let label = UILabel()

        override init(frame: CGRect) {
            super.init(frame: frame)
            label.textAlignment = .center
            label.adjustsFontSizeToFitWidth = true
            label.minimumScaleFactor = 0.6
            contentView.addSubview(label)
        }

        @available(*, unavailable)
        required init?(coder: NSCoder) { fatalError() }

        override var isHighlighted: Bool { didSet { alpha = isHighlighted ? 0.4 : 1 } }

        override func layoutSubviews() {
            super.layoutSubviews()
            label.frame = bounds
            label.font = .systemFont(ofSize: bounds.height * 0.74)
        }
    }
}

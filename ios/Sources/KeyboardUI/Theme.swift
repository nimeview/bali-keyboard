import CoreText
import UIKit

/// Цвета системной клавиатуры iPhone. Фон рисует сама система.
enum Theme {
    private static func pair(_ light: UIColor, _ dark: UIColor) -> UIColor {
        UIColor { $0.userInterfaceStyle == .dark ? dark : light }
    }

    static let key = pair(.white, UIColor(white: 1, alpha: 0.30))
    static let special = pair(UIColor(red: 0.67, green: 0.69, blue: 0.73, alpha: 1), UIColor(white: 1, alpha: 0.12))
    static let pressed = pair(UIColor(red: 0.72, green: 0.74, blue: 0.78, alpha: 1), UIColor(white: 1, alpha: 0.42))
    static let shade = pair(UIColor(white: 0, alpha: 0.30), UIColor(white: 0, alpha: 0.35))
    static let bubble = pair(.white, UIColor(white: 0.42, alpha: 1))
    static let text = UIColor.label
    static let muted = UIColor.secondaryLabel

    private static let family: String? = {
        let url = Assets.url("NotoSansBalinese-Regular.ttf")
        CTFontManagerRegisterFontsForURL(url as CFURL, .process, nil)
        let found = CTFontManagerCreateFontDescriptorsFromURL(url as CFURL) as? [CTFontDescriptor]
        return found?.first.flatMap { CTFontDescriptorCopyAttribute($0, kCTFontNameAttribute) as? String }
    }()

    /// Аксара своим шрифтом, чтобы на клавишах были и знаки, которых нет в системном.
    static func font(for text: String, size: CGFloat) -> UIFont {
        guard Script.isBalinese(text), let family, let font = UIFont(name: family, size: size) else {
            return .systemFont(ofSize: size)
        }
        return font
    }

    /// Надпись с общей базовой линией ряда: по высоте строчной буквы, а не по самой надписи.
    /// `within`: балийский знак сдвигается, а если надо, и уменьшается, чтобы поместиться в эту область.
    static func draw(_ text: String, in box: CGRect, size: CGFloat, color: UIColor = text, within: CGRect? = nil) {
        let font = font(for: text, size: size)
        let line = NSAttributedString(string: text, attributes: [.font: font, .foregroundColor: color])
        let balinese = Script.isBalinese(text)
        var base = box.midY + (balinese ? font.pointSize * 0.29 : font.xHeight / 2)
        var x = box.midX - line.size().width / 2
        if let within, balinese {
            let ink = CTLineGetBoundsWithOptions(CTLineCreateWithAttributedString(line), .useGlyphPathBounds)
            let scale = min(within.height / ink.height, within.width / ink.width)
            if scale < 1 { return draw(text, in: box, size: size * scale * 0.98, color: color, within: within) }
            base = min(max(base, within.minY + ink.maxY), within.maxY + ink.minY)
            x = min(max(x, within.minX - ink.minX), within.maxX - ink.maxX)
        }
        line.draw(at: CGPoint(x: x, y: base - font.ascender))
    }
}

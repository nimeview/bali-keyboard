import KeyboardUI
import UIKit

@objc(LatinKeyboardController)
final class LatinKeyboardController: KeyboardController {
    override var style: KeyboardStyle { .latin }
}

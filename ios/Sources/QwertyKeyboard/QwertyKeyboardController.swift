import KeyboardUI
import UIKit

@objc(QwertyKeyboardController)
final class QwertyKeyboardController: KeyboardController {
    override var style: KeyboardStyle { .qwerty }
}

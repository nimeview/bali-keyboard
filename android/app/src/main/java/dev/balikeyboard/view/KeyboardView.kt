package dev.balikeyboard.view

import android.content.Context
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Path
import android.graphics.Rect
import android.graphics.RectF
import android.graphics.Typeface
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.view.HapticFeedbackConstants
import android.view.MotionEvent
import android.view.View
import android.view.ViewConfiguration
import android.view.accessibility.AccessibilityEvent
import android.view.accessibility.AccessibilityManager
import android.view.accessibility.AccessibilityNodeInfo
import android.view.accessibility.AccessibilityNodeProvider
import dev.balikeyboard.R
import dev.balikeyboard.view.Layout.Action
import kotlin.math.abs

object Icons {
    fun backspace(x: Float, y: Float, u: Float) = Path().apply {
        moveTo(x - 4 * u, y - 7 * u)
        lineTo(x + 9 * u, y - 7 * u)
        lineTo(x + 9 * u, y + 7 * u)
        lineTo(x - 4 * u, y + 7 * u)
        lineTo(x - 10 * u, y)
        close()
        moveTo(x, y - 3 * u)
        lineTo(x + 5 * u, y + 3 * u)
        moveTo(x + 5 * u, y - 3 * u)
        lineTo(x, y + 3 * u)
    }
}

/** Рисует раскладку и превращает касания в нажатия. О словах ничего не знает. */
class KeyboardView(context: Context, private val colors: Palette, private val sounds: Sounds) : View(context) {
    interface Listener {
        fun onText(text: String)
        fun onAction(action: Action)
        fun onNextLongPress()

        /** Показать над клавишами варианты; `selected` меньше нуля для обычной всплывающей буквы. */
        fun showBubble(key: RectF, items: List<String>, notes: List<String>, selected: Int): List<RectF>
        fun hideBubble()
    }

    var listener: Listener? = null
    var hints = Hints.NONE
        set(value) {
            field = value
            invalidate()
        }

    /** Текст перед курсором кончается adeg-adeg. */
    var subjoined = false
        set(value) {
            if (field != value) {
                field = value
                invalidate()
            }
        }

    private class Cell(val key: Layout.Key, val touch: RectF, val cap: RectF)

    private val dp = resources.displayMetrics.density
    private val landscape = resources.displayMetrics.run { widthPixels > heightPixels }
    private val rowHeight = (if (landscape) 42 else 54) * dp
    private val handler = Handler(Looper.getMainLooper())
    private val fill = Paint(Paint.ANTI_ALIAS_FLAG)
    private val label = Paint(Paint.ANTI_ALIAS_FLAG).apply { textAlign = Paint.Align.CENTER }
    private val stroke = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeWidth = 1.8f * dp
        strokeCap = Paint.Cap.ROUND
        strokeJoin = Paint.Join.ROUND
    }
    private val path = Path()
    private val bounds = Rect()

    private var layout: Layout? = null
    private var layer = "base"
    private var locked = false
    private var lastShift = 0L
    private var cells: List<Cell> = emptyList()

    fun setLayout(value: Layout, firstLayer: String = "base") {
        cancel()
        layout = value
        locked = false
        setLayer(firstLayer)
    }

    private fun setLayer(name: String) {
        layer = name
        arrange()
        invalidate()
        sendAccessibilityEvent(AccessibilityEvent.TYPE_WINDOW_CONTENT_CHANGED)
    }

    // Размеры

    override fun onMeasure(widthSpec: Int, heightSpec: Int) =
        setMeasuredDimension(MeasureSpec.getSize(widthSpec), (rowHeight * 4 + 6 * dp).toInt())

    override fun onSizeChanged(w: Int, h: Int, oldw: Int, oldh: Int) = arrange()

    private fun arrange() {
        val rows = layout?.layers?.get(layer) ?: return
        if (width == 0) return
        val side = 3 * dp
        val full = minOf(width - side * 2, 720 * dp)
        val left = (width - full) / 2
        cells = rows.flatMapIndexed { y, keys ->
            val total = maxOf(keys.sumOf { it.weight.toDouble() }.toFloat(), 10f.takeIf { keys.size == 9 && keys[0].action == null } ?: 0f)
            val unit = full / total
            var x = left + (full - unit * keys.sumOf { it.weight.toDouble() }.toFloat()) / 2
            val top = y * rowHeight + 2 * dp
            keys.mapIndexed { i, key ->
                val end = x + unit * key.weight
                // Крайние клавиши ловят касания до самого края экрана.
                val touch = RectF(if (i == 0) 0f else x, top, if (i == keys.lastIndex) width.toFloat() else end, top + rowHeight)
                val cap = RectF(x + 2.6f * dp, top + 4.5f * dp, end - 2.6f * dp, top + rowHeight - 4.5f * dp)
                x = end
                Cell(key, touch, cap)
            }
        }
    }

    // Рисование

    override fun onDraw(canvas: Canvas) {
        val radius = 7 * dp
        for (cell in cells) {
            val key = cell.key
            val down = touches.any { it.cell === cell }
            val enter = key.action == Action.ENTER
            val active = key.action == Action.SHIFT && layer == "shift"
            fill.color = when {
                enter -> colors.accent
                down && (key.action != null) -> colors.pressed
                active -> colors.key
                key.action != null && key.action != Action.SPACE -> colors.special
                else -> colors.key
            }
            canvas.drawRoundRect(cell.cap, radius, radius, fill)
            val ink = if (enter) colors.onAccent else colors.text
            when (key.action) {
                null -> drawLetter(canvas, cell, ink)
                Action.SPACE -> Unit
                Action.LAYER -> drawText(canvas, key.text, cell.cap, (if (Script.isNumber(key.text)) 14 else 15) * dp, ink)
                else -> drawIcon(canvas, key.action, cell.cap, ink)
            }
        }
    }

    /** Подпись клавиши: балийские знаки по выбору пользователя, остальные клавиши без подписи. */
    private fun hint(key: Layout.Key): String = when (hints) {
        Hints.SOUND -> sounds[key.text].ifEmpty { if (Script.isBalinese(key.text)) key.hint else "" }
        Hints.KEY -> key.hint
        Hints.NONE -> ""
    }

    /** В меню похожие буквы различаем по звуку, если латиница не выключена. */
    private fun notes(items: List<String>) = items.map { if (hints == Hints.NONE) "" else sounds[it] }

    private fun drawLetter(canvas: Canvas, cell: Cell, ink: Int) {
        val face = Script.face(cell.key.text, subjoined)
        val aksara = Script.isBalinese(face)
        val note = hint(cell.key)
        val hint = note.isNotEmpty()
        val box = RectF(cell.cap)
        if (aksara && hint) box.top += 5 * dp
        // Знаки над кружком оказались бы под подписью: сдвигаем их влево.
        if (hint && face.startsWith('\u25CC') && !Script.isWide(face)) box.offset(-6 * dp, 0f)
        // Подписные формы уходят вниз, поэтому рисуем их мельче и выше.
        val low = face.contains(Script.ADEG)
        if (low) box.offset(0f, -7 * dp)
        val size = when {
            !aksara -> 22f
            low -> 16f
            Script.isNumber(face) -> 17f
            Script.isWide(face) -> 15f
            else -> 20f
        }
        drawText(canvas, face, box, (if (landscape) size * 0.88f else size) * dp, ink, cell.cap)
        if (hint) {
            label.typeface = Typeface.DEFAULT
            label.textSize = 10 * dp
            label.color = colors.muted
            label.textAlign = Paint.Align.RIGHT
            canvas.drawText(note, cell.cap.right - 4 * dp, cell.cap.top + 11 * dp, label)
            label.textAlign = Paint.Align.CENTER
        }
    }

    /** `within`: балийский знак сдвигается ровно настолько, чтобы не вылезать за клавишу. */
    private fun drawText(canvas: Canvas, text: String, box: RectF, size: Float, ink: Int, within: RectF = box) {
        val aksara = Script.isBalinese(text)
        label.typeface = if (aksara) colors.aksara else Typeface.DEFAULT
        label.textSize = size
        label.color = ink
        // Общая базовая линия ряда: по образцовой букве, а не по самой надписи.
        val sample = if (aksara) "\u1B13" else "x"
        label.getTextBounds(sample, 0, sample.length, bounds)
        var x = box.centerX()
        var y = box.centerY() - bounds.exactCenterY()
        if (aksara) {
            label.getTextBounds(text, 0, text.length, bounds)
            val start = x - label.measureText(text) / 2
            val edge = 2 * dp
            x += maxOf(0f, within.left + edge - start - bounds.left) - maxOf(0f, start + bounds.right - within.right + edge)
            y -= maxOf(0f, y + bounds.bottom - within.bottom + edge)
        }
        canvas.drawText(text, x, y, label)
    }

    private fun drawIcon(canvas: Canvas, action: Action, box: RectF, ink: Int) {
        val u = dp
        val x = box.centerX()
        val y = box.centerY()
        stroke.color = ink
        path.reset()
        when (action) {
            Action.SHIFT -> {
                path.moveTo(x, y - 8 * u)
                path.lineTo(x - 8 * u, y)
                path.lineTo(x - 4 * u, y)
                path.lineTo(x - 4 * u, y + 6 * u)
                path.lineTo(x + 4 * u, y + 6 * u)
                path.lineTo(x + 4 * u, y)
                path.lineTo(x + 8 * u, y)
                path.close()
                if (locked) {
                    path.moveTo(x - 4 * u, y + 9.5f * u)
                    path.lineTo(x + 4 * u, y + 9.5f * u)
                }
                if (layer == "shift") {
                    fill.color = ink
                    canvas.drawPath(path, fill)
                }
            }
            Action.BACKSPACE -> {
                path.set(Icons.backspace(x, y, u))
            }
            Action.EMOJI -> {
                path.addCircle(x, y, 8.5f * u, Path.Direction.CW)
                path.addArc(x - 4.5f * u, y - 3.5f * u, x + 4.5f * u, y + 4.5f * u, 20f, 140f)
                fill.color = ink
                canvas.drawCircle(x - 3 * u, y - 2.5f * u, 1.2f * u, fill)
                canvas.drawCircle(x + 3 * u, y - 2.5f * u, 1.2f * u, fill)
            }
            Action.ENTER -> {
                path.moveTo(x + 7 * u, y - 5 * u)
                path.lineTo(x + 7 * u, y + 1 * u)
                path.lineTo(x - 7 * u, y + 1 * u)
                path.moveTo(x - 3 * u, y - 3 * u)
                path.lineTo(x - 7 * u, y + 1 * u)
                path.lineTo(x - 3 * u, y + 5 * u)
            }
            else -> {
                path.addCircle(x, y, 8 * u, Path.Direction.CW)
                path.addOval(x - 3.6f * u, y - 8 * u, x + 3.6f * u, y + 8 * u, Path.Direction.CW)
                path.moveTo(x - 8 * u, y)
                path.lineTo(x + 8 * u, y)
            }
        }
        canvas.drawPath(path, stroke)
    }

    // Касания

    private class Touch(val id: Int, var cell: Cell?, var x: Float) {
        /** Нажатие уже сработало: при отпускании ничего не делать. */
        var done = false
        var items: List<String>? = null
        var boxes: List<RectF> = emptyList()
        var picked = 0
        var menuX: Float? = null
    }

    private val touches = mutableListOf<Touch>()
    private val hold = ViewConfiguration.getLongPressTimeout().toLong().coerceIn(250, 450)

    private fun at(x: Float, y: Float): Cell? = cells.firstOrNull { it.touch.contains(x, y) }
        ?: cells.filter { it.touch.left <= x && x < it.touch.right }.minByOrNull { abs(it.touch.centerY() - y) }
        ?: cells.minByOrNull { abs(it.touch.centerY() - y) * 4 + abs(it.touch.centerX() - x) }

    @Suppress("ClickableViewAccessibility")
    override fun onTouchEvent(e: MotionEvent): Boolean {
        val i = e.actionIndex
        when (e.actionMasked) {
            MotionEvent.ACTION_DOWN, MotionEvent.ACTION_POINTER_DOWN -> {
                // Второй палец завершает первое нажатие: буквы не теряются и не меняются местами.
                touches.toList().forEach(::finish)
                begin(Touch(e.getPointerId(i), null, e.getX(i)), e.getX(i), e.getY(i), e.eventTime)
            }
            MotionEvent.ACTION_MOVE -> for (n in 0 until e.pointerCount) {
                touches.firstOrNull { it.id == e.getPointerId(n) }?.let { move(it, e.getX(n), e.getY(n)) }
            }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_POINTER_UP ->
                touches.firstOrNull { it.id == e.getPointerId(i) }?.let(::finish)
            MotionEvent.ACTION_CANCEL -> cancel()
        }
        return true
    }

    private fun begin(t: Touch, x: Float, y: Float, time: Long) {
        val cell = at(x, y) ?: return
        touches += t
        performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
        enter(t, cell)
        when (cell.key.action) {
            Action.BACKSPACE -> {
                t.done = true
                listener?.onAction(Action.BACKSPACE)
                repeat(hold)
            }
            Action.SHIFT -> {
                t.done = true
                shift(time)
            }
            Action.NEXT -> handler.postDelayed({
                t.done = true
                listener?.onNextLongPress()
            }, hold)
            else -> Unit
        }
    }

    private fun repeat(delay: Long) {
        handler.postDelayed({
            listener?.onAction(Action.BACKSPACE)
            repeat(60)
        }, delay)
    }

    private fun enter(t: Touch, cell: Cell) {
        handler.removeCallbacksAndMessages(null)
        t.cell = cell
        invalidate()
        if (cell.key.action != null) {
            listener?.hideBubble()
            return
        }
        listener?.showBubble(cell.cap, listOf(Script.face(cell.key.text, subjoined)), listOf(""), -1)
        if (cell.key.alternatives.isNotEmpty()) handler.postDelayed({ openMenu(t, cell) }, hold)
    }

    private fun openMenu(t: Touch, cell: Cell) {
        var items = listOf(cell.key.text) + cell.key.alternatives
        // У правого края меню раскрывается влево, сама буква остаётся над пальцем.
        if (cell.cap.centerX() + items.size * 44 * dp > width) items = items.reversed()
        performHapticFeedback(HapticFeedbackConstants.LONG_PRESS)
        t.items = items
        t.picked = items.indexOf(cell.key.text)
        t.menuX = t.x
        t.boxes = listener?.showBubble(cell.cap, items.map { Script.face(it, subjoined) }, notes(items), t.picked) ?: emptyList()
    }

    private fun move(t: Touch, x: Float, y: Float) {
        t.x = x
        val items = t.items
        if (items != null) {
            // Дрожание пальца не должно менять выбор.
            if (t.menuX?.let { abs(x - it) < 8 * dp } == true) return
            t.menuX = null
            val next = t.boxes.indexOfFirst { x < it.right }.let { if (it < 0) items.lastIndex else it }
            if (next != t.picked) {
                t.picked = next
                t.boxes = listener?.showBubble(t.cell!!.cap, items.map { Script.face(it, subjoined) }, notes(items), next) ?: emptyList()
            }
            return
        }
        if (t.done) return
        val cell = at(x, y) ?: return
        if (cell !== t.cell && cell.key.action !in setOf(Action.SHIFT, Action.BACKSPACE) && !t.cell!!.touch.contains(x, y)) enter(t, cell)
    }

    private fun finish(t: Touch) {
        handler.removeCallbacksAndMessages(null)
        touches -= t
        listener?.hideBubble()
        invalidate()
        val key = t.cell?.key ?: return
        if (!t.done) press(key, t.items?.get(t.picked) ?: key.text)
    }

    private fun press(key: Layout.Key, text: String) {
        when (key.action) {
            null -> {
                listener?.onText(text)
                if (layer == "shift" && !locked) setLayer("base")
            }
            Action.LAYER -> setLayer(key.target)
            Action.SPACE -> {
                listener?.onAction(Action.SPACE)
                if (layer != "base" && layer != "shift") setLayer("base")
            }
            else -> listener?.onAction(key.action)
        }
    }

    private fun shift(time: Long) {
        if (layer == "shift") {
            val twice = !locked && time - lastShift < ViewConfiguration.getDoubleTapTimeout()
            locked = twice
            setLayer(if (twice) "shift" else "base")
        } else {
            lastShift = time
            locked = false
            setLayer("shift")
        }
    }

    private fun cancel() {
        handler.removeCallbacksAndMessages(null)
        touches.clear()
        listener?.hideBubble()
        invalidate()
    }

    override fun onDetachedFromWindow() {
        cancel()
        super.onDetachedFromWindow()
    }

    // Экранный диктор: каждая клавиша отдельный элемент.

    private fun describe(key: Layout.Key): String = when (key.action) {
        null -> sounds[key.text].let { if (it.isEmpty()) key.text else "$it, ${key.text}" }
        Action.SHIFT -> context.getString(R.string.key_shift)
        Action.BACKSPACE -> context.getString(R.string.key_backspace)
        Action.ENTER -> context.getString(R.string.key_enter)
        Action.NEXT -> context.getString(R.string.key_next)
        Action.SPACE -> context.getString(R.string.key_space)
        Action.LAYER -> context.getString(R.string.key_symbols)
        Action.EMOJI -> context.getString(R.string.key_emoji)
    }

    private val nodes = object : AccessibilityNodeProvider() {
        override fun createAccessibilityNodeInfo(id: Int): AccessibilityNodeInfo? {
            val view = this@KeyboardView
            @Suppress("DEPRECATION")
            if (id == HOST_VIEW_ID) return AccessibilityNodeInfo.obtain(view).also { info ->
                onInitializeAccessibilityNodeInfo(info)
                cells.indices.forEach { info.addChild(view, it) }
            }
            val cell = cells.getOrNull(id) ?: return null
            @Suppress("DEPRECATION")
            return AccessibilityNodeInfo.obtain(view, id).apply {
                packageName = context.packageName
                className = "android.widget.Button"
                contentDescription = describe(cell.key)
                setParent(view)
                val box = Rect().also(cell.touch::roundOut)
                val origin = IntArray(2).also(::getLocationOnScreen)
                @Suppress("DEPRECATION")
                setBoundsInParent(box)
                setBoundsInScreen(Rect(box).apply { offset(origin[0], origin[1]) })
                isEnabled = true
                isClickable = true
                isVisibleToUser = true
                addAction(AccessibilityNodeInfo.AccessibilityAction.ACTION_CLICK)
            }
        }

        override fun performAction(id: Int, action: Int, arguments: Bundle?): Boolean {
            val key = cells.getOrNull(id)?.key ?: return false
            if (action != AccessibilityNodeInfo.ACTION_CLICK) return false
            when (key.action) {
                Action.SHIFT -> shift(0)
                Action.BACKSPACE -> listener?.onAction(Action.BACKSPACE)
                else -> press(key, key.text)
            }
            return true
        }
    }

    override fun getAccessibilityNodeProvider(): AccessibilityNodeProvider = nodes

    private var hovered = -1
    override fun dispatchHoverEvent(e: MotionEvent): Boolean {
        val manager = context.getSystemService(AccessibilityManager::class.java)
        if (!manager.isTouchExplorationEnabled) return super.dispatchHoverEvent(e)
        val id = if (e.action == MotionEvent.ACTION_HOVER_EXIT) -1 else cells.indexOf(at(e.x, e.y))
        // Как в системной клавиатуре: палец поднят, значит буква выбрана.
        if (e.action == MotionEvent.ACTION_HOVER_EXIT && hovered >= 0) nodes.performAction(hovered, AccessibilityNodeInfo.ACTION_CLICK, null)
        if (id != hovered) {
            hovered = id
            if (id >= 0) {
                @Suppress("DEPRECATION")
                val event = AccessibilityEvent.obtain(AccessibilityEvent.TYPE_VIEW_HOVER_ENTER)
                event.packageName = context.packageName
                event.className = "android.widget.Button"
                event.contentDescription = describe(cells[id].key)
                event.setSource(this, id)
                parent.requestSendAccessibilityEvent(this, event)
            }
        }
        return true
    }
}

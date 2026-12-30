package dev.balikeyboard.view

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Canvas
import android.graphics.DashPathEffect
import android.graphics.Paint
import android.graphics.Rect
import android.graphics.RectF
import android.graphics.Typeface
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.view.WindowInsets
import android.widget.FrameLayout
import android.widget.HorizontalScrollView
import android.widget.LinearLayout
import android.widget.TextView
import dev.balikeyboard.R
import dev.balikeyboard.core.Suggestion
import dev.balikeyboard.core.SuggestionKind

/** Вся область клавиатуры: строка подсказок, клавиши и всплывающие буквы поверх. */
@SuppressLint("ViewConstructor")
class InputView(context: Context, sounds: Sounds, private val listener: KeyboardListener) : FrameLayout(context) {
    interface KeyboardListener {
        var recentEmoji: List<String>
        fun onText(text: String)
        fun onAction(action: Layout.Action)
        fun onNextLongPress()
        fun onPick(index: Int)

        /** Пользователь удержал своё слово и согласился его забыть. */
        fun onForget(word: String)
    }

    private val colors = Palette(context)
    private val dp = resources.displayMetrics.density
    private val bubble = BubbleView(context, colors)
    private val strip = SuggestionStrip(context, colors, listener::onPick, listener::onForget)
    private val column = LinearLayout(context).apply { orientation = LinearLayout.VERTICAL }
    val keys = KeyboardView(context, colors, sounds)

    /** Создаётся при первом открытии: список смайликов нужен не всегда. */
    private val emoji by lazy(LazyThreadSafetyMode.NONE) {
        EmojiPanel(context, colors, object : EmojiPanel.Listener {
            override var recentEmoji by listener::recentEmoji
            override fun onText(text: String) = listener.onText(text)
            override fun onAction(action: Layout.Action) = listener.onAction(action)
            override fun onClose() = showEmoji(null)
            override fun hideTones() = bubble.hide()
            override fun showTones(over: View, items: List<String>, selected: Int): List<RectF> {
                val box = Rect(0, 0, over.width, over.height).also { offsetDescendantRectToMyCoords(over, it) }
                return bubble.show(RectF(box), items, items.map { "" }, selected)
            }
        }).also { addView(it, 1, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT)) }
    }
    private var emojiShown = false

    /** `letters`: подпись клавиши, которая возвращает к буквам; null закрывает смайлики. */
    fun showEmoji(letters: String?) {
        if (letters == null && !emojiShown) return
        emojiShown = letters != null
        column.visibility = if (emojiShown) INVISIBLE else VISIBLE
        emoji.visibility = if (emojiShown) VISIBLE else GONE
        if (letters != null) emoji.open(letters)
        bubble.hide()
    }

    init {
        setBackgroundColor(colors.board)
        column.addView(strip, LinearLayout.LayoutParams(LayoutParams.MATCH_PARENT, (56 * dp).toInt()))
        column.addView(keys, LinearLayout.LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT))
        addView(column, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT))
        addView(bubble, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT))
        keys.listener = object : KeyboardView.Listener {
            override fun onText(text: String) = listener.onText(text)
            override fun onAction(action: Layout.Action) = listener.onAction(action)
            override fun onNextLongPress() = listener.onNextLongPress()
            override fun showBubble(key: RectF, items: List<String>, notes: List<String>, selected: Int) =
                bubble.show(RectF(key).apply { offset(0f, keys.top.toFloat()) }, items, notes, selected)
            override fun hideBubble() = bubble.hide()
        }
    }

    /** Высоту задают строка и клавиши. Слой всплывающих букв её не меняет, иначе клавиатура займёт весь экран. */
    override fun onMeasure(widthSpec: Int, heightSpec: Int) {
        val width = MeasureSpec.makeMeasureSpec(MeasureSpec.getSize(widthSpec), MeasureSpec.EXACTLY)
        column.measure(width, MeasureSpec.makeMeasureSpec(0, MeasureSpec.UNSPECIFIED))
        super.onMeasure(width, MeasureSpec.makeMeasureSpec(column.measuredHeight + paddingBottom, MeasureSpec.EXACTLY))
    }

    override fun onApplyWindowInsets(insets: WindowInsets): WindowInsets {
        @Suppress("DEPRECATION")
        setPadding(0, 0, 0, insets.systemWindowInsetBottom)
        return insets
    }

    fun suggest(list: List<Suggestion>, readings: Boolean) = strip.show(list, readings)

    /** Поле без подсказок: строка остаётся пустой, чтобы клавиши не прыгали между полями. */
    fun clearSuggestions() = strip.show(emptyList(), false)
}

@SuppressLint("ViewConstructor")
private class SuggestionStrip(
    context: Context,
    private val colors: Palette,
    private val pick: (Int) -> Unit,
    private val forget: (String) -> Unit,
) : LinearLayout(context) {
    private val dp = resources.displayMetrics.density
    private val row = LinearLayout(context)
    private val scroll = HorizontalScrollView(context).apply {
        isHorizontalScrollBarEnabled = false
        isFillViewport = true
        addView(row, LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.MATCH_PARENT))
    }
    private val literal = ItemView(context, colors)
    private val question = LinearLayout(context).apply { visibility = GONE }

    /** Вопрос занимает место подсказок, пока на него не ответят или не нажмут клавишу. */
    private fun ask(s: Suggestion): Boolean {
        if (!s.mine) return false
        question.removeAllViews()
        val word = ItemView(context, colors).apply { bind(s, readings = false, divider = false) }
        question.addView(word, LayoutParams(0, LayoutParams.MATCH_PARENT, 1f))
        question.addView(answer(R.string.forget_word, colors.accent) { forget(s.text) }, LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.MATCH_PARENT))
        question.addView(answer(android.R.string.cancel, colors.text) {}, LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.MATCH_PARENT))
        asking(true)
        return true
    }

    private fun answer(label: Int, ink: Int, action: () -> Unit) = TextView(context).apply {
        setText(label)
        setTextColor(ink)
        setTextSize(TypedValue.COMPLEX_UNIT_DIP, 15f)
        typeface = Typeface.create("sans-serif-medium", Typeface.NORMAL)
        gravity = Gravity.CENTER
        setPadding((14 * dp).toInt(), 0, (14 * dp).toInt(), 0)
        setOnClickListener {
            asking(false)
            action()
        }
    }

    private fun asking(on: Boolean) {
        question.visibility = if (on) VISIBLE else GONE
        scroll.visibility = if (on) GONE else VISIBLE
        if (on) literal.visibility = GONE
    }

    init {
        addView(question, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT))
        addView(scroll, LayoutParams(0, LayoutParams.MATCH_PARENT, 1f))
        addView(literal, LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.MATCH_PARENT))
        literal.maxWidth = (130 * dp).toInt()
        literal.visibility = GONE
    }

    fun show(list: List<Suggestion>, readings: Boolean) {
        asking(false)
        // Исходная латиница закреплена справа и видна всегда.
        val pinned = list.indexOfFirst { it.kind == SuggestionKind.LITERAL }
        val others = list.indices.filter { it != pinned }
        while (row.childCount < others.size) {
            row.addView(ItemView(context, colors), LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.MATCH_PARENT, 1f))
        }
        for (i in 0 until row.childCount) {
            val view = row.getChildAt(i) as ItemView
            val n = others.getOrNull(i)
            view.visibility = if (n == null) GONE else VISIBLE
            if (n != null) {
                view.bind(list[n], readings, i > 0)
                view.setOnClickListener { pick(n) }
                view.setOnLongClickListener { ask(list[n]) }
            }
        }
        literal.visibility = if (pinned < 0) GONE else VISIBLE
        if (pinned >= 0) {
            literal.bind(list[pinned], false, others.isNotEmpty())
            literal.setOnClickListener { pick(pinned) }
        }
        scroll.scrollTo(0, 0)
    }
}

/** Одна подсказка: чтение мелко сверху, слово под ним. */
@SuppressLint("ViewConstructor")
private class ItemView(context: Context, private val colors: Palette) : LinearLayout(context) {
    private val dp = resources.displayMetrics.density
    private val reading = TextView(context)
    private val word = TextView(context)
    private val line = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = colors.divider
        strokeWidth = dp
    }
    private val dots = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = colors.muted
        strokeWidth = 1.5f * dp
        style = Paint.Style.STROKE
        strokeCap = Paint.Cap.ROUND
        pathEffect = DashPathEffect(floatArrayOf(0.5f * dp, 3.5f * dp), 0f)
    }
    private var divided = false
    private var unverified = false
    var maxWidth = Int.MAX_VALUE

    init {
        orientation = VERTICAL
        gravity = Gravity.CENTER
        setPadding((14 * dp).toInt(), 0, (14 * dp).toInt(), 0)
        minimumWidth = (76 * dp).toInt()
        setWillNotDraw(false)
        val pressed = TypedValue().also { context.theme.resolveAttribute(android.R.attr.selectableItemBackground, it, true) }
        setBackgroundResource(pressed.resourceId)
        for (v in listOf(reading, word)) {
            v.isSingleLine = true
            v.includeFontPadding = false
            v.gravity = Gravity.CENTER
            addView(v)
        }
        reading.setTextSize(TypedValue.COMPLEX_UNIT_DIP, 12f)
        reading.setTextColor(colors.muted)
        word.setTextColor(colors.text)
    }

    fun bind(s: Suggestion, readings: Boolean, divider: Boolean) {
        val aksara = Script.isBalinese(s.text)
        word.typeface = if (aksara) colors.aksara else Typeface.DEFAULT
        word.setTextSize(TypedValue.COMPLEX_UNIT_DIP, if (aksara) 19f else 17f)
        word.text = s.text
        reading.text = s.reading
        reading.visibility = if (readings && s.text != s.reading) VISIBLE else GONE
        divided = divider
        unverified = !s.attested
        contentDescription = buildString {
            append(s.reading)
            if (aksara) append(", ").append(s.text)
            if (unverified) append(", ").append(context.getString(R.string.not_verified))
        }
        invalidate()
    }

    override fun onMeasure(widthSpec: Int, heightSpec: Int) {
        val size = MeasureSpec.getSize(widthSpec)
        val limited = if (maxWidth == Int.MAX_VALUE) widthSpec
        else MeasureSpec.makeMeasureSpec(if (MeasureSpec.getMode(widthSpec) == MeasureSpec.UNSPECIFIED) maxWidth else minOf(size, maxWidth), MeasureSpec.AT_MOST)
        super.onMeasure(limited, heightSpec)
    }

    override fun onDraw(canvas: Canvas) {
        if (divided) canvas.drawLine(0f, 14 * dp, 0f, height - 14 * dp, line)
        if (unverified) {
            val y = height - 5 * dp
            canvas.drawLine(word.left.toFloat(), y, word.right.toFloat(), y, dots)
        }
    }
}

/** Всплывающая буква и меню долгого нажатия. */
@SuppressLint("ViewConstructor")
private class BubbleView(context: Context, private val colors: Palette) : View(context) {
    private val dp = resources.displayMetrics.density
    private val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply { textAlign = Paint.Align.CENTER }
    private val shade = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = colors.bubble
        setShadowLayer(5 * dp, 0f, 1.5f * dp, 0x55000000)
    }
    private val ink = Rect()
    private var items: List<String> = emptyList()
    private var notes: List<String> = emptyList()
    private var boxes: List<RectF> = emptyList()
    private var selected = -1

    fun show(key: RectF, items: List<String>, notes: List<String>, selected: Int): List<RectF> {
        this.items = items
        this.notes = notes
        this.selected = selected
        val w = 44 * dp
        val h = 50 * dp
        val total = w * items.size
        val start = key.centerX() - w * (maxOf(selected, 0) + 0.5f)
        // Место меню задаёт первый показ: дальше меняется только выделение.
        val left = if (boxes.size == items.size && items.size > 1) boxes[0].left
        else start.coerceIn(4 * dp, maxOf(4 * dp, width - total - 4 * dp))
        val top = maxOf(2 * dp, key.top - h - 8 * dp)
        boxes = items.indices.map { RectF(left + it * w, top, left + (it + 1) * w, top + h) }
        invalidate()
        return boxes
    }

    fun hide() {
        items = emptyList()
        boxes = emptyList()
        invalidate()
    }

    override fun onDraw(canvas: Canvas) {
        if (items.isEmpty()) return
        val all = RectF(boxes.first()).apply { union(boxes.last()) }
        canvas.drawRoundRect(all, 10 * dp, 10 * dp, shade)
        items.forEachIndexed { i, text ->
            if (i == selected) {
                paint.color = colors.accent
                canvas.drawRoundRect(RectF(boxes[i]).apply { inset(3 * dp, 3 * dp) }, 8 * dp, 8 * dp, paint)
            }
            val aksara = Script.isBalinese(text)
            paint.typeface = if (aksara) colors.aksara else Typeface.DEFAULT
            val size = if (text == "ZWNJ") 11 else if (text.contains(Script.ADEG)) 19 else if (aksara) 23 else if (text.length > 1 && text[0] < '\u2000') 21 else 26
            paint.textSize = size * dp
            paint.color = if (i == selected) colors.onAccent else colors.text
            val noted = notes[i].isNotEmpty()
            // Балийский знак целиком внутри своей рамки: подписные формы уходят далеко вниз, гласные вверх.
            val top = boxes[i].top + (if (noted) 17 else 5) * dp
            val bottom = boxes[i].bottom - 5 * dp
            var base = boxes[i].centerY() + (if (noted) 12 else 7) * dp
            if (aksara) {
                paint.getTextBounds(text, 0, text.length, ink)
                val scale = minOf((bottom - top) / ink.height(), (boxes[i].width() - 6 * dp) / ink.width(), 1f)
                paint.textSize *= scale
                base = base.coerceIn(minOf(top - ink.top * scale, bottom - ink.bottom * scale), bottom - ink.bottom * scale)
            }
            canvas.drawText(text, boxes[i].centerX(), base, paint)
            if (noted) {
                paint.typeface = Typeface.DEFAULT
                paint.textSize = 11 * dp
                canvas.drawText(notes[i], boxes[i].centerX(), boxes[i].top + 13 * dp, paint)
            }
        }
    }
}

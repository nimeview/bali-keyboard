package dev.balikeyboard.view

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.ColorMatrix
import android.graphics.ColorMatrixColorFilter
import android.graphics.Paint
import android.graphics.RectF
import android.os.Handler
import android.os.Looper
import android.util.TypedValue
import android.view.Gravity
import android.view.HapticFeedbackConstants
import android.view.MotionEvent
import android.view.View
import android.view.ViewConfiguration
import android.view.ViewGroup
import android.widget.AbsListView
import android.widget.BaseAdapter
import android.widget.LinearLayout
import android.widget.ListView
import android.widget.TextView
import dev.balikeyboard.R

/** Смайлик и он же с пятью цветами кожи. */
class Emoji(val text: String, val tones: List<String>) {
    class Group(val id: String, val list: List<Emoji>)

    companion object {
        /** Android 9 знает смайлики до версии 11, про новые надо спрашивать. */
        private const val ALWAYS_KNOWN = 11.0

        fun parse(tsv: String, known: (String) -> Boolean): List<Group> = tsv.lineSequence()
            .map { it.split('\t') }
            .filter { it.size == 4 && (it[1].toDouble() <= ALWAYS_KNOWN || known(it[2])) }
            .groupBy({ it[0] }, { Emoji(it[2], it[3].split(' ').filter(String::isNotEmpty)) })
            .map { (id, list) -> Group(id, list) }

        /** Недавние: новый первым, без повторов. */
        fun recent(old: List<String>, added: String): List<String> = (listOf(added) + old.filter { it != added }).take(36)
    }
}

/** Панель смайликов вместо клавиш. Картинок в приложении нет: их рисует шрифт телефона. */
@SuppressLint("ViewConstructor")
class EmojiPanel(context: Context, private val colors: Palette, private val listener: Listener) : LinearLayout(context) {
    interface Listener {
        var recentEmoji: List<String>
        fun onText(text: String)
        fun onAction(action: Layout.Action)
        fun onClose()

        /** Показать над смайликом цвета кожи. */
        fun showTones(over: View, items: List<String>, selected: Int): List<RectF>
        fun hideTones()
    }

    private companion object {
        val TITLES = mapOf(
            "recent" to ("\uD83D\uDD52" to R.string.emoji_recent),
            "people" to ("\uD83D\uDE00" to R.string.emoji_people),
            "nature" to ("\uD83D\uDC3B" to R.string.emoji_nature),
            "food" to ("\uD83C\uDF54" to R.string.emoji_food),
            "activity" to ("\u26BD" to R.string.emoji_activity),
            "travel" to ("\uD83D\uDE97" to R.string.emoji_travel),
            "objects" to ("\uD83D\uDCA1" to R.string.emoji_objects),
            "symbols" to ("\u2764\uFE0F" to R.string.emoji_symbols),
            "flags" to ("\uD83C\uDFC1" to R.string.emoji_flags),
        )
    }

    private val dp = resources.displayMetrics.density
    private val all = Emoji.parse(context.assets.open("emoji.tsv").bufferedReader().use { it.readText() }, Paint()::hasGlyph)
    private val tones = all.flatMap { it.list }.associate { it.text to it.tones }
    private val tabs = LinearLayout(context)
    private val list = ListView(context)
    private val letters = TextView(context)
    private val handler = Handler(Looper.getMainLooper())

    /** Строка списка: заголовок группы или ряд смайликов. */
    private class Row(val title: Int, val list: List<Emoji>)

    private var rows: List<Row> = emptyList()
    private var starts: List<Int> = emptyList()
    private var columns = 0

    private val adapter = object : BaseAdapter() {
        override fun getCount() = rows.size
        override fun getItem(i: Int) = rows[i]
        override fun getItemId(i: Int) = i.toLong()
        override fun getViewTypeCount() = 2
        override fun getItemViewType(i: Int) = if (rows[i].list.isEmpty()) 0 else 1
        override fun areAllItemsEnabled() = false
        override fun isEnabled(i: Int) = false

        override fun getView(i: Int, old: View?, parent: ViewGroup): View {
            val row = rows[i]
            if (row.list.isEmpty()) return ((old as? TextView) ?: TextView(context).apply {
                setTextColor(colors.muted)
                setTextSize(TypedValue.COMPLEX_UNIT_DIP, 12f)
                setPadding((12 * dp).toInt(), (8 * dp).toInt(), 0, (4 * dp).toInt())
            }).apply { setText(row.title) }
            val line = (old as? LinearLayout) ?: LinearLayout(context).apply {
                setPadding((4 * dp).toInt(), 0, (4 * dp).toInt(), 0)
            }
            while (line.childCount < columns) line.addView(Cell(), LayoutParams(0, (42 * dp).toInt(), 1f))
            for (n in 0 until line.childCount) {
                val cell = line.getChildAt(n) as Cell
                cell.visibility = if (n < columns) VISIBLE else GONE
                cell.bind(row.list.getOrNull(n))
            }
            return line
        }
    }

    init {
        orientation = VERTICAL
        isClickable = true
        list.divider = null
        list.selector = context.getDrawable(android.R.color.transparent)
        list.isVerticalScrollBarEnabled = false
        list.adapter = adapter
        list.setOnScrollListener(object : AbsListView.OnScrollListener {
            override fun onScrollStateChanged(view: AbsListView, state: Int) = Unit
            override fun onScroll(view: AbsListView, first: Int, visible: Int, total: Int) = mark(starts.indexOfLast { it <= first })
        })
        addView(tabs, LayoutParams(LayoutParams.MATCH_PARENT, (42 * dp).toInt()))
        addView(list, LayoutParams(LayoutParams.MATCH_PARENT, 0, 1f))
        val bar = LinearLayout(context)
        letters.gravity = Gravity.CENTER
        letters.setTextColor(colors.text)
        letters.contentDescription = context.getString(R.string.key_letters)
        letters.setOnClickListener { listener.onClose() }
        bar.addView(letters, LayoutParams((72 * dp).toInt(), LayoutParams.MATCH_PARENT))
        bar.addView(View(context), LayoutParams(0, LayoutParams.MATCH_PARENT, 1f))
        bar.addView(DeleteKey(), LayoutParams((72 * dp).toInt(), LayoutParams.MATCH_PARENT))
        addView(bar, LayoutParams(LayoutParams.MATCH_PARENT, (44 * dp).toInt()))
    }

    /** `title`: чем вернуться к буквам. Недавние обновляются при открытии, чтобы смайлики не прыгали под пальцем. */
    fun open(title: String) {
        letters.text = title
        letters.typeface = if (Script.isBalinese(title)) colors.aksara else android.graphics.Typeface.DEFAULT
        letters.setTextSize(TypedValue.COMPLEX_UNIT_DIP, 16f)
        fill()
        list.setSelection(0)
    }

    override fun onSizeChanged(w: Int, h: Int, oldw: Int, oldh: Int) {
        super.onSizeChanged(w, h, oldw, oldh)
        if (w != oldw) post(::fill)
    }

    private fun fill() {
        if (width == 0) return
        columns = (width / (44 * dp)).toInt().coerceIn(6, 16)
        val recent = listener.recentEmoji.map { Emoji(it, tones[it].orEmpty()) }
        val groups = listOf(Emoji.Group("recent", recent)).filter { it.list.isNotEmpty() } + all
        val filled = mutableListOf<Row>()
        starts = groups.map { group ->
            filled.size.also {
                filled += Row(TITLES.getValue(group.id).second, emptyList())
                group.list.chunked(columns).mapTo(filled) { Row(0, it) }
            }
        }
        rows = filled
        tabs.removeAllViews()
        groups.forEachIndexed { i, group -> tabs.addView(tab(group.id, i), LayoutParams(0, LayoutParams.MATCH_PARENT, 1f)) }
        adapter.notifyDataSetChanged()
        mark(0)
    }

    private fun tab(id: String, i: Int) = TextView(context).apply {
        val (icon, title) = TITLES.getValue(id)
        text = icon
        gravity = Gravity.CENTER
        setTextSize(TypedValue.COMPLEX_UNIT_DIP, 18f)
        contentDescription = context.getString(title)
        setOnClickListener {
            list.setSelection(starts[i])
            mark(i)
        }
    }

    private fun mark(current: Int) {
        for (i in 0 until tabs.childCount) {
            val tab = tabs.getChildAt(i) as TextView
            if (tab.isSelected == (i == current) && tab.tag != null) continue
            tab.tag = true
            tab.isSelected = i == current
            // Невыбранные серые, как значки системной клавиатуры.
            tab.alpha = if (i == current) 1f else 0.55f
            tab.setLayerType(LAYER_TYPE_HARDWARE, Paint().apply {
                if (i != current) colorFilter = ColorMatrixColorFilter(ColorMatrix().apply { setSaturation(0f) })
            })
        }
    }

    private fun insert(text: String) {
        listener.recentEmoji = Emoji.recent(listener.recentEmoji, text)
        listener.onText(text)
    }

    override fun onDetachedFromWindow() {
        handler.removeCallbacksAndMessages(null)
        super.onDetachedFromWindow()
    }

    /** Нажатие вставляет, удержание открывает цвета кожи: палец выбирает, отпускание вставляет. */
    private inner class Cell : TextView(context) {
        private var emoji: Emoji? = null
        private var items: List<String> = emptyList()
        private var boxes: List<RectF> = emptyList()
        private var picked = 0

        init {
            gravity = Gravity.CENTER
            includeFontPadding = false
            setTextSize(TypedValue.COMPLEX_UNIT_DIP, 28f)
            setTextColor(colors.text)
            val pressed = TypedValue().also { context.theme.resolveAttribute(android.R.attr.selectableItemBackgroundBorderless, it, true) }
            setBackgroundResource(pressed.resourceId)
            setOnClickListener {
                performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
                emoji?.let { insert(it.text) }
            }
            setOnLongClickListener { openTones() }
        }

        fun bind(value: Emoji?) {
            emoji = value
            text = value?.text ?: ""
            isClickable = value != null
            isLongClickable = value?.tones?.isNotEmpty() == true
        }

        private fun openTones(): Boolean {
            val e = emoji ?: return false
            items = listOf(e.text) + e.tones
            val right = left + width / 2 > (parent as View).width / 2
            if (right) items = items.reversed()
            picked = if (right) items.lastIndex else 0
            boxes = listener.showTones(this, items, picked)
            parent.requestDisallowInterceptTouchEvent(true)
            return true
        }

        @SuppressLint("ClickableViewAccessibility")
        override fun onTouchEvent(e: MotionEvent): Boolean {
            if (items.isEmpty()) return super.onTouchEvent(e)
            when (e.actionMasked) {
                MotionEvent.ACTION_MOVE -> {
                    val x = left + (parent as View).left + e.x
                    val next = boxes.indexOfFirst { x < it.right }.let { if (it < 0) items.lastIndex else it }
                    if (next != picked) {
                        picked = next
                        listener.showTones(this, items, picked)
                    }
                }
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                    val text = items[picked]
                    items = emptyList()
                    listener.hideTones()
                    if (e.actionMasked == MotionEvent.ACTION_UP) insert(text)
                    // Кнопка должна забыть нажатие, иначе останется подсвеченной.
                    super.onTouchEvent(MotionEvent.obtain(e).apply { action = MotionEvent.ACTION_CANCEL })
                }
            }
            return true
        }
    }

    private inner class DeleteKey : View(context) {
        private val stroke = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            style = Paint.Style.STROKE
            strokeWidth = 1.8f * dp
            strokeCap = Paint.Cap.ROUND
            strokeJoin = Paint.Join.ROUND
            color = colors.text
        }

        init {
            contentDescription = context.getString(R.string.key_backspace)
            isClickable = true
            setOnClickListener { listener.onAction(Layout.Action.BACKSPACE) }
        }

        override fun onDraw(canvas: android.graphics.Canvas) =
            canvas.drawPath(Icons.backspace(width / 2f, height / 2f, dp), stroke)

        private fun repeat(delay: Long) {
            handler.postDelayed({
                listener.onAction(Layout.Action.BACKSPACE)
                repeat(60)
            }, delay)
        }

        @SuppressLint("ClickableViewAccessibility")
        override fun onTouchEvent(e: MotionEvent): Boolean {
            when (e.actionMasked) {
                MotionEvent.ACTION_DOWN -> {
                    performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
                    listener.onAction(Layout.Action.BACKSPACE)
                    repeat(ViewConfiguration.getLongPressTimeout().toLong())
                }
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> handler.removeCallbacksAndMessages(null)
            }
            return true
        }
    }
}

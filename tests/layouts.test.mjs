import test from 'node:test'
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'

const read = p => readFileSync(new URL(`../${p}`, import.meta.url), 'utf8')
const load = id => JSON.parse(read(`layouts/${id}.json`))

const codes = { AD: 'qwertyuiop', AC: "asdfghjkl;'", AB: 'zxcvbnm,./' }
const xkb = {}
const all = new Set()
for (const [, code, list] of read('references/bali.xkb').matchAll(/key <(\w+)>.*?\[ ([^\]]*)\]/g)) {
  const level = list.split(',').map(x => x.trim()).map(x => (/^U[0-9A-F]{4}$/.test(x) ? String.fromCodePoint(parseInt(x.slice(1), 16)) : null))
  level.filter(Boolean).forEach(c => all.add(c))
  const name = codes[code.slice(0, 2)]?.[Number(code.slice(2)) - 1]
  if (name) xkb[name] = level
}

test('буквенные клавиши совпадают с компьютерной раскладкой', () => {
  const { layers } = load('qwerty')
  for (const [layer, level] of [['base', 0], ['shift', 1]]) {
    const letters = layers[layer].flat().filter(k => /^[a-z]$/.test(k.h ?? ''))
    assert.equal(letters.length, 26)
    for (const k of letters) assert.equal(k.t, xkb[k.h][level], `${layer} ${k.h}`)
  }
})

test('все знаки компьютерной раскладки достижимы', () => {
  assert.equal(all.size, 100)
  const have = new Set(Object.values(load('qwerty').layers).flat(2).flatMap(k => [k.t, ...(k.l ?? [])]))
  assert.deepEqual([...all].filter(c => !have.has(c)).map(c => c.codePointAt(0).toString(16)), [])
})

for (const id of ['latin', 'qwerty']) {
  test(`${id}: слои связаны и у каждой клавиши есть смысл`, () => {
    const { layers } = load(id)
    for (const rows of Object.values(layers)) {
      assert.equal(rows.length, 4)
      for (const k of rows.flat()) {
        assert.ok(k.t || k.a)
        if (k.a === 'layer') assert.ok(layers[k.v], k.v)
        if (k.l) assert.equal(new Set(k.l).size, k.l.length)
      }
      for (const a of ['backspace', 'space', 'enter', 'next']) assert.ok(rows.flat().some(k => k.a === a), a)
    }
  })
}

test('обычные символы телефона есть в обеих клавиатурах', () => {
  const usual = [...'1234567890-/:;()&@".,?!\'[]{}#%^*+=_\\|~<>€£¥$•', 'Rp']
  for (const id of ['latin', 'qwerty']) {
    const { layers } = load(id)
    const have = new Set(['num', 'arabic', 'sym'].flatMap(n => (layers[n] ?? []).flat()).flatMap(k => [k.t, ...(k.l ?? [])]))
    assert.deepEqual(usual.filter(c => !have.has(c)), [], id)
    for (const rows of Object.values(layers)) assert.ok(rows[3].some(k => k.a === 'emoji'), id)
  }
})

test('список смайликов читается', () => {
  const rows = read('data/emoji/emoji.tsv').split('\n').filter(Boolean).map(l => l.split('\t'))
  assert.ok(rows.length > 1800)
  assert.deepEqual([...new Set(rows.map(r => r[0]))], ['people', 'nature', 'food', 'activity', 'travel', 'objects', 'symbols', 'flags'])
  for (const [, version, text, tones] of rows) {
    assert.ok(Number(version) > 0 && text)
    assert.ok(tones === '' || tones.split(' ').length === 5, text)
  }
  assert.equal(new Set(rows.map(r => r[2])).size, rows.length)
})

test('у каждой буквы и знака есть своя подпись звука', () => {
  const sounds = JSON.parse(read('layouts/sounds.json'))
  const letters = [...all].filter(c => /[\u1B00-\u1B4C]/.test(c))
  assert.deepEqual(letters.filter(c => !sounds[c]), [])
  assert.equal(Object.keys(sounds).length, letters.length)
  // Похожие буквы должны различаться, иначе подпись бесполезна.
  const labels = Object.values(sounds)
  assert.deepEqual(labels.filter((l, i) => labels.indexOf(l) !== i), [])
  assert.ok(labels.every(l => l === l.normalize('NFC')))
})

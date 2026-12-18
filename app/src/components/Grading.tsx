import { useRef, useState } from 'react'
import { DEFAULT_RECIPE, type Recipe } from '../lib/types'
import { useDevelop } from '../lib/develop'
import { Panel } from './Primitives'
import { SliderRow } from './SliderRow'
import { applyHarmony, BASE_COLOURS, HARMONIES, harmonyHues, type HarmonyId } from '../lib/harmony'

type Grading = Recipe['grading']
type WheelKey = 'shadows' | 'midtones' | 'highlights' | 'global'
type WheelValue = Grading['shadows']

const WHEELS: { key: WheelKey; name: string }[] = [
  { key: 'shadows', name: 'Shadows' },
  { key: 'midtones', name: 'Midtones' },
  { key: 'highlights', name: 'Highlights' },
  { key: 'global', name: 'Global' },
]

const store = () => useDevelop.getState()
const grading = (): Grading => store().recipe.grading ?? DEFAULT_RECIPE.grading
const isZero = (g: Grading) => (['shadows', 'midtones', 'highlights', 'global'] as WheelKey[]).every((k) => g[k].sat === 0 && g[k].lum === 0)

/** A point on the wheel: its angle is the hue and its distance from the middle is how much colour (0 at the middle, 100 at the rim). */
export function wheelPoint(hue: number, sat: number): [number, number] {
  const a = ((hue - 90) * Math.PI) / 180 // the hue starts at the top
  const r = (sat / 100) * 50
  return [50 + r * Math.cos(a), 50 + r * Math.sin(a)]
}

/** The hue and colour amount for a pointer at (x, y) on a 100 x 100 wheel. */
export function wheelValue(x: number, y: number): { hue: number; sat: number } {
  const dx = x - 50
  const dy = y - 50
  let hue = (Math.atan2(dy, dx) * 180) / Math.PI + 90
  if (hue < 0) hue += 360
  return { hue: Math.round(hue % 360), sat: Math.round(Math.min(100, (Math.hypot(dx, dy) / 50) * 100)) }
}

function ColourWheel({ k, name, value }: { k: WheelKey; name: string; value: WheelValue }) {
  const box = useRef<HTMLDivElement>(null)
  const dragging = useRef(false)
  const set = (patch: Partial<WheelValue>) => store().live({ grading: { ...grading(), [k]: { ...grading()[k], ...patch } } })
  const commit = () => void store().commit({ label: `Colour grading: ${name.toLowerCase()}`, deltaText: null, valueText: `${Math.round(grading()[k].hue)}°, ${Math.round(grading()[k].sat)}` })
  const at = (e: React.PointerEvent) => {
    const r = box.current!.getBoundingClientRect()
    const v = wheelValue(((e.clientX - r.left) / r.width) * 100, ((e.clientY - r.top) / r.height) * 100)
    set(v)
  }
  const [px, py] = wheelPoint(value.hue, value.sat)
  return (
    <div
      ref={box}
      className="grade-wheel"
      role="group"
      aria-label={`${name} colour wheel. Drag the dot: the angle is the colour, the distance from the middle is how much.`}
      onPointerDown={(e) => {
        if (e.button !== 0) return
        dragging.current = true
        e.currentTarget.setPointerCapture(e.pointerId)
        at(e)
      }}
      onPointerMove={(e) => dragging.current && at(e)}
      onPointerUp={() => {
        if (!dragging.current) return
        dragging.current = false
        commit()
      }}
      onDoubleClick={() => {
        set({ sat: 0 })
        commit()
      }}
    >
      <span className="grade-dot" style={{ left: `${px}%`, top: `${py}%` }} />
    </div>
  )
}

/** The colours a rule would use, as dots, so the person sees what a rule does before choosing it. */
function RuleDots({ id, base }: { id: HarmonyId; base: number }) {
  const hues = harmonyHues(id, base).filter((h): h is number => h !== null)
  return (
    <span className="rule-dots" aria-hidden>
      {hues.map((h, i) => (
        <span key={i} style={{ background: `hsl(${h} 70% 50%)` }} />
      ))}
    </span>
  )
}

/**
 * Colour rules: pick a rule (opposites 180° apart, neighbours, a triangle...), a base colour and how strong; the wheels below are set to match
 * in one step. They stay free to move by hand afterwards.
 */
function RulesGroup() {
  const [rule, setRule] = useState<HarmonyId | null>(null)
  const [base, setBase] = useState(200)
  const [strength, setStrength] = useState(40)
  const run = (id: HarmonyId, b: number, s: number, commit: boolean, label: string) => {
    const g = applyHarmony(id, b, s, grading())
    if (commit) void store().setAndCommit({ grading: g }, { label, deltaText: null, valueText: `${Math.round(b)}°, ${Math.round(s)}` })
    else store().live({ grading: g })
  }
  const note = HARMONIES.find((h) => h.id === rule)?.note
  return (
    <fieldset className="sgroup" aria-label="Colour rules">
      <legend>Colour rules</legend>
      <div className="row" role="group" aria-label="Colour rule">
        {HARMONIES.map((h) => (
          <button
            key={h.id}
            type="button"
            className="btn sm"
            aria-pressed={rule === h.id}
            title={h.note}
            onClick={() => {
              setRule(h.id)
              run(h.id, base, strength, true, `Colour rule: ${h.label}`)
            }}
          >
            <RuleDots id={h.id} base={base} /> {h.label}
          </button>
        ))}
      </div>
      <div className="row" role="group" aria-label="Base colour">
        {BASE_COLOURS.map((c) => (
          <button
            key={c.label}
            type="button"
            className="btn sm"
            aria-pressed={rule !== null && Math.round(base) === c.hue}
            title={`Start from ${c.label.toLowerCase()}`}
            disabled={rule === null}
            onClick={() => {
              setBase(c.hue)
              if (rule) run(rule, c.hue, strength, true, `Colour rule: ${c.label.toLowerCase()} base`)
            }}
          >
            <span className="rule-dots" aria-hidden>
              <span style={{ background: `hsl(${c.hue} 70% 50%)` }} />
            </span>{" "}
            {c.label}
          </button>
        ))}
      </div>
      <SliderRow
        id="sl-rule-base"
        label="Base colour"
        value={base}
        min={0}
        max={360}
        step={1}
        digits={0}
        onLive={(v) => {
          setBase(v)
          if (rule) run(rule, v, strength, false, "")
        }}
        onCommit={() => rule && run(rule, base, strength, true, "Colour rule: base colour")}
        onReset={() => setBase(200)}
      />
      <SliderRow
        id="sl-rule-strength"
        label="Rule strength"
        value={strength}
        min={0}
        max={100}
        step={1}
        digits={0}
        onLive={(v) => {
          setStrength(v)
          if (rule) run(rule, base, v, false, "")
        }}
        onCommit={() => rule && run(rule, base, strength, true, "Colour rule: strength")}
        onReset={() => setStrength(40)}
      />
      <p className="hint">{note ?? "Choose a rule to set the wheels from a base colour. You can still move every wheel by hand afterwards."}</p>
    </fieldset>
  )
}

/**
 * Colour grading: a wheel for the shadows, midtones and highlights and one for the whole picture. Drag a wheel's dot to pick a colour; the Hue,
 * Saturation and Luminance sliders say the same in numbers. Blending and Balance share the tones between the regions.
 */
export function GradingPanel() {
  const g = useDevelop((s) => s.recipe.grading ?? DEFAULT_RECIPE.grading)
  const sliders = (k: WheelKey, name: string) => {
    const w = g[k]
    const row = (field: 'hue' | 'sat' | 'lum', label: string, min: number, max: number) => (
      <SliderRow
        key={`${k}-${field}`}
        id={`sl-grade-${k}-${field}`}
        label={`${name} ${label}`}
        value={w[field]}
        min={min}
        max={max}
        step={1}
        digits={0}
        onLive={(v) => store().live({ grading: { ...grading(), [k]: { ...grading()[k], [field]: v } } })}
        onCommit={() => void store().commit({ label: `Colour grading: ${name.toLowerCase()} ${label.toLowerCase()}`, deltaText: null, valueText: String(Math.round(grading()[k][field])) })}
        onReset={() => void store().setAndCommit({ grading: { ...grading(), [k]: { ...grading()[k], [field]: 0 } } }, { label: `Reset ${name.toLowerCase()} ${label.toLowerCase()}`, deltaText: null, valueText: null })}
      />
    )
    return (
      <fieldset className="sgroup" key={k}>
        <legend>{name}</legend>
        <ColourWheel k={k} name={name} value={w} />
        {row('hue', 'hue', 0, 360)}
        {row('sat', 'colour', 0, 100)}
        {row('lum', 'brightness', -100, 100)}
      </fieldset>
    )
  }
  const shared = (field: 'blending' | 'balance', label: string, min: number, max: number, neutral: number) => (
    <SliderRow
      key={field}
      id={`sl-grade-${field}`}
      label={label}
      value={g[field]}
      min={min}
      max={max}
      step={1}
      digits={0}
      neutral={neutral}
      onLive={(v) => store().live({ grading: { ...grading(), [field]: v } })}
      onCommit={() => void store().commit({ label: `Colour grading: ${label.toLowerCase()}`, deltaText: null, valueText: String(Math.round(grading()[field])) })}
      onReset={() => void store().setAndCommit({ grading: { ...grading(), [field]: neutral } }, { label: `Reset ${label.toLowerCase()}`, deltaText: null, valueText: null })}
    />
  )
  return (
    <Panel
      title="Colour grading"
      defaultOpen={false}
      action={
        <button type="button" className="btn sm ghost" disabled={isZero(g) && g.blending === 50 && g.balance === 0} onClick={() => void store().setAndCommit({ grading: DEFAULT_RECIPE.grading }, { label: 'Reset colour grading', deltaText: null, valueText: null })}>
          Reset
        </button>
      }
    >
      <RulesGroup />
      {WHEELS.map((w) => sliders(w.key, w.name))}
      {shared('blending', 'Blending', 0, 100, 50)}
      {shared('balance', 'Balance', -100, 100, 0)}
      <p className="hint">Drag a dot to tint that part of the tones. Double-click a wheel to take its colour away.</p>
    </Panel>
  )
}

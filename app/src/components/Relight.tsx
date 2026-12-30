import { useEffect, useRef, useState } from 'react'
import { api } from '../lib/api'
import { DEFAULT_RECIPE, useDevelop } from '../lib/develop'
import type { Relight, RelightLight } from '../lib/types'
import type { Box } from './Masks'
import { Panel } from './Primitives'
import { SliderRow } from './SliderRow'

const store = () => useDevelop.getState()
const MAX_LIGHTS = 4
const NEW_LIGHT: RelightLight = { x: 0.5, y: 0.35, height: 0.5, size: 0.6, brightness: 50, colour: [255, 244, 224], depth: 0 }

const hex = (c: [number, number, number]) => `#${c.map((v) => v.toString(16).padStart(2, '0')).join('')}`
const fromHex = (h: string): [number, number, number] => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16)) as [number, number, number]

type Field = { key: 'x' | 'y' | 'height' | 'size' | 'brightness' | 'depth'; label: string; min: number; max: number; step: number; digits: number; scale?: number }
const FIELDS: Field[] = [
  { key: 'brightness', label: 'Brightness', min: -100, max: 100, step: 1, digits: 0 },
  { key: 'x', label: 'Across', min: 0, max: 100, step: 1, digits: 0, scale: 100 },
  { key: 'y', label: 'Down', min: 0, max: 100, step: 1, digits: 0, scale: 100 },
  { key: 'height', label: 'Height', min: 5, max: 200, step: 1, digits: 0, scale: 100 },
  { key: 'size', label: 'Reach', min: 5, max: 300, step: 1, digits: 0, scale: 100 },
  // where the light stands in the depth of the picture: low lights the background, high lights what is near. Only with a depth measurement.
  { key: 'depth', label: 'Depth', min: 0, max: 100, step: 1, digits: 0, scale: 100 },
]

function LightControls({ index, light, hasDepth }: { index: number; light: RelightLight; hasDepth: boolean }) {
  const set = (patch: Partial<RelightLight>) => {
    const r = store().recipe.relight
    store().live({ relight: { ...r, lights: r.lights.map((l, i) => (i === index ? { ...l, ...patch } : l)) } })
  }
  const done = (label: string) => void store().commit({ label: `Light ${index + 1}: ${label}`, deltaText: null, valueText: null })
  return (
    <fieldset className="sgroup">
      <legend>Light {index + 1}</legend>
      {FIELDS.filter((f) => f.key !== 'depth' || hasDepth).map((f) => {
        const k = f.scale ?? 1
        return (
          <SliderRow
            key={f.key}
            id={`sl-light-${index}-${f.key}`}
            label={f.label}
            value={Math.round((light[f.key] ?? NEW_LIGHT[f.key] ?? 0) * k)}
            min={f.min}
            max={f.max}
            step={f.step}
            digits={f.digits}
            onLive={(v) => set({ [f.key]: v / k })}
            onCommit={() => done(f.label.toLowerCase())}
            onReset={() => {
              set({ [f.key]: NEW_LIGHT[f.key] })
              done(f.label.toLowerCase())
            }}
          />
        )
      })}
      <div className="field-row">
        <label className="lbl" htmlFor={`light-colour-${index}`}>
          Colour
        </label>
        <input id={`light-colour-${index}`} type="color" value={hex(light.colour)} onChange={(e) => set({ colour: fromHex(e.target.value) })} onBlur={() => done('colour')} />
        <button
          type="button"
          className="btn sm"
          onClick={() => {
            const r = store().recipe.relight
            store().live({ relight: { ...r, lights: r.lights.filter((_, i) => i !== index) } })
            done('removed')
          }}
        >
          Remove light {index + 1}
        </button>
      </div>
    </fieldset>
  )
}

/** One handle per light on the photo: drag it to place the light, or use the arrow keys. The ring shows how far it reaches. */
export function RelightOverlay({ box }: { box: Box }) {
  const lights = useDevelop((s) => s.recipe.relight?.lights ?? [])
  const svg = useRef<SVGSVGElement>(null)
  const drag = useRef<number | null>(null)
  const { w, h } = box
  const long = Math.max(w, h)
  const place = (i: number, x: number, y: number) => {
    const r = store().recipe.relight
    store().live({ relight: { ...r, lights: r.lights.map((l, k) => (k === i ? { ...l, x: Math.min(1, Math.max(0, x)), y: Math.min(1, Math.max(0, y)) } : l)) } })
  }
  const at = (e: { clientX: number; clientY: number }): [number, number] => {
    const r = svg.current!.getBoundingClientRect()
    return [(e.clientX - r.left) / r.width, (e.clientY - r.top) / r.height]
  }
  const done = (i: number) => void store().commit({ label: `Light ${i + 1}: move`, deltaText: null, valueText: null })
  return (
    <svg
      ref={svg}
      className="mask-layer spot-layer"
      style={{ left: box.left, top: box.top, width: w, height: h }}
      viewBox={`0 0 ${w} ${h}`}
      role="group"
      aria-label="Lights on the photo"
      onPointerMove={(e) => {
        if (drag.current !== null) place(drag.current, ...at(e))
      }}
      onPointerUp={() => {
        if (drag.current === null) return
        const i = drag.current
        drag.current = null
        done(i)
      }}
      onPointerCancel={() => (drag.current = null)}
    >
      {lights.map((l, i) => (
        <g key={i}>
          <circle className="spot-ring faint" cx={l.x * w} cy={l.y * h} r={Math.max(l.size * long, 6)} />
          <circle
            className="mask-dot"
            cx={l.x * w}
            cy={l.y * h}
            r={7}
            fill={hex(l.colour)}
            tabIndex={0}
            role="button"
            aria-label={`Light ${i + 1}: position`}
            onPointerDown={(e) => {
              if (e.button !== 0) return
              e.stopPropagation() // a drag on a light is not a click on the picture
              drag.current = i
              svg.current!.setPointerCapture(e.pointerId)
            }}
            onKeyDown={(e) => {
              const step = e.shiftKey ? 0.05 : 0.01
              const moves: Record<string, [number, number]> = { ArrowLeft: [-step, 0], ArrowRight: [step, 0], ArrowUp: [0, -step], ArrowDown: [0, step] }
              const m = moves[e.key]
              if (!m) return
              e.preventDefault()
              e.stopPropagation() // the arrow keys also step to the next photo; here they belong to the light
              place(i, l.x + m[0], l.y + m[1])
              done(i)
            }}
          />
          <text x={l.x * w + 11} y={l.y * h - 9} className="mask-label" aria-hidden>
            {i + 1}
          </text>
        </g>
      ))}
    </svg>
  )
}

/** Measure how far away each part of the picture is, so the lights can shape it. Throws what went wrong. Shared by the panel and the palette. */
export async function measureRelightDepth() {
  const { photoId, recipe } = store()
  if (photoId === null) return
  const { map } = await api().maskDepth(photoId, recipe)
  const s = store()
  if (s.photoId !== photoId) return
  s.live({ relight: { ...s.recipe.relight, depth: map } })
  await s.commit({ label: 'Relight: measure depth', deltaText: null, valueText: null })
}

/** One more light at the usual starting place: the same as the panel's "Add a light", for the command palette. */
export function addRelightLight() {
  const s = useDevelop.getState()
  const relight = s.recipe.relight ?? DEFAULT_RECIPE.relight
  if (relight.lights.length >= MAX_LIGHTS) return
  s.live({ relight: { ...relight, lights: [...relight.lights, { ...NEW_LIGHT }] } })
  void s.commit({ label: 'Relight: add a light', deltaText: null, valueText: null })
}

export function RelightPanel() {
  const relight = useDevelop((s) => s.recipe.relight) ?? DEFAULT_RECIPE.relight
  const photoId = useDevelop((s) => s.photoId)
  const [busy, setBusy] = useState(false)
  const [problem, setProblem] = useState<string | null>(null)
  // the depth model takes a few seconds to load the first time: start it now, while the lights are being set up
  useEffect(() => {
    void api().warmModels(true, false).catch(() => {})
  }, [])
  const change = (next: Relight, label: string) => {
    store().live({ relight: next })
    void store().commit({ label, deltaText: null, valueText: null })
  }
  const measure = async () => {
    if (photoId === null) return
    setBusy(true)
    setProblem(null)
    try {
      await measureRelightDepth()
    } catch (e) {
      setProblem(String(e))
    } finally {
      setBusy(false)
    }
  }
  return (
    <Panel title="Relight">
      <p className="hint">Add virtual lights after the photo was taken. A light brightens what faces it and is near it; a negative brightness darkens. It shades the picture and cannot cast shadows from objects.</p>
      <div className="row">
        <button type="button" className="btn sm" disabled={relight.lights.length >= MAX_LIGHTS} onClick={() => change({ ...relight, lights: [...relight.lights, { ...NEW_LIGHT }] }, 'Relight: add a light')}>
          Add a light
        </button>
        <button type="button" className="btn sm" disabled={busy || photoId === null} aria-busy={busy} title="Measure how far away each part of the picture is, so lights can shape it like a surface in space" onClick={() => void measure()}>
          {relight.depth ? 'Measure depth again' : 'Measure depth'}
        </button>
        {relight.lights.length > 0 && (
          <button type="button" className="btn sm" onClick={() => change({ ...DEFAULT_RECIPE.relight, depth: relight.depth }, 'Relight: remove the lights')}>
            Remove all lights
          </button>
        )}
      </div>
      {problem && (
        <p role="alert" className="err">
          {problem}
        </p>
      )}
      {relight.depth ? (
        <SliderRow
          id="sl-relight-relief"
          label="3D shape"
          value={relight.relief}
          min={0}
          max={100}
          step={1}
          digits={0}
          onLive={(v) => store().live({ relight: { ...store().recipe.relight, relief: v } })}
          onCommit={() => void store().commit({ label: 'Relight: 3D shape', deltaText: null, valueText: null })}
          onReset={() => change({ ...store().recipe.relight, relief: 50 }, 'Relight: 3D shape')}
        />
      ) : (
        <p className="hint">Without a depth measurement the picture is treated as a flat wall, so a light makes a pool of light. Press Measure depth for a light that follows the shapes in the photo. After that each light has a Depth slider: low puts it at the background (a light low over the background lights the background and leaves the subject alone), high puts it level with what is near.</p>
      )}
      {relight.lights.map((l, i) => (
        <LightControls key={i} index={i} light={l} hasDepth={!!relight.depth} />
      ))}
    </Panel>
  )
}

export function RelightRight() {
  const ready = useDevelop((s) => s.photoId !== null && !s.loading)
  return (
    <aside className="side right" aria-label="Relight controls" aria-busy={!ready || undefined}>
      <div className="side-scroll">
        <RelightPanel />
      </div>
    </aside>
  )
}

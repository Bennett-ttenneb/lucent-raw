// Turns the Lensfun database (https://github.com/lensfun/lensfun, data/db/*.xml, CC BY-SA 3.0) into the one small JSON file the program ships:
//   node tools/make-lens-db.mjs <lensfun/data/db> app/src-tauri/resources/lensfun.json
// Kept: camera crop factors and mounts, each lens's distortion (ptlens, poly3, poly5), colour-fringe (linear, poly3) and vignetting (pa) numbers.
import fs from 'node:fs'
import path from 'node:path'

const [dir, out] = process.argv.slice(2)
const text = (s, tag) => [...s.matchAll(new RegExp(`<${tag}(?: [^>]*)?>([^<]*)</${tag}>`, 'g'))].map((m) => m[1].trim())
const attrs = (s) => Object.fromEntries([...s.matchAll(/([\w-]+)="([^"]*)"/g)].map((m) => [m[1], m[2]]))
const num = (v, d = 0) => (v === undefined || v === '' || Number.isNaN(Number(v)) ? d : Number(v))
const r = (v) => Math.round(v * 1e7) / 1e7
const aspect = (s) => { const m = /^(\d+(?:\.\d+)?):(\d+(?:\.\d+)?)$/.exec(s || ''); return m ? Number(m[1]) / Number(m[2]) : num(s, 1.5) }

const mounts = {}, cameras = [], lenses = []
for (const f of fs.readdirSync(dir).filter((f) => f.endsWith('.xml')).sort()) {
  const xml = fs.readFileSync(path.join(dir, f), 'utf8').replace(/<!--[\s\S]*?-->/g, '')
  for (const [, b] of xml.matchAll(/<mount>([\s\S]*?)<\/mount>/g)) mounts[text(b, 'name')[0]] = text(b, 'compat')
  for (const [, b] of xml.matchAll(/<camera>([\s\S]*?)<\/camera>/g)) {
    const models = text(b, 'model')
    if (models.length) cameras.push([text(b, 'maker')[0], models[models.length - 1], text(b, 'mount')[0] || '', num(text(b, 'cropfactor')[0], 1)])
  }
  for (const [, b] of xml.matchAll(/<lens>([\s\S]*?)<\/lens>/g)) {
    const cal = b.match(/<calibration[^>]*>([\s\S]*?)<\/calibration>/)?.[1] || ''
    const d = [], t = [], vAll = new Map()
    for (const [, a] of cal.matchAll(/<distortion ([^>]*?)\/?>/g)) {
      const o = attrs(a), f = num(o.focal)
      if (o.model === 'ptlens') d.push([f, 3, r(num(o.a)), r(num(o.b)), r(num(o.c))])
      else if (o.model === 'poly3') d.push([f, 3, 0, r(num(o.k1)), 0]) // poly3 is ptlens with a = 0, b = k1, c = 0
      else if (o.model === 'poly5') d.push([f, 5, r(num(o.k1)), r(num(o.k2)), 0])
    }
    for (const [, a] of cal.matchAll(/<tca ([^>]*?)\/?>/g)) {
      const o = attrs(a), f = num(o.focal)
      if (o.model === 'poly3') t.push([f, 3, r(num(o.vr, 1)), r(num(o.vb, 1)), r(num(o.cr)), r(num(o.cb)), r(num(o.br)), r(num(o.bb))])
      else if (o.model === 'linear') t.push([f, 1, r(num(o.kr, 1)), r(num(o.kb, 1)), 0, 0, 0, 0])
    }
    for (const [, a] of cal.matchAll(/<vignetting ([^>]*?)\/?>/g)) {
      const o = attrs(a)
      if (o.model !== 'pa') continue
      const key = `${num(o.focal)}|${num(o.aperture)}`, dist = num(o.distance, 1000)
      if (!vAll.has(key) || vAll.get(key).dist < dist) vAll.set(key, { dist, row: [num(o.focal), num(o.aperture), r(num(o.k1)), r(num(o.k2)), r(num(o.k3))] }) // the farthest focus is the one for ordinary photos
    }
    const v = [...vAll.values()].map((x) => x.row)
    const models = text(b, 'model')
    if (!models.length || (!d.length && !t.length && !v.length)) continue
    const lens = { k: text(b, 'maker')[0] || '', n: models[0], m: text(b, 'mount'), c: num(text(b, 'cropfactor')[0], 1), a: aspect(text(b, 'aspect-ratio')[0]) }
    const byFocal = (x, y) => x[0] - y[0]
    if (d.length) lens.d = d.sort(byFocal)
    if (t.length) lens.t = t.sort(byFocal)
    if (v.length) lens.v = v.sort((x, y) => x[0] - y[0] || x[1] - y[1])
    lenses.push(lens)
  }
}
fs.writeFileSync(out, JSON.stringify({ mounts, cameras, lenses }))
console.log(`${cameras.length} cameras, ${lenses.length} lenses, ${Object.keys(mounts).length} mounts -> ${out} (${(fs.statSync(out).size / 1024).toFixed(0)} KB)`)

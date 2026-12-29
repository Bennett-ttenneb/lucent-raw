import { describe, expect, it } from 'vitest'
import { betaNumber, RELEASES, releasesSince } from './whatsNew'

describe('what is new', () => {
  it('reads the beta number', () => {
    expect(betaNumber('0.1.0-beta25')).toBe(25)
    expect(betaNumber('0.1.0')).toBe(0)
    expect(betaNumber(null)).toBe(0)
  })
  it('lists the releases between the last version shown and this one, newest first', () => {
    expect(releasesSince('0.1.0-beta23', '0.1.0-beta25').map((r) => r.version)).toEqual(['0.1.0-beta25', '0.1.0-beta24'])
    expect(releasesSince('0.1.0-beta25', '0.1.0-beta25')).toEqual([])
    expect(releasesSince('0.1.0-beta10', '0.1.0-beta25').length).toBe(5)
  })
  it('shows only the newest release to someone with no last version, and nothing newer than the running one', () => {
    expect(releasesSince(null, '0.1.0-beta25').map((r) => r.version)).toEqual(['0.1.0-beta25'])
    expect(releasesSince(null, '0.1.0-beta23').map((r) => r.version)).toEqual(['0.1.0-beta23'])
    expect(releasesSince('0.1.0-beta1', '0.1.0-beta3')).toEqual([])
  })
  it('has every release written out and sorted newest first', () => {
    const n = RELEASES.map((r) => betaNumber(r.version))
    expect([...n].sort((a, b) => b - a)).toEqual(n)
    for (const r of RELEASES) expect(r.items.length).toBeGreaterThan(0)
  })
})

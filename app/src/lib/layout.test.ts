import { beforeEach, describe, expect, it } from 'vitest'
import { clampSide, LEFT_DEFAULT, SIDE_MAX, SIDE_MIN, useLayout } from './layout'

describe('panel layout', () => {
  beforeEach(() => {
    localStorage.clear()
    useLayout.setState({ leftW: LEFT_DEFAULT, rightW: 275, hideLeft: false, hideRight: false, hideFilm: false, hideTop: false })
  })

  it('keeps a side panel between its smallest and largest width', () => {
    expect(clampSide(10)).toBe(SIDE_MIN)
    expect(clampSide(9999)).toBe(SIDE_MAX)
    expect(clampSide(NaN)).toBe(SIDE_MIN)
    useLayout.getState().setWidth('left', 400.4)
    expect(useLayout.getState().leftW).toBe(400)
  })

  it('hides and shows each panel on its own, and Reset width puts the width back', () => {
    const l = useLayout.getState()
    l.toggle('left')
    expect(useLayout.getState().hideLeft).toBe(true)
    expect(useLayout.getState().hideRight).toBe(false)
    useLayout.getState().toggle('left')
    expect(useLayout.getState().hideLeft).toBe(false)
    useLayout.getState().setWidth('left', 450)
    useLayout.getState().resetWidth('left')
    expect(useLayout.getState().leftW).toBe(LEFT_DEFAULT)
  })

  it('hides everything at once, then shows everything', () => {
    useLayout.getState().toggle('film')
    useLayout.getState().toggleAll() // one is still showing: hide all
    expect(Object.values(useLayout.getState()).filter((v) => v === true)).toHaveLength(4)
    useLayout.getState().toggleAll()
    expect(useLayout.getState().hideTop || useLayout.getState().hideLeft || useLayout.getState().hideRight || useLayout.getState().hideFilm).toBe(false)
  })

  it('remembers the choice for next time', () => {
    useLayout.getState().toggle('right')
    useLayout.getState().setWidth('right', 380)
    const saved = JSON.parse(localStorage.getItem('lucent.layout') ?? '{}')
    expect(saved).toMatchObject({ hideRight: true, rightW: 380 })
  })
})

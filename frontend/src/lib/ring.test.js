import { describe, it, expect } from 'vitest';
import { ringSize, slotItem, frontIndex, turnTo, place } from './ring.js';

describe('merry-go-round geometry', () => {
  it('fits fewer seats on a narrow page, and never more seats than titles', () => {
    const wide = ringSize(30, 1100);
    const narrow = ringSize(30, 380);
    expect(wide.slots).toBeGreaterThan(narrow.slots);
    expect(wide.slots).toBeLessThanOrEqual(24);
    expect(narrow.slots).toBeGreaterThanOrEqual(5);
    expect(ringSize(4, 1100).slots).toBe(4);
    expect(narrow.cover).toBeLessThan(wide.cover);
  });

  it('spreads the ring to fill a wide stage', () => {
    // Side covers reach close to the stage edges: projected half-width ~ width/2.
    for (const [n, width] of [[30, 1900], [8, 1900], [30, 1100]]) {
      const { rx, rz, cover } = ringSize(n, width);
      const half = (rx * 1400) / (1400 + rz) + cover / 3;
      expect(half).toBeGreaterThan(width / 2 - 40);
      expect(half).toBeLessThanOrEqual(width / 2);
    }
  });

  it('brings every title round to the front in order', () => {
    const n = 30, m = 12;
    for (let pos = 0; pos < 3 * n; pos++) {
      const front = frontIndex(pos, n);
      expect(front).toBe(pos % n);
      // The seat in front carries the front title.
      expect(slotItem(pos % m, m, n, pos)).toBe(front);
    }
  });

  it('never shows the same title in two seats', () => {
    const n = 30, m = 12;
    for (let pos = 0; pos < n; pos += 0.25) {
      const shown = Array.from({ length: m }, (_, s) => slotItem(s, m, n, pos));
      expect(new Set(shown).size).toBe(m);
    }
  });

  it('turns the short way to a title', () => {
    expect(turnTo(2, 0, 30)).toBe(2);
    expect(turnTo(28, 0, 30)).toBe(-2);
    expect(turnTo(0, 59, 30)).toBe(60);
  });

  it('puts the front seat in front, fully lit', () => {
    const css = place(3, 12, 3, 800, 400);
    expect(css).toContain('translate3d(0.0px,0.0px,400.0px)');
    expect(css).toContain('opacity:1.000');
    expect(css).toContain('--cp-shade:0.000');
    expect(place(9, 12, 3, 800, 400)).toContain(',-400.0px)');
    expect(place(9, 12, 3, 800, 400)).toContain('--cp-shade:0.600');
  });
});

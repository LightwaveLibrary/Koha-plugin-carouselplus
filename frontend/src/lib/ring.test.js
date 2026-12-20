import { describe, it, expect } from 'vitest';
import { ringSize, slotItem, frontIndex, turnTo, place } from './ring.js';

describe('merry-go-round geometry', () => {
  it('fits fewer seats on a narrow page, and never more seats than titles', () => {
    const wide = ringSize(30, 1100);
    const narrow = ringSize(30, 380);
    expect(wide.slots).toBeGreaterThan(narrow.slots);
    expect(wide.slots).toBeLessThanOrEqual(16);
    expect(narrow.slots).toBeGreaterThanOrEqual(5);
    expect(ringSize(4, 1100).slots).toBe(4);
    expect(narrow.cover).toBeLessThan(wide.cover);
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
    const css = place(3, 12, 3, 500);
    expect(css).toContain('rotateY(0.00deg)');
    expect(css).toContain('opacity:1.000');
    expect(css).toContain('--cp-shade:0.000');
    expect(place(9, 12, 3, 500)).toContain('rotateY(180.00deg)');
  });
});

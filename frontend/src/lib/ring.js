// Geometry for the merry-go-round layout: covers ride on a ring that turns around
// a vertical axis, all facing the viewer, the far side smaller and darker.
//
// The ring is an ellipse: as wide as the stage, so the side covers reach its
// edges, but only so deep that the far side stays readable.
//
// The ring has a fixed number of seats ("slots"), as many as fit the page. With
// more titles than seats, a seat takes the next title while it passes behind the
// ring, so every title comes round to the front in turn.
//
// The ring's turn is `pos`, counted in seats: pos 0 has seat 0 in front, pos 1
// has seat 1 in front, and pos 30 (with 30 titles) is back where it started.

export const PERSPECTIVE = 1400; // px, the viewer's distance from the front cover
const GAP = 24; // px between neighbouring covers at the front
const MIN_SLOTS = 5;
const MAX_SLOTS = 24;

const mod = (a, n) => ((a % n) + n) % n;

// Folds a turn into (-n/2, n/2], the short way round.
function fold(a, n) {
  const x = mod(a, n);
  return x > n / 2 ? x - n : x;
}

/**
 * Size of the ring for `n` titles on a stage `width` px wide: cover height, number
 * of seats, the ring's half-width `rx` and half-depth `rz` (px), and its tilt in
 * degrees.
 */
export function ringSize(n, width, maxCover = 260) {
  const w0 = Math.max(width, 240);
  // 30% of the width on small screens, 220 px on most, a little larger on very wide ones.
  const cover = Math.round(Math.max(110, Math.min(maxCover, w0 * 0.3, 220 + Math.max(0, w0 - 1300) * 0.07)));
  const w = (cover * 2) / 3;
  const half = w0 / 2 - 12 - w / 2; // how far from the centre a side cover may stand
  // Depth first (a side cover sits rz back, so it shows at P/(P+rz) of its size),
  // then the width that puts the side covers at the stage's edges at that depth.
  const rz = Math.max(w, Math.min(half * 0.5, 520));
  const rx = Math.max(w, (half * (PERSPECTIVE + rz)) / PERSPECTIVE);
  const fits = Math.floor((2 * Math.PI * rx) / (w + GAP));
  const slots = Math.max(Math.min(n, MAX_SLOTS, fits), Math.min(n, MIN_SLOTS), 1);
  // Tip the ring towards the viewer just enough that the far side shows about a
  // third of a cover above the near side.
  const rise = cover * 0.35;
  const sin = Math.min(0.35, (rise * (PERSPECTIVE + 2 * rz)) / (2 * rz * PERSPECTIVE));
  const tilt = (Math.asin(sin) * 180) / Math.PI;
  return { cover, slots, rx, rz, tilt };
}

/** The title (0..n-1) riding in seat `s` of `m` when the ring is at `pos`. */
export function slotItem(s, m, n, pos) {
  const q = s + m * Math.round((pos - s) / m);
  return mod(q, n);
}

/** The title nearest the front at `pos`. */
export function frontIndex(pos, n) {
  return n ? mod(Math.round(pos), n) : 0;
}

/** The turn, near `pos`, that brings title `i` of `n` to the front. */
export function turnTo(i, pos, n) {
  return pos + fold(i - pos, n);
}

/**
 * CSS for seat `s` of `m` at turn `pos`, on a ring `rx` px wide and `rz` px deep
 * (each a half). `bob` lifts the cover by that many px, the way carousel horses
 * ride up and down.
 */
export function place(s, m, pos, rx, rz, bob = 0) {
  const rad = ((fold(s - pos, m) * 360) / m) * (Math.PI / 180);
  const facing = (Math.cos(rad) + 1) / 2; // 1 at the front, 0 at the back
  const x = Math.sin(rad) * rx;
  const z = Math.cos(rad) * rz;
  // Covers face the viewer, turned a little with the ring so the sides show some angle.
  const turn = -Math.sin(rad) * 30;
  return (
    `transform:translate3d(${x.toFixed(1)}px,${bob.toFixed(1)}px,${z.toFixed(1)}px) rotateY(${turn.toFixed(2)}deg);` +
    `opacity:${Math.min(1, 0.2 + facing * 1.6).toFixed(3)};--cp-shade:${((1 - facing) * 0.6).toFixed(3)};z-index:${Math.round(facing * 100)}`
  );
}

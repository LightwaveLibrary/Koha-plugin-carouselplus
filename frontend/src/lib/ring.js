// Geometry for the merry-go-round layout: covers ride on a ring that turns around
// a vertical axis, all facing the viewer, the far side smaller and darker.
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
const MAX_SLOTS = 16;

const mod = (a, n) => ((a % n) + n) % n;

// Folds a turn into (-n/2, n/2], the short way round.
function fold(a, n) {
  const x = mod(a, n);
  return x > n / 2 ? x - n : x;
}

// The radius whose side covers land `x` px from the centre of the stage.
function fitRadius(x) {
  if (x <= 0) return 0;
  return x >= PERSPECTIVE ? 1e6 : (x * PERSPECTIVE) / (PERSPECTIVE - x);
}

/**
 * Cover height, ring radius and number of seats for `n` titles on a stage
 * `width` px wide. Covers are at most `maxCover` px tall.
 */
export function ringSize(n, width, maxCover = 220) {
  const w0 = Math.max(width, 240);
  const cover = Math.round(Math.max(110, Math.min(maxCover, w0 * 0.3)));
  const w = (cover * 2) / 3;
  const roomy = fitRadius(w0 / 2 - 12 - w / 2);
  const fits = Math.floor((2 * Math.PI * roomy) / (w + GAP));
  const slots = Math.max(Math.min(n, MAX_SLOTS, fits), Math.min(n, MIN_SLOTS), 1);
  const natural = slots > 1 ? (w + GAP) / (2 * Math.sin(Math.PI / slots)) : 0;
  return { cover, slots, radius: Math.max(natural, w * 0.9) };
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
 * CSS for seat `s` of `m` on a ring of `radius` px at turn `pos`. `bob` lifts the
 * cover by that many px, the way carousel horses ride up and down.
 */
export function place(s, m, pos, radius, bob = 0) {
  const a = (fold(s - pos, m) * 360) / m;
  const facing = (Math.cos((a * Math.PI) / 180) + 1) / 2; // 1 at the front, 0 at the back
  // Each cover turns most of the way back towards the viewer, so the side ones
  // show a little angle and none shows its back.
  const turn = -a * 0.75;
  return (
    `transform:rotateY(${a.toFixed(2)}deg) translateZ(${radius.toFixed(1)}px) rotateY(${turn.toFixed(2)}deg) translateY(${bob.toFixed(1)}px);` +
    `opacity:${Math.min(1, 0.2 + facing * 1.6).toFixed(3)};--cp-shade:${((1 - facing) * 0.6).toFixed(3)};z-index:${Math.round(facing * 100)}`
  );
}

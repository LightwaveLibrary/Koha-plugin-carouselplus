// Turns a carousel's style (from the API, already checked on the server) into CSS
// custom properties. The carousel's CSS reads only these, so a theme, custom colors
// and a wallpaper all go through the same path.

const HEX = /^#[0-9a-fA-F]{6}$/;
const SAFE_URL = /^(https:\/\/[^/]+\/|\/(?!\/))[^"'()\s\\<>]*$/;

export function styleVars(style) {
  const s = style || {};
  const out = [];
  if (HEX.test(s.background || '')) out.push(`--cp-bg:${s.background}`);
  if (HEX.test(s.text || '')) out.push(`--cp-text:${s.text}`);
  if (HEX.test(s.accent || '')) out.push(`--cp-accent:${s.accent}`);
  if (s.wallpaper && SAFE_URL.test(s.wallpaper)) {
    out.push(`--cp-wallpaper:url("${s.wallpaper}")`);
    const fit = s.fit === 'tile' ? 'auto' : s.fit === 'contain' ? 'contain' : 'cover';
    out.push(`--cp-wallpaper-size:${fit}`);
    out.push(`--cp-wallpaper-repeat:${s.fit === 'tile' ? 'repeat' : 'no-repeat'}`);
    const dim = Number(s.dim);
    out.push(`--cp-dim:${Number.isFinite(dim) && dim >= 0 && dim <= 1 ? dim : 0.35}`);
  }
  return out.join(';');
}

// Amazon sends a 1x1 GIF when it has no cover.
export function isPlaceholder(img) {
  return !img || img.naturalWidth <= 1 || img.naturalHeight <= 1;
}

// The same choice the server makes in Controller.pm's style_vars(), for the settings
// page's live preview.
export function styleFromAppearance(appearance, themes) {
  const a = appearance || {};
  if (a.mode === 'colors') return { ...(a.colors || {}) };
  if (a.mode === 'wallpaper') {
    const w = a.wallpaper || {};
    return w.url ? { wallpaper: w.url, fit: w.fit, dim: w.dim, text: w.text } : {};
  }
  const theme = (themes || []).find((t) => t.id === (a.theme || 'opac'));
  return theme ? { ...theme.vars } : {};
}

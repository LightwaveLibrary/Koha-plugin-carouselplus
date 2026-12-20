// Calls to the plugin's staff routes, with Koha's CSRF token as Yellow Sticky sends it.

export function client(base) {
  async function call(method, path, body) {
    const headers = { Accept: 'application/json' };
    const token = document.querySelector('meta[name="csrf-token"]');
    if (token) headers['CSRF-TOKEN'] = token.getAttribute('content');
    if (body !== undefined) headers['Content-Type'] = 'application/json';
    const res = await fetch(base + path, {
      method,
      credentials: 'same-origin',
      headers,
      body: body === undefined ? undefined : JSON.stringify(body),
    });
    let data = null;
    try { data = await res.json(); } catch (e) { /* empty body */ }
    if (!res.ok) {
      const err = new Error((data && data.error) || `HTTP ${res.status}`);
      err.status = res.status;
      throw err;
    }
    return data;
  }
  return {
    getConfig: () => call('GET', '/config'),
    saveConfig: (carousels) => call('PUT', '/config', { carousels }),
    rebuild: (id) => call('POST', `/carousels/${encodeURIComponent(id)}/rebuild`),
  };
}

// A new carousel's settings; the same shape as default_carousel() in CarouselPlus.pm.
export function blankCarousel(id) {
  return {
    id,
    title: { en: '' },
    enabled: true,
    source: { type: 'newest_with_covers' },
    limit: 30,
    layout: 'row',
    show_titles: 'below',
    autoplay: { enabled: false, delay_seconds: 4, direction: 'left' },
    missing_cover: 'hide',
    placement: { position: 'below_main' },
    libraries: [],
    cache_hours: 24,
    appearance: {
      mode: 'theme',
      theme: 'opac',
      colors: { background: '#ffffff', text: '#1f2933', accent: '#2b6cb0' },
      wallpaper: { url: '', fit: 'cover', dim: 0.35, text: '#ffffff' },
    },
  };
}

// OPAC entry. The plugin's opac_js loader adds this script on the OPAC home page only.
// It asks the plugin's API for the carousels (already built and cached by the Rust
// builder) in the page's language, and mounts one Carousel per entry.

import { mount } from 'svelte';
import Carousel from './Carousel.svelte';
import { translator } from '../lib/i18n.js';
import './carousel.css';

const script = document.querySelector('script[data-api][src*="carousel.js"]');
const api = (script && script.dataset.api) || '/api/v1/contrib/carouselplus';

// The OPAC marks the library being viewed as a body class, e.g. "branch-MAIN".
function currentLibrary() {
  const m = /(?:^|\s)branch-([A-Za-z0-9_-]+)/.exec(document.body.className);
  return m && m[1] !== 'default' ? m[1] : '';
}

// Where the carousel goes, from its placement setting.
function target(placement) {
  const p = placement || {};
  const main = document.querySelector('.maincontent') || document.querySelector('.main') || document.body;
  const box = document.createElement('section');
  box.className = 'carouselplus-host';

  if (p.position === 'selector' && p.selector) {
    let el = null;
    try { el = document.querySelector(p.selector); } catch (e) { /* bad selector: fall through */ }
    if (el) { el.appendChild(box); return box; }
  }
  if (p.position === 'above_main') main.insertBefore(box, main.firstChild);
  else main.appendChild(box);
  return box;
}

async function start() {
  const lang = document.documentElement.lang || 'en';
  const params = new URLSearchParams({ lang });
  const library = currentLibrary();
  if (library) params.set('library', library);

  let data;
  try {
    const res = await fetch(`${api}/carousels?${params}`, { headers: { Accept: 'application/json' } });
    if (!res.ok) return;
    data = await res.json();
  } catch (e) {
    return; // no carousel is better than a broken home page
  }

  const T = translator(data.i18n || {});
  for (const carousel of data.carousels || []) {
    if (!carousel.items || !carousel.items.length) continue;
    mount(Carousel, { target: target(carousel.placement), props: { carousel, T } });
  }
}

if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', start);
else start();

// Staff settings page entry. configure.tt puts window.CarouselPlusSetup on the page:
// { api, version, themes, i18n } (i18n holds every shipped language).

import { mount } from 'svelte';
import Configure from './Configure.svelte';
import { pickLanguage, translator } from '../lib/i18n.js';
import '../carousel/carousel.css';
import './configure.css';

const setup = window.CarouselPlusSetup || {};
const lang = pickLanguage(document.documentElement.lang, setup.i18n);

mount(Configure, {
  target: document.getElementById('carouselplus-configure'),
  props: {
    setup,
    T: translator(lang.t),
    lang: lang.code,
    // [{ code, name }], English first, as I18N.pm's languages() lists them.
    languages: Object.entries(setup.i18n || { en: { _language: 'English' } })
      .map(([code, t]) => ({ code, name: t._language || code }))
      .sort((a, b) => (a.code === 'en' ? -1 : b.code === 'en' ? 1 : a.code.localeCompare(b.code))),
  },
});

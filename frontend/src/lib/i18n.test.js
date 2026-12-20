import { describe, it, expect } from 'vitest';
import { pickLanguage, translator, pickTitle } from './i18n.js';
import { styleVars } from './style.js';

const all = { en: { hi: 'Hello {name}' }, fr: { hi: 'Bonjour {name}' }, 'fr-ca': { hi: 'Allô {name}' } };

describe('pickLanguage', () => {
  it('uses the regional file when shipped', () => expect(pickLanguage('fr-CA', all).code).toBe('fr-ca'));
  it('falls back to the base language', () => expect(pickLanguage('fr_BE', all).code).toBe('fr'));
  it('falls back to English', () => expect(pickLanguage('de-DE', all).code).toBe('en'));
  it('handles no tag', () => expect(pickLanguage(undefined, all).code).toBe('en'));
});

describe('translator', () => {
  const T = translator(all.fr);
  it('fills placeholders', () => expect(T('hi', { name: 'Rudy' })).toBe('Bonjour Rudy'));
  it('leaves unknown placeholders', () => expect(T('hi')).toBe('Bonjour {name}'));
  it('shows unknown keys', () => expect(T('nope')).toBe('nope'));
});

describe('pickTitle', () => {
  const title = { en: 'New arrivals', es: 'Novedades' };
  it('picks the language', () => expect(pickTitle(title, 'es-MX')).toBe('Novedades'));
  it('falls back to English', () => expect(pickTitle(title, 'cy')).toBe('New arrivals'));
  it('accepts a plain string', () => expect(pickTitle('Staff picks', 'fr')).toBe('Staff picks'));
});

describe('styleVars', () => {
  it('keeps valid hex colors only', () => {
    expect(styleVars({ background: '#ffffff', text: 'red;x:y', accent: '#2b6cb0' }))
      .toBe('--cp-bg:#ffffff;--cp-accent:#2b6cb0');
  });
  it('drops unsafe wallpaper URLs', () => {
    expect(styleVars({ wallpaper: 'javascript:alert(1)' })).toBe('');
    expect(styleVars({ wallpaper: 'https://x.org/a.jpg") ; evil' })).toBe('');
  });
  it('builds wallpaper variables', () => {
    expect(styleVars({ wallpaper: '/cgi-bin/koha/opac-retrieve-file.pl?id=abc', fit: 'tile', dim: 0.5 }))
      .toBe('--cp-wallpaper:url("/cgi-bin/koha/opac-retrieve-file.pl?id=abc");--cp-wallpaper-size:auto;--cp-wallpaper-repeat:repeat;--cp-dim:0.5');
  });
});

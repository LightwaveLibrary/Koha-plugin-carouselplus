// The same language rule as Koha Yellow Sticky (and I18N.pm's resolve()):
// "fr-CA" uses "fr-ca" if shipped, else "fr", else English.

export function pickLanguage(tag, all) {
  all = all || {};
  let l = String(tag || '').toLowerCase().replace(/_/g, '-');
  while (l) {
    if (all[l]) return { code: l, t: all[l] };
    l = l.indexOf('-') > 0 ? l.replace(/-[^-]*$/, '') : '';
  }
  return { code: 'en', t: all.en || {} };
}

// T(table)('key', { name: 'x' }): the text for key with {name} filled in.
// An unknown key shows the key; a placeholder with no value is left as written.
export function translator(table) {
  return function T(key, vars) {
    let s = table && table[key];
    if (s == null) s = key;
    return String(s).replace(/\{(\w+)\}/g, (m, k) =>
      vars && Object.prototype.hasOwnProperty.call(vars, k) ? String(vars[k]) : m);
  };
}

// A carousel title is a string or { lang: text }; pick like pickLanguage, then English.
export function pickTitle(title, tag) {
  if (!title || typeof title === 'string') return title || '';
  let l = String(tag || '').toLowerCase().replace(/_/g, '-');
  while (l) {
    if (title[l]) return title[l];
    l = l.indexOf('-') > 0 ? l.replace(/-[^-]*$/, '') : '';
  }
  return title.en || '';
}

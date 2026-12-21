<script>
  // Editor for one carousel: what it shows, how it looks, where it goes.
  // Appearance is a preset theme, custom colors from color pickers, or a wallpaper,
  // with a live preview drawn by the same Carousel component the OPAC uses.
  import Carousel from '../carousel/Carousel.svelte';
  import { styleFromAppearance } from '../lib/style.js';

  let { carousel = $bindable(), T, lang, languages, themes, choices = {}, api = '', onchange } = $props();

  const HEX = /^#[0-9a-fA-F]{6}$/;
  const uid = `cpe-${carousel.id}`;

  // Settings saved by older versions may lack newer keys.
  carousel.title = typeof carousel.title === 'string' ? { en: carousel.title } : carousel.title || { en: '' };
  carousel.autoplay ||= { enabled: false, delay_seconds: 4, direction: 'left' };
  carousel.placement ||= { position: 'below_main' };
  carousel.source ||= { type: 'newest_with_covers' };
  carousel.appearance ||= { mode: 'theme', theme: 'opac' };
  carousel.appearance.colors ||= { background: '#ffffff', text: '#1f2933', accent: '#2b6cb0' };
  carousel.appearance.wallpaper ||= { url: '', fit: 'cover', dim: 0.35, text: '#ffffff' };

  carousel.libraries ||= [];
  for (const k of ['branch', 'itemtype', 'ccode']) carousel.source[k] ??= '';
  let librariesText = $state(carousel.libraries.join(', '));

  // The dropdowns' entries, from this Koha. A code saved earlier that Koha no
  // longer has stays on the list, marked, so saving doesn't drop it silently.
  function options(list, current) {
    const out = (list || []).map((o) => ({ code: String(o.code), name: String(o.name) === String(o.code) ? String(o.code) : `${o.name} (${o.code})` }));
    if (current && !out.some((o) => o.code === current)) out.unshift({ code: current, name: T('unknown_code', { code: current }) });
    return out;
  }
  const libraryList = choices.libraries || [];

  function changed() {
    onchange?.();
  }

  // Animated sample wallpapers shipped with the plugin (scripts/make-wallpapers.py).
  const samples = ['aquarium', 'city-night', 'city-sunset', 'snowfall', 'northern-lights'].map((id) => ({
    id,
    url: `${api}/static/dist/wallpapers/${id}.svg`,
  }));

  function useSample(sample) {
    // The pictures are dark enough for white titles, so they need little veil.
    Object.assign(carousel.appearance.wallpaper, { url: sample.url, fit: 'cover', dim: 0.1, text: '#ffffff' });
    changed();
  }

  function setLibraries() {
    carousel.libraries = librariesText.split(/[\s,]+/).map((s) => s.trim()).filter(Boolean);
    changed();
  }

  function toggleLibrary(code, on) {
    const set = new Set(carousel.libraries);
    if (on) set.add(code);
    else set.delete(code);
    carousel.libraries = libraryList.map((l) => l.code).filter((c) => set.has(c));
    changed();
  }

  // A hex box next to each color picker, so a color can be typed or pasted too.
  function setHex(obj, key, value) {
    const v = value.trim().startsWith('#') ? value.trim() : '#' + value.trim();
    if (HEX.test(v)) {
      obj[key] = v.toLowerCase();
      changed();
    }
  }

  const sample = [1, 2, 3, 4, 5, 6, 7, 8].map((n) => ({
    biblionumber: n,
    title: T('preview_title', { n }),
    author: T('preview_author'),
    link: '#',
  }));

  let preview = $derived({
    id: `preview-${carousel.id}`,
    title: carousel.title[lang] || carousel.title.en || T('default_title'),
    layout: carousel.layout,
    show_titles: carousel.show_titles,
    missing_cover: 'text',
    autoplay: { enabled: false },
    style: styleFromAppearance(carousel.appearance, themes),
    items: sample,
  });

  let wallpaperOk = $derived(
    !carousel.appearance.wallpaper.url ||
      /^(https:\/\/[^/]+\/|\/(?!\/))[^"'()\s\\<>]*$/.test(carousel.appearance.wallpaper.url),
  );
</script>

<div class="cpe" oninput={changed} onchange={changed}>
  <fieldset>
    <legend>{T('section_content')}</legend>

    <div class="cpe-row">
      <label class="cpe-check"><input type="checkbox" bind:checked={carousel.enabled} /> {T('enabled')}</label>
    </div>

    <div class="cpe-row">
      <span class="cpe-label">{T('title')}</span>
      <div class="cpe-titles">
        {#each languages as l (l.code)}
          <label>
            <span class="cpe-lang">{l.name}</span>
            <input type="text" class="form-control" bind:value={carousel.title[l.code]} placeholder={l.code === 'en' ? T('default_title') : T('title_fallback')} />
          </label>
        {/each}
      </div>
    </div>

    <div class="cpe-row">
      <label for="{uid}-source" class="cpe-label">{T('source')}</label>
      <select id="{uid}-source" class="form-select" bind:value={carousel.source.type}>
        <option value="newest_with_covers">{T('source_newest_with_covers')}</option>
        <option value="newest">{T('source_newest')}</option>
        <option value="list">{T('source_list')}</option>
        <option value="report">{T('source_report')}</option>
      </select>
    </div>
    {#if carousel.source.type === 'newest_with_covers'}
      <p class="cpe-hint">{T('hint_newest_with_covers', { count: carousel.limit })}</p>
    {/if}
    {#if carousel.source.type === 'newest_with_covers' || carousel.source.type === 'newest'}
      <div class="cpe-row cpe-inline">
        <label>{T('filter_branch')}
          <select class="form-select" bind:value={carousel.source.branch}>
            <option value="">{T('any_library')}</option>
            {#each options(choices.libraries, carousel.source.branch) as o (o.code)}<option value={o.code}>{o.name}</option>{/each}
          </select>
        </label>
        <label>{T('filter_itemtype')}
          <select class="form-select" bind:value={carousel.source.itemtype}>
            <option value="">{T('any_itemtype')}</option>
            {#each options(choices.itemtypes, carousel.source.itemtype) as o (o.code)}<option value={o.code}>{o.name}</option>{/each}
          </select>
        </label>
        <label>{T('filter_ccode')}
          <select class="form-select" bind:value={carousel.source.ccode} disabled={!choices.ccodes?.length && !carousel.source.ccode}>
            <option value="">{choices.ccodes?.length || carousel.source.ccode ? T('any_ccode') : T('no_ccodes')}</option>
            {#each options(choices.ccodes, carousel.source.ccode) as o (o.code)}<option value={o.code}>{o.name}</option>{/each}
          </select>
        </label>
      </div>
    {:else if carousel.source.type === 'list'}
      <div class="cpe-row">
        <label for="{uid}-list" class="cpe-label">{T('list_id')}</label>
        <input id="{uid}-list" type="number" min="1" class="form-control cpe-narrow" bind:value={carousel.source.list_id} />
      </div>
    {:else if carousel.source.type === 'report'}
      <div class="cpe-row">
        <label for="{uid}-report" class="cpe-label">{T('report_id')}</label>
        {#if choices.reports?.length}
          <select id="{uid}-report" class="form-select" bind:value={carousel.source.report_id}>
            <option value={undefined} disabled>{T('choose_report')}</option>
            {#each options(choices.reports, carousel.source.report_id ? String(carousel.source.report_id) : '') as o (o.code)}
              <option value={Number(o.code)}>{o.name}</option>
            {/each}
          </select>
        {:else}
          <input id="{uid}-report" type="number" min="1" class="form-control cpe-narrow" bind:value={carousel.source.report_id} />
        {/if}
      </div>
      <div class="alert alert-info cpe-report-hint">{T('hint_report')}<br /><code>SELECT items.biblionumber FROM items … ORDER BY items.dateaccessioned DESC LIMIT 30</code></div>
    {/if}

    <div class="cpe-row">
      <label for="{uid}-limit" class="cpe-label">{T('limit')}</label>
      <input id="{uid}-limit" type="number" min="5" max="100" class="form-control cpe-narrow" bind:value={carousel.limit} />
    </div>

    <div class="cpe-row">
      <label for="{uid}-missing" class="cpe-label">{T('missing_cover')}</label>
      <select id="{uid}-missing" class="form-select" bind:value={carousel.missing_cover}>
        <option value="hide">{T('missing_hide')}</option>
        <option value="placeholder">{T('missing_placeholder')}</option>
        <option value="text">{T('missing_text')}</option>
      </select>
    </div>
  </fieldset>

  <fieldset>
    <legend>{T('section_display')}</legend>
    <div class="cpe-row">
      <label for="{uid}-layout" class="cpe-label">{T('layout')}</label>
      <select id="{uid}-layout" class="form-select" bind:value={carousel.layout}>
        <option value="ring">{T('layout_ring')}</option>
        <option value="row">{T('layout_row')}</option>
        <option value="coverflow">{T('layout_coverflow')}</option>
        <option value="grid">{T('layout_grid')}</option>
        <option value="featured">{T('layout_featured')}</option>
      </select>
    </div>
    <div class="cpe-row">
      <label for="{uid}-titles" class="cpe-label">{T('show_titles')}</label>
      <select id="{uid}-titles" class="form-select" bind:value={carousel.show_titles}>
        <option value="below">{T('titles_below')}</option>
        <option value="hover">{T('titles_hover')}</option>
        <option value="off">{T('titles_off')}</option>
      </select>
    </div>
    <div class="cpe-row cpe-inline">
      <label class="cpe-check"><input type="checkbox" bind:checked={carousel.autoplay.enabled} /> {T('autoplay')}</label>
      {#if carousel.autoplay.enabled}
        <label>{T('autoplay_delay')} <input type="number" min="2" max="30" class="form-control cpe-narrow" bind:value={carousel.autoplay.delay_seconds} /></label>
        <label>{T('autoplay_direction')}
          <select class="form-select" bind:value={carousel.autoplay.direction}>
            <option value="left">{T('direction_left')}</option>
            <option value="right">{T('direction_right')}</option>
          </select>
        </label>
      {/if}
    </div>
    <div class="cpe-row cpe-inline">
      <label>{T('placement')}
        <select class="form-select" bind:value={carousel.placement.position}>
          <option value="below_main">{T('placement_below')}</option>
          <option value="above_main">{T('placement_above')}</option>
          <option value="selector">{T('placement_selector')}</option>
        </select>
      </label>
      {#if carousel.placement.position === 'selector'}
        <label>{T('css_selector')} <input type="text" class="form-control" bind:value={carousel.placement.selector} placeholder="#opacmainuserblock" /></label>
      {/if}
    </div>
    <div class="cpe-row">
      {#if libraryList.length}
        <span class="cpe-label">{T('libraries')}</span>
        <div class="cpe-libs">
          {#each libraryList as l (l.code)}
            <label class="cpe-check">
              <input type="checkbox" checked={carousel.libraries.includes(l.code)} onchange={(e) => toggleLibrary(l.code, e.currentTarget.checked)} />
              {l.name}
            </label>
          {/each}
        </div>
      {:else}
        <label for="{uid}-libs" class="cpe-label">{T('libraries')}</label>
        <input id="{uid}-libs" type="text" class="form-control" bind:value={librariesText} onblur={setLibraries} placeholder={T('libraries_all')} />
      {/if}
    </div>
    {#if libraryList.length}<p class="cpe-hint">{T('hint_libraries')}</p>{/if}
    <div class="cpe-row">
      <label for="{uid}-cache" class="cpe-label">{T('cache_hours')}</label>
      <input id="{uid}-cache" type="number" min="1" max="168" class="form-control cpe-narrow" bind:value={carousel.cache_hours} />
    </div>
  </fieldset>

  <fieldset>
    <legend>{T('section_appearance')}</legend>
    <div class="cpe-modes" role="radiogroup" aria-label={T('section_appearance')}>
      {#each ['theme', 'colors', 'wallpaper'] as mode (mode)}
        <label class={['cpe-mode', { 'cpe-mode-on': carousel.appearance.mode === mode }]}>
          <input type="radio" name="{uid}-mode" value={mode} bind:group={carousel.appearance.mode} />
          {T('mode_' + mode)}
        </label>
      {/each}
    </div>

    {#if carousel.appearance.mode === 'theme'}
      <div class="cpe-themes">
        {#each themes as theme (theme.id)}
          <label class={['cpe-theme', { 'cpe-theme-on': carousel.appearance.theme === theme.id }]}>
            <input type="radio" name="{uid}-theme" value={theme.id} bind:group={carousel.appearance.theme} />
            <span class="cpe-swatch" style="background:{theme.vars.background || 'transparent'};color:{theme.vars.text || 'inherit'};border-color:{theme.vars.accent || 'currentColor'}">
              <span style="background:{theme.vars.accent || 'currentColor'}"></span>Aa
            </span>
            {T('theme_' + theme.id)}
          </label>
        {/each}
      </div>
    {:else if carousel.appearance.mode === 'colors'}
      <div class="cpe-colors">
        {#each ['background', 'text', 'accent'] as key (key)}
          <label>
            <span>{T('color_' + key)}</span>
            <input type="color" bind:value={carousel.appearance.colors[key]} />
            <input type="text" class="form-control cpe-hex" value={carousel.appearance.colors[key]} maxlength="7"
              oninput={(e) => setHex(carousel.appearance.colors, key, e.currentTarget.value)} aria-label={T('hex_of', { name: T('color_' + key) })} />
          </label>
        {/each}
      </div>
    {:else}
      <div class="cpe-row">
        <span class="cpe-label">{T('sample_wallpapers')}</span>
        <div class="cpe-samples">
          {#each samples as sample (sample.id)}
            <button type="button" class={['cpe-sample', { 'cpe-sample-on': carousel.appearance.wallpaper.url === sample.url }]}
              aria-pressed={carousel.appearance.wallpaper.url === sample.url} onclick={() => useSample(sample)}>
              <img src={sample.url} alt="" width="120" height="38" />
              <span>{T('wp_' + sample.id.replace('-', '_'))}</span>
            </button>
          {/each}
        </div>
      </div>
      <div class="cpe-row">
        <label for="{uid}-wp" class="cpe-label">{T('wallpaper_url')}</label>
        <input id="{uid}-wp" type="url" class={['form-control', { 'is-invalid': !wallpaperOk }]} bind:value={carousel.appearance.wallpaper.url} placeholder="https://…" />
      </div>
      <p class="cpe-hint">{T('hint_wallpaper')}</p>
      {#if !wallpaperOk}<p class="text-danger">{T('err_wallpaper')}</p>{/if}
      <div class="cpe-row cpe-inline">
        <label>{T('wallpaper_fit')}
          <select class="form-select" bind:value={carousel.appearance.wallpaper.fit}>
            <option value="cover">{T('fit_cover')}</option>
            <option value="contain">{T('fit_contain')}</option>
            <option value="tile">{T('fit_tile')}</option>
          </select>
        </label>
        <label>{T('wallpaper_dim', { percent: Math.round((carousel.appearance.wallpaper.dim ?? 0.35) * 100) })}
          <input type="range" min="0" max="0.9" step="0.05" bind:value={carousel.appearance.wallpaper.dim} />
        </label>
        <label>{T('color_text')}
          <input type="color" bind:value={carousel.appearance.wallpaper.text} />
        </label>
      </div>
    {/if}

    <div class="cpe-preview">
      <span class="cpe-label">{T('preview')}</span>
      {#key JSON.stringify(preview)}
        <Carousel carousel={preview} {T} />
      {/key}
    </div>
  </fieldset>
</div>

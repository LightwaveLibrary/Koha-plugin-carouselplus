<script>
  // The CarouselPlus settings page: the list of carousels, their build status,
  // and an editor for the one being changed.
  import { onMount } from 'svelte';
  import { client, blankCarousel } from './api.js';
  import CarouselEditor from './CarouselEditor.svelte';
  import { pickTitle } from '../lib/i18n.js';

  let { setup, T, lang, languages } = $props();

  const api = client(setup.api);

  let carousels = $state([]);
  let status = $state({});
  let warnings = $state({ amazon: true, builder: true });
  let loading = $state(true);
  let saving = $state(false);
  let notice = $state(null); // { kind: 'ok' | 'error', text }
  let editing = $state(null); // index being edited
  let dirty = $state(false);

  async function load() {
    try {
      const data = await api.getConfig();
      carousels = data.carousels || [];
      status = Object.fromEntries((data.status || []).map((s) => [s.carousel_id, s]));
      warnings = { amazon: !!data.amazon_covers, builder: !!data.builder_found };
    } catch (e) {
      notice = { kind: 'error', text: T('err_load', { reason: e.message }) };
    } finally {
      loading = false;
    }
  }

  onMount(load);

  function newId() {
    let n = carousels.length + 1;
    while (carousels.some((c) => c.id === `carousel-${n}`)) n++;
    return `carousel-${n}`;
  }

  function add() {
    carousels.push(blankCarousel(newId()));
    editing = carousels.length - 1;
    dirty = true;
  }

  function remove(i) {
    if (!confirm(T('confirm_delete', { title: label(carousels[i]) }))) return;
    carousels.splice(i, 1);
    editing = null;
    dirty = true;
  }

  function move(i, step) {
    const j = i + step;
    if (j < 0 || j >= carousels.length) return;
    const [c] = carousels.splice(i, 1);
    carousels.splice(j, 0, c);
    if (editing === i) editing = j;
    dirty = true;
  }

  async function save() {
    saving = true;
    notice = null;
    try {
      await api.saveConfig($state.snapshot(carousels));
      dirty = false;
      notice = { kind: 'ok', text: T('saved') };
      setTimeout(load, 1500);
    } catch (e) {
      notice = { kind: 'error', text: T('err_save', { reason: e.message }) };
    } finally {
      saving = false;
    }
  }

  async function rebuild(c) {
    try {
      await api.rebuild(c.id);
      status[c.id] = { ...(status[c.id] || {}), status: 'building' };
      setTimeout(load, 3000);
    } catch (e) {
      notice = { kind: 'error', text: T('err_rebuild', { reason: e.message }) };
    }
  }

  function label(c) {
    return pickTitle(c.title, lang) || T('default_title');
  }

  function sourceText(c) {
    const s = c.source || {};
    if (s.type === 'list') return T('source_list_n', { id: s.list_id || '?' });
    if (s.type === 'report') {
      const r = (setup.choices?.reports || []).find((x) => String(x.code) === String(s.report_id));
      return r ? `${T('source_report')}: ${r.name}` : T('source_report_n', { id: s.report_id || '?' });
    }
    return T('source_' + (s.type || 'newest_with_covers'));
  }

  function statusText(c) {
    const s = status[c.id];
    if (!s) return T('status_never');
    if (s.status === 'ok') return T('status_ok', { count: s.item_count, when: s.built_at || '' });
    if (s.status === 'error') return T('status_error', { reason: s.message || '' });
    return T('status_' + s.status);
  }
</script>

<div class="cpc">
  <header class="cpc-head">
    <img class="cpc-logo" src="{setup.api}/static/dist/logo.svg" alt="" width="56" height="56" />
    <div>
      <h1>CarouselPlus</h1>
      <p class="cpc-sub">{T('page_intro')} <span class="cpc-version">v{setup.version}</span></p>
    </div>
  </header>

  {#if !loading && !warnings.amazon}
    <div class="alert alert-warning">{T('warn_amazon')}</div>
  {/if}
  {#if setup.csp_blocks_covers}
    <div class="alert alert-warning">{T('warn_csp')}</div>
  {/if}
  {#if !loading && !warnings.builder}
    <div class="alert alert-warning">{T('warn_builder')}</div>
  {/if}
  {#if notice}
    <div class="alert {notice.kind === 'ok' ? 'alert-success' : 'alert-danger'}" role="status">{notice.text}</div>
  {/if}

  {#if loading}
    <p>{T('loading')}</p>
  {:else}
    {#if !carousels.length}
      <p class="cpc-empty">{T('no_carousels')}</p>
    {/if}

    <ol class="cpc-list">
      {#each carousels as c, i (c.id)}
        <li class={['cpc-card', { 'cpc-off': !c.enabled }]}>
          <div class="cpc-card-head">
            <div>
              <h2>{label(c)} {#if !c.enabled}<span class="badge bg-secondary">{T('disabled')}</span>{/if}</h2>
              <p class="cpc-meta">{sourceText(c)} · {T('layout_' + c.layout)} · {statusText(c)}</p>
            </div>
            <div class="cpc-actions">
              <button type="button" class="btn btn-sm btn-default" onclick={() => move(i, -1)} disabled={i === 0} aria-label={T('move_up')}>↑</button>
              <button type="button" class="btn btn-sm btn-default" onclick={() => move(i, 1)} disabled={i === carousels.length - 1} aria-label={T('move_down')}>↓</button>
              <button type="button" class="btn btn-sm btn-default" onclick={() => rebuild(c)} disabled={dirty}>{T('rebuild')}</button>
              <button type="button" class="btn btn-sm btn-primary" onclick={() => (editing = editing === i ? null : i)} aria-expanded={editing === i}>
                {editing === i ? T('close') : T('edit')}
              </button>
              <button type="button" class="btn btn-sm btn-danger" onclick={() => remove(i)}>{T('delete')}</button>
            </div>
          </div>
          {#if editing === i}
            <CarouselEditor bind:carousel={carousels[i]} {T} {lang} {languages} themes={setup.themes} choices={setup.choices} api={setup.api} onchange={() => (dirty = true)} />
          {/if}
        </li>
      {/each}
    </ol>

    <div class="cpc-footer">
      <button type="button" class="btn btn-default" onclick={add}>+ {T('add_carousel')}</button>
      <button type="button" class="btn btn-primary" onclick={save} disabled={saving || !dirty}>
        {saving ? T('saving') : T('save')}
      </button>
      {#if dirty}<span class="cpc-unsaved">{T('unsaved')}</span>{/if}
    </div>
  {/if}
</div>

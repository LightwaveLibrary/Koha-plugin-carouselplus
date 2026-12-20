<script>
  // One carousel on the OPAC home page. Layouts: ring (a 3D merry-go-round),
  // row (scrolling), coverflow (3D), grid, featured (one title at a time). Covers load lazily; a cover Amazon doesn't
  // have (a 1x1 image) is hidden or replaced, as the carousel's settings say.
  import { onMount } from 'svelte';
  import { styleVars, isPlaceholder } from '../lib/style.js';
  import { ringSize, slotItem, frontIndex, turnTo, place, PERSPECTIVE } from '../lib/ring.js';

  let { carousel, T } = $props();

  const layout = ['ring', 'row', 'coverflow', 'grid', 'featured'].includes(carousel.layout) ? carousel.layout : 'ring';
  const showTitles = carousel.show_titles || 'below';
  const missing = carousel.missing_cover || 'hide';
  const autoplay = carousel.autoplay || {};
  const reduceMotion = typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;

  let items = $state(carousel.items.map((it) => ({ ...it, broken: !it.cover })));
  let visible = $derived(missing === 'hide' ? items.filter((it) => !it.broken) : items);
  let index = $state(0);
  let playing = $state(!!autoplay.enabled && !reduceMotion);
  let hovered = $state(false);
  let track;

  const titleId = `carouselplus-title-${carousel.id}`;

  function coverLoaded(e, it) {
    if (isPlaceholder(e.currentTarget)) it.broken = true;
  }

  function go(step) {
    const n = visible.length;
    if (!n) return;
    if (layout === 'row' || layout === 'grid') {
      if (!track) return;
      const dir = step > 0 ? 1 : -1;
      const atEnd = track.scrollLeft + track.clientWidth >= track.scrollWidth - 2;
      if (dir > 0 && atEnd) track.scrollTo({ left: 0, behavior: reduceMotion ? 'auto' : 'smooth' });
      else track.scrollBy({ left: dir * track.clientWidth * 0.9, behavior: reduceMotion ? 'auto' : 'smooth' });
      return;
    }
    if (layout === 'ring') {
      target = Math.round(pos) + step;
      return;
    }
    index = (index + step + n) % n;
  }

  function onKey(e) {
    if (e.key === 'ArrowRight') { go(1); e.preventDefault(); }
    if (e.key === 'ArrowLeft') { go(-1); e.preventDefault(); }
  }

  // Ring: `pos` is how far the ring has turned, in seats (see lib/ring.js). It eases
  // towards `target` after an arrow, a click or a drag, and otherwise, with autoplay
  // on, turns slowly so a new cover reaches the front every few seconds.
  const delaySeconds = Math.min(Math.max(Number(autoplay.delay_seconds) || 4, 2), 30);
  const spinDir = autoplay.direction === 'right' ? -1 : 1;
  let stageWidth = $state(0);
  let pos = $state(0);
  let clock = $state(0);
  let target = null;
  let drag = null;
  let dragged = false;
  let ring = $derived(ringSize(visible.length, stageWidth, Number(carousel.cover_height) || undefined));
  let front = $derived(layout === 'ring' ? frontIndex(pos, visible.length) : index);
  // Who rides in each seat right now; a seat takes its next title while it is behind.
  let riders = $derived(
    Array.from({ length: ring.slots }, (_, s) => {
      const i = slotItem(s, ring.slots, visible.length, pos);
      return { s, i, it: visible[i] };
    }),
  );

  function seatStyle(s) {
    const bob = reduceMotion ? 0 : Math.sin(clock * 1.6 + s * 1.7) * 7;
    return place(s, ring.slots, pos, ring.rx, ring.rz, bob);
  }

  function ringClick(e, i) {
    if (dragged) { e.preventDefault(); return; }
    if (i !== front) {
      e.preventDefault();
      target = turnTo(i, pos, visible.length);
    }
  }

  function dragStart(e) {
    if (e.button !== 0 || layout !== 'ring') return;
    drag = { x: e.clientX, pos };
    dragged = false;
  }
  function dragMove(e) {
    if (!drag) return;
    const dx = e.clientX - drag.x;
    if (Math.abs(dx) > 6 && !dragged) {
      dragged = true;
      e.currentTarget.setPointerCapture?.(e.pointerId);
    }
    if (dragged) {
      target = null;
      pos = drag.pos - (dx / Math.max(ring.rx, 1)) * (ring.slots / (2 * Math.PI));
    }
  }
  function dragEnd() {
    if (!drag) return;
    drag = null;
    if (dragged) target = Math.round(pos);
    // Let the click that ends a drag see `dragged`, then clear it.
    setTimeout(() => (dragged = false), 0);
  }

  onMount(() => {
    if (layout !== 'ring') return;
    let raf;
    let last = performance.now();
    const frame = (now) => {
      const dt = Math.min((now - last) / 1000, 0.1);
      last = now;
      const n = visible.length;
      if (n && !drag) {
        if (target !== null) {
          const k = reduceMotion ? 1 : Math.min(1, dt * 5);
          pos += (target - pos) * k;
          if (Math.abs(target - pos) < 0.002) { pos = target; target = null; }
        } else if (playing && !hovered) {
          pos += (spinDir * dt) / delaySeconds;
        }
      }
      if (!reduceMotion) clock += dt;
      raf = requestAnimationFrame(frame);
    };
    raf = requestAnimationFrame(frame);
    return () => cancelAnimationFrame(raf);
  });

  onMount(() => {
    if (!autoplay.enabled || layout === 'ring') return;
    const delay = Math.min(Math.max(Number(autoplay.delay_seconds) || 4, 2), 30) * 1000;
    const dir = autoplay.direction === 'right' ? -1 : 1;
    const timer = setInterval(() => {
      if (playing && !hovered && !document.hidden) go(dir);
    }, delay);
    return () => clearInterval(timer);
  });

  // Coverflow: each cover's place relative to the one in front.
  function flow(i) {
    const n = visible.length;
    let d = i - index;
    if (d > n / 2) d -= n;
    if (d < -n / 2) d += n;
    const a = Math.abs(d);
    if (a > 4) return 'opacity:0;pointer-events:none;transform:translateX(-50%) scale(.5)';
    // The neighbours sit well clear of the front cover, the rest stack up behind them.
    const x = d === 0 ? 0 : Math.sign(d) * (70 + (a - 1) * 35);
    const rot = d === 0 ? 0 : d > 0 ? -40 : 40;
    const z = -a * 140;
    return `transform:translateX(calc(-50% + ${x}%)) translateZ(${z}px) rotateY(${rot}deg);z-index:${10 - a};opacity:${1 - a * 0.12}`;
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<section
  class={['cp', `cp-${layout}`, `cp-titles-${showTitles}`, { 'cp-wallpaper': !!carousel.style?.wallpaper }]}
  style={styleVars(carousel.style)}
  aria-roledescription="carousel"
  aria-labelledby={titleId}
  onmouseenter={() => (hovered = true)}
  onmouseleave={() => (hovered = false)}
  onfocusin={() => (hovered = true)}
  onfocusout={() => (hovered = false)}
  onkeydown={onKey}
>
  <header class="cp-head">
    <h2 id={titleId} class="cp-title">{carousel.title}</h2>
    {#if visible.length > 1 && layout !== 'grid'}
      <div class="cp-controls">
        {#if autoplay.enabled}
          <button type="button" class="cp-btn" onclick={() => (playing = !playing)} aria-pressed={!playing}>
            {playing ? T('pause') : T('play')}
          </button>
        {/if}
        <button type="button" class="cp-btn" onclick={() => go(-1)} aria-label={T('previous')}>&#8249;</button>
        <button type="button" class="cp-btn" onclick={() => go(1)} aria-label={T('next')}>&#8250;</button>
      </div>
    {/if}
  </header>

  {#if layout === 'ring'}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
      class="cp-stage"
      bind:clientWidth={stageWidth}
      style="--cp-cover-h:{ring.cover}px;--cp-ring-r:{ring.rz}px;--cp-ring-x:{ring.rx}px;--cp-tilt:{ring.tilt}deg;perspective:{PERSPECTIVE}px"
      onpointerdown={dragStart}
      onpointermove={dragMove}
      onpointerup={dragEnd}
      onpointercancel={dragEnd}
    >
      <div class="cp-floor" aria-hidden="true"></div>
      {#if stageWidth}
      <ul class="cp-track cp-wheel" aria-live={playing ? 'off' : 'polite'}>
        {#each riders as { s, i, it } (s)}
          <li
            class={['cp-item', { 'cp-current': i === front }]}
            style={seatStyle(s)}
            aria-roledescription="slide"
            aria-label={T('slide_count', { n: i + 1, total: visible.length })}
          >
            <a class="cp-link" href={it.link} draggable="false" tabindex={i === front ? 0 : -1}
              onclick={(e) => ringClick(e, i)} title={it.title}>
              <span class="cp-cover">
                {#if !it.broken}
                  <img
                    src={it.cover}
                    alt={T('cover_of', { title: it.title })}
                    loading="eager"
                    decoding="async"
                    draggable="false"
                    onload={(e) => coverLoaded(e, it)}
                    onerror={() => (it.broken = true)}
                  />
                {:else if missing === 'text'}
                  <span class="cp-textcover" aria-hidden="true">
                    <span class="cp-textcover-title">{it.title}</span>
                    {#if it.author}<span class="cp-textcover-author">{it.author}</span>{/if}
                  </span>
                {:else}
                  <span class="cp-placeholder" aria-hidden="true"></span>
                {/if}
              </span>
            </a>
          </li>
        {/each}
      </ul>
      {/if}
    </div>
    {#if showTitles !== 'off' && visible[front]}
      <p class="cp-caption cp-ring-caption">
        <a class="cp-item-title" href={visible[front].link}>{visible[front].title}</a>
        {#if visible[front].author}<span class="cp-item-author">{T('by_author', { author: visible[front].author })}</span>{/if}
      </p>
    {/if}
  {:else}
  <ul class="cp-track" bind:this={track} aria-live={playing ? 'off' : 'polite'}>
    {#each visible as it, i (it.biblionumber)}
      <li
        class={['cp-item', { 'cp-current': (layout === 'coverflow' || layout === 'featured') && i === index }]}
        style={layout === 'coverflow' ? flow(i) : ''}
        hidden={layout === 'featured' && i !== index}
        aria-roledescription="slide"
        aria-label={T('slide_count', { n: i + 1, total: visible.length })}
      >
        <a class="cp-link" href={it.link} title={showTitles === 'hover' ? it.title : undefined}>
          <span class="cp-cover">
            {#if !it.broken}
              <img
                src={it.cover}
                alt={T('cover_of', { title: it.title })}
                loading={i < 6 ? 'eager' : 'lazy'}
                decoding="async"
                onload={(e) => coverLoaded(e, it)}
                onerror={() => (it.broken = true)}
              />
            {:else if missing === 'text'}
              <span class="cp-textcover" aria-hidden="true">
                <span class="cp-textcover-title">{it.title}</span>
                {#if it.author}<span class="cp-textcover-author">{it.author}</span>{/if}
              </span>
            {:else}
              <span class="cp-placeholder" aria-hidden="true"></span>
            {/if}
          </span>
          {#if showTitles !== 'off'}
            <span class="cp-caption">
              <span class="cp-item-title">{it.title}</span>
              {#if it.author}<span class="cp-item-author">{T('by_author', { author: it.author })}</span>{/if}
            </span>
          {/if}
        </a>
      </li>
    {/each}
  </ul>
  {/if}
</section>

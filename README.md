<p align="center">
  <img src="brand/carouselplus-logo-light.png" alt="CarouselPlus: Book carousels for the Koha OPAC" width="520">
</p>

# Koha CarouselPlus

Fast, configurable book carousels for the Koha OPAC home page, with Amazon cover images.
A replacement for the InLibro Carrousel plugin that **never writes into Koha news, HTML
customizations or OpacUserJS**, and never stores cover URLs ahead of time.

## What it does

- **Newest titles with covers**: finds the most recently added titles (30 by default) that
  actually have an Amazon cover, so the carousel never fills with blanks.
- Other sources: newest titles, a public list, or a **saved SQL report** that returns a
  `biblionumber` column (for example `SELECT items.biblionumber FROM items ... LIMIT 30`).
  The report's order is kept; it runs read-only, and reports that ask for values can't be used.
- **Filters** from dropdowns of this Koha's libraries, item types and collection codes
  (collection code is optional; Koha without collection codes just shows "Any").
- Layouts: **merry-go-round** (the default: covers ride a turning 3D ring, bobbing like
  carousel horses; drag or click a cover to spin it to the front), scrolling row, coverflow
  (3D), grid, one title at a time. Optional autoplay that pauses on hover and respects the
  visitor's reduced-motion setting.
- **Appearance per carousel**: a preset theme, your own hex colors from a color picker, or a
  wallpaper picture (an `https://` link or a file from Tools > Upload). Five animated sample
  wallpapers come with the plugin: aquarium, city at night, city sunset, snowfall and
  northern lights. They are small animated SVGs (10 to 30 KB) drawn by
  `scripts/make-wallpapers.py`, and they hold still for visitors who ask for reduced motion.
- **Languages**: English, Español, Français, Cymraeg, Gàidhlig and Gaeilge, using the same
  translation core as Koha Yellow Sticky. Carousel titles can be set per language. See
  [docs/translating.md](docs/translating.md).
- Uninstalling removes everything the plugin added.

## How it works

| Part | Language | Job |
| --- | --- | --- |
| `plugin/` | Perl | The Koha plugin: hooks, REST routes, settings, cache table |
| `builder/` | Rust | `carouselplus-builder`: reads Koha's database, normalizes ISBNs the way Koha does, checks which Amazon covers exist, writes ready-made JSON to the cache table |
| `frontend/` | Svelte | The OPAC carousel and the staff settings page |

On the OPAC home page a loader of a few hundred bytes fetches the carousel script, which asks
`/api/v1/contrib/carouselplus/carousels` for cached JSON in the page's language. The builder
runs when staff save settings and from Koha's nightly plugin cron job.

The .kpz ships static builder binaries for x86_64 and ARM (aarch64) Linux.

## Install

Download `koha-carouselplus-X.Y.Z.kpz` from [Releases](../../releases) and upload it in
Koha under Administration › Manage plugins. Then open the plugin's **Configure** page.
Turn on the `OPACAmazonCoverImages` system preference if it is off.

### Troubleshooting

- **No covers on the OPAC, and the settings page warns about the Content Security Policy.**
  Koha 25.05 and later can send a Content-Security-Policy (koha-conf.xml,
  `content_security_policy` › `opac`). Its built-in policy allows images only from Koha
  itself, so browsers refuse Amazon covers. Set `csp_header_value` to your policy with
  `https://images-na.ssl-images-amazon.com` added to `img-src`, then stop and start Plack.
- **Settings page errors** are logged in `plack-api-error.log` in Koha's log folder.
- **Builder errors** (it runs in the background) are in `carouselplus.log` in the same folder.
  To check that the server can reach Amazon:
  `.../CarouselPlus/bin/carouselplus-builder-x86_64 --check-cover 9780306406157`.
- After installing a new version, run `koha-plack --stop <instance>; koha-plack --start <instance>`.

## Develop

```sh
# Perl tests (no Koha needed)
cd plugin && prove -I. -It/lib t/
# Rust builder
cd builder && cargo test
# Front end
cd frontend && npm ci && npm test && npm run build
# Package (needs the front end built; add builder binaries to plugin/…/CarouselPlus/bin/)
plugin/build.sh
```

Try the builder against a Koha database without changing anything:

```sh
carouselplus-builder --koha-conf /etc/koha/sites/<instance>/koha-conf.xml --dry-run
```

## Release

After merging into `main`: **Actions › release › Run workflow**, type the new tag (for
example `v0.2.0`) and run it. The workflow stamps the version, runs every test, builds both
Linux binaries and the .kpz, and **publishes** release `v0.2.0` with them attached. There
is no draft to publish. This is the same flow as Koha Sentinel.

- Typing the tag of a release that already exists rebuilds its .kpz from that tag.
- Publishing a release yourself under Releases also builds and attaches the .kpz.
- Leftover draft releases are deleted on each run, so an old draft can't be published by
  mistake.

## License

GPL-3.0. See [LICENSE](LICENSE).

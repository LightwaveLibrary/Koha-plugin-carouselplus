# Translating Koha CarouselPlus

Everything the carousels say to patrons (buttons, cover descriptions, "by {author}") and
everything the settings page says to staff comes from
`plugin/Koha/Plugin/Pro/Koha/CarouselPlus/i18n/<lang>.json`.

This is the same system as Koha Yellow Sticky: the same file format, the same rule for
picking a language, and the same `I18N.pm` core.

The language is the one Koha writes into the page as `<html lang="es-ES">`: the patron's
OPAC language on the carousel, the staff member's language on the settings page. Nothing
needs setting up.

## Shipped languages

| Code | Language | State |
|---|---|---|
| `en` | English | Source text |
| `es` | Español | Draft, needs review by a native speaker |
| `fr` | Français | Draft, needs review by a native speaker |
| `cy` | Cymraeg (Welsh) | Draft, needs review by a native speaker |
| `gd` | Gàidhlig (Scottish Gaelic) | Draft, needs careful review by a native speaker |
| `ga` | Gaeilge (Irish) | Draft, needs careful review by a native speaker |

These are the same languages as Koha Yellow Sticky and Koha OfflinePlus.

## The file format

Each file is one flat JSON object: `"key": "text"`. `en.json` holds every key and is the source.

- `_language` is the language's own name.
- `{name}` is a placeholder. Keep every placeholder from the English text, in whatever order the
  sentence needs. The tests fail if one is lost or added.
- A key you leave out, or leave empty, shows in English.

How a language is picked: `fr-CA` uses `fr-ca.json` if it exists, otherwise `fr.json`, otherwise
English. The server does this in `I18N.pm`, the settings page in `frontend/src/lib/i18n.js`;
keep the two in step.

## Carousel titles

A carousel's title is not in these files: staff type it per language on the settings page.
A language left blank uses the English title, and a blank English title uses `default_title`.

## Adding a language

1. Copy `en.json` to `<code>.json`, using the base language code (`de`, `pt`) or a full tag if
   the variant matters (`pt-br`). Use lower case.
2. Translate the values. Leave the keys alone.
3. Run the tests: `cd plugin && prove -I. -It/lib t/`.
4. Update the list of shipped languages in `t/i18n.t` and in this file.

## What is not translated

- The plugin's name and one-line description in Koha's plugin list (Koha reads them from the
  plugin's metadata, which has one language).
- Book titles and authors: they come from the catalogue.

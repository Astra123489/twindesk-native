---
type: reference
tags: ["twindesk", "reference", "i18n"]
---

# Localization

TwinDesk ships **18 languages** in both the desktop shells and the web client. The English catalogue (`shared/lang/en.js`) contains **4,503 keys** at the pinned commit.

## Languages

Arabic (`ar`), German (`de`), English (`en`), Spanish (`es`), Persian (`fa`), French (`fr`), Hebrew (`he`), Indonesian (`id`), Italian (`it`), Punjabi (`pa`), Polish (`pl`), Brazilian Portuguese (`pt-BR`), Russian (`ru`), Sinhala (`si`), Turkish (`tr`), Ukrainian (`uk`), Simplified Chinese (`zh-CN`), Traditional Chinese (`zh-TW`). (`pick.js` is the locale chooser, not a language.)

Arabic, Persian and Hebrew are **right-to-left**; the look layer applies direction and mirrored layout.

## How strings work

- `shared/lang/en.js` is a dictionary `{ "English key": "English text" }`; other languages override keys, falling back to English for missing ones.
- `shared/lang/pick.js` chooses the locale from the saved setting / OS; `shared/i18n.js` exposes `I18n.t(key, vars)` with `{name}` interpolation; `windows/i18n.js` bridges it to the renderer.
- Every page uses `t('...')`, `tr('...')` or `I18n.t('...')`. The vault extractor captures these calls plus UI helper literals, which is why some labels appear with placeholders such as `{name}`.
- Translations live in `shared/lang/*.js` and `web/lang/*.js`; `TRANSLATIONS.md` explains how to contribute.
- Language can be changed live in **General › Language** (`api.setLanguage`).

## Native TwinDesk v0.1

The native app is **English-only** in v0.1; strings are centralised in page modules and `theme`/`model` so a Fluent or JSON catalogue can be added in phase 2 without touching layout. The vault page notes are the reference for every label that must exist in the native catalogue.

## Related

- [[02 UI/UI Components & Design Language]]
- [[06 Reference/Source Map]]

---
paths:
  - "src/**"
description: Enforces Svelte 5 runes ($state, $derived, $props) and passing svelte-check (UI-06).
---

When working in `src/`:
- Use Svelte 5 runes (`$state`, `$derived`, `$props`) exclusively. Never use legacy Svelte 4 `export let`, `$:`, or `writable` stores.
- Ensure `npm run check` (`svelte-check`) passes with 0 errors before finishing (`UI-06`).

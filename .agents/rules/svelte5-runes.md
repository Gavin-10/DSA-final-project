---
paths:
  - "src/**"
---

When writing or modifying SvelteKit / Svelte 5 frontend code in `src/`:
- Use Svelte 5 runes (`$state`, `$derived`, `$effect`, `$props`) exclusively. Never use Svelte 4 `export let`, `$:`, or `writable` stores.
- Implement the execution-time line chart as a dependency-free custom Svelte 5 SVG/Canvas component supporting linear/logarithmic Y-axis toggling and normalized theoretical complexity curves.
- Never measure algorithm execution duration in JavaScript; always consume the nanosecond/microsecond measurements streamed from the Rust backend.

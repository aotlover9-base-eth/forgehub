# ForgeHub UI Reform Log ("Obsidian Precision")

Branch: `ui/obsidian-precision` (created from `main`)

## Decisions Used (per `reform.md` §10)
- **D1:** Keep `Instrument Serif` on Landing (`LandingPage`) and public SSR pages (`/s/<owner>/<name>`), UI grotesk (`Roboto Flex`) inside app screens.
- **D1b:** Remove `observe-bg.jpg` and all `.liquid-glass*` / `backdrop-filter` rules from `.fh-app` shell and signed-in routes; keep a heavily dimmed static hero accent on `.fh-landing` (`opacity: 0.22`) over `#09090b` solid canvas.
- **D2:** Keep self-hosted `Roboto Flex` + `Roboto Mono` (`web/public/fonts/`), tighten heading scale via `font-variation-settings` (`wdth` 96, weight 600, tracking `-0.015em`).
- **D3:** Sky (`#7dd3fc`) for focus ring, selection, and `Public` chip; Emerald (`#34d399`) for verified SHA-256 trust / clean checks; Amber (`#fbbf24`) for danger warnings (`sudo`, `curl | sh`, unlisted notices); Red (`#f87171`) for blocked secrets / errors / destructive confirmations.
- **D4:** Single dark theme (`data-theme="dark"` in `web/index.html`).
- **D5:** Install & use `motion` (`motion/react` with `<MotionConfig reducedMotion="user">` + `<LazyMotion features={domAnimation} strict>`) across UI primitives and layout indicators.
- **D6:** Keep `@material/web` controls under the hood, re-skinned via `--md-sys-color-*` and `--md-sys-shape-*` inside `.fh-app`, supplemented by clean native semantic components (`CommandBar`, `TrustBadge`, `Callout`).

---

## Phase 0 — Baseline & Contrast Verification
- **Status:** Complete
- **Web Baseline (`task-1214`):**
  - `npm run lint`: 0 errors, 1 pre-existing warning (`ExplorePage.tsx:28`), `check-tokens: clean`
  - `npm run typecheck`: passed
  - `npx vitest run`: **15 files, 84 tests passed** (`0` failed)
  - `npm run build`: `index` JS `793.67 kB` (`203.43 kB` gz), lazy chunks `21.83 kB` gz -> total JS `225.26 kB` gz; CSS `39.14 kB` (`6.44 kB` gz)
- **Before Screenshots:** Copied baseline captures into `docs/screenshots/before/` (untracked).
- **Observe Reference Audit (`rg -n "observe|liquid-glass|backdrop-filter|--fh-observe"`):**
  - App CSS & tokens: `web/src/design/tokens.css`, `web/src/design/observe.css`, `web/src/index.css`
  - Shell & landing: `web/src/design/components/AppShell.tsx`, `web/src/pages/LandingPage.tsx`
  - Tests & docs: `web/src/design/observe.test.ts`, `web/src/design/design.test.ts`, `web/src/pages/landing-video.test.tsx`, `web/src/design/design.md`
  - Server SSR: `crates/forge-server/src/pages.rs`
  - Historical notes (untouched): `docs/design/PEAK-DIRECTION.md`, `docs/video/pipeline/build_scenes.py`
- **WCAG AA Contrast Matrix (Obsidian Precision):**
  - `#f4f4f5` (`--fh-text`) -> canvas `18.10:1`, surface `17.03:1`, raised `15.97:1`, code `17.90:1`
  - `#a1a1aa` (`--fh-text-2`) -> canvas `7.76:1`, surface `7.30:1`, raised `6.85:1`, code `7.68:1`
  - `#8b8b95` (`--fh-text-3`) -> canvas `5.90:1`, surface `5.55:1`, raised `5.20:1`, code `5.83:1`
  - `#34d399` (`--fh-emerald`) -> surface `9.74:1`, raised `9.13:1`, code `10.24:1`
  - `#fbbf24` (`--fh-amber`) -> surface `11.21:1`, raised `10.52:1`, code `11.79:1`
  - `#f87171` (`--fh-red`) -> surface `6.77:1`, raised `6.35:1`, code `7.11:1`
  - `#7dd3fc` (`--fh-sky`) -> surface `11.23:1`, raised `10.53:1`, code `11.80:1`
  - `#09090b` on `#f4f4f5` (primary filled button) -> `18.10:1`
  - `#5f6678` (`--fh-outline`, interactive borders/controls) -> canvas `3.47:1`, surface `3.26:1`, raised `3.06:1` (passes WCAG 3.0:1 non-text AA)

---

## Phase Checklist
- [x] **Phase 0:** Baseline checks, screenshot backup, Observe audit, contrast math
- [x] **Phase 1:** `motion` dependency (`npm install motion`), Obsidian token generator (`generate-tokens.mjs`), `.fh-app` scope (`theme.css` replacing `observe.css`), remove app smoke/blur, `theme.test.ts` — **PASSED** (15 files, 84 tests, CSS `36.42 kB` / `6.05 kB` gz, JS `203.38 kB` gz)
- [x] **Phase 2:** `AppShell` (`232px` rail + `layoutId="fh-nav-active"`, `56px` topbar search + `Ctrl+K`, compact-only FAB), restyled primitives + `CommandBar` / `TrustBadge` / `Callout`, `<MotionConfig reducedMotion="user"><LazyMotion features={domAnimation} strict>`, jsdom shims, `DesignPage`, `design.md` — **PASSED** (15 files, 88 tests; `index` JS `234.83 kB` gz, CSS `40.70 kB` / `6.56 kB` gz; async-split / unused landing CSS trim planned in Phase 3/5)
- [ ] **Phase 3:** Page-by-page layout reform (1..7) + unit test updates
- [ ] **Phase 4:** Server SSR `PAGE_CSS` reform (`crates/forge-server/src/pages.rs`) + `forge-server` tests
- [ ] **Phase 5:** Full E2E (`e2e-web.sh`), visual goldens (`visual-web.sh --update` + eye review + verify run), zero-CDN check, new screenshots & collages, doc sync

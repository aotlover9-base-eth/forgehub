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
- [x] **Phase 3:** Page-by-page layout reform (1..7) + unit test updates — **PASSED** (15 files, 89 tests passed; commits `90207b2` Home+Library, `f142d35` Editor, `d1b7d16` Snippet, `76c6752` Collections, `d9ea6d1` Explore+Profile+Settings, `8c89a32` Auth+Device+NotFound+ErrorBoundary, `d8e4b62` Landing+CSS optimization)
- [x] **Phase 4:** Server SSR `PAGE_CSS` reform (`crates/forge-server/src/pages.rs`) + `forge-server` unit test (`page_css_uses_obsidian_without_observe_glass`) + workspace test suite — **PASSED** (commit `d14fed3`, `cargo fmt --check`, `cargo clippy -p forge-server -- -D warnings`, `cargo test --workspace` clean)
- [x] **Phase 5:** Full E2E (`scripts/e2e-web.sh` 3 passed / 1 skipped visual, zero axe violations across all signed-in & signed-out routes at 360/768/1280px), visual goldens (`scripts/visual-web.sh --update` -> eye review + 360px mobile Landing & Library row-wrap fixes -> `scripts/visual-web.sh` pass without `--update`), zero-CDN check (`rg "https?://" web/dist`), updated `docs/screenshots/*.jpg` & collages, doc sync (`web/e2e/{a11y.spec.ts,visual/visual.spec.ts,visual/README.md}`) — **PASSED**

## Final Metrics & Bundle Notes
- **Tests (Unit + Integration + E2E):** Final post-edit pass: `vitest` (`15 files, 90 tests passed`), `cargo test --workspace`, `e2e-web.sh`, `visual-web.sh`.
- **Bundle Size (`npm run build`):**
  - Baseline (Phase 0): `index` JS `793.67 kB` (`203.43 kB` gz), lazy chunks `21.83 kB` gz -> total `225.26 kB` gz JS; CSS `39.14 kB` (`6.44 kB` gz).
  - Obsidian Precision (Phase 5): `index` JS `857.63 kB` (`228.81 kB` gz, delta **`+25.38 KB` gz**, within `<= +30 KB` cap); lazy chunks `34.23 kB` gz (`DashboardPage`, `LoginPage`, `SignupPage`, `ForgotPasswordPage`, `ResetPasswordPage`, `NotFoundPage` code-split from `index`); CSS `39.71 kB` (`6.89 kB` gz; `tokens.css`+`theme.css` reduced from `tokens.css`+`observe.css` while adding Obsidian layout/landing/component rules).
- **Bundle Tradeoff Note:** `motion@14.14.0` (`domAnimation` + `MotionConfig`) adds ~29 KB gz runtime across the app; initial-paint `index` JS stays at `+25.38 KB` gz (`<= +30 KB`), while summed JS across all lazy chunks reaches `263.04 kB` gz (`+37.78 KB` gz across all routes combined).
- **Decisions Taken Beyond Defaults:**
  - Removed unused `--md-sys-color-*-fixed*` / duplicate light+dark color scheme blocks from `tokens.css` (single dark theme D4) and removed unused `@material/web/icon/icon.js` from `md.ts`.
  - Replaced non-subset icons `playlist_add` -> `library_books` and `link_off` -> `close` in `CollectionPage.tsx`.
  - Made `LandingPage`'s `TerminalDemoCard` use CSS/React state + `IntersectionObserver` so standalone `<LandingPage />` tests without `LazyMotion` work seamlessly and respect `reducedMotion`.
  - Replaced topbar `aria-label` mismatch at `1280px` using `.fh-topbar__search-label` visible text + `aria-hidden="true"` on `<kbd>` and clip-path sr-only at `<600px`.
  - Updated `.fh-owner-link` to `--fh-sky` underlined to satisfy WCAG 2.2 `link-in-text-block`.

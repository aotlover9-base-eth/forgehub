# ForgeHub Design System ("Obsidian Precision")

The component library lives in `web/src/design/`. Everything visual in the app
is built from these components plus the CSS custom properties in `tokens.css`
and `fonts.css` (`scripts/check-tokens.mjs` enforces zero literal colours, radii,
or font sizes outside those token files). The dev gallery at `/__design` shows
every primitive and semantic state.

## Foundations

- **One dark theme (`data-theme="dark"` in `web/index.html`):** solid layered
  obsidian surfaces (`--fh-canvas: #09090b`, `--fh-rail: #0c0d10`,
  `--fh-surface: #111216`, `--fh-surface-raised: #171920`,
  `--fh-code: #0a0b0e`) bounded by crisp 1px hairlines (`--fh-line-subtle`,
  `--fh-line`, `--fh-line-strong`). Zero photographic wallpaper or glass blur in
  `.fh-app`.
- **Semantic safety colours:** colour carries verification state rather than
  chrome decoration:
  - **Emerald (`--fh-emerald`):** verified `sha256` hashes, clean scans.
  - **Amber (`--fh-amber`):** risky commands (`sudo`, `curl | sh`), warnings.
  - **Red (`--fh-red`):** blocked secrets, API errors, destructive actions.
  - **Sky (`--fh-sky`):** keyboard focus rings (`2px`, `2px` offset) and `Public` chip tint.
- **Typography & shape:** self-hosted `Roboto Flex` for UI, `Roboto Mono` with
  `tabular-nums` for commands/YAML/hashes, `Instrument Serif` scoped strictly to
  the landing and SSR public `h1` headlines. Architectural radii (`4px` / `6px` /
  `8px` / `12px` / `16px`; `9999px` for small badges/avatars only).
- **Density:** `forgehub-density` (`comfortable` / `compact`) controls list row
  block padding via `--fh-row-pad-block`.

## Rules That Apply to Every Component

- Tokens only. New visual values require tokens in `generate-tokens.mjs`.
- Semantic states always pair an icon with readable text (never colour alone).
- One primary filled action per page header; never duplicate it with a desktop FAB.
- Logical CSS properties (`margin-inline-start`, `inset-inline-*`, `text-align: start`)
  keep RTL mirroring intact.
- Text is never truncated in snippet lists or code blocks; long lines wrap.

## Motion Language (`motion/react` via `LazyMotion`)

- App root wraps with `<MotionConfig reducedMotion="user"><LazyMotion features={domAnimation} strict>`.
- Use `m.*` primitives inside components.
- Active rail indicator glides with `layoutId="fh-nav-active"` (`spring`,
  `stiffness: 500, damping: 40`).
- Route mounts fade/rise `6px` over `160ms`; hover transitions are CSS `border-color`
  only (`120ms`); list stagger caps at 8 items (`20ms` step). No bouncing, no blur
  animations, no looping decorative motion in the workspace shell.

## Components

- **`AppShell` (`components/AppShell.tsx`):** Adaptive three-class shell (`<600`
  compact bottom bar + compact-only FAB; `<840` icon rail; `>=840` `232px` left
  rail with brand header, `Settings` footer nav, and `56px` top bar with search
  trigger). Exactly one `<nav>` renders per width class.
- **`Button` / `IconButton` / `CopyIconButton` / `Fab` (`components/core.tsx`):**
  Restyled `@material/web` controls (`filled`, `tonal`, `outlined`, `text`, `36px`
  button height, `8px` radius).
- **`StatusChip` / `TrustBadge` / `CommandBar` (`components/core.tsx`):**
  Visibility badge, icon+text cryptographic/lint status badge, and recessed
  `$ fg ...` command bar with inline copy state.
- **`Callout` / `Card` / `PageHeader` / `CodeBlock` / `EmptyState` / `ErrorState`
  (`components/surfaces.tsx`):** `Callout` sets `role="alert"` only for
  `danger` and `role="region"` otherwise.
- **`TextField` / `SearchBar` / `Tabs` / `Menu` / `Switch` / `Checkbox` / `Radio`
  / `SelectField` / `SegmentedControl` / `FilterChip` (`components/inputs.tsx`):**
  Accessible wrappers over Material Web + controlled search/selection state.
- **`DiffView` / `ConfirmDialog` / `ToastProvider`:** Guttered diff rows with
  semantic emerald/red tints and tokenized dialog/snackbar surfaces.

## Icon Subset (`web/public/fonts/material-symbols.woff2`)

Only glyphs present in the self-hosted font subset render (unknown names appear as
raw text): `access_time`, `account_circle`, `add`, `app_registration`, `arrow_back`,
`bookmark`, `call_split`, `check`, `chevron_right`, `clear`, `close`, `code`,
`content_copy`, `contrast`, `create`, `dark_mode`, `delete`, `devices`, `download`,
`edit`, `error`, `expand_more`, `explore`, `file_download`, `file_upload`,
`filter_list`, `grade`, `help`, `history`, `home`, `https`, `info`, `key`,
`library_books`, `light_mode`, `link`, `local_offer`, `lock`, `login`, `logout`,
`menu`, `more_vert`, `person`, `phonelink`, `play_arrow`, `public`, `refresh`,
`report`, `restore`, `save_alt`, `schedule`, `search`, `sell`, `send`, `settings`,
`share`, `shield`, `sort`, `star`, `tag`, `terminal`, `update`, `upload`,
`verified`, `visibility`, `visibility_off`, `warning`, `watch_later`.

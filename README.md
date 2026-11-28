![ForgeHub - save a command once, run it anywhere](docs/banner.jpg)

<div align="center">

# ForgeHub (`fg`)

### Stop playing archaeologist in your `.zsh_history` at 2 AM.

_Your best 6-flag shell spells should not die when you wipe a laptop - or leak your API keys into a random gist._

<br/>

**Codeverse Hackathon · Round 1 · Team "Tactic"**  
**Aashi Jain** (Team Leader · [@birdie-pal](https://github.com/birdie-pal)) · **Nikhil Gupta** ([@aotlover9-base-eth](https://github.com/aotlover9-base-eth)) · **Naeva** ([@naeva01](https://github.com/naeva01))

<br/>

[Why You Need This](#-the-problem-every-dev-pretends-is-fine) · [The 20-Second Glow-Up](#-the-20-second-glow-up) · [Visual Tour](#-see-it-in-action) · [Quickstart](#-try-it-in-30-seconds) · [Technical Deep Dive](#-under-the-hood--the-nerdy-stuff)

</div>

---

## The Problem Every Dev Pretends Is Fine

You finally nailed that nightmare `docker` + `iptables` + `ffmpeg` command after 40 minutes of trial and error.

Two weeks later?
1. You switch machines -> **it is trapped inside `.zsh_history` on the old box.**
2. You check your notes -> **you pasted a live `Bearer` token right next to it.**
3. You grab someone else's `curl | sh` gist -> **one silent upstream edit runs commands you never reviewed.**
4. You try a live terminal recorder -> **you literally have to execute destructive commands on your machine just to record them.**

**ForgeHub turns fragile shell history into hash-locked, secret-checked, portable runbooks.**

---

## The 20-Second Glow-Up

### 1. Paste Steps One-by-One (Zero Live Execution!)

Traditional recorders hook your shell and actually run your commands while recording. **ForgeHub (`fg record`) does not execute a single byte while saving:**

```console
$ fg record prod-check --description "Check containers and disk space"
Step 1> docker compose ps
Step 2> curl -fsS http://127.0.0.1:8080/api/v1/health
Step 3> df -h /var/lib/docker
Step 4> [Enter]

Saved `prod-check` (3 steps) -> mode: steps · hash: 62536143
```

### 2. Try Sneaking In an API Key. I Dare You.

Accidentally paste a Stripe key, AWS secret, Bearer token, or `DB_PASSWORD=...`? Blocked **before anything touches disk or server**:

```console
$ fg record oops-deploy
Step 1> curl -H "Authorization: Bearer sk_live_demo1234567890abcd" https://api.example.com/deploy
Blocked: potential Bearer token detected in step 1 (value never echoed; nothing written).
```

### 3. Upstream Edited a Public Snippet? Caught Red-Handed.

Every remote runbook pins to a SHA-256 hash in local `trust.db`. Even `-y` **refuses** to skip a changed byte:

```console
$ fg run alice/docker-setup -y
! HASH CHANGED since last trusted run (a18c4410 -> e904d21b)
  --- trusted (v2)
  +++ current (v3)
  - pg_dump "$DB" | gzip > backup.sql.gz
  + pg_dump "$DB" | zstd > backup.sql.zst
forgehub: refused - hash changed and no interactive terminal to re-approve (exit 2)
```

---

## Old Way vs. ForgeHub Way

| What Usually Happens | With ForgeHub (`fg`) |
|---|---|
| `history \| grep docker` -> sadness | `fg find docker` -> instant fuzzy match |
| Execute dangerous commands just to record them | Paste each line into `fg record` safely (`--live` still optional) |
| Leak `API_KEY=...` in shared docs | Blocked upfront locally and on server save |
| Run blind `curl \| sh` scripts | Full command plan + SHA-256 hash shown before `[y/N]` |
| Rewrite the same path/URL 5 times | `fg parameterize` turns literals into `{{VARIABLE}}` prompts |
| Pay SaaS tax to share team runbooks | `$0` self-hosted Docker Compose + Caddy stack |

---

## See It in Action

Every screen sorted cleanly in workflow order, captured straight from a local self-hosted instance. Click any collage to inspect it full-bleed:

<p align="center">
  <img src="docs/screenshots/collage-overview.jpg" alt="01 Landing, 02 Home, 03 Library, and 04 Explore sorted collage" width="100%" />
</p>

<p align="center">
  <img src="docs/screenshots/collage-workflow.jpg" alt="05 Editor, 06 Snippet Detail, 07 Collections, and 08 Zero-JS Public Page sorted collage" width="100%" />
</p>

<p align="center">
  <img src="docs/screenshots/collage-account.jpg" alt="09 Profile and 10 Security Settings sorted collage" width="100%" />
</p>

<details>
<summary><strong>Open All 10 Individual Screenshots Full-Width (01 - 10)</strong></summary>

<br/>

**01. Landing**  
<img src="docs/screenshots/landing.jpg" alt="Landing page" width="100%" />

**02. Home Dashboard**  
<img src="docs/screenshots/home.jpg" alt="Home page" width="100%" />

**03. Snippet Library**  
<img src="docs/screenshots/library.jpg" alt="Library page" width="100%" />

**04. Explore Public Runbooks**  
<img src="docs/screenshots/explore.jpg" alt="Explore page" width="100%" />

**05. New Snippet Editor**  
<img src="docs/screenshots/editor.jpg" alt="Editor page" width="100%" />

**06. Snippet Detail & Danger Warnings**  
<img src="docs/screenshots/snippet.jpg" alt="Snippet page" width="100%" />

**07. Collections & Read-Only Share Links**  
<img src="docs/screenshots/collection.jpg" alt="Collection page" width="100%" />

**08. Zero-JS Public Snippet Page**  
<img src="docs/screenshots/public-page.jpg" alt="Public page" width="100%" />

**09. User Profile**  
<img src="docs/screenshots/profile.jpg" alt="Profile page" width="100%" />

**10. Security & CLI Settings**  
<img src="docs/screenshots/settings.jpg" alt="Settings page" width="100%" />

</details>

---

## Try It in 30 Seconds

### Local CLI (`~/.forgehub`)

```console
cargo install --path crates/forge-cli
forgehub alias install                  # registers `fg`
fg init
fg record hello                         # paste steps, hit Enter on an empty line
fg hello                                # previews commands + hash, asks [y/N], runs
```

### Self-Hosted Sync Server ($0 Docker Setup)

```console
git clone https://github.com/aotlover9-base-eth/forgehub.git
cd forgehub
cp .env.example .env                    # set FORGEHUB_SECRET_KEY and FORGEHUB_DOMAIN
docker compose up -d --build
```

Point your CLI at your server:

```console
export FORGEHUB_REGISTRY=https://localhost
fg login                                # browser device-code approval
fg push hello --public
fg run alice/docker-setup
```

> Linux CLI builds from source cleanly via the pinned toolchain in `rust-toolchain.toml` (no prebuilt release tarballs shipped here yet). Self-hosted deployments also include a web dashboard once running (`docker compose up`). Deployment guide: [docs/deploy.md](docs/deploy.md).

---

## Under the Hood & The Nerdy Stuff

All the architecture specs, security guarantees, benchmarks, CLI tables, and environment knobs live down here.

<div align="left">

![Release](https://img.shields.io/badge/release-v0.1.6-FFFFFF?style=flat-square&labelColor=0D1117)
![Tests](https://img.shields.io/badge/tests-630%20passing-2EA043?style=flat-square&labelColor=0D1117)
![License](https://img.shields.io/badge/license-MIT-9E9E9E?style=flat-square&labelColor=0D1117)
![Rust](https://img.shields.io/badge/Rust-DEA584?style=flat-square&logo=rust&logoColor=black&labelColor=0D1117)
![axum](https://img.shields.io/badge/axum-0.8-5B8DEF?style=flat-square&labelColor=0D1117)
![React](https://img.shields.io/badge/React-19-61DAFB?style=flat-square&logo=react&logoColor=black&labelColor=0D1117)
![TypeScript](https://img.shields.io/badge/TypeScript-5.9-3178C6?style=flat-square&logo=typescript&logoColor=white&labelColor=0D1117)
![SQLite](https://img.shields.io/badge/SQLite-003B57?style=flat-square&logo=sqlite&logoColor=white&labelColor=0D1117)
![Docker](https://img.shields.io/badge/Docker-2496ED?style=flat-square&logo=docker&logoColor=0D1117)

</div>

### Architecture & Metrics

- **Zero-unsafe core & CLI:** `#![forbid(unsafe_code)]` enforced on `forge-core` and `forge-cli`, sharing one canonical YAML parser, danger linter, secret scanner, and SHA-256 hasher with the Axum `0.8` server.
- **Single-file SQLite backend:** `WAL` mode + `FTS5` full-text search, immutable version history, optimistic concurrency (`ETag` / `412`), Argon2id password hashing, SHA-256 hashed bearer tokens, and server-rendered fallback pages at `/s/<owner>/<name>` (zero JS required; private snippets always answer `404`).
- **Footprint & bounds:** ~10 MB CLI binary, ~5 ms `--version` startup, text-only YAML snippets capped at `<= 64 KiB` (no binary uploads), zero external CDNs or telemetry.
- **Test coverage:** `546` Rust tests (`208` CLI, `215` Core including 10 doctests, `123` Server + 2 `#[ignore]`d perf benchmarks) and `84` Vitest tests (`15` suites), plus WCAG 2.2 AA `axe` checks and tokenized UI styling (`~750` i18n strings ready for translation).
- **Engineering log:** `22` core build milestones + `29` Peak hardening packages recorded in [PROGRESS.md](PROGRESS.md) and [reports/](reports/).

### Enforced Safety Boundaries

- **Nothing executes unseen:** Every run renders substituted commands, owner, version, and hash before execution.
- **Graduated consent:** Own snippet -> `[y/N]`. Another user's snippet -> first time requires typing `yes` to pin the SHA-256 hash in `trust.db`.
- **Fail-closed automation:** Non-TTY runs exit `2` on unskippable trust prompts; `-y` cannot override hash changes or first-time foreign trust.
- **Terminal spoofing defense:** Strips ANSI escapes, carriage returns, and Unicode bidi/isolate control characters before displaying remote snippet fields.
- **Bounded exception (`ADR 0011`):** Collection share links grant read-only access with expiration and revocation, never execution permissions.

Details: [docs/security.md](docs/security.md) · [docs/threat-model.md](docs/threat-model.md).

<details>
<summary><strong>Full CLI Command Reference (Local, Cloud, Utility & Flags)</strong></summary>

<br/>

**Local** (offline, `~/.forgehub`):

| Command | Purpose |
|---|---|
| `fg <name>` / `fg run <name>` | Preview substituted commands + hash, ask confirmation, execute |
| `fg record <name>` | Stepwise paste capture (`:undo`, `:cancel`, blank line to save; `--live` for shell hook) |
| `fg new` | Create snippet from template in `$EDITOR` |
| `fg list` · `fg show <name>` · `fg search <text>` | Inspect and search local snippets |
| `fg find <text>` | Fuzzy search across local snippets and cached cloud names |
| `fg lint <name>` | Danger lints + secret scan (`0` clean, `1` warnings, `2` blocking) |
| `fg edit` · `fg rename` · `fg delete` · `fg tag` · `fg clone` | Manage local snippet files |
| `fg parameterize <name>` | Extract repeated URLs/paths into `{{variable}}` prompts |
| `fg import` · `fg export` | Import/export YAML snippets (Forgenesis supported) |
| `fg analyze` · `fg stats` | Offline bash/zsh/fish history miner and run statistics |
| `fg backup` · `fg restore` | Tar archive backup/restore of `~/.forgehub` |

**Cloud** (requires `fg login`):

| Command | Purpose |
|---|---|
| `fg login` · `fg logout` · `fg whoami` | RFC-8628 device-code auth and session state |
| `fg push <name> [--public]` | Publish snippet or create a new immutable version |
| `fg pull <name>` | Pull remote snippet to local library |
| `fg status` · `fg diff <name>` | Compare local vs cloud revisions |
| `fg history <name>` · `fg rollback <name>` | View version log or republish an older revision |
| `fg fork <owner>/<name>` | Fork public snippet into your account |
| `fg edit <owner>/<name>` | Edit remote snippet cleanly and push updated version |
| `fg collection` | Create, order, share, and execute multi-snippet runbooks |
| `fg remote list\|show\|delete\|visibility\|search` | Manage server-side snippets directly |
| `fg trust list\|add\|show\|revoke <owner>/<name>` | Manage local `trust.db` approvals |
| `fg activity` | View/export account activity events |

**Utility:** `fg ui` (ratatui TUI) · `fg doctor` · `fg config` · `fg cache list|clear|prune|path` · `fg update --check` · `forgehub self-check` · `fg completions <shell>` · `fg alias install|uninstall|show` · `fg help <topic>`.

**Common flags:** `--json` · `--dry-run` · `-y` (own snippets only) · `--offline` · `--color auto|always|never` (`NO_COLOR`) · `-v`.

See [docs/cli-reference.md](docs/cli-reference.md) and [docs/user-guide.md](docs/user-guide.md).

</details>

<details>
<summary><strong>Environment Configuration (CLI & Server Variables)</strong></summary>

<br/>

| Variable | Meaning |
|---|---|
| `FORGEHUB_REGISTRY` | CLI: registry URL (or pass `--registry` / configure via `fg config`) |
| `FORGEHUB_HOME` | CLI: local snippet directory (default `~/.forgehub`) |
| `FORGEHUB_TOKEN` | CLI: bearer token override for automation |
| `FORGEHUB_CREDENTIAL_STORE` | CLI: `auto` (default), `file`, or `keyring` |
| `FORGEHUB_SECRET_KEY` | Server: session signing key (`>= 32` random bytes) |
| `FORGEHUB_DOMAIN` | Server (Compose/Caddy): served hostname (default `localhost`) |
| `FORGEHUB_ALLOW_SIGNUP` | Server: enable/disable public registration (`true`/`false`) |
| `FORGEHUB_BASE_URL` | Server: external base URL for share/public metadata |
| `FORGEHUB_TRUST_PROXY` | Server: honor `X-Forwarded-For` / `X-Real-IP` only from loopback/private proxy peers (`true` in Compose, `false` default) |
| `FORGEHUB_GIST_API_BASE` | Server: GitHub API base for Gist imports (default `https://api.github.com`) |
| `FORGEHUB_SMTP_URL` | Server: SMTP URL for password-reset emails |
| `FORGEHUB_MAIL_FROM` | Server: sender address for password-reset emails |

</details>

### Development Checks

```console
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cd web && npm ci --legacy-peer-deps && npm run lint && npm run typecheck && npm test -- --run && npm run build
```

### Documentation

[User Guide](docs/user-guide.md) · [CLI Reference](docs/cli-reference.md) · [API](docs/api.md) · [OpenAPI](docs/openapi.yaml) · [Self-Hosting](docs/self-hosting.md) · [Deploy](docs/deploy.md) · [Operations](docs/operations.md) · [FAQ](docs/faq.md) · [Known Gaps](docs/known-gaps.md) · [Forgenesis Migration](docs/forgenesis-migration.md) · [Security Policy](SECURITY.md) · [Contributing](CONTRIBUTING.md) · [Changelog](CHANGELOG.md) · [Demo Data Pack](demo-data/) (105 starter snippets)

## License

MIT - [LICENSE](LICENSE)

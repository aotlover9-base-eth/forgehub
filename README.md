<h1 align="center">FORGEHUB</h1>

<p align="center">
  <img src="docs/hero.png" alt="ForgeHub: save a command once, run it anywhere" width="100%" />
</p>

<p align="center">
  <b>Save, check, and run shell commands as named snippets.</b><br />
  A self-hosted web dashboard and the <code>fg</code> command-line tool, with the same safety checks in both.
</p>

<p align="center">
  <b>Codeverse Hackathon Project</b> &middot; Team <b>"Tactic"</b><br />
  Contributors:
  <a href="https://github.com/aotlover9-base-eth">@aotlover9-base-eth</a> &middot;
  <a href="https://github.com/naeva01">@naeva01</a> &middot;
  <a href="https://github.com/birdie-pal">@birdie-pal</a>
</p>

<p align="center">
  <a href="#part-1-gui-web-dashboard">GUI</a> &middot;
  <a href="#part-2-cli-fg">CLI</a> &middot;
  <a href="#documentation">Docs</a>
</p>

ForgeHub has two parts:

1. **GUI:** a web dashboard, served by the self-hosted server, for managing and sharing snippets in a browser.
2. **CLI:** the `fg` command-line tool for recording and running snippets in the terminal. It works on its own, without the server.

Both parts apply the same safety checks: secrets are blocked before saving, and nothing runs without showing you the commands first.

---

## Part 1: GUI (Web Dashboard)

The GUI is a web app that runs on your own server. Use it to organize snippets, browse public ones, and share them with others.

**What it does**

- **Library:** view, search, and organize all your snippets.
- **Editor:** create and edit snippets, with secret detection and danger warnings shown before saving.
- **Snippet detail:** view the full command plan, version history, and the SHA-256 hash.
- **Explore:** browse snippets that others have made public.
- **Collections:** group snippets into ordered runbooks and share them through read-only links that can expire or be revoked.
- **Public pages:** shared snippets open as plain pages that need no JavaScript. Private snippets are never exposed.
- **Profile and security settings:** manage your account and CLI access.

**Install and run**

```
git clone https://github.com/aotlover9-base-eth/forgehub.git
cd forgehub
cp .env.example .env
docker compose up -d --build
```

Set `FORGEHUB_SECRET_KEY` and `FORGEHUB_DOMAIN` in `.env` before starting. Then open `https://localhost` (or your domain) in a browser.

**Screenshots**

<p align="center">
  <img src="docs/screenshots/collage-overview.jpg" alt="Landing, Home, Library and Explore pages" width="100%" />
</p>

<p align="center">
  <img src="docs/screenshots/collage-workflow.jpg" alt="Editor, Snippet Detail, Collections and Public Page" width="100%" />
</p>

<p align="center">
  <img src="docs/screenshots/collage-account.jpg" alt="Profile and Security Settings" width="100%" />
</p>

---

## Part 2: CLI (`fg`)

The CLI records and runs snippets from the terminal. Snippets are stored locally in `~/.forgehub`. Connecting to a server is optional and only needed for syncing and sharing.

**What it does**

- **Records without executing.** Steps are pasted in and saved. Nothing is run while recording.
- **Blocks secrets.** API keys, tokens, and passwords are rejected before anything is saved.
- **Previews before running.** Each run shows the exact commands and a SHA-256 hash, then asks for confirmation.
- **Detects changes.** Shared snippets are pinned by hash. If one changes after you trusted it, the run is refused until you re-approve.
- **Syncs with the server.** Push, pull, fork, and view version history of snippets.

**Install**

```
cargo install --path crates/forge-cli
forgehub alias install
fg init
```

**Connect to a server (optional)**

```
export FORGEHUB_REGISTRY=https://localhost
fg login
```

**Common commands**

```
fg record <name>        # save a snippet (paste steps, empty line to finish)
fg <name>               # preview and run it
fg list                 # list local snippets
fg show <name>          # view a snippet
fg find <text>          # search snippets
fg lint <name>          # check for dangerous commands and secrets
fg push <name>          # upload to the server (add --public to share)
fg pull <name>          # download from the server
fg run <owner>/<name>   # run a shared snippet
fg backup               # back up ~/.forgehub
```

<p align="center">
  <img src="docs/screenshots/collage-cli.jpg" alt="ForgeHub CLI workflow screenshots" width="100%" />
</p>

Full list: [CLI Reference](docs/cli-reference.md).

---

## Documentation

[User Guide](docs/user-guide.md) · [CLI Reference](docs/cli-reference.md) · [Self-Hosting](docs/self-hosting.md) · [Security](docs/security.md) · [FAQ](docs/faq.md)

## License

MIT. See [LICENSE](LICENSE).

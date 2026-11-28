# ForgeHub

ForgeHub is a command-line tool for saving, checking, and running shell commands. Commands are stored as named snippets and can be synced to a self-hosted server and shared.

## What it does

- **Saves commands.** Record a sequence of shell commands under a name and run it later with `fg <name>`. Recording does not execute anything.
- **Blocks secrets.** API keys, tokens, and passwords are detected and rejected before a snippet is saved.
- **Previews before running.** Each run shows the exact commands and a SHA-256 hash, then asks for confirmation.
- **Detects changes.** Shared snippets are pinned by hash. If one changes after you trusted it, ForgeHub refuses to run it until you re-approve.
- **Syncs and shares.** Push snippets to your own server, keep version history, and share them publicly or through read-only links.
- **Includes a web dashboard** for browsing and editing snippets.

## Install

### CLI

```
cargo install --path crates/forge-cli
forgehub alias install
fg init
```

### Server (optional, Docker)

```
git clone https://github.com/aotlover9-base-eth/forgehub.git
cd forgehub
cp .env.example .env
docker compose up -d --build
```

Set `FORGEHUB_SECRET_KEY` and `FORGEHUB_DOMAIN` in `.env` before starting. To connect the CLI to the server:

```
export FORGEHUB_REGISTRY=https://localhost
fg login
```

## Basic usage

```
fg record <name>      # save a snippet (paste steps, empty line to finish)
fg <name>             # preview and run it
fg list               # list local snippets
fg push <name>        # upload to the server (add --public to share)
fg run <owner>/<name> # run a shared snippet
```

## Screenshots

<p align="center">
  <img src="docs/screenshots/collage-overview.jpg" alt="Landing, Home, Library and Explore pages" width="100%" />
</p>

<p align="center">
  <img src="docs/screenshots/collage-workflow.jpg" alt="Editor, Snippet Detail, Collections and Public Page" width="100%" />
</p>

<p align="center">
  <img src="docs/screenshots/collage-account.jpg" alt="Profile and Security Settings" width="100%" />
</p>

## Documentation

[User Guide](docs/user-guide.md) · [CLI Reference](docs/cli-reference.md) · [Self-Hosting](docs/self-hosting.md) · [Security](docs/security.md) · [FAQ](docs/faq.md)

## License

MIT. See [LICENSE](LICENSE).

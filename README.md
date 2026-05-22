<div align="center">

# ▮▮▮&nbsp; BAR

**An analog-style instrument panel for your Claude Code usage.**

Token burn, rate-limit windows, per-project cost, and session history —
the numbers behind the statusline, on a proper gauge.

[![CI](../../actions/workflows/ci.yml/badge.svg)](../../actions/workflows/ci.yml)
&nbsp;
![Platforms](https://img.shields.io/badge/platforms-macOS%20Windows%20Linux-1b1712?style=flat-square)
&nbsp;
![Stack](https://img.shields.io/badge/Rust%20%2B%20React%20%2B%20Tauri-ff9e2c?style=flat-square)

</div>

---

Bar reads the data Claude Code already writes to disk and renders it as a live
desktop dashboard. It's a [Tauri](https://tauri.app) app — a Rust core with a
React UI — so it ships as one small native binary, no Electron.

<div align="center">
  <img src="docs/screenshot.png" alt="The Bar dashboard — live status, token usage, cost, and projects" width="760" />
</div>

## The readout

- **Live status** — 5-hour and 7-day usage windows with reset countdowns.
- **Token usage** — input / output / cache tokens, charted hourly (24 h) and daily (14 d).
- **Projects & sessions** — token and cost per project, expandable to individual sessions.
- **Cost** — today / last-7-days / all-time spend, with a daily bar chart.

## How it works

Bar's primary source is the files Claude Code already writes under `~/.claude`:

| File | What Bar reads |
| --- | --- |
| `metrics/costs.jsonl` | per-session token + cost records |
| `projects/**/*.jsonl` | session transcripts — per-message token usage |

For the **live quota card**, Bar additionally makes one authenticated request per
refresh to Claude's `/usage` endpoint (`api.anthropic.com`), reusing the
credentials Claude Code already stored — or a token you paste in Settings. That
request is the only network traffic Bar generates.

### Live quota tracking (optional)

The exact 5 h / 7 d quota percentages are handed by the Claude Code harness only
to its *statusline command* — they are never written to disk. Bar can capture
them by becoming that statusline:

1. **Settings → Live quota tracking → Enable.**
2. Bar patches `~/.claude/settings.json` so Claude Code runs `bar statusline`
   (a backup is saved to `settings.json.bak`; the change is reversible).
3. `bar statusline` prints the usual 3-row status line **and** caches the real
   quota data to `~/.claude/usage-tracker/latest.json` for the dashboard.

Without it, Bar falls back to token-based rolling-window estimates.

## Build from source

You need the **Rust toolchain** and **Node.js**, plus the system libraries Tauri
links against.

<details>
<summary><strong>Linux system libraries</strong></summary>

**Debian / Ubuntu**

```sh
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev \
                 libsoup-3.0-dev libdbus-1-dev pkg-config
```

**Fedora**

```sh
sudo dnf install webkit2gtk4.1-devel gtk3-devel librsvg2-devel \
                 libsoup3-devel dbus-devel pkgconf-pkg-config
```

**Arch**

```sh
sudo pacman -S webkit2gtk-4.1 gtk3 librsvg libsoup3 pkgconf
```

**NixOS** — a `shell.nix` is included; prefix the commands below with
`nix-shell --run "…"`.
</details>

```sh
npm install
npm run tauri dev        # run the app
npm run tauri build      # produce a distributable bundle

cd src-tauri && cargo test   # backend unit tests
```

`tauri build` emits `.deb` / `.rpm` / `.AppImage` on Linux, `.msi` on Windows,
and `.dmg` on macOS. The AppImage is the most portable; end users never need the
`-dev` packages.

## Layout

```
src/            React UI — one component per dashboard card
src/lib/        Tauri command wrappers, shared types, formatting
src-tauri/src/  Rust core — data readers, /usage client, statusline bridge
```

The Rust side does every read and aggregation; React only renders. Each backend
module carries its own unit tests — see `cargo test`.

## Troubleshooting

**Wayland crash** — `Error 71 Protocol error dispatching to Wayland display`:
some compositors disagree with WebKitGTK. Bar already exports
`WEBKIT_DISABLE_DMABUF_RENDERER=1`; if it still crashes, force XWayland:

```sh
GDK_BACKEND=x11 ./src-tauri/target/release/bar
```

## Requirements

[Claude Code](https://claude.com/claude-code) must be installed — Bar reads its
data directory. Bar surfaces your own usage only, and makes no network calls
beyond the single authenticated `/usage` request described above.

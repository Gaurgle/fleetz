# fleetz

![Rust](https://img.shields.io/badge/rust-stable-dea584?logo=rust)
![Platform](https://img.shields.io/badge/platform-macOS%20·%20Linux-lightgrey)
![License](https://img.shields.io/badge/License-MIT-green)
![TUI](https://img.shields.io/badge/TUI-ratatui-cba6f7)

One terminal dashboard for all your git repos: what changed, what is dirty,
what is behind, which PRs are open and what CI says.

![fleetz detail view](docs/screenshots/detail.png)

fleetz is the interactive sibling of [repoz](https://github.com/Gaurgle/repoz).
repoz prints the picture once and exits. fleetz is the one you leave open in a
tmux pane: it keeps itself current and puts fetches, branch cleanup, PRs and CI
one keystroke away.

## Features

- **Every repo at a glance.** Recent GitHub activity, local uncommitted or
  unpushed work, and repos that are behind, grouped and sorted so the worklist
  comes first.
- **Live CI and PRs.** A `◉` lamp per repo (green, red, blinking orange while
  running) and open PR counts, from one cheap GraphQL call.
- **Opens instantly.** The first frame paints from a disk cache. GitHub and
  your folders load in the background.
- **Watch mode.** Re-polls GitHub and re-sweeps your repos on an interval. A
  push from another machine shows up as `behind` within seconds.
- **Nine views per repo.** `info`, `commits` (with a lazygit-style graph),
  `reflog`, `graph`, `worktrees`, `branches`, `ci` (runs, jobs, logs, rerun
  and cancel), `notes` (rendered markdown and todo boards) and `changes`.
- **Light on the network.** Fetches skip file contents (`blob:none`), big
  fetches wait for you to ask, and polling slows down when your GitHub
  allowance runs low.
- **Contribution strip.** Three years of activity, from GitHub or from your
  local commits.
- **Print mode.** `fleetz --print` writes a one-shot report, as repoz does.

## A closer look

**CI.** Every workflow run on every branch. The inspector shows the selected
run's jobs and steps, its log or its workflow file. `a` reruns, `x` cancels.

![ci view with a run's jobs and steps](docs/screenshots/ci.png)

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/commits.png" alt="commits view with graph"><br><b>Commits.</b> Full history with a lazygit-style graph and per-commit churn.</td>
    <td width="50%"><img src="docs/screenshots/graph.png" alt="graph view"><br><b>Graph.</b> git's own <code>log --graph</code>, wrapped to the pane.</td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/worktrees.png" alt="worktrees view"><br><b>Worktrees.</b> Each linked checkout with its branch, dirt and sync state.</td>
    <td><img src="docs/screenshots/branches.png" alt="branches view"><br><b>Branches.</b> Local and remote branches in one list.</td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/branch-overlay.png" alt="branch overlay"><br><b>Branch cleanup.</b> <code>b</code> switches branches or deletes merged ones.</td>
    <td><img src="docs/screenshots/notes.png" alt="notes view with rendered markdown"><br><b>Notes.</b> The repo's markdown and todo boards, rendered.</td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/help.png" alt="help overlay"><br><b>Help.</b> <code>?</code> lists every key.</td>
    <td><img src="docs/screenshots/settings.png" alt="settings overlay"><br><b>Settings.</b> <code>,</code> edits the config live.</td>
  </tr>
</table>

**Compact grid.** `v` packs the whole fleet into a few rows for a small tmux pane.

![compact grid view](docs/screenshots/compact.png)

## Install

You need the Rust toolchain.

```bash
git clone https://github.com/Gaurgle/fleetz.git
cd fleetz
cargo install --path .
```

You also need:

- `git`
- `gh`, signed in with `gh auth login`
- a [Nerd Font](https://www.nerdfonts.com/) in your terminal, or set
  `icons = "plain"` in the config
- `lazygit` (optional, for `Enter`)

## Usage

```bash
fleetz                                # what changed since I last sat down
fleetz --since 1w                     # the last week
fleetz --since 1w --author andreas    # only my commits
fleetz -a -p                          # everything, with the PR list
fleetz -d                             # local dirty repos only, no GitHub
fleetz --print                        # one-shot report, then exit
```

| Flag | What it does |
|------|--------------|
| *(none)* | Activity since the last time slot boundary (work, evening, night) |
| `--since DATE` | Activity since DATE: `2026-03-15`, `yesterday`, `3d`, `1w` |
| `--before DATE` | Only repos pushed before DATE |
| `-t`, `--today` | Activity since midnight |
| `-a`, `--all` | All divergence, regardless of time |
| `-d`, `--dirty` | Local changes only, no GitHub call |
| `--author NAME` | Filter commits by author |
| `-p`, `--prs` | Show the full open PR list in the repo pane |
| `--watch`, `--no-watch` | Force watch mode on or off for this session |
| `--interval SECS` | Watch refresh interval |
| `--print` | Print a report instead of opening the TUI |

With `--print`, `-s`, `-r`, `--commits N` and `--no-glyphs` work as they do in
repoz, and a `/owner/repo` argument reports one repo. `fleetz --help` lists
them all.

## Keys

| Key | Action |
|-----|--------|
| `1` `2` `3` `4`, `Tab` | Focus repo list, repo pane, inspector, contributions |
| `j` `k` | Move in the focused pane |
| `J` `K` | Drive the next pane without leaving this one |
| `[` `]` | Step the repo pane through its views |
| `v` | Switch between the detail view and the compact grid |
| `/` | Fuzzy search by name, owner or author; `#dirty`, `#behind`, `#ci`, `#prs` filter |
| `t` | Change the time window |
| `h` `l` | Move between columns in the compact grid |
| `gg` `G` | First, last entry in the focused pane |
| `gt` `gT` | Cycle repo groups, show all |
| `f` `F` | Fetch this repo, fetch all |
| `b` | Branches: switch, or clean up merged ones |
| `Enter` `e` `o` | Open in lazygit, `$EDITOR`, a shell |
| `O` | Open the PR or CI run in the browser |
| `yy` `yp` | Copy the thing under the cursor, or its path or URL |
| `r` `R` | Refresh, reload and rediscover |
| `w` | Toggle watch mode |
| `,` | Settings |
| `?` | Help |
| `q` | Quit |

The mouse works too: click to focus, drag borders to resize, scroll anywhere.
Every key, in every view, is in the [manual](docs/manual.md#keybindings).

## Config

Optional, at `~/.config/fleetz/config.toml`. Every key has a default.

```toml
repo_dir = "~/repos"            # where your clones live
extra_dirs = ["~/.dotfiles"]    # more places to look
work_start = 9                  # time slots: work, evening, night
work_end = 18
watch = true                    # start in watch mode
refresh_interval = 60           # seconds between local sweeps
github_poll_interval = 30       # seconds between GitHub polls
icons = "nerd"                  # or "plain" without a Nerd Font

[groups]                        # for the g filter
work = ["api", "infra", "frontend-app"]
```

The `,` settings overlay edits the common keys live. Every key and what it
costs is in the [manual](docs/manual.md#config).

## More

- [docs/manual.md](docs/manual.md): every view, status word, key and config
  key in detail
- [docs/ideas.md](docs/ideas.md): the design backlog
- [docs/architecture.md](docs/architecture.md): the code map

Personal project, used daily. Config keys may still change before 1.0.

fleetz was named `epoz` before. That name now belongs to
[epoz](https://github.com/Gaurgle/epoz), a modular dashboard app.

## Credits

The commit graph is a port of [lazygit](https://github.com/jesseduffield/lazygit)'s
(`pkg/gui/presentation/graph/` at `v0.59.0`), including nine of its test
fixtures. lazygit is MIT licensed; see [NOTICES.md](NOTICES.md).

[repoz](https://github.com/Gaurgle/repoz) is the source of fleetz's discovery
rules, time slots and status vocabulary.

Built with [ratatui](https://github.com/ratatui/ratatui),
[crossterm](https://github.com/crossterm-rs/crossterm),
[tokio](https://github.com/tokio-rs/tokio),
[reqwest](https://github.com/seanmonstar/reqwest) and
[clap](https://github.com/clap-rs/clap).

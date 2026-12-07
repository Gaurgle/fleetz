# Fetch size filter design

Status: **accepted by Andreas on 2026-12-08.** Written against `main` at
`a58990e`; line numbers drift, follow the symbols. It amends
[fetch-outcome-contract.md](fetch-outcome-contract.md) amendment 4 (the
automatic-fetch cap): the cap stays, and a per-file filter comes before it.

## Problem

On 2026-12-07 a push to `bonsai-education/content` added several GB of
files. Bash repoz fetches every clone with no size limit and prints nothing
until the fetches end. Each run downloaded about 3.4 GB. A cancelled run
left its temp pack, and the next run started again from zero. Fleetz capped
its own fetches at `fetch_max_mb`, so it held the repo and showed
`fetch over N MB, press f`. That kept the download away, and it also kept
the behind count, the incoming commits and the graph away.

Neither tool exists to download file contents. Both need the history: the
behind count, the commit list and the graph. File contents are the user's
business, through a pull or a checkout in their own terminal.

## Decision

1. **Fetch history, skip big files.** Every fetch passes
   `--filter=blob:limit=<N>`. The server sends all commits and trees and every
   file up to N. It omits each file larger than N.
2. **N is a config key.** `fetch_file_max_mb`, default 10. `0` means no
   filter, which is the fetch of today.
3. **The clone becomes partial.** The first filtered fetch sets
   `remote.<name>.promisor=true` and `remote.<name>.partialclonefilter` in the
   clone's own config. Later fetches in the user's terminal use the same
   filter. A checkout or a merge that needs a skipped file downloads it then.
   Andreas accepted this change to his clones.
4. **No hidden downloads.** Every git command that fleetz runs sets
   `GIT_NO_LAZY_FETCH=1` (git 2.44 and later). A log, a stat or a diff that
   touches a skipped file then fails. It does not download the file.
5. **Say what was skipped.** Fleetz lists the skipped files of the incoming
   range with `git rev-list --objects --missing=print HEAD..@{u}`. Each line
   that starts with `?` is a skipped file. The row and the detail pane say
   `N big files not fetched`. A commit that touches a skipped file has no line
   counts and says `big file not fetched` in their place.
6. **The cap stays as a backstop.** `fetch_max_mb` (200) still bounds the
   whole fetch. A push of many small files, or a server that does not
   support filters, can still be large. `f` still lifts the cap. `f` does
   not lift the filter.

Rejected:

- **No fetch, refs from `git ls-remote` and counts from the GitHub API.**
  The graph and the commit list need the commits on disk. Repos that are not
  on GitHub would get no count.
- **`--filter=tree:0` or `blob:none`.** They skip small files too. Line
  counts then go blank for every incoming commit. With `tree:0`, a later
  checkout downloads trees one at a time, which is very slow.

## Measured

git 2.50.1, a `file://` remote with `uploadpack.allowFilter=true`, run
2026-12-08:

| Case | Downloaded | Behind | Line counts |
|---|---|---|---|
| 5 MB file and a small file, `blob:limit=1m` | 2.8 KiB | correct | fail for the commit with the big file |
| 20 MB file, then a small commit, `blob:limit=10m` | under 24 KiB in total | correct | as above |

`git show origin/main:small.txt` read the small file. With
`GIT_NO_LAZY_FETCH=1`, `git log --numstat` on the big commit failed with
`could not fetch ... from promisor remote`. It did not download.

## Where it lands in the code

- `git.rs::git_cmd` adds `GIT_NO_LAZY_FETCH=1` to every command.
- `git.rs::FETCH_ARGS` gets the filter from the config.
- `git.rs` commit log with `--numstat`: one missing file fails the whole
  `git log`. On that failure, run the log again without stats, then get
  stats per commit. A commit whose stat fails is marked as having a skipped
  file.
- A skipped-files probe after each successful fetch, stored on the fetch
  facts, drawn by the row and the detail pane.
- `README.md`: the `fetch_file_max_mb` key, the new row text and the
  partial clone note.
- `fetch-outcome-contract.md`: amendment 5, which points here.

## Tickets

In order. Each one lands with a test in `git/real_repo_tests.rs` that uses a
`file://` remote with `uploadpack.allowFilter=true`.

1. **FZ-126, filtered fetch and no lazy fetch.** Config key, `FETCH_ARGS`,
   `GIT_NO_LAZY_FETCH`. Test: a 20 MB file upstream, the fetch receives under
   1 MB, the behind count is right.
2. **FZ-127, commit log survives a skipped file.** The fallback above. Test:
   the incoming range lists every commit, and only the big commit has no
   counts.
3. **FZ-128, show what was skipped.** The probe, the row text and the detail
   pane text. Test: the probe counts the skipped files, and a full clone
   reports none.

## Bash repoz

Fixed directly on 2026-12-08, outside this ticket list, because it hung on
every run. `run_git` sets `GIT_NO_LAZY_FETCH=1`, every fetch passes
`--filter=blob:limit=10m`, and `--stat` lists a range without stats when
its stat log fails. The print mode (FZ-46 to FZ-51) inherits fleetz's
behavior when it replaces the script.

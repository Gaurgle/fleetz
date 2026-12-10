# Fetch size filter design

Status: **accepted by Andreas on 2026-12-08**, revised the same day from a
10 MB per-file limit to no file contents. Written against `main` at
`a58990e`; line numbers drift, follow the symbols. It amends
[fetch-outcome-contract.md](fetch-outcome-contract.md) amendment 4 (the
automatic-fetch cap): the cap stays, and the filter comes before it.

## Problem

On 2026-12-07 a push to `bonsai-education/content` added about 3.6 GB.
Bash repoz fetches every clone with no size limit and prints nothing until
the fetches end. Each run downloaded GBs. A cancelled run left its temp
pack, and the next run started again from zero. Fleetz capped its own
fetches at `fetch_max_mb`, so it held the repo and showed
`fetch over N MB, press f`. That kept the download away, and it also kept
the behind count, the incoming commits and the graph away.

Neither tool exists to download file contents. Both need the history: the
behind count, the commit list and the graph. File contents are the user's
business, through a pull or a checkout in their own terminal.

## Decision

1. **Fetch history, no file contents.** Every fetch passes
   `--filter=blob:none`. The server sends all commits and trees. It omits
   every file whose contents the clone does not have.
2. **The clone becomes partial.** The first filtered fetch sets
   `remote.<name>.promisor=true` and `remote.<name>.partialclonefilter` in the
   clone's own config. Later fetches in the user's terminal use the same
   filter. A checkout or a merge that needs a file downloads it then.
   Andreas accepted this change to his clones.
3. **No hidden downloads.** Every git command that fleetz runs sets
   `GIT_NO_LAZY_FETCH=1` (git 2.44 and later). A log, a stat or a diff that
   needs a missing file then fails. It does not download the file.
4. **Commits whose files are not local have no line counts.** A commit
   whose file contents the clone lacks shows `not downloaded` in place of
   its `+N -N`. Commits with their files present keep their counts. Amended
   2026-12-10 (FZ-127 ruling 1 on #185, wording his): this is not only an
   incoming commit. A fast-forward pull checks out the tip, so the
   intermediate commits of a pulled branch still lack their files. The
   counts appear once a checkout or diff downloads them.
5. **The cap stays as a backstop.** `fetch_max_mb` (200) still bounds the
   whole fetch. A server that does not support filters sends everything.
   `f` still lifts the cap. `f` does not lift the filter.

Rejected:

- **No fetch, refs from `git ls-remote` and counts from the GitHub API.**
  The graph and the commit list need the commits on disk. Repos that are not
  on GitHub would get no count.
- **`--filter=blob:limit=10m`, a per-file limit.** Accepted first, then
  measured on the real push: most of its 3.6 GB was files under 10 MB, so the
  fetch was still GBs.
- **`--filter=tree:0`.** A later checkout downloads trees one at a time,
  which is very slow. Trees are small, so `blob:none` costs little more.

## Measured

git 2.50.1, run 2026-12-08.

| Case | Result |
|---|---|
| Scratch, `file://` remote, 5 MB file and a small file, `blob:limit=1m` | 2.8 KiB downloaded, behind count correct |
| `bonsai/content`, 1508 commits behind, `blob:none`, first fetch | 3.8 MB pack downloaded, 30 s in total |
| `bonsai/content`, second fetch | 1 s |

The first filtered fetch of a full clone also wrote a 4 GB pack with an
empty `.promisor` file. Of its 57,750 objects, 55,970 were already in the
older packs, so it was a local copy, not a download. It cost about 27 s and
doubles the disk use of those objects until a `git gc`. A later fetch does
not repeat it.

With `GIT_NO_LAZY_FETCH=1`, `git log --numstat` on an incoming commit failed
with `could not fetch ... from promisor remote`. It did not download.

## Where it lands in the code

- `git.rs::git_cmd` adds `GIT_NO_LAZY_FETCH=1` to every command.
- `git.rs::FETCH_ARGS` adds `--filter=blob:none`.
- `git.rs` commit log with `--numstat`: one missing file fails the whole
  `git log`. On that failure, run the log again without stats, then get
  stats for the commits whose files are present. A commit whose files the
  clone lacks is marked `counts_missing`, drawn as `not downloaded`.
- `README.md`: the partial clone note and the `not downloaded` text.
- `fetch-outcome-contract.md`: amendment 5, which points here.

## Tickets

In order, filed 2026-12-08 under M1. Each one lands with a test in `git/real_repo_tests.rs` that uses a
`file://` remote with `uploadpack.allowFilter=true`.

1. **FZ-126 ([#184](https://github.com/Gaurgle/fleetz/issues/184)), filtered fetch and no lazy fetch.** `FETCH_ARGS` and
   `GIT_NO_LAZY_FETCH`. Test: a 20 MB file upstream, the fetch receives under
   1 MB, the behind count is right, and no later git call downloads the file.
2. **FZ-127 ([#185](https://github.com/Gaurgle/fleetz/issues/185)), commit log survives missing files.** The fallback above. Test:
   the range lists every commit, local commits keep their counts, and
   incoming commits have none.
3. **FZ-128 ([#186](https://github.com/Gaurgle/fleetz/issues/186)), say `not downloaded`.** The row, the detail pane and the
   inspector text for a commit without counts. Test: the text appears for a
   commit whose files are missing and not for one whose files are present.

## Bash repoz

Fixed directly on 2026-12-08, outside this ticket list, because it hung on
every run. `run_git` sets `GIT_NO_LAZY_FETCH=1`, every fetch passes
`--filter=blob:none`, and `--stat` lists a range without stats when its
stat log fails. The print mode (FZ-46 to FZ-51) inherits fleetz's behavior
when it replaces the script.

## Print mode length

Filed with this design, not part of it: FZ-129
([#183](https://github.com/Gaurgle/fleetz/issues/183)) limits `fleetz --print`
to the newest 10 commits per range, with `--commits <N|all>` for more. The
row counts stay exact. Counting 1,463 commits took 0.02 s; printing thousands
of lines through bash took about 2 minutes.

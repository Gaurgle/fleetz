# Fleetz coordinator handoff

The baton between leads: at most 60 lines, read on every start. GitHub
(the issues and https://github.com/users/Gaurgle/projects/1) holds status,
each issue its record and rulings, `docs/agent-log.md` finished work, the
owner's dated words and the practical notes. Also read `release-plan.md`.

## Current lead

Baton released 2026-12-10 13:55 CET by session `4ebb943a`
(`claude-fable-5-1`, at-a, took over 11:20 on his "continue"):
retired by automatic handoff at 75% context. No worker, reviewer or
background command running; `main` CI green.
`main` at `6e86267` (the FZ-127 merge) after FZ-126 `41fc9c4` and
FZ-129 `10b4065` today. The `0.7.1` bump (his word 12-10 14:05) is
the last commit; he tags `v0.7.1` on it (`release.yml` publishes).

## Standing authority

| What | Granted | Scope | Until |
|---|---|---|---|
| Integrate under safe-merge; coordination docs straight to `main` | 2026-10-01 setup, `CLAUDE.md` Ship policy | the release effort | revoked by word |
| Choose and dispatch tickets from the board | 2026-10-27 11:05, "you, as the lead, have authority to decide what tickets to start on" | two workers plus one `fz-small`; look items stop for him; FZ-52 and the `0.7.0` bump need his explicit word; issues only on his yes | revoked by word |
| Small look changes merge without his try | 2026-10-02 | a character, color, label, status line, small row or badge; new screens, keys, config keys and test edits still his | revoked by word |
| Existing-test exception | validation contract in `agent-workflow.md` | a compile-forced new field with no assertion changed | revoked by word |
| Refactor batch (ended) | 2026-11-09 15:14 to 11-19 about 18:45, "refactoring can probably stop here now" (log) | FZ-103 to FZ-124 all Done; R2 (FZ-125) and the survey's seams need a new word | the refactor lands or revoked by word |

Astra is the preferred lead. No `cargo install`, tag or release. His
FZ-45 look rules (10-27, log) apply; subjects end with `(#n)`.

## In flight

- FZ-126 (#184), FZ-129 (#183) and FZ-127 (#185) Done 12-10 (log,
  records on the issues). `main` CI 48549387764 green, worktrees
  swept, no branch left. His parallel word of 13:17 ("you can do
  more tickets in parallel if it fits") was given to this session;
  the successor asks before reading it as standing.
- Wait on his word: the F1 ruling (#166), FZ-100 (#157), FZ-102 (#159), the build label,
  FZ-114 (#171, not on the board), FZ-125 (#182), the survey seams
  (log, "Survey after the app-split batch"); FZ-83, FZ-95 follow-ups.

## Open questions

- `scripts/measure-modules`? The flaky `poll/tests.rs:1282` test
  (his)? Older in the log.

## Next step

Successor: nothing is running or owed to CI; ask him before
dispatching. Candidates he has named: FZ-128 (#186,
unblocked by FZ-127, text `not downloaded`, his word 12-10 13:15)
and FZ-97 (#154). Release note: FZ-126 and FZ-127 both landed, so
the "no release between them" hold is over; the bump class is his
(a new flag `--commits` and a model field). Owed: the waiting
tickets explained one by one ("the build label" is untraceable).

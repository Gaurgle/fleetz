# Fleetz coordinator handoff

The baton between leads: at most 60 lines, read on every start. GitHub
(the issues and https://github.com/users/Gaurgle/projects/1) holds status,
each issue its record and rulings, `docs/agent-log.md` finished work, the
owner's dated words and the practical notes. Also read `release-plan.md`.

## Current lead

Session `4ebb943a` (`claude-fable-5-1`, at-a) took over 2026-12-10
11:20 CET on his "continue"; the 11-19 baton was released, no agent
or other lead running, no worktrees. `main` now at `41fc9c4` (the
FZ-126 merge) on top of his own commits since `v0.7.0` at `159af0c`
(fetch filter design, FZ-126 to 129 filed, quit y/n) and `98a5b24`
(strip levels, 12-05). `Cargo.toml` still `0.7.0`; bump class his.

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

- FZ-127 (#185) In progress since 12-10 13:10 on his "yes" to
  "Dispatch FZ-127 now?": worker opus/high running, base `6a5f394`,
  branch `feat/fz-127-log-without-stats`, worktree
  `.claude/worktrees/fz-127`; record and ruling 1 (counts missing
  for any commit whose files the clone lacks, new
  `Commit.counts_missing`) on #185. No release before it lands.
- FZ-129 (#183) In progress since 12-10 13:25 on his "you can do
  more tickets in parallel if it fits" (13:17): worker opus/medium
  running, base `be0de2d`, branch `feat/fz-129-print-commit-cap`,
  worktree `.claude/worktrees/fz-129`; no `git.rs` edit (ruling 1 on
  #183). Bash repoz's matching cap is his, in `~/repos/repoz`.
- Lead ruling for his review: F1's `include_str!` test change (#166).
- Survey seams (log, "Survey after the app-split batch": G1 `git.rs`,
  `ui/header.rs`, S1, A1j) and FZ-125 #182 wait on his word.
- Wait on his word: FZ-100 (#157), FZ-102 (#159), the build label,
  FZ-97 (#154); FZ-114 (#171, a feature, not on the board, filed 11-10
  on his "put the contributions restore on a ticket"); FZ-83 and FZ-95
  follow-ups in the log.

## Open questions

- `scripts/measure-modules`? The flaky fixed-dir test in
  `poll/tests.rs:1282` (an existing test, his)? Older in the log.

## Next step

Finish FZ-127 and FZ-129: scope check, review, commit, CI, verify,
gate, merge (FZ-129 may stop at Ready to integrate if a golden
recording changes). Then FZ-128 (#186, blocked on FZ-127) and FZ-97
(#154) as worker slots free, under his parallel word of 13:17.
FZ-128 says `not downloaded` (his word 12-10 13:15, on #186). Owed:
the waiting tickets explained one by one (FZ-100, FZ-102, FZ-97,
FZ-114; "the build label" is untraceable, ask).

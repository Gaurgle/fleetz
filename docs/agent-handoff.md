# Fleetz coordinator handoff

The baton between leads: at most 60 lines, read on every start. GitHub
(the issues and https://github.com/users/Gaurgle/projects/1) holds status,
each issue its record and rulings, `docs/agent-log.md` finished work, the
owner's dated words and the practical notes. Also read `release-plan.md`.

## Current lead

Baton held by session `c504a609` since 2026-12-17 17:17 CET
(`claude-opus-5-5`, his `/model` switch from `claude-fable-5-1` in the
same session), on his "get going" and "you do the tickets that makes
sense". The previous lead `4ebb943a` released it 2026-12-10 13:55.
`v0.7.1` is tagged; `main` was `22440aa`, CI green, at takeover.

**Unattended run**, his word 2026-12-17, "you can do the autonomous
mode". Scope, in order: FZ-128, FZ-97, FZ-130, then FZ-92 (#149) and
FZ-90 (#147) built to Ready to integrate for his look, not merged. Cap:
those five tickets, or 2026-12-18 05:00 CET. Stop: a safe-merge condition
fails or is unclear, a blocker survives two fix cycles, `main` CI red,
usage limit near. Merge opt-in `claude.agentMergeUntil` is set to the
cap on his yes to the guard; unset it when the run ends.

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

- FZ-128 (#186) Done 12-17, merge `283e317` (log, record on the issue).
- FZ-97 (#154): In progress, cause found, worker on the small fix of
  ruling 1 (issue). It runs alone: other builds would skew its times.
- FZ-130 (#187): the larger launch fix, added to the run after FZ-97
  on his word 12-17 (issue); `fz-architect`'s check is running.
- Wait on his word: FZ-84 (#141, written before FZ-64's tabs; needs
  edits to existing title tests), the F1 ruling (#166), FZ-100 (#157), FZ-102 (#159), the build label,
  FZ-114 (#171, not on the board), FZ-125 (#182), the survey seams
  (log, "Survey after the app-split batch"); FZ-83, FZ-95 follow-ups.

## Open questions

- `scripts/measure-modules`? The flaky `poll/tests.rs:1282` test
  (his)? Older in the log.

## Next step

Review FZ-97's fix, then FZ-130, FZ-92 and FZ-90 for his look. Owed: the
waiting tickets explained one by one ("the build label" is
untraceable).

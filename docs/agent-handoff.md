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
mode". Scope: FZ-128, FZ-97, FZ-130. He asked at 21:07 for "a good
place to stop soon", so FZ-92 and FZ-90 left the scope and the run ends
with FZ-130. Cap: 2026-12-18 05:00 CET. Stop: a safe-merge condition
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

- FZ-128 (#186) and FZ-97 (#154) Done 12-17, merges `283e317` and
  `8637270` (log, records on the issues).
- FZ-130 (#187): review 1 found one blocker; rework round 1 of 2 is
  running (ruling 2 on the issue).
- Filed on his yes 12-17, Backlog: FZ-131 (#188, slow local history,
  architect's check first), FZ-132 (#189, small files with a fetch).
- Wait on his word: FZ-84 (#141, written before FZ-64's tabs; needs
  edits to existing title tests), the F1 ruling (#166), FZ-100 (#157), FZ-102 (#159), the build label,
  FZ-114 (#171, not on the board), FZ-125 (#182), the survey seams
  (log, "Survey after the app-split batch"); FZ-83, FZ-95 follow-ups.

## Open questions

- `scripts/measure-modules`? The flaky `poll/tests.rs:1282` test
  (his)? Older in the log.

## Next step

Review and merge FZ-130, then end the run and release the baton. Next
candidates on his word: FZ-132, FZ-131, FZ-92 (#149), FZ-90 (#147). Owed: the
waiting tickets explained one by one ("the build label" is
untraceable).

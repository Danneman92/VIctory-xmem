# Session summary

Hand-off notes for agent work in this repository, so the next session starts from where the last one stopped instead
of cold. Keep it short: overwrite the "Latest session" section at the end of each session, in that session's last
commit; durable lessons belong in `.claude/memory/corrections.tsv`, figures and reasoning in
`docs/ARCHITECTURE-PERF.md`, not here.

Format: date, what was worked on, outcome, open follow-ups in the order to take them, gotchas for next time.

## Latest session

- 2026-12-02, later: research and the counters it asked for, on the branch `pin-and-counters` off `main` (not
  pushed, not on `main`). `main` is as before: 30.4 fps, 33.2 ms a frame at 9,354 draws (`play-20261202-150300`).
- Two research reports, read from source and the record, citations not checked line by line:
  `docs/RESEARCH-VICTORY-PERF.md` and `docs/RESEARCH-UNIFIED-MEMORY-STACK.md`. Both find the card the limit (busy
  98 %, a serial chain of about 12,000 small pieces a frame) and no single large gain for the mean frame; the memory
  layer costs hitches, not the mean.
- RADV's pipeline cache key is pinned (`RADV_BUILD_ID` in `setup.sh`); a Mesa rebuild kept the key and `warm` made
  nothing.
- Counters built for one diagnostics run (`docs/ARCHITECTURE-PERF.md`, section 10): first touches by read or write,
  the audit of card writes to pages that go up (`VICTORY_PAGE_AUDIT=1`), scopes for clamp passes, placed copies and
  joints. The run:
  `EXE=target/x86_64-pc-windows-msvc/diag/victory.exe ./run.sh play VICTORY_PORT_TIMES=1 VICTORY_PAGE_AUDIT=1`.
- Open, in order:
  1. That diagnostics run and its analysis, if section 10 has no run yet: the `page touches:` line at the go mark and
     at the end, the `renderer port RT: the host's scopes` line.
  2. By what it shows, from the reports' lists: a copy in RAM and a copy on the card for pages the card only reads
     (first a move that does not wait for the queue); the texture cache on the card; resolved records (size it first
     in the harness with the three named pipelines); the floor test for mesh draws as state-template executions.
  3. From before: pages refused in `move_batch` take the wave's budget again at every wave; moving takes 11 to 17 s
     of the residency thread in two minutes; waits for the shared reservation (121 in two minutes at the last trace).
  4. Clean-ups: the thread that makes pages ahead of a first touch (7c7e524, no gain measured), and the
     measurement-only fields of the `picked_textures` frame line.
  5. From other trees, undecided: `VICTORY_THIN_ORDER`, the early depth test (b97c80a), the launch guard (17d812f);
     upstream's FSR and interface plane work against ours (the `fsr-output` branch is still on the fork).
- Gotchas: `descriptor::tests::views_die_with_their_resource` crashes the whole test run and is skipped (cause not
  known). `victory-hle` has five failing tests that predate this session (three in `gameinput`, one in `net`, one in
  `xgamesave`), not looked into. The `fork` remote was renamed with the repository; the local folder is still
  `VIctory-xmem`. `local/cache/pipelines/` holds two key folders (7.8 GB each); the older one, `…b8fa4cd6e701b9c9`,
  can go. `run.conf` is the commented file of `run.conf.example`; the one before it is
  `local/run.conf.before-rdna-profile`. Documents the record names as `PERF-PLAN.md`, `RESEARCH-*.md` and
  `docs/reviews/` are in the history at 71955de.

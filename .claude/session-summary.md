# Session summary

Hand-off notes for agent work in this repository, so the next session starts from where the last one stopped instead
of cold. Keep it short: overwrite the "Latest session" section at the end of each session, in that session's last
commit; durable lessons belong in `.claude/memory/corrections.tsv`, figures and reasoning in
`docs/ARCHITECTURE-PERF.md`, not here.

Format: date, what was worked on, outcome, open follow-ups in the order to take them, gotchas for next time.

## Latest session

- 2026-12-02, later: research, counters and the texture passes on a thread of their own, on the branch
  `pin-and-counters` off `main` (not pushed, not on `main`). `main` is as before: 30.4 fps, 33.2 ms a frame at 9,354
  draws (`play-20261202-150300`). The branch: 30.2 fps, 33.8 ms at 9,539 draws, title textures 74 ms late on average
  where they were 1.6 s (`play-20261202-191006`); the walk's frame time the same, the drive's 2.5 ms more.
- Two research reports, read from source and the record, citations not checked line by line:
  `docs/RESEARCH-VICTORY-PERF.md` and `docs/RESEARCH-UNIFIED-MEMORY-STACK.md`. Both find the card the limit (busy
  98 %, a serial chain of about 12,000 small pieces a frame) and no single large gain for the mean frame; the memory
  layer costs hitches, not the mean.
- RADV's pipeline cache key is pinned (`RADV_BUILD_ID` in `setup.sh`); a Mesa rebuild kept the key and `warm` made
  nothing.
- The diagnostics run for the reports' open questions (`play-20261202-170019`, section 10 of
  `docs/ARCHITECTURE-PERF.md`; counters in 2fa6df9, `VICTORY_PAGE_AUDIT=1`, scopes with `VICTORY_PORT_TIMES=1` in the
  diagnostics build): of 1,986 pages on the card the CPU reached, the card had changed 8; pool 15's bouncing pages
  are first read (2,252 of 3,095), pool 7's first written (806 of 811); CPU reads of the card run at 27 MB/s plain
  and 437 MB/s streamed; placed copies and joints take 0.13 ms of card time a frame, clamp passes 0.57 ms.
- `docs/PLAN.md` is the one-screen overview of what is done and what is left; keep it current.
- Open, in order:
  1. The guard change (d5fcf1b, `inplace::follow_texture`) had its run (`play-20261202-194149`): preparing on the
     drive stayed (7.1 ms a frame against 7.2; 4.3 on `main`), the drive's frame is 35.5 ms at 9,000 draws (36.7
     before it, 34.2 on `main`), textures 71 ms late. Whether guards are set less often is not known: the release
     build does not count them. Next: a diagnostics run of this build (the line `asking about title memory per
     frame`, beside `play-20261202-192011`), then keep the change, or take it out as
     `docs/tried/guard-again.patch` and bound the looks. Whether the branch goes to `main` is the user's to say.
  2. The audit is done: with every window write told, the card changed none of 1,473 pages the CPU reached. The
     writers through the window are DirectStorage's.
  3. Then: the move that does not wait for the queue for pages the card only reads, toward a copy in RAM plus a copy
     on the card; resolved records (size it first in the harness); the floor test for mesh draws as state-template
     executions. Dropped by the run: fewer full waits of our own.
  4. From before: pages refused in `move_batch` take the wave's budget again at every wave; moving takes 11 to 17 s
     of the residency thread in two minutes; waits for the shared reservation (121 in two minutes at the last trace).
  5. Clean-ups: the thread that makes pages ahead of a first touch (7c7e524, no gain measured), and the
     measurement-only fields of the `picked_textures` frame line.
  6. From other trees, undecided: `VICTORY_THIN_ORDER`, the early depth test (b97c80a), the launch guard (17d812f);
     upstream's FSR and interface plane work against ours (the `fsr-output` branch is still on the fork).
- Gotchas: `descriptor::tests::views_die_with_their_resource` crashes the whole test run and is skipped (cause not
  known). `victory-hle` has five failing tests that predate this session (three in `gameinput`, one in `net`, one in
  `xgamesave`), not looked into. The `fork` remote was renamed with the repository; the local folder is still
  `VIctory-xmem`. `local/cache/pipelines/` holds two key folders (7.8 GB each); the older one, `…b8fa4cd6e701b9c9`,
  can go. `run.conf` is the commented file of `run.conf.example`; the one before it is
  `local/run.conf.before-rdna-profile`. Documents the record names as `PERF-PLAN.md`, `RESEARCH-*.md` and
  `docs/reviews/` are in the history at 71955de.

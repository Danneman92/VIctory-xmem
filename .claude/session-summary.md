# Session summary

Hand-off notes for agent work in this repository, so the next session starts from where the last one stopped instead
of cold. Keep it short: overwrite the "Latest session" section at the end of each session, in that session's last
commit; durable lessons belong in `.claude/memory/corrections.tsv`, figures and reasoning in
`docs/ARCHITECTURE-PERF.md`, not here.

Format: date, what was worked on, outcome, open follow-ups in the order to take them, gotchas for next time.

## Latest session

- 2026-12-02, page moves, upstream and RDNA-proton-line; everything is on `main` and pushed (`fork`, the repository is
  now `VIctory-xmem-RDNA3`). The branches `perf`, `perf-upstream` and `perf-rdna` are merged and deleted; new work
  starts on a fresh branch off `main`.
- Outcome: 30.4 fps, 33.2 ms a frame at 9,354 draws (`play-20261202-150300`, the settings of `run.conf.example`).
  A batch of page moves goes in one copy submit (25 pages a copy, place calls 5-7 ms where they were 25-37). Seen-only
  up moves are off by default. The chosen parts of upstream `origin/main` (d044248) and twelve commits of
  kroeeee-eeee/RDNA-proton-line are in (about 1 ms a frame in one run); their 20 GB profile cost 3.5 ms and was
  dropped. Tried and taken out: the watch before a move down (`docs/tried/watch-before-down.patch`). What was taken and
  skipped, and every run: `docs/ARCHITECTURE-PERF.md`, section 9 to the end.
- The user's next chapter: deeper research and improvements across the stack, off `main`.
- Open, in order:
  1. A title thread that touches a moving page waits 20-42 ms, one wait for the GPU's queue. Reads from the old frame
     are ruled out (a readback could miss a later submit's writes). Of 4,790 pages that went up in 132 s, 3,740 came
     down at a CPU touch: the warm pages are mostly pages the CPU uses. Make a page earn its way up by longer than 2 s
     off the CPU (`PROBATION`), or count CPU touches as the card's reads are counted and leave pages with both down.
     Whether moves give any frame rate is still not shown; a run with `VICTORY_PAGES=0` is the control, the user's to
     ask for.
  2. Pages refused in `move_batch` take the wave's budget again at every wave (the 3 GB room run: 128 refused a
     second, nothing else planned). A refused page should stand back for a while.
  3. Moving takes 11 to 17 s of the residency thread in two minutes, nearly all of it the settle's wait, once a tick.
     `GEM_VA` calls and VRAM frame creates are the other slow parts; make VRAM frames ahead of need.
  4. Waits for the shared reservation: 121 in two minutes at the last trace (10 ms at the median); the trace's
     `SLOW-GEM` lines show who holds it.
  5. A Mesa rebuild changes the pipeline cache key (about 10 minutes of pipelines). Key the driver's cache id on its
     compiler only, or keep rebuilds few.
  6. Clean-ups: the thread that makes pages ahead of a first touch (7c7e524, no gain measured), and the
     measurement-only fields of the `picked_textures` frame line.
  7. From other trees, undecided: `VICTORY_THIN_ORDER`, the early depth test (b97c80a), the launch guard (17d812f);
     upstream's FSR and interface plane work against ours (the `fsr-output` branch is still on the fork).
- Gotchas: `descriptor::tests::views_die_with_their_resource` crashes the whole test run and is skipped (cause not
  known). `victory-hle` has five failing tests that predate this session (three in `gameinput`, one in `net`, one in
  `xgamesave`), not looked into. The `fork` remote was renamed with the repository; the local folder is still
  `VIctory-xmem`. `local/cache/pipelines/` holds two key folders (7.8 GB each); the older one, `…b8fa4cd6e701b9c9`,
  can go. `run.conf` is the commented file of `run.conf.example`; the one before it is
  `local/run.conf.before-rdna-profile`. Documents the record names as `PERF-PLAN.md`, `RESEARCH-*.md` and
  `docs/reviews/` are in the history at 71955de.

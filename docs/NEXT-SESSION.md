# Where the perf work stands (end of 2026-12-01 / early 2026-12-02)

Branch `perf`. The full record of the day's runs is `docs/ARCHITECTURE-PERF.md`, section 9 and the sections after it. Goals (top of that file): stable fps, more fps, less hitching.

## Where things are

- Frame rate on the route: about 29-31 fps, 33-34 ms a frame fitted at 9,000 draws, spread about 3 ms. The control run of the day was 27.1 fps, 36.3 ms fitted.
- Texture streaming: the texture pass has an allowance of 5 ms for every 33 (user's choice); title textures reach the screen about 1 s after their write (25 ms in the control, 2.7-7 s earlier in the day).
- The 20-47 ms stalls that held up every thread (first touches of title memory, reads of it, Wine's memory lock, the kernel's mmap lock) came from unified memory page moves: a TTM move fenced the reservation all unified memory pages share. Found with a bpftrace run (`docs/RESEARCH-WINE-MEMORY-LOCKS.md`, `docs/RESEARCH-WINE-MEMORY-KERNEL.md`, "What the trace run found" in ARCHITECTURE-PERF).
- Fixed by frame swap (`docs/DESIGN-UM-PAGE-MOVES.md`, commits adb0438 and 11fb300): pages move by our own copy between fixed VRAM and RAM frames. The shared stall is gone in the trace. No fps gain yet: the cost moved into the moves themselves and into touches of a page while it moves.

## Open, in the order to take them

1. A title thread that touches a moving page waits 26-65 ms (one batch: place, the copy behind the GPU queue, settle). Options: let a read of a moving page go to its old frame (it stays mapped read-only until settle) and make only writes wait; or do not move pages the CPU is touching.
2. Moving costs 19 s of the residency thread in two minutes. About two thirds of the up moves are pages only seen by the card, and about half as many pages go down again because the CPU touched them. Cut the churn: no "seen" up moves, or a hold-off before a touched page may go up again. `GEM_VA` calls (5.8 ms at the median when slow) and buffer creates (VRAM clears) are the slow parts; make VRAM frames ahead of need, outside the move batches.
3. Waits for the shared reservation are down to 121 in two minutes (10 ms at the median), but not gone; the trace's `SLOW-GEM` lines and the summary's `@gem_us_sum` / `@cs_us_sum` show who holds it.
4. Every Mesa rebuild changes the pipeline cache key (the serialized pipeline library carries the driver's id), and the game compiles its pipelines again (about 10 minutes). Either keep Mesa rebuilds few, or key the driver's cache id on its compiler only. Old folders in `local/cache/pipelines/` can go (ask first).
5. Clean-ups once the moves settle: take out the thread that makes pages ahead of a first touch (commit 7c7e524, no gain measured), and the measurement-only fields of the `picked_textures` frame line.

## How to run and measure

- Builds and tests inside the distrobox only: `distrobox enter development -- bash -c 'cd /var/home/tim/Git/VIctory-xmem; PKG=victory-gpu ./build.sh test --lib --no-run'`, game `PKG=victory ./build.sh build`, Mesa `./setup.sh mesa` after editing `deps/mesa` and saving with `./tools/patch.sh mesa`.
- Tests under Wine with a memory cap (see the summary in ARCHITECTURE-PERF or earlier commits); baseline 290 passed, 11 known failures. The card test `um::tests::pages_move_between_ram_and_card_with_their_bytes` runs with `--ignored`.
- A run: arm `./local/perf/sample.sh`, the user starts `./run.sh play`, says "go" at the spot, walks about 60 s, drives about 60 s, closes. Analysis: `python3 local/perf/analyze.py <log> <samples.csv> <go UTC>`.
- The trace (needs the user's sudo): `sudo ./local/perf/wine-trace.sh --check`, then `sudo ./local/perf/wine-trace.sh` before the game. Writes `local/perf/wine-trace-<UTC>.log`. Its offsets are for GE-Proton11-16's ntdll.so.
- Rules the user set: no switch/flag A/B runs; build a change complete, on by default, check it offline, show it in one run. Wrap heavy runs in a systemd-run memory cap.

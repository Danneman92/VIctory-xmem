# Research: host and driver changes for the frame at 9,000 draws

Written 2026-12-01 on branch `perf`. Desk research only: nothing was built or run for it. It answers one question: which host-side and driver-side changes (not changes to the translator's shader code) should be built now, all together and on by default, for the one game run the user has asked for, and how to build each one completely.

Sources: our code (cited `path:line`, paths under `crates/victory-gpu/src/` unless given in full), the `deps/vkd3d` and `deps/mesa` trees, the run logs in `local/run/`, the kernel at torvalds/linux `19cc08c1a6a6` (the commit the deep dive read; cited as `amdgpu_*.c:line`, from `https://raw.githubusercontent.com/torvalds/linux/19cc08c1a6a650f8e54c0461ff198be6448f425d/drivers/gpu/drm/...`), and the ReVIctory fork (`https://github.com/ReTerryDavis/ReVIctory`, branch `main`, read 2026-12-01). It builds on `docs/ARCHITECTURE-PERF.md`, `docs/RESEARCH-PERF-DEEP-DIVE.md` and `docs/PERF-PLAN.md` and does not repeat them. Where a statement is an inference and not a reading of code or a measurement, it says so.

## 1. Summary

The set to build now, on by default, each with a switch that turns it off:

| # | Change | Kind | Off switch | Expected gain at 9,000 draws |
|---|---|---|---|---|
| 1 | The parts of a joined flight go to the card in one `ExecuteCommandLists`, with a list of ours holding one full barrier at each cut | Host | `VICTORY_ONE_EXECUTE=0` | 0.2 to 0.8 ms [inference] |
| 2 | The batched clamp pass in one group with a prefix sum, sized directly, over tables of 1,024 jobs from up to 8 sources, checked against the old pass on the card at first use | Host (our own clamp shader) | `VICTORY_CLAMP_SCAN=0`, `VICTORY_INDIRECT_BATCH_WIDE=0` | 0.3 to 1.0 ms [inference] |
| 3 | `nosam` no longer added to `RADV_PERFTEST` | Driver setting | `NOSAM=1` | 0 to 1.5 ms [inference]; one game run showed none beyond noise |
| 4 | `VICTORY_RECORDS_COPY` on by default | Host (an existing switch) | `VICTORY_RECORDS_COPY=0` | 0 to 0.85 ms; measured 0.85 ms less stamped compute in one diagnostics run |

Together: about 0.5 to 4 ms a frame, most likely 1 to 2.5 ms [inference]. The frame at 9,000 draws is 36.3 ms by the control's fit (`docs/ARCHITECTURE-PERF.md:322`); 33.3 ms needs 3 ms. So the set can reach the target, and more likely it does not alone. Section 5 says what the one run can show.

Not in the set, with the reason in section 3: lighter barriers around our copies (no evidence of size; the real fix is a Mesa rule change; counters go in now), page-table edits once per frame (silent corruption, no verify), movable committed heaps (placement never shown to matter; adds page-table work), `VICTORY_LATE_MOST` (the card already has work queued), the bind filter (the floor shows no card cost to remove), merging barrier calls (RADV already merges their flushes), `amdgpu.sched_hw_submission` (every job boundary has a pipeline sync anyway), context rolls (no host lever found), the deep dive's fixes 1 to 5 and 8 to 9 (tried, measured, or unsafe), and option A form 1 (a ceiling of 2.7 ms that the hand-overs eat; correctness work of weeks).

## 2. A finding that changes the picture: every `ExecuteCommandLists` ends in a full drain

This is the evidence item 1 rests on. It was not in the earlier notes.

1. Every `ExecuteCommandLists` (ECL) call of the host becomes one `vkQueueSubmit2` on vkd3d-proton's submission thread (`deps/vkd3d/libs/vkd3d/command.c:25817-25823`, `25909`; the deep dive's `RESEARCH-PERF-DEEP-DIVE.md:601`).
2. On RADV, vkd3d does not append its full-barrier command buffer to a submission, because RADV is a driver that "implicitly syncs host readback" (`command.c:109-115`, `162-211`). It makes a binary "serializing" semaphore instead (`command.c:26746-26750`). The last submit of every ECL signals it (`command.c:25885-25891`, `25925`) and the first submit of the next ECL waits for it (`command.c:25875-25880` with `24914-24922`). Binary waits are never dropped as complete (`command.c:24868-24893`: only waits with a value are checked).
3. RADV gives every submission that waits on anything its "full flush" preamble (`deps/mesa/src/amd/vulkan/radv_queue.c:1684-1697`). That preamble waits for all earlier compute, vertex and pixel work and invalidates the instruction, scalar, vector and L2 caches (`radv_queue.c:1076-1090`).
4. The kernel sees a dependency on a fence of the same ring. It records it as an explicit sync (`amdgpu_cs.c:1258-1273`). The scheduler only waits for that job to be scheduled (`drivers/gpu/drm/scheduler/sched_entity.c:486-498`), but `amdgpu_ib_schedule` then emits a pipeline sync on the ring, a wait for the previous job's fence (`amdgpu_ib.c:183-212`).

So each ECL boundary is a complete stop of the graphics pipe, a cold cache, and a job of its own, on top of whatever barriers the lists hold. The host makes about 39 ECL calls a frame in play: 17.4 flights, and 22 more parts of submissions that the line's thread prepared together but sends in calls of their own (control run `local/run/play-20261201-150936.log`, median over the report lines with more than 5,000 draws: `submissions sent ahead per frame` 17.4, `stats: sender ... joined=` 22.0, `submissions=` 38.5). The kernel trace counted 51.5 graphics jobs a frame and 9.1 pushes a frame onto an empty ring (`RESEARCH-PERF-DEEP-DIVE.md:585-588`).

Why the parts are separate calls: `Host::submit` sends each part in its own call "as they would have" (`host.rs:3981-3983`, `4163-4176`). The idea came from fxceless with that restriction (`host.rs:2823-2837`). A part is taken along only when its wait is already met or is met by a bottom-of-pipe write of a list already in the joined submission (`queue/behind.rs:612-679`, `host.rs:2873-2884`). So between two parts the card needs exactly what a full barrier gives, and nothing a kernel job boundary adds.

## 3. The candidates

Each candidate below has: what is built, the mechanism, the evidence and the gain, the risk, offline verification, effort, and the verdict.

### 3.1 One `ExecuteCommandLists` per flight (deep dive fix 7; `PERF-PLAN.md` step 8) — in the set

Built: no. `VICTORY_ONE_EXECUTE` does not exist in `crates/`. The joining of parts on the CPU is built and always on (`JOINS = (8, 48)`, `host.rs:2837`; it was `VICTORY_JOIN_PARTS=8` in `run.sh` until upstream `2773fdf` made it the default).

Mechanism, hop by hop:
- Today: `submit` builds `lists` (preludes and title lists, with the diagnostics' stamp lists in front and behind), computes `cuts` from `parts` and `firsts`, and calls `ExecuteCommandLists(&lists[from..to])` once per part, then one `Signal` (`host.rs:4155-4176`).
- Each call goes through section 2: serializing semaphore, full-flush preamble, kernel pipeline sync.
- After the change: one call with all lists, and at each cut a small closed list of ours that holds one global barrier `SYNC_ALL / ACCESS_COMMON` on both sides. That is the barrier `place::wait_for_all` already records (`host/place.rs:161-214`). vkd3d turns `SYNC_ALL` into `ALL_COMMANDS` and `ACCESS_COMMON` into `MEMORY_READ | MEMORY_WRITE` (`command.c:22425-22426`, `22538-22539`). RADV turns that into partial flushes of all stages, a colour and depth flush at end of pipe, the L2 written back and invalidated, and `PFP_SYNC_ME` because the destination includes indirect reads (`radv_cmd_buffer.c:7877-7920`, `8008-8089`). That orders everything before against everything after, indirect arguments and bottom-of-pipe writes included.
- What goes away per cut: the kernel's pipeline sync, the full-flush preamble with its cache invalidations and state re-emission, a kernel job (CS ioctl, VMID grab, fence), and a chance for the two-job ring to run dry. What stays: one full drain.

Evidence and gain:
- ReVIctory built exactly this (`VICTORY_JOIN_SEND=1`, `crates/victory-gpu/src/host/joints.rs:1-24` on its `main`). In a replay on an RX 9070 XT, under Windows with AMD's driver, joins of up to 2 and up to 8 parts saved about 0.6 and 0.8 ms, the card's idle between submissions falling from 0.58 to 0.26 ms (`docs/card-time.md:198` of that repository). Its own reading of that number is lower: most of the replay's idle was the replay's own extra calls, and it puts what joining saves in game at about 12 microseconds a call, 0.3 to 0.6 ms for `VICTORY_JOIN_SEND` (`card-time.md:202-208`). The 1.80 ms of all 50 submissions as one (`card-time.md:107`) is inflated the same way.
- Here 22 parts a frame are joined (section 2). At 12 microseconds a boundary that is 0.26 ms. On this stack a boundary also carries the kernel's pipeline sync and RADV's full-flush preamble (section 2), which the Windows replay did not have in this form, so 10 to 35 microseconds a boundary is the range taken here [inference], 0.2 to 0.8 ms. Fewer and longer jobs also leave fewer chances for the ring to run empty (9.1 a frame, `RESEARCH-PERF-DEEP-DIVE.md:588`) and fewer submissions at which page-table edits are applied (`patches/mesa.patch:1883`) [inference: the edits arrive in 9.1 bursts a frame now, `RESEARCH-PERF-DEEP-DIVE.md:586`, so this part is small].
- Expected: 0.2 to 0.8 ms a frame [inference]. The floor variant of section 4.1 measures the boundary's cost on this card before the run.

Risk and how it is made safe:
- Hangs: the deep dive's warning (`RESEARCH-PERF-DEEP-DIVE.md:65`) was about a missing order at a cut letting indirect records be read early. The joint's barrier is the strongest one D3D12 has, and every record still goes through the clamp, so a record read early would still be bounded (`indirect.rs` module text, `RESEARCH-PERF-DEEP-DIVE.md:322-331`). No hang path is added [inference].
- Resource first use. vkd3d runs the initial layout transitions of all lists of one call before the first list (`command.c:24408-24431`, `25727-25761`). Today a texture first used in part 2 is transitioned after part 1; joined, before it. That could clobber memory part 1 still uses only if the new texture aliases it. Two facts rule that out: pooled host textures reuse a piece of memory only two seconds after it was given back (`pool.rs:12-16`), and vkd3d gives placed render targets and depth targets no initial transition at all (`deps/vkd3d/libs/vkd3d/resource.c:4827-4844`). Invariant to keep: no host resource placed in memory reused in less than one frame.
- Query resets: vkd3d hoists the query resets of all lists of a call to its front only when no two lists reset overlapping ranges (`command.c:24098`, `24187-24201`), so a joined call stays correct.
- States: legacy state decay happens at the end of a call. Every host list starts and ends with its textures in the states the host keeps for them; the prelude moves them (`host.rs:5047-5216`). ReVIctory states the same invariant for its joints (`joints.rs:16-20` there).
- CPU-side order: `submit` prepares every part's refreshes, records and heaps before the first call (`host.rs:4074-4141`); that does not change.

Offline verification:
- A unit test of where the joints go in the list vector (no device).
- A host test on WARP or the card, as ReVIctory's `parts_in_one_call_run_in_order` (`joints.rs:108-181` there): three parts that each copy what the one before copied, sent as one call with two joints; the last value must arrive and the debug layer must say nothing.
- A test where part 1 writes indirect dispatch records with a shader and a value with `WriteBufferImmediate`, and part 2 executes those records through the batched clamp: the dispatch counts must match.
- A floor variant on the card (`indirect::floor`, ignored test): 8 parts of 300 one-group dispatches with a precise barrier after every third, sent as 8 calls and as one call with 7 joints, timed from the first list's first stamp to the last list's last stamp. The difference divided by 7 is the cost of a boundary on this stack. The harness already sends every list in a call of its own and prints the largest gap between lists (`indirect/floor.rs:1091-1110`, `1409-1430`), so the new variant is a mode of `Card::run`.

Effort: about a day.

Verdict: in the set.

### 3.2 The clamp pass: one group, prefix sum, wide tables — in the set

This is not on the list of section 4 of `ARCHITECTURE-PERF.md`. It is the deep dive's indirect solution 6 ("fewer forced ends: more sources", `RESEARCH-PERF-DEEP-DIVE.md:484-488`) and a measured change of ReVIctory's, and it targets serial time the earlier notes left unmeasured.

Built: the batching is built and on (`indirect/batch.rs`). The pass is groups of 64 (`batch.rs:89`), the budget charged once per group with an atomic compare-and-swap loop (`batch.rs:170-194`, the `PREFIX` path, which `indirect.rs:373-380` always compiles in), 256 jobs and 4 sources a table (`batch.rs:17-26`), sized indirectly from the table's header (`indirect.rs:748-782`, `batch.rs:437-441`). No scan and no wide table exist here. The clamp passes are not stamped (`RESEARCH-PERF-DEEP-DIVE.md:309`; nothing in `batch.rs` calls `rtstamps`).

Mechanism, hop by hop:
- About 168 passes a frame in play (control run, `clamp batches per frame`, median over reports with more than 5,000 draws).
- Each pass is on the frame's critical path: it follows a title barrier that already drained the card, and it ends in `waits::CLAMPED` (`waits.rs:185-190`), which RADV turns into a compute drain, `PFP_SYNC_ME` and an L2 flush (`RESEARCH-PERF-DEEP-DIVE.md:176`). Nothing after it starts until the pass is done [inference from the barrier's flush bits].
- What the pass waits on now, one after the other: the command processor reads the group count from the table in upload memory (an indirect dispatch, `indirect.rs:748-782`); each thread reads the table's count, then its job, then the record; thread 0 of each group reads the budget atomically, then loops on a compare-and-swap; then the records are written (`batch.rs:89-240`). ReVIctory counts this as about five trips to memory between two full waits (`crates/victory-gpu/src/indirect/batch.rs:17-29` of its `main`).
- After: a direct `Dispatch(1, 1, 1)`; one group reads the count, its job and the budget words at once; a prefix sum in group memory charges the costs in lane order; thread 0 writes the budget back with a plain store. Two trips. With 1,024 jobs and 8 sources a table, passes that ended only because the table was full or a fifth host copy came are not opened at all.

Evidence and gain:
- ReVIctory, replay on an RX 9070 XT: the scan saved 0.66 and 1.06 ms in two passes; wide tables 0.79 and 0.78 ms; both 1.26 ms (`docs/card-time.md:195-197`), on a frame with 218 passes, 24 of them after a full table and 7 after a fifth source (`card-time.md:196`; `batch.rs:30-34` there). Those differences were taken in a session where the same frame ran at 56 to 57 ms instead of 33.9, every list slower (`card-time.md:186-192`), so they may be larger than in a normal frame [inference]. Its first pass put all its clamps, passes and the waits before them, at 2.0 ms of a 33.9 ms frame (`card-time.md:106`, `179-182`), which bounds what any change to the pass can take there.
- Here 168 passes. Scaled to them, and allowing that ReVIctory's figures came from a slowed session, 0.3 to 1.0 ms [inference]. The table lives in upload memory, which is system memory [inference from D3D12's upload heap], so each saved trip is a bus round trip of about a microsecond (`reports/PERF-SPLIT-MEMORY.md` section 3, "each miss is a round trip of the order of a microsecond"); three saved trips over 168 passes is about 0.5 ms [inference].
- How many passes the wide table removes here is not counted: the batch has no counter of why it ended (`RESEARCH-PERF-DEEP-DIVE.md:354`). The counter is part of the change.
- Not the same as `VICTORY_BATCH_FINAL`, which cut passes from 174 to 116 by ending batches at fewer barriers, at the cost of stale but clamped records, and showed no gain (`PERF-PLAN.md:302-305`). This change ends no fewer batches at barriers and reads no record later.

Risk and how it is made safe:
- The clamp is the hang guard. A bug in it that lets an unbounded record through can hang the card (`PERF-PLAN.md` step 5). So:
  - The rules per record do not change: the new body keeps the per-record code of the current one, word for word (`batch.rs:110-153`). Only the charging and the reads around it change.
  - The charging rule is pinned by WARP tests that exist today (`indirect.rs:2728`, `2930`, `2944`, `3491`, `3610`, `3691`). They run against every shape.
  - At first use (`batch_clamp`, `indirect.rs:717-733`) the host runs the old and the new pass over one fixed table of adversarial records on the card, through a list of its own, and compares the clamped records and the budget words byte for byte. On any difference it logs a warning and uses the old pass for the session. That covers the path WARP does not run: DXBC through vkd3d-shader and ACO on this card.
- The plain read and write of the budget is correct only if every writer of a list's budget word is ordered before the next by a barrier that makes compute writes visible to compute. Batch passes end in `CLAMPED` (`batch.rs:443-449`), whose destination includes the compute stage and shader reads (`command.c:22509-22515`, `22597-22610` as the deep dive cites them); single clamps end in a transition of their destination buffer (`indirect.rs:58`, `623`), which vkd3d makes a global barrier [inference from `command.c:22792-22801` and the legacy path]. A WARP test that records single clamps, a window and batches with no title barrier between them checks it.
- Memory: wide tables make a batch's place in the scratch buffer four times as large. To keep each scratch buffer at 256 KiB, the number of batches per buffer drops from 32 to 8 (`host.rs:1107`, `5687-5705`).
- Data risk: none beyond a bug the tests above catch; no record is read later than now.

Offline verification:
- The WARP tests above, for the four shapes (old or scan, 256 or 1,024 jobs).
- New WARP tests: a table of 1,024 jobs whose budget runs out at job 700 (across what were group borders); jobs from 8 sources; an empty table.
- A floor variant on the card: N times [a writer dispatch, a precise barrier, a batch pass, `CLAMPED`, an indirect dispatch or mesh draw reading one clamped record], for each shape, with and without `nosam`. This times the pass's serial cost directly, which nothing has done on this card.

Effort: two to three days.

Verdict: in the set.

### 3.3 `nosam` off — in the set

Built: `run.sh:45-46` adds `nosam` unless `NOSAM=0`. With it, RADV keeps command buffers and its upload buffer in system memory (`deps/mesa/src/amd/vulkan/winsys/amdgpu/radv_amdgpu_cs.c:205-222`). It came with upstream `2773fdf` without a reason (`ARCHITECTURE-PERF.md:237`).

Evidence:
- The floor on the card: push data past a small size costs about 0.56 microseconds more per dispatch that waits with `nosam`, 0.86 with views beside it; small indirect mesh draws cost 0.39 microseconds each with it and 0.20 without (`ARCHITECTURE-PERF.md:260`, `269-271`, `281-282`). At 590 waiting dispatches and about 7,500 indirect mesh draws a frame that is 0.3 to 0.5 ms and about 1.4 ms [inference: rates carried over from the floor].
- The game: one run without it was no faster beyond the noise (36.4 against 36.3 ms at 9,000 draws, twice the spread), the card was waited for 2.2 ms a frame less, and there was much less flicker (`ARCHITECTURE-PERF.md:323`, `330`).
- Expected: 0 to 1.5 ms [inference]; the one game run so far points to the low end.

Risk: command buffers and push data in VRAM through the BAR. The card's memory was 16.8 to 17.5 GB of 20 in use in an earlier reading (`reports/PERF-SPLIT-MEMORY.md`, "Real free VRAM is the tighter limit"); run 2 showed no trouble. No hang path.

Offline verification: the floor rows exist; nothing new.

Effort: minutes.

Verdict: in the set.

### 3.4 `VICTORY_RECORDS_COPY` on — in the set

Built: yes, off by default (`records.rs:883-898`). The card reads the view heap's records from a copy on the card, updated before each submission (`PERF-PLAN.md` step 6). The emitted shaders read one more row of the records' table, and the pipeline cache key carries the bit (`crates/victory-shader/src/emit/lower.rs:2024`, `11946`). It is a choice the translator already offers, not new translator work.

Evidence: the diagnostics run with it saved 0.86 ms of stamped title compute a frame (12.16 to 11.30 ms), the waiting dispatches 12 % cheaper (13.1 to 11.5 microseconds), fps the same at 25.7 (`ARCHITECTURE-PERF.md:367-378`). Step 6 found no visual errors (`PERF-PLAN.md` step 6). Expected: 0 to 0.85 ms [inference: stamped time saved in a serial frame should show nearly one for one, but one run showed no fps change].

Risk: a slot the title changes without its stores marking it is read stale until the audit sweep reaches it (`PERF-PLAN.md` step 6). No hang path. All pipelines are made again once (about 10 minutes, `ARCHITECTURE-PERF.md:380`).

Offline verification: the check step 6 ran, every program in `shaders.rpf` translated with the copy on validating as with it off, is run again.

Effort: an hour, plus the 10 minutes of pipelines.

Verdict: in the set.

### 3.5 Lighter barriers around our own placed and alias copies (deep dive fix 6; `PERF-PLAN.md` steps 8 and 15) — counters in the set, the change not

Built: no. The counters needed to size it are not built either.

Mechanism:
- A placed copy records `wait_for_all` before and after the copy, and twice more where source and destination share a buffer (`host/place.rs:257`, `276`, `294`). That barrier is `SYNC_ALL / COMMON` (`place.rs:177-191`). About 30 such copies a frame in play (control run, `title buffer copies at their place` line; `PERF-PLAN.md:311` says 25 to 32).
- An alias copy records legacy transitions of its staging buffer `COMMON > COPY_DEST`, `COPY_DEST > COPY_SOURCE`, `COPY_SOURCE > COMMON`, plus the source's and the target's own transitions (`texture.rs:281-353`). About 84 a frame (`RESEARCH-PERF-DEEP-DIVE.md` section 5, `port: alias copy`).
- RADV makes every barrier whose source access holds a transfer write flush colour and depth (`radv_cmd_buffer.c:8077-8086`), and `COMMON` expands to colour and depth writes as well (`8061-8075` with `vk_expand_src_access_flags2`). On gfx11 that is an end-of-pipe event and a wait for it (`deps/mesa/src/amd/common/ac_barrier.c:129-220`, as the deep dive cites).
- So narrowing the host's accesses alone does not remove the end-of-pipe wait: the copy itself is a transfer write. `PERF-PLAN.md:311` says the same. The real change is in RADV: skip `SYNC_AND_INV_CB|DB` for a barrier that names no image when no colour or depth block has written since the last such flush (a flag set at every draw and render-pass clear, cleared where the flush is emitted). That is a Mesa patch, a rebuild and a remake of all prepared pipelines (`PERF-PLAN.md` step 14 "Cost found on the way").

Evidence: the command processor waits on an end-of-pipe event in 13.7 % of samples, about 4.4 ms of a 32 ms frame (`PERF-PLAN.md:216`). What raises those events is not split: job ends, colour and depth flushes after draws, copies. The heavy barriers of copies are 100 to 400 a frame by the counts above [inference], and the difference between such a barrier and a plain drain is the colour and depth flush and the end-of-pipe latency, a few microseconds each [inference]. So 0.1 to 1 ms, unmeasured.

Risk: a missed colour or depth write behind the RADV rule shows as stale pixels, not as a hang.

Verdict: not in the set; the gain has no measurement behind it, and the Mesa rule needs its own testing. In the set instead: a count per frame, in the normal build, of the host's own barriers by kind (`wait_for_all`, alias buffer transitions, prelude transitions), so the one run gives the numbers this item needs.

### 3.6 Page-table edits once per frame (deep dive fix 8; `PERF-PLAN.md` step 7) — not in the set

Built: no. Edits are applied at every submission that finds them pending (`patches/mesa.patch:1057-1065`, called at `1883`).

Evidence: about 9 bursts a frame, 5 to 12 graphics pushes gated by page-table jobs at 25 to 35 microseconds each, 0.5 to 2 ms by the deep dive's estimate (`RESEARCH-PERF-DEEP-DIVE.md:586-596`). Copy engines busy 5.1 % (`PERF-PLAN.md` step 12).

Risk: holding an edit means a page the title rebound in the middle of a frame stays mapped to its old memory on the card until the frame's end: silent wrong data, with no way to check it offline (`RESEARCH-PERF-DEEP-DIVE.md:620`). Item 1 already lowers the number of submissions at which edits can be applied, with no change of meaning.

Verdict: not in the set.

### 3.7 The committed GPU heaps movable (`PERF-PLAN.md` step 9) — not in the set

Built: no. Committed memory is made a pool with `paged` only when it is write-combined (`crates/victory-hle/src/modules/xmem.rs:239-240`); the at least 2.3 GB of `0x22004` heaps stay in RAM (`reports/PERF-SPLIT-MEMORY.md`, table "Title allocation").

Evidence against: placement of title memory was changed twice in game with 2 to 7 % that one run cannot tell from noise (`ARCHITECTURE-PERF.md:26`); reads of title memory by address cost 0.3 ms a frame (`PERF-PLAN.md:180`). The mover promotes at most 8 MiB a second (`reports/PERF-FINAL-VERDICT.md:43`), so 2.3 GB takes minutes; every moved page is a placement change and a page-table update (`mesa.patch:1212-1238` as the deep dive cites), the kind of work section 3.6 wants less of; and free VRAM is the tighter limit already (`reports/PERF-SPLIT-MEMORY.md:59`).

Verdict: not in the set.

### 3.8 `VICTORY_LATE_MOST` — not in the set

Built: yes (`host.rs:2282-2297`), default 256, never compared.

Evidence: in play the card has work queued nearly all the time: `stats: clock busy_percent` is 93 to 100 % with `idle_ms` 0 to 3 in the control run's play lines (`local/run/play-20261201-150936.log`). The sender waits at the limit because it is ahead of the card (`PERF-PLAN.md:312`). The kernel's 32-job window per context is a second limit (`RESEARCH-PERF-DEEP-DIVE.md:604`). A higher limit gives the card nothing more to do and holds more descriptor slots, which ran out before (`host.rs:2282-2286`).

Verdict: not in the set; leave at 256.

### 3.9 Skip root constants and views that did not change (bind filter; deep dive section 5, solution 6) — not in the set

Built: no. `Draw::bind` sets the root-constant block and every root view on every draw (`RESEARCH-PERF-DEEP-DIVE.md` section 5, "What one title draw costs in commands"). PedroRBC's fork ships `VICTORY_BIND_FILTER=1`, "Skip root arguments the host list already holds" (`https://github.com/PedroRBC/RDNA2-proton-cherrypick/blob/main/README.md`, line 173).

Evidence against a card gain: the floor on the card shows root constants and views cost the same set once or set every dispatch, with and without `nosam` (`ARCHITECTURE-PERF.md:257`, `269`). The cost that remains with `nosam` is the load of push data after a barrier, which skipping the set does not remove; item 3 does. The gain would be CPU time, and the frame waits on the card (`gpu_wait_ms` 8 to 14, `PERF-PLAN.md` step 4 and the control run's frame lines). VKtory found no gain from bind caching (`RESEARCH-PERF-DEEP-DIVE.md` section 5).

Verdict: not in the set.

### 3.10 Merge barrier calls with nothing between them (deep dive section 5, solution 7) — not in the set

Built: it was. `host/rec.rs` held the host's legacy barriers and joined them (`VICTORY_JOIN_BARRIERS=1`, off by default); upstream `2773fdf` removed the switch and the holding, and left the text (`host/rec.rs:1-11`, `114-128`). The title's own enhanced barriers were never held: `Rec::precise` records what is held first (`rec.rs:85-101`).

Evidence: RADV does not emit a barrier's flushes where it is recorded; it ORs them into the command buffer's pending bits and emits them once before the next draw, dispatch or copy (`radv_cmd_buffer.c:16739`, `16810`, emitted by `radv_emit_cache_flush` at `16575`). vkd3d ends the render pass at the first call and has none to end at the second (`command.c:23048`). So two calls with nothing between them cost the card what one does, except where image layout changes do work [inference from the same code]. The deep dive already put this under "Not worth doing" (`RESEARCH-PERF-DEEP-DIVE.md:285-287`). The replays that measured 0.85 to 1.34 ms (`card-time.md:108`, `341-342` of ReVIctory) and 2.4 ms (`host/rec.rs:8-11`) ran on Windows drivers, and ReVIctory's larger saving came from folding a depth target's change there and back (`card-time.md:344-356`), which this tree handles with depth twins (`host.rs:5038-5080`).

Verdict: not in the set.

### 3.11 `amdgpu.sched_hw_submission=4` (deep dive section 5, solution 8) — not in the set

Built: a boot parameter; default 2 (`amdgpu_drv.c:178`).

Evidence against: every job of ours depends on the one before through the serializing semaphore, so every job starts with a pipeline sync on the ring (section 2). A deeper ring lets the scheduler put a third job on it, which still waits for the second. What it could save is the scheduler's wake-up after a short job; item 1 removes 22 of the short boundaries a frame. The card is busy 93 to 100 % by the host's clock (section 3.8).

Verdict: not in the set. It changes the whole machine's scheduling for a small gain.

### 3.12 Context rolls — no item

Evidence: the engine is held by a context roll in 7.5 % of samples (`PERF-PLAN.md:217`). Rolls come from pipeline changes and render-pass restarts (`RESEARCH-PERF-DEEP-DIVE.md` section 5), and every non-empty barrier call ends the render pass (`command.c:23048`), so about 1,000 restarts a frame. None of the host items changes the number of barrier points between draws. Item 2 removes the render-pass ends of the passes that wide tables no longer open; the RADV preamble re-emits state at every job, which item 1 halves [inference].

Measurement: `MESA_VK_TRACE=ctxroll` would count them for one frame, but setting `MESA_VK_TRACE` made the host or its workers create about 740 devices once (`RESEARCH-PERF-DEEP-DIVE.md` section 5, open questions). It should not ride along in the one run.

### 3.13 The deep dive's ranked fixes, 1 to 9

| Fix (`RESEARCH-PERF-DEEP-DIVE.md:57-67`) | State | Verdict |
|---|---|---|
| 1. Write-after-read groups as execution-only barriers | Not built | Not in the set. It removes only the cache flush, and all barriers' own flushes take 0.76 ms a frame (`PERF-PLAN.md:179`); keeping the L2 warm across 95 % of barriers gave nothing (`PERF-PLAN.md` step 14) |
| 2. Skip or lighten a barrier when nothing was written | Built as `VICTORY_WAIT_FOR_WRITERS`, run, reverted (`PERF-PLAN.md` step 13) | Not in the set: 1.5 cases a frame, no change in drain share, flicker |
| 3. RADV: no full L2 flush for shader barriers | Built as `RADV_LAZY_L2_WRITEBACK=2` (`patches/mesa.patch`, `radv_cmd_buffer.c:7940-7954`), run | Not in the set: no gain (`PERF-PLAN.md` step 14) |
| 4. End a clamp batch only at final arguments | Built as `VICTORY_BATCH_FINAL` (`indirect/batch.rs:27-41`), run | Not in the set: a third fewer passes and no gain shown (`PERF-PLAN.md:302-305`), with a stale-record risk. Section 3.2 makes each pass cheaper instead |
| 5. Clamp rule for `[x, 0, 0]` mesh records | Built as `VICTORY_MESH_ONE_DIMENSIONAL` (`indirect.rs:346-359`), run | Correctness, not frame rate; about 1 ms longer (`ARCHITECTURE-PERF.md:332`). The user's call; left as it is |
| 6. Lighter barriers around our copies | Not built | Section 3.5: counters only |
| 7. One submission per flight | Not built | Section 3.1: in the set |
| 8. Page-table edits once per frame | Not built | Section 3.6: not in the set |
| 9. Join single-record indirect executions | Built as `VICTORY_INDIRECT_MERGE` (`indirect/merge.rs`), run | Not in the set: 0 of 7,516 can join (`PERF-PLAN.md:296`) |

### 3.14 Option A, form 1: the title's compute queues on a host compute queue — not in the set

Built: no. The host has one direct queue; the line's thread sends every title queue's work to it in the title's order (`queue/behind.rs:1-45`, `host.rs:4172`).

Evidence: run Q gives the four compute queues 2.7 ms a frame of stamped time in about 1,140 dispatches, sent as about 15 runs a frame (`ARCHITECTURE-PERF.md:346`). That is the ceiling of what overlap could take off.

What it would take, hop by hop:
- A title queue's run waits for a memory value or a fence. Today such a wait is often met without a trip to the CPU: a flight already in the air writes the value at the bottom of the pipe, and the part goes behind it on the same queue (`host.rs:2904-2956`, `2873-2884`). On two host queues that shortcut is gone. Each hand-over needs a host fence signalled after the writer and a wait on the other queue, or a wait on the CPU for the landing. ReVIctory found the title's lists cut into chains by such waits ("a compute list of 433 commands with 13 waits; graphics lists of the form '341 dispatches, wait, draws'", `crates/victory-gpu/src/queue.rs:100-110` of its `main`). Each hand-over then costs a kernel job and a cross-ring dependency, tens to hundreds of microseconds (`ARCHITECTURE-PERF.md:63`). At 15 hand-overs a frame that can eat most of 2.7 ms [inference].
- The host keeps one timeline of texture states, brought up to date by each submission's prelude in submission order (`host.rs:5154-5159`). A compute-queue list running beside a graphics list that holds the same texture in another state would break it. The host copies of title memory are refreshed by preludes in the same single order (`host.rs:4100-4114`). Both need cross-queue tracking that does not exist.
- Hangs: the clamp still bounds every record, so a wrong order gives wrong records, not unbounded ones [inference]. Wrong data stays possible.

Verdict: not in the set. Weeks of work for at most 2.7 ms, likely much less after hand-overs [inference].

### 3.15 The ECL boundary between flights — not in the set

Item 1 removes the boundaries inside a flight. The 17 between flights stay, each with the serializing semaphore of section 2. Removing them would mean a vkd3d change: on RADV, a call the host marks as "ordered by a full barrier in its first list" would skip the semaphore wait. vkd3d's own comment says a simultaneous-use barrier command buffer "seems to cause problems" on these drivers (`command.c:162`), and the semaphore also orders vkd3d's own submissions (swapchain, transfer fallback, `command.c:25763-25851`). Not safe to do without its own study; the counter of item 1 will say how much a boundary costs first.

## 4. The set to build now: plans

Order of work: the counters (4.0), item 1, item 2, then items 3 and 4, then the offline checks, then the one run. Items 1 and 2 touch different code (`host.rs` `submit` and the clamp) and can be built in either order.

### 4.0 Counters, normal build, every report line

1. Item 1: in `host.rs`, beside `LATE_SENT` (`host.rs:2562`), a static `EXECUTE_CALLS: [AtomicU64; 2]`: calls made, joints placed. Printed on the `submissions sent ahead per frame` line (`host.rs:3145`): "ExecuteCommandLists calls a frame N (joints M, VICTORY_ONE_EXECUTE on/off)".
2. Item 2: in `indirect/batch.rs`, `BATCHES` grows from 3 to 8 entries: opened, ended by a title group, kept, and the new reasons: a new list (`draw.rs:5267`), table full and source not in the table (both `place` returning `None`, `draw.rs:5271-5276`; tell them apart by having `Table::place` return why), a copy (`draw.rs:5226`), a legacy sync (`draw.rs:5231`). `kept_line` (`batch.rs:50-60`) prints them with the shape in use.
3. Section 3.5: in `host/place.rs`, count `wait_for_all` calls; in `texture.rs` `alias`, count staging-buffer transitions; in `host.rs` `prelude`, count transitions recorded. One line: "host barriers a frame: full waits N, alias buffer transitions M, prelude transitions K".

Tests: none beyond a build; they are counts.

### 4.1 Item 1: one `ExecuteCommandLists` per flight

Switch: `VICTORY_ONE_EXECUTE=0` turns it off (on when unset). A function `one_execute()` in `host.rs` with a `OnceLock`, as `late_most` does (`host.rs:2286-2297`).

Data: none new; the joints are host lists from the prelude pool.

Changes:
1. `host/place.rs`: make `wait_for_all` (`place.rs:161`) `pub(super)`, so the joint records exactly the barrier placed copies use (enhanced `SYNC_ALL / COMMON`; without enhanced barriers, an aliasing barrier of nothing and a UAV barrier of nothing, `place.rs:193-212`).
2. `host.rs`: a function `joint(host: &Host, pooled: &mut Vec<Pooled>) -> Option<ID3D12CommandList>`: `take_prelude` (`host.rs:1269`), `Reset`, `wait_for_all`, `Close`, push the `Pooled` into `pooled` so `preludes_sent` (`host.rs:1298-1322`) gives it back once the submission's fence has passed. Recording per use, not one closed list sent again: vkd3d may begin its command buffers one-time (`command.c:2177-2178` and the other `ONE_TIME_SUBMIT` sites), so a list is not sent twice.
3. `host.rs`, a pure function `fn joined(lists: Vec<Option<ID3D12CommandList>>, cuts: &[usize], joints: Vec<Option<ID3D12CommandList>>) -> Vec<Option<ID3D12CommandList>>` that inserts `joints[i]` before `lists[cuts[i]]`, `cuts` ascending and unique, each inside `1..lists.len()`. Generic over the element type so it is testable without a device.
4. `Host::submit`, the `late` branch (`host.rs:4163-4176`): after `cuts` is computed, if `one_execute()` and `cuts` is not empty, make `cuts.len()` joints; if all were made, call `ExecuteCommandLists` once on `joined(...)`; if any failed, send the parts as today. Count the calls and joints (4.0). The `Signal` after it stays as it is.
5. The diagnostics' front and behind lists (`host.rs:4144-4162`) shift `firsts` as now; the cut positions are computed after them, as now.

Invariants, each with a check:
- Parts are of one title queue and in its order: `Job::take_along` (`queue/behind.rs:612-679`). A `debug_assert!` that `cuts` is ascending and inside the list.
- All CPU-side preparation of all parts happens before the call: true of `submit` (`host.rs:4074-4141`); no change.
- No host resource placed in memory reused within a frame: `pool.rs:12-16`. State it in the module text of the joint.
- Every host list starts and ends with its textures in the host's states: the prelude's contract (`host.rs:5047-5053`).

Tests:
1. Unit, no device: `joined` with no cuts, one cut, cuts next to each other, a cut after a front stamp list; the order of elements is checked.
2. Host test (WARP and card, as the host tests run today): three parts each copying 4 bytes from the buffer the part before wrote, through `send_late`'s path with `parts = [1, 2]`; the last buffer holds the first value; `host.log_messages()` is empty (ReVIctory's `parts_in_one_call_run_in_order`, `joints.rs:108-181` there, is the model).
3. Host test: part 1 runs a dispatch that writes an indirect dispatch record of 3 groups and a `WriteBufferImmediate` of a value; part 2 executes that record through the batched clamp, and its shader counts groups with an atomic. The count is 3. With the switch off it is 3 too.
4. Floor variant `floor_parts` (ignored, on the card), as in section 3.1, printing the cost of one boundary, run with and without `nosam`. Expected: tens of microseconds a boundary; if it is under 5, item 1 is worth little and the run will show it.

Effort: a day.

### 4.2 Item 2: the clamp pass in one group, wide tables

Switches: `VICTORY_CLAMP_SCAN=0` and `VICTORY_INDIRECT_BATCH_WIDE=0` turn each off (on when unset). Read once, in `batch.rs`, into a `Shape`.

As built: the wide tables are off by default (`VICTORY_INDIRECT_BATCH_WIDE=1` turns them on). `floor_clamp` measured a pass with its wait at 5.4 microseconds as groups of 64, 2.3 in one group over 256 jobs and 3.2 over 1,024, so wide tables pay only if they save about a quarter of the passes; the counters of 4.0 show how many end on a full table or a fifth source. The scan pass charges the budget with one compare-and-exchange by thread 0 and changes the notes with atomics, not plain stores: `waits::CLAMPED` waits for indirect reads, not for the next pass's compute reads, so two passes may overlap or read the budget through a stale cache (found in review). The check runs on a compute queue of its own, not through `Host::execute`, so it takes no host lock.

Data:
- `batch.rs`: `pub(crate) struct Shape { jobs: u32, sources: usize, scan: bool }`, `Shape::OLD = (256, 4, false)`, `Shape::now()` from the switches. Constants `JOBS = 256`, `WIDE_JOBS = 1024`, `SOURCES = 4`, `MOST_SOURCES = 8`; `fn table_bytes(jobs) = 16 + 16 * jobs`. `Table` keeps its shape; its arrays sized by `MOST_SOURCES` and `WIDE_JOBS`.
- `host.rs`: `BATCHES` (`host.rs:1107`) becomes `BATCH_SLOTS = 8192` slots a buffer, and `batch_place` (`host.rs:5687-5705`) hands out `shape.jobs` slots at a time, so a buffer stays 256 KiB.

Changes:
1. `batch.rs` `SOURCE` becomes a function `source(shape) -> String` that writes the root signature with `shape.sources` SRVs and the jobs table and two UAVs, `#define JOBS`, and one of two bodies:
   - the current body, groups of 64 (`batch.rs:89-260`), unchanged;
   - the scan body, `[numthreads(JOBS, 1, 1)]`. Each thread loads `count = jobs.Load(0)` and its job `jobs.Load4(16 + gi * 16)` (inside the table whatever the count), and thread 0 the budget word 0 and the diagnostic words, all before any use of them. The per-record rules are the current ones (`batch.rs:110-153`), unchanged. Costs go to group memory; a Hillis–Steele inclusive prefix sum over `JOBS` entries in group memory (no wave operations: the clamp compiles as `cs_5_1` through `D3DCompile`, `indirect.rs:384-392`), saturating at `BUDGET + 1` as the current loop does. A record fits if its cost is 0 or `before + prefix <= BUDGET`; with `REST = 1` (`indirect.rs:344`) the first record that does not fit takes the rest, so the new budget is `before + total` if all fit and `BUDGET` otherwise. This is the rule the current `PREFIX` path computes per group (`batch.rs:170-194` and its use of `group_start` and `fits` at `252-258`). Thread 0 stores the budget and the diagnostic words (4, 8, 12, 16, 20, 24) with plain stores after one group sync.
2. `indirect.rs`: `make_with` (`indirect.rs:368-430`) compiles `batch::source(shape)`; `batch_clamp` (`indirect.rs:717-733`) builds the shape now in use and, the first time, the self-check of step 4. `open_batch` (`indirect.rs:739-790`) takes up to `shape.sources` copies and passes `None` for `dispatch` when `shape.scan`.
3. `batch.rs` `record_sized` (`batch.rs:405-454`): with `scan`, `Dispatch(1, 1, 1)` and no indirect sizing; `Table::new` and `Table::place` stop writing the group count into header word 1 when `scan` (`batch.rs:309-322`, `366-368`).
4. Self-check, at the first `batch_clamp()`: one table of 64 adversarial jobs (draws of 2^23 and 2^32-1 vertices, instances that overflow, dispatches past 2^20 groups, mesh x past 65,535, y and z at 0, records repeated 31 times, a budget word set 100 below `BUDGET` so that the cut falls inside the table) in a buffer of its own; both passes run through `Host::execute` (`host.rs:3814-3818`) into two scratch places and two budget buffers; both are read back and compared byte for byte. On a difference: `tracing::warn!` with the first differing slot, and `Shape::OLD` for the session. It runs once, during loading, where the first batch opens. `Host::execute` waits for every flight in the air (`host.rs:3814-3818`, `3972-3974`); if the first `batch_clamp()` is reached on a recording thread that holds a lock the landing needs, the check moves to the host's start, after unified memory has laid out title memory (the order `host/node_test.rs:8-12` says a buffer made earlier broke an RDNA 2 card's scene), with nothing in the air.
5. `draw.rs` `argument_copies` (`draw.rs:352`) takes `shape.sources - 1` recent copies.
6. The counters of 4.0.

Invariant: every writer of a list's budget word is followed by a barrier that makes compute writes visible to compute before the next writer. Batch passes end in `CLAMPED`; single clamps and windows end in a transition of their destination (`indirect.rs:58`, `623`); the budget's renewal is its own pass (`indirect.rs:646-661` as the deep dive cites). State it at the scan body.

Tests:
1. Every WARP test of the batch and its charging (`indirect.rs:2728`, `2930`, `2944`, `3153`, `3491`, `3610`, `3691`) runs for the four shapes.
2. New WARP tests: 1,024 jobs with the budget running out at job 700; 8 sources, a job from each; one job; jobs whose cost is 0 after a refused one (they still run, as now).
3. New WARP test: a single clamp, a window and two batch passes in one list with no title barrier between them; the budget word equals the sum of what each charged.
4. The self-check as a test of its own (card and WARP): the adversarial table gives the same bytes from both passes.
5. Floor variant `floor_clamp` (ignored, on the card), as in section 3.2, with and without `nosam`, printing microseconds a pass for each shape.

Effort: two to three days.

### 4.3 Item 3: `nosam` off

Change: `run.sh:45-46`: `nosam` only with `NOSAM=1`. The log's first line already names `RADV_PERFTEST` (`run.sh:63`).

Switch: `NOSAM=1` puts it back.

Tests: none new; the floor's `nosam` rows (`ARCHITECTURE-PERF.md:241-286`) are the offline evidence.

### 4.4 Item 4: `VICTORY_RECORDS_COPY` on

Change: `records.rs:888-898`: on unless `VICTORY_RECORDS_COPY=0`; the log line says which. Check that the pipeline preparation of `./run.sh warm` (`run.sh:67`) reaches `set_records_copy(copy_wanted())` as the game does (`descriptor/host.rs:1617`); if it does not, call it there too, or the game makes all pipelines again at its first start.

Switch: `VICTORY_RECORDS_COPY=0`.

Tests: the validation step 6 ran, all programs of `shaders.rpf` translated with the copy on against off (`PERF-PLAN.md` step 6); then `./run.sh warm` once.

### 4.5 Before the run

- Offline: the unit and WARP tests of 4.1 and 4.2; the host tests on the card; the floor variants `floor_parts` and `floor_clamp` with and without `nosam` (run by name as `ARCHITECTURE-PERF.md:312` describes). Each floor variant gives a number a microsecond a boundary or a pass; together with the counters of the run they give each item's share [inference: multiply the count a frame by the cost each].
- `./run.sh warm` after item 4.
- The run: the release build, everything on, the route of `PERF-PLAN.md`, the status sampler `local/perf/gpu-status.py` beside it.

## 5. What the set can give, and what the one run can show

Expected gain, at 9,000 draws [inference throughout]:

| Item | Low | High | What the estimate rests on |
|---|---|---|---|
| 1 | 0.2 | 0.8 | ReVIctory's in-game reading of about 12 microseconds a call; 22 joined parts a frame here; a boundary here carries a pipeline sync and a full-flush preamble |
| 2 | 0.3 | 1.0 | ReVIctory's 0.66 to 1.26 ms on 218 passes in a slowed session, scaled to 168; three bus round trips saved a pass |
| 3 | 0 | 1.5 | the floor's `nosam` rows; the one game run without it showed nothing beyond noise |
| 4 | 0 | 0.85 | 0.86 ms of stamped compute saved in one diagnostics run |
| All | 0.5 | 4.15 | most likely 1 to 2.5 |

So the frame at 9,000 draws would go from 36.3 ms to about 34 to 35 ms, 28.5 to 29.5 fps. 33.3 ms needs 3 ms; the set reaches it only near its high end. How sure: none of the four numbers was measured on this card for this change in the game; two come from another fork's replays on another card and driver, one from a floor that the game did not confirm, one from one diagnostics run. Low confidence in the total; moderate confidence that it is positive [inference].

What the one run can show:
- That each item applied: ECL calls a frame (about 17 plus our own submissions instead of about 39), clamp passes a frame by end reason and the shape in use, the self-check's result, `RADV_PERFTEST` without `nosam`, the records copy line.
- Frame time against draws, fitted as the earlier runs (`ARCHITECTURE-PERF.md:320-327`). Against the control's fit (34.9 / 36.3 / 37.7 ms at 8,000 / 9,000 / 10,000 draws, spread 2.2 ms) a change of 2 ms or more is likely visible; one under the spread is not [inference from single runs differing by 1.3 to 3 ms, `ARCHITECTURE-PERF.md:297`].
- The status registers: the share held at a drain (35.6 % before) and at an end-of-pipe event (13.7 %). Item 1 removes drains, so a fall in one of the two would support it.
- The counts of section 3.5 for the next decision.
- Flicker by eye, against the control's and run 2's.

What it cannot show:
- How much each item gave. Four changes in one run give one total; the shares can only be estimated from the floor variants times the run's counts.
- Whether a gain smaller than the run's spread is real.
- Anything about the compute queues' overlap, page tables, or copies' barriers, which the set does not change.

## 6. Open questions

- What one ECL boundary costs on this stack (`floor_parts` answers it offline).
- What one clamp pass costs on this card, old and new (`floor_clamp`).
- How the 168 passes split by end reason (the counters of 4.0).
- Which events make up the 13.7 % of samples at an end-of-pipe event; needed before section 3.5's Mesa rule is worth building.
- Whether the boundary between flights (section 3.15) can lose its semaphore safely; needs a reading of every vkd3d submission that relies on it.

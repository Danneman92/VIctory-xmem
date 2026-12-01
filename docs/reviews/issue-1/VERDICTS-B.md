# Verdicts of reviewer B

| # | Verdict | Confidence | In one line |
|---|---|---|---|
| 1 | TRUE | high | Every stamped dispatch is followed by a resolve that vkd3d turns into a WAIT_BIT copy and RADV into a bottom-of-pipe wait plus INV_VMEM; the floor test has none; the draft does not name this bias. |
| 2 | TRUE | medium | Section 1's table is step 11's 18 fps stamped run shown under "about 27 fps"; its sum against a normal frame is a coincidence of two runs, not proof of serialization. |
| 3 | TRUE | medium | Section 1 (2,860 / 18.9 ms, step 11) and section 6 (2,650 / 18.4 ms, run 023547) are different runs; section 1's table names no run. |
| 4 | FALSE | medium | Row 1's facts hold, but the draft already labels it "one clamp pass per 48" and uses it only as a per-dispatch rate in a stream, never as an isolated latency. |
| 5 | TRUE | high | Row 2 is two dispatches, two pipeline and root-signature switches, six root parameters and two barrier groups per iteration; the draft names only "a second small dispatch and a barrier". |
| 6 | FALSE | medium | The worker does one InterlockedAdd, but section 6 calls it "a trivial shader", which is accurate; one atomic does not change any conclusion. |
| 7 | TRUE | high | Row 3 changes clamp shader, group count (4 vs 1), root views, job-table memory and barrier shape at once, and differs from the in-game pass; its 12 µs cannot be put down to binding and shared memory. |
| 8 | TRUE | high | The ~830 waits are step 13's frame-wide count (169 for draws, 660 for compute); nothing places them one per three small dispatches. |
| 9 | TRUE | medium | Charging row 2 (an extra dispatch and an extra barrier) to every title wait overstates the floor and so understates the gap. |
| 10 | FALSE | medium | The draft already gives this caveat in section 6, points to it at line 71 and writes "Up to" in section 4; binding costs are counted inside the gap on purpose. |
| 11 | FALSE | medium | The draft already words it "Up to about 10 ms [inference]" and says the gap contains the shaders' loads and settings; the real defect (not even a valid ceiling) is finding 1's. |
| 12a | UNPROVEN | medium | The arithmetic is right, but neither 1.45 nor 2.9 µs is a calibrated cost of a stamped, serialized dispatch, so "like with like" and the 5.3 to 10 range are not established. |
| 12b | TRUE | medium | The tail below the cut averages 3.3 µs against 7.9 µs for the listed small pipelines; under every candidate floor element most of the gap sits in the listed ones. |
| 13 | TRUE | medium | 18.4 − 5.6 treats the ~5.4 ms / ~1,630 dispatches below the cut as all small, unstated; the effect is small (they average 3.3 µs). |
| 14 | TRUE | high | Section 1 rules out where title memory lives; section 6 names descriptor records and title memory in system RAM as where the gap sits. |
| 15 | FALSE | high | Section 1 already cites the drain share right under the serialization claim; a drain share is not a measurement of the gap above the floor. |
| 16 | FALSE | high | One title pipeline's minimum (6 groups, its own shader work) is not a stack floor element and does not generalize to all small steps. |
| 17 | FALSE | high | Row 3 is not title-like (finding 7); comparing it with the title's mean says nothing about the removable share. |
| 18 | TRUE | medium | run.sh appends nosam, which puts RADV command buffers and the push-data upload buffer in GTT; the floor test runs through build.sh/env.sh without it; the deep dive's VRAM sentence is wrong for game runs. |
| 19a | UNPROVEN | medium | The floor bursts run without awake.rs after CPU recording gaps, a pattern the repo documents as clock-lowering, but no clock was recorded during the test. |
| 19b | FALSE | high | Timestamps tick at the fixed crystal frequency (timestampPeriod = 1e6 / clock_crystal_freq), not shader-clock cycles; clock swing does not enter the conversion. |
| 20 | FALSE | medium | The draft already calls the CPU figures upper bounds; for 2,355-dispatch batches GPU timing would refine, not change, any conclusion. |
| 21 | FALSE | high | The stage is confirmed (ALL_COMMANDS → RADV cache flush + BOTTOM_OF_PIPE_TS) and documented in the deep dive; the draft's reading is right on this point. |
| 22 | TRUE | high | With a bottom-of-pipe wait after every stamped dispatch, two consecutive stamped dispatches cannot overlap; the draft's reading of near-zero intervals is impossible as stated. |
| 23 | FALSE | medium | The code does saturate into `least`, but a pair is two EOP stamps on one queue in order; no mechanism or evidence for backward pairs. |
| 24 | TRUE | medium | `least` takes every pair, groups only non-zero ones; record-sized pipelines of ~500 µs show a shortest of 0.0 in many reports, which only empty dispatches explain. |
| 25 | TRUE | high | Under per-pair drains every stamped dispatch runs alone with cold vector caches, so a long interval cannot be read as "behind a barrier"; the draft does not separate this. |
| 26 | TRUE | medium | Min and mean cannot tell empty, overlapped and serialized dispatches apart, and the draft's open question 1 depends on that. |
| 27 | TRUE | medium | Per-dispatch stamps with a drain each cannot show overlap in the normal stream; the draft names no other arbiter although the deep dive lists the card-tiles timeline. |
| 28 | TRUE | high | The gap compares stamped title intervals with an unstamped floor; without a stamped (and a deferred-resolve) floor run the 10 ms cannot be closed. |
| 29 | TRUE | high | Every floor row has a clamp pass; no row or variant has a barrier alone, though the mix's largest term (830 × 2.9 µs) rests on that split. |
| 30 | TRUE | medium | The floor is all ExecuteIndirect; of the listed small dispatches about 834 a frame are direct against about 121 record-sized. |
| 31 | UNPROVEN | low | No combined variant exists, but non-additivity on GFX11 is asserted, not shown. |
| 32 | TRUE | medium | The draft has "loads that depend on each other" but no replay of a real translated shader, the one variant that would attribute the gap to the shader itself. |
| 33 | FALSE | medium | Chain latency adds per hop; two separate variants give depth and per-hop latency; the 2-D sweep is a refinement. |
| 34 | FALSE | medium | The draft's variant is "as State::bind does" and line 68 already names the push-data upload copy. |
| 35 | FALSE | medium | Stamp pairs lie inside one list, so submission feeding cannot be inside the 12.8 ms; the sender is ahead of the card anyway. |
| 36 | UNPROVEN | low | A wave-shape variant could matter, but the title shaders' thread counts and VGPRs were not checked; the group counts are already in the run. |
| 37 | FALSE | medium | Row 2 measures switches together with an extra dispatch and two barriers; their cost in a barrier-free stream is not measured. |
| 38 | FALSE | medium | bare_cost exists as described but times ordinary draws only (no mesh, no compute floor); naming it is an implementation choice. |
| 39 | FALSE | high | Section 5 step 2 already runs "first steps 2 and 3" together; step 3 is the mesh floor. |
| 40 | FALSE | low | Step 4 needs no game and can run any time; its order among no-game steps decides nothing. |
| 41 | FALSE | medium | The in-game pass has no pre-barrier, ~1.7 groups and a different table; row 3 minus row 2 does not price it. |
| 42 | TRUE | high | Section 5 says "A if the stretches are long"; long stretches are necessary, not sufficient, and the counter is count-based. |
| 43 | TRUE | medium | A count-weighted median can be small while a few long stretches hold most compute time; the kill rule is unsound. |
| 44 | TRUE | medium | waits.rs reads only the 16-byte scope of each barrier, never pResource; the draft does not say how "can depend on" is counted. |
| 45 | FALSE | medium | Cross-ring dependencies in drm_sched wait for the other scheduler's fence through a CPU callback; the draft's "kernel round trip" is the right mechanism. |
| 46 | TRUE | medium | The title creates a compute queue (pipe 1) ordered by a fence on the graphics queue's depth; the draft does not mention it. |
| 47 | UNPROVEN | medium | "Likely about 0" is no more measured than the draft's "0 to 17, could be near zero". |
| 48 | TRUE | medium | Steps 2 and 6 saw 2 to 7 % gains in the busiest bins and the noise is 2 to 3 ms; "ruled out" is too strong. |
| 49 | TRUE | medium | Two single runs, one policy each, both with a same-direction gain inside the noise, and step 9 not run, do not rule out placement. |
| 50 | FALSE | medium | The flickering version skipped more waits than a correct one would and still gained nothing; only the compute-without-stores case is untested, and step 13 says so. |
| 51 | TRUE | medium | Steps 14 and 15 ran on the shifted baseline the draft itself says forbids comparison; only the join count is settled. |
| 52 | TRUE | medium | Steps 7, 8 and 9 are unticked and step 15 lists open items; "that is used up" is too strong and section 4 omits them. |
| 53 | TRUE | low | 7.5 % context-roll stalls are measured and named "worth a look" in step 12; the draft drops them entirely. |
| 54 | TRUE | medium | Both clamps keep y, z = min(v, 1), which zeroes `[x, 0, 0]` records that VKtory found are filled ones; it is an hours-scale fix that changes the scene being measured, buried in F. |
| 55 | TRUE | high | `dropped` counts draws not run on the host; records zeroed on the card are not in it. |
| 56 | FALSE | medium | Skipping unchanged root parameters needs list-binding state, not step 13's writer tracker. |
| 57 | TRUE | medium | `CONSOLE=series-s` is a documented switch (run.sh defaults to series-x); D is one defined run, not a menu search. |
| 58a | FALSE | high | The draft already says "Shown frames, not real ones" and "no change to how the title's frame is made". |
| 58b | FALSE | medium | The variables were added in 2773fdf ("some offline mining", 29 Nov) together with nosam, not in the first commit. |
| 59 | FALSE | high | The draft's step 2 needs no game, and step 3 already states that no new game number can be compared before the control run. |
| 60 | FALSE | medium | The tree already batches clamps the VKtory way and step 15 tested fewer passes; the lesson is already applied. |
| 61 | FALSE | high | The cited levers are in this tree and on by default: VICTORY_SHADER_OPT clean-up passes and VICTORY_RDNA_FLOAT (legacy multiply included). |
| 62 | FALSE | medium | perf contains origin/main; a run of upstream main on this stack is nearly the draft's control run; the README figure is another card. |
| 63 | TRUE | medium | The draft sets no target; the 30 fps play cap and BuildWatch's stable-30 bar give one, and 4 to 7 ms changes how options weigh. |

## 1

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: looking for a deferred resolve in `rtstamps`, for an inline (no-copy) timestamp path in vkd3d, and for RADV skipping the wait for timestamps; and for the draft naming this bias anywhere.
- Evidence: `crates/victory-gpu/src/host/rtstamps.rs:248-258` (`EndQuery` then `ResolveQueryData` of the pair, every time). `deps/vkd3d/libs/vkd3d/vkd3d_private.h:1941-1945` (only occlusion and SO heaps are inline), so `command.c:17906-17913` runs: `vkCmdCopyQueryPoolResults(..., VK_QUERY_RESULT_64_BIT | VK_QUERY_RESULT_WAIT_BIT)`. `deps/mesa/src/amd/vulkan/radv_query.c:39-56` (timestamp → `AC_BARRIER_SYNC_BOTTOM_OF_PIPE`), `:1700-1704` (`INV_VMEM`, then the wait bits), then a meta dispatch. `src/amd/common/ac_barrier.c:124-145, 164-207`: on GFX11 gfx a `BOTTOM_OF_PIPE_TS` release plus an ACQUIRE at the ME, a CP-level wait. `draw.rs:4139-4164, 5306-5355`: every title dispatch, direct and indirect, is stamped. `indirect.rs:3800-3877`: the floor test records no stamps. Draft lines 119-153 never mention the per-pair wait; the deep dive line 764 and PERF-PLAN line 169 do.
- Wrong or unsupported parts: G's "the near-zero shortest intervals show overlap survived the stamps" is wrong (see 22). M's "explains the drop from 27 to 18 fps" is plausible but not shown (sampled pairs and port pairs add their own waits). The cache invalidated is the vector L0/L1 (`INV_VMEM`), not L2 (L2 only on GFX8 or older or `cp_sdma_ge_use_system_memory_scope`, `radv_query.c:1706-1708`).
- If addressed, the draft should: state that every stamped dispatch runs behind a bottom-of-pipe wait and on cold vector caches, so the 12.8 ms is a serialized sum and "about 10 ms" is uncalibrated; re-measure with one resolve per list.

## 2

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: checking whether the table could come from a normal run, and whether the draft names its source.
- Evidence: `docs/PERF-PLAN.md:169` (step 11: "18 fps, slower than normal because the timestamps add stalls"), `:172-180` (the same four figures), `:183` (sum 38 against a normal frame of 37 "fits ... and does not prove it"). Draft line 7 introduces the table under "about 27 fps"; line 16 concludes "So the card runs these ... one after another". 18.9 + 15.4 + 3.9 + 1.25 = 39.45 ms. Under finding 1 the stamped figures are inflated "alone" costs, so their sum matching a normal frame is not evidence of little overlap.
- Wrong or unsupported parts: M's "~16 ms of the stamped 55.6 ms frame was instrumentation overhead" is not measured. Q's "normal-frame overlap is bounded by step 12's drain share" mixes two different quantities.
- If addressed, the draft should: name the table's run (step 11, stamped, 18 fps), drop "so the card runs these one after another" as a conclusion from the sum, and rest the serialization claim on step 12's samples.

## 3

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: checking whether section 1's table comes from run `023547`, and whether the draft attributes it.
- Evidence: my parse of `local/run/play-20261201-023547.log` (125 in-play reports) gives medians of 18.42 ms in 2,650 compute, 13.2 ms in 6,377 mesh, 3.81 ms in 1,256 draws, matching draft line 119, not lines 11-13. Lines 11-13 equal `PERF-PLAN.md:174-177` (step 11). Draft line 30 says "from the step 11 log" for the compute paragraph only; the table has no source.
- Wrong or unsupported parts: none.
- If addressed, the draft should: label section 1's table as step 11's stamped run and section 6 as run `023547`.

## 4

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: reading `batch_costs` for what row 1 records, then the draft for how it describes and uses it.
- Evidence: `indirect.rs:3818` (`run = 2355 / 49 = 48`), `:3837-3851` (a batch pass every 48), `:3858-3862` (worker root signature, pipeline and view set only when `i % run == 0`). The facts hold, but draft line 143 labels the row "one clamp pass per 48", line 149 uses it as "when nothing separates it from its neighbours" (a rate in a stream), and line 150 uses it only for dispatches with no wait. The draft never presents it as an isolated latency.
- Wrong or unsupported parts: none of the facts; the defect claimed is not in the draft. Using 0.2 µs for dispatches that do change bindings is finding 10's subject.

## 5

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: reading `record_clamp_as` and `record_clamp` to see whether row 2 is really one dispatch behind one barrier.
- Evidence: `indirect.rs:3825-3834` (row 2 calls `record_clamp_as` for every execution), `:568-605` (barrier group `[uav_barrier, transition → UNORDERED_ACCESS]`; clamp root signature and pipeline; 6 root constants in one parameter plus 2 SRV and 2 UAV root views; `Dispatch(1)`; barrier group `[uav_barrier, transition → INDIRECT_ARGUMENT]`), `:3858-3862` (worker root signature, pipeline and one UAV view again), then `ExecuteIndirect`. Draft line 149: "about 3 with a second small dispatch and a barrier in front of it". Line 150 charges 3 µs per title wait.
- Wrong or unsupported parts: O's "about 1.45 µs per serialized dispatch" (half of row 2) assumes both halves cost the same; not measured. O's "six root parameters" and M's "6 root constants and 4 root views" are both right; they count different units.
- If addressed, the draft should: describe row 2 as two dispatches, two pipeline switches and two barrier groups per execution, and not use 2.9 µs as the cost of one dispatch behind one barrier.

## 6

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: reading `WORKER_CS` and the draft's description of it.
- Evidence: `indirect.rs:770-779` (`hits.InterlockedAdd(0, 1, prev)`, `numthreads(1,1,1)`). The fact holds. Draft line 152 calls it "a trivial shader", which it is; line 69 describes what the floor is meant to be, not the test. One atomic per one-thread dispatch does not move any figure the draft draws from the test.
- Wrong or unsupported parts: none of the facts; it does not bear on the draft's conclusions.

## 7

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: diffing row 3 against row 2 and against the in-game `open_batch`.
- Evidence: row 3 = `batch::record` (`indirect.rs:3837-3844`, `indirect/batch.rs:358-376`) → `record_sized` with `Around::States` and `dispatch: None` (`batch.rs:390-427`): barrier group `[uav, transition]` before, a different shader (`batch::SOURCE`), 5 SRV + 2 UAV root views, `Dispatch(JOBS.div_ceil(64))` = 4 groups of 64 threads (`batch.rs:414`), one transition after. Its job table is in `shared_buffer` = custom heap, `WRITE_BACK`, `MEMORY_POOL_L0` (`indirect.rs:862-868`). Row 2's input records are in the same kind of memory (`dispatch_records` uses `shared_buffer`, `indirect.rs:3079-3091`), so "reads its input from memory shared with the CPU" does not even separate row 3 from row 2. In game, `open_batch` (`indirect.rs:686-730`) uses `around(...)` which is `Around::Named(precise, 0)` on precise lists (`indirect.rs:51-60`; the run logs "waits per frame (precise true)"): no barrier before, a `CLAMPED` global barrier after, and an indirect dispatch of the table's group count (the run's line: "176.4 passes, 300.6 of 705.5 GPU groups", about 1.7 groups a pass). Draft line 153 attributes the fourfold cost to "binds more and reads its input from memory shared with the CPU".
- Wrong or unsupported parts: draft line 145's "five root views" is seven (5 SRV + 2 UAV). M's "1.6 groups" is about 1.7 in this run.
- If addressed, the draft should: keep row 3 as a lead only and list what changes between rows 2 and 3 (shader, 4 groups, views, table memory, barrier shape).

## 8

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: looking for any measurement of where the waits sit relative to small dispatches.
- Evidence: `PERF-PLAN.md:248` ("About 169 groups a frame really wait for draws. Those and the roughly 660 waits for compute are where the 35 % goes"), from step 13's normal-build run, over the whole frame. No counter in step 13, 15 or 16 splits waits by the size of the dispatch after them. Draft line 150 states "about one waiting barrier per three dispatches (about 830 waits for about 2,600 small dispatches)" as a fact.
- Wrong or unsupported parts: none.
- If addressed, the draft should: mark the one-in-three assignment as an assumption, or count waits by what follows them in the next diagnostics run.

## 9

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: asking whether a title wait carries the same work as one row 2 iteration.
- Evidence: one row 2 iteration is a clamp dispatch, a worker dispatch, two barrier groups and two pipeline switches (finding 5, `indirect.rs:568-605, 3858-3862`). A title wait is one barrier before one title dispatch; the clamp passes are ours, outside the stamped 18.4 ms, and only 116 to 174 a frame (`PERF-PLAN.md:302`). Charging 2.9 µs to each of 830 waits therefore charges a second dispatch and a second barrier the title does not have: the floor is overstated, the gap understated.
- Wrong or unsupported parts: the reason is the extra dispatch and barrier in each row 2 iteration; the 116 to 174 clamp passes only show that the title has no such pair before most of its waits. Whether a title barrier weighs the same as the clamp's is not measured either way.
- If addressed, the draft should: name this bias next to the floor mix, with the opposite biases (finding 1, finding 10).

## 10

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: reading every place the 10 ms appears.
- Evidence: draft line 152 gives the caveat (the test sets nothing between dispatches, the title changes pipeline and bindings); line 71 says "[inference, with the caveats given there]"; line 103 says "Up to about 10 ms". The draft defines the gap against the bare stack and puts binding costs inside it as candidates (line 150, "what is set before it"), so a floor above 3 ms is a framing choice, not an error.
- Wrong or unsupported parts: G's and the draft's (line 152) use of step 15's "4,458 of 7,516 ... binding change, 1,710 a pipeline change" as evidence about dispatches is wrong: those are indirect executions, mostly mesh draws; only 961 of them are dispatches (`PERF-PLAN.md:297-299`).

## 11

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: reading lines 71, 103, 112 and 150 for wording that treats 10 ms as recoverable.
- Evidence: line 103 "Up to about 10 ms a frame in compute [inference]" (a ceiling); line 71 "[inference, with the caveats given there]"; line 150 says the gap "sits in what a small step of the title does ... what its shader loads and from where ... and what is set before it", that is, it contains the title's own work. The draft already words it as a ceiling and an inference.
- Wrong or unsupported parts: line 112's "a measured gap" is loose wording. The substantive problem, that 10 ms is not even a calibrated ceiling, is finding 1's and 28's.

## 12

- Verdict (a): UNPROVEN
- Verdict (b): TRUE
- Confidence: medium
- Tried to disprove by: recomputing the tail and the listed small group from the log, and checking whether any floor element is a calibrated cost of a stamped dispatch.
- Evidence: from the 125 in-play reports, the tail below the cut is 5.41 ms in 1,631 dispatches a frame, 3.3 µs each (18.42 compute less the listed 13.12 ms in 1,016). Draft line 130: 976 small listed dispatches at 7.9 µs. (a): O's arithmetic is right (2,600 × 1.45 µs = 3.8 ms → 9.0; × 2.9 µs = 7.5 ms → 5.3), but under finding 1 a stamped dispatch also starts after a wait with cold vector caches and push data from GTT (finding 18); no floor element measures that, so the true gap could be outside 5.3 to 10. (b): with the draft's mix average (1.06 µs), 1.45 µs or 2.9 µs, the listed small dispatches hold 6.7, 6.3 or 4.9 ms and the tail 3.7, 2.9 or 0.6 ms; the listed group holds most of it in every case.
- Wrong or unsupported parts: (b) "already at the serialized floor" holds only for the 2.9 µs element; "5 to 6 ms" is 4.9 to 6.7 ms across the elements.
- If addressed, the draft should: (b) say that the tail averages about 3.3 µs and most of the gap sits in the listed small pipelines, which points option B's step 4 at them.

## 13

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: checking whether the draft states the assumption, and how large the tail's large share could be.
- Evidence: draft line 123 describes the tail but line 150 takes 18.4 − 5.6 = 12.8 ms as "small" with no statement that the tail is all small. `rtstamps.rs:367-370` lists only the top 96 by time, ports included. The tail averages 3.3 µs (finding 12), so at most a small part of it can be large. The cut in this run is about 0.05 ms a frame (median of the 96th entry; at most 0.07), not the draft's "under 0.03 ms".
- Wrong or unsupported parts: G's "if some are large, the small-dispatch gap shrinks" is right in direction but the effect is bounded small.
- If addressed, the draft should: state the assumption and correct the cut to about 0.05 ms; the planned uncut totals settle it.

## 14

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: reading both lines for a reading under which they agree.
- Evidence: draft line 24 rules out "Where title memory lives (page moves, a VRAM copy of the descriptor records)"; line 150 says the gap sits in "what its shader loads and from where (descriptor records, title memory that stays in system RAM)". `PERF-PLAN.md:132` (records copy: 2 to 7 % within noise), `:186` (by-address reads 0.3 ms). The two lines contradict unless "from where" means the chain rather than the placement, which the draft does not say.
- Wrong or unsupported parts: on which side to resolve it, the evidence supports neither fully: step 6 showed a same-direction gain inside the noise (finding 49), and step 11's 0.3 ms covers only the 17 by-address dispatches.
- If addressed, the draft should: say whether placement is ruled out or open, and if open, take it off the ruled-out list and test it in option B's memory variants.

## 15

- Verdict: FALSE
- Confidence: high
- Tried to disprove by: checking whether the draft already uses step 12 for serialization, and what the 35.6 % measures.
- Evidence: draft line 17 ("held at a barrier in a third of all samples") sits right under the serialization claim at line 16. `PERF-PLAN.md:220-221`: the drain share is time the CP may not start new work while earlier work still runs, "an upper bound on what removing barriers can gain". It is not the gap above a stack floor; matching 11 ms to 10 ms is a coincidence of magnitude.
- Wrong or unsupported parts: "independent support of the same size" (G, M) equates two different quantities.

## 16

- Verdict: FALSE
- Confidence: high
- Tried to disprove by: checking the pipeline's numbers and what kind of element they could feed.
- Evidence: from the log, `512416d975ace48b` has 6 groups, a shortest of 9.6 µs over the run and a mean of 31.7 µs (matches draft line 134). That minimum is that title shader's own work on 6 groups; the floor elements are the stack's cost for a trivial shader. A title pipeline's minimum cannot raise the stack floor, and one pipeline does not set the cost of all small steps.
- Wrong or unsupported parts: G's "pushes the serialized-cost element of the floor model up" confuses floor with title work.

## 17

- Verdict: FALSE
- Confidence: high
- Tried to disprove by: checking whether row 3 is the most title-like configuration.
- Evidence: finding 7: row 3 runs a 4-group batch shader, seven root views and an L0 job table before every dispatch, and differs from both the title's dispatches and the in-game batch pass (`batch.rs:390-427`, `indirect.rs:686-730`). Comparing its per-iteration CPU wall time with the title's per-dispatch stamped mean says nothing about how much of the title's cost is removable.
- Wrong or unsupported parts: "the most title-like floor configuration" is wrong.

## 18

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: looking for nosam anywhere else (env.sh, build.sh, run.conf, tools), for how the floor test is run, and at what nosam does in this Mesa.
- Evidence: `run.sh:35` appends `nosam` to `RADV_PERFTEST`, added in `2773fdf` ("some offline mining", 2026-11-29) with no reason. `deps/mesa/src/amd/vulkan/winsys/amdgpu/radv_amdgpu_cs.c:205-222` (nosam → `RADEON_DOMAIN_GTT`), used for command buffers (`:232`) and the upload buffer (`radv_cmd_buffer.c:1516-1518`). Tests run through `build.sh` (`CARGO_TARGET_..._RUNNER`, `build.sh:9`), which sources `env.sh`; neither sets nosam, nor does `run.conf`. `RESEARCH-PERF-DEEP-DIVE.md:720` says the upload buffer is in VRAM "because resizable BAR is on", which is wrong for game runs.
- Wrong or unsupported parts: that the floor test ran without nosam is an inference: no record of the exact command exists, only the absence of the setting in the test path.
- If addressed, the draft should: note that game runs use nosam (command buffers and push-data uploads in GTT) while the floor test most likely did not, and run the floor variants both ways plus one game run without it.

## 19

- Verdict (a): UNPROVEN
- Verdict (b): FALSE
- Confidence: medium (a), high (b)
- Tried to disprove by: (a) reading how `batch_costs` submits and whether it keeps the card awake; (b) reading how ticks become microseconds.
- Evidence: (a) `indirect.rs:3818-3868`: each repeat records 2,355 executions on the CPU, then `submit_and_wait`; nothing keeps the card awake. `host/awake.rs:1-7` documents that idle gaps of 1.2 to 2.4 ms lower the clocks (30 ms of lists → 38 to 40 ms). No clock was sampled during the floor test, so whether its clocks were low is not shown. (b) `rtstamps.rs:140` uses `GetTimestampFrequency`; vkd3d `command.c:24532` derives it from `timestampPeriod`; RADV `radv_physical_device.c:1918` sets that from `clock_crystal_freq`, a fixed reference clock. Clock swing changes how long the work takes, not the conversion.
- Wrong or unsupported parts: (b) G's "intervals are device cycles ... cycles→µs over a run with clock swing" is wrong. (a) O's ReVIctory figures (`docs/card-time.md`) not checked.

## 20

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: checking `bare_cost`'s timing and whether GPU timing would change any figure the draft relies on.
- Evidence: `indirect.rs:4397-4508` (`bare_cost` brackets a batch with one timestamp pair, `EndQuery` at 4411 and 4479). Draft line 151 already says the CPU figures are upper bounds. Submit-and-wait overhead is fixed per batch; across 2,355 dispatches it shifts row 1 by at most a fraction of 0.2 µs, that is, a few tenths of a millisecond in the 3 ms floor. It refines, it does not change a decision.
- Wrong or unsupported parts: none of the facts.

## 21

- Verdict: FALSE
- Confidence: high
- Tried to disprove by: tracing the stage through vkd3d and RADV.
- Evidence: vkd3d `command.c:17786-17789` (`vkCmdWriteTimestamp2(ALL_COMMANDS)`); RADV `radv_query.c:2713` (`radv_emit_cache_flush` before the write) and `:2657-2671` (anything but `TOP_OF_PIPE` is a `BOTTOM_OF_PIPE_TS` event). So the first stamp is written when earlier work is done, as `rtstamps.rs:9-13` and draft line 134 say. `RESEARCH-PERF-DEEP-DIVE.md:210` documents this with citations. The concern is settled in the draft's favour; a citation would change nothing.
- Wrong or unsupported parts: none.

## 22

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: looking for any path that lets a stamped dispatch overlap the stamped dispatch before it.
- Evidence: after each stamped dispatch, `rtstamps.rs:250-257` → `command.c:17912` (WAIT_BIT copy) → `radv_query.c:1703-1704` (`SYNC_BOTTOM_OF_PIPE`) → `ac_barrier.c:164-207` (the ME waits for the bottom-of-pipe event). The next title dispatch is issued only after the previous one has completed. Draft line 134: "A small dispatch with no barrier in front runs beside the one before it and finishes no later, so its interval is near zero". That cannot happen between two stamped dispatches. What remains: overlap with the unstamped meta copy dispatch between them (the next start stamp fires when that copy completes), or empty dispatches (finding 24). Log evidence: `c9da71da40af2e28` (direct, one group, mean 10.3 µs) has a shortest of 0.0 in all 125 reports.
- Wrong or unsupported parts: G ("overlap survived the stamps") and D ("harmless") are contradicted. K's and Q's "timestamp quantization / same-tick writes" cannot make microsecond-scale zeroes at a 100 MHz-class reference clock [inference from the fixed crystal clock, `radv_physical_device.c:1918`]. M's "early exit on flags" is possible but unshown.
- If addressed, the draft should: withdraw the overlap reading of near-zero intervals for this run, and say they come from empty dispatches or overlap with the resolve's copy until a run with deferred resolves says otherwise.

## 23

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: looking for a way a pair's end could precede its start.
- Evidence: `rtstamps.rs:304` (`end.saturating_sub(start)`) and `:317-319` (into `least`): the code fact holds. But both stamps of a pair are EOP timestamps written in order on one queue in one list (`rtstamps.rs:159-161, 249`), zeroed after reading (`:299-303`), and pairs with a missing stamp are held back (`:290-296`). No mechanism produces a backward pair short of a device reset; nothing in the log suggests one.
- Wrong or unsupported parts: the claim's effect on `least` is not shown to occur.

## 24

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: checking the code, and looking in the log for near-zero shortest values that overlap cannot explain.
- Evidence: `rtstamps.rs:317-323` (`least` takes every weight-1 pair; `counted`/`groups` only when `p.groups > 0`); indirect dispatches pass `groups = 0` always (`draw.rs:5345-5353`), direct ones `x*y*z` (`draw.rs:4156-4163`), so a direct `Dispatch` with a zero dimension is excluded from the groups column but enters `least`. Log: record-sized `87df99711607dd60` (mean about 490 µs) has a shortest of 0.0 in 46 of 87 reports; `776d835da5ffa646` (about 560 µs) in 12 of 119; `8bbcbda6008eaa37` (about 520 µs) in 7 of 110. Under the per-pair wait (finding 22) a 500 µs dispatch can only read 0 if it ran no groups. The draft sets record-sized small pipelines aside (line 135) but reads near-zero shortest values of direct pipelines (line 133) without excluding empty ones.
- Wrong or unsupported parts: O's "common in GPU-driven culling" is general, not shown for these pipelines; for the direct pipelines, zero-group dispatches are possible but not shown.
- If addressed, the draft should: count zero-group dispatches (direct with a zero dimension; indirect records read back) before reading any shortest or spread.

## 25

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: asking whether "long interval = ran alone behind a barrier" can hold in a run where every stamped dispatch is followed by a wait.
- Evidence: finding 22's chain: every stamped dispatch runs alone, whether a title barrier precedes it or not, and after `INV_VMEM` (`radv_query.c:1701`). The interval also includes the CP work vkd3d emits at dispatch time after the start stamp (root parameter and push-data flush), and the push-data load from GTT (finding 18). Draft line 134 reads a long interval as "behind a barrier ... its whole latency".
- Wrong or unsupported parts: G's "submission starvation" cannot fall inside a pair (both stamps are in one list) and the sender waits on the in-flight cap, i.e. it is ahead (`PERF-PLAN.md:312`). Q's and M's "partial overlap with a predecessor" cannot happen between stamped dispatches. D's "conflated with the previous pair's drain": the wait comes before the next start stamp, so it is not inside the interval; its effect (cold caches, no overlap) is.
- If addressed, the draft should: say that in this run every stamped dispatch ran serialized on cold vector caches, so long intervals cannot be assigned to barriers.

## 26

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: asking whether min and mean per pipeline could answer the draft's open question 1 given findings 22 and 24.
- Evidence: `rtstamps.rs:79-90` (per pipeline only dispatches, ticks, least, counted, groups). Findings 22 and 24 show that near-zero values can be empty dispatches or overlap with the resolve copy; min and mean cannot separate these. Draft line 157 (open question 1) depends on exactly that separation.
- Wrong or unsupported parts: K's full list (descriptor-heap changes, list identity, and so on) is more than the question needs; a zero-group count, a per-pipeline histogram and the uncut totals are the decisive part.
- If addressed, the draft should: plan a zero-group count and a small histogram per pipeline in the next diagnostics run, alongside the deferred resolve.

## 27

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: checking whether the draft names any measurement besides the intervals that can show overlap.
- Evidence: draft sections 6 and 7 rely on the intervals alone. `RESEARCH-PERF-DEEP-DIVE.md:797` and `:844-850` describe `VICTORY_CARD_TILES`, whose stamps are resolved once per list (`host/tiles.rs:741-770`), as "the frame timeline RGP was meant to give". Under finding 22 the per-dispatch stamps cannot show overlap at all.
- Wrong or unsupported parts: card-tiles stamps are bottom-of-pipe too, so they show completion times without per-pair waits, not start times; they show overlap only by comparison with isolated costs. Direct proof of overlap needs SQTT/RGP, which crashed the machine in step 10 (`PERF-PLAN.md:158-162`).
- If addressed, the draft should: name the card-tiles timeline (without per-pair waits) as the check on overlap, with RGP as the last resort.

## 28

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: looking for any stamped measurement of the floor or unstamped measurement of the title.
- Evidence: the title side is stamped with a wait per pair (finding 1); `batch_costs` has no stamps and is timed on the CPU (`indirect.rs:3865-3868`). Nothing in the draft or the log calibrates what a known trivial dispatch reads under `rtstamps`. Without it the 12.8 ms and the 3 ms are in different units.
- Wrong or unsupported parts: none.
- If addressed, the draft should: add as option B's first variant a floor run stamped exactly as `rtstamps` stamps, and one with the resolve deferred.

## 29

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: looking for a floor row or proposed variant with a barrier and no clamp dispatch.
- Evidence: rows 1 to 3 each carry a clamp or batch pass (`indirect.rs:3818-3862`); draft line 75's variants are pipeline, root parameters, shared memory, dependent loads; none is a barrier alone. The floor mix's largest term is 830 × 2.9 µs = 2.4 ms (line 150), resting on row 2's barrier-plus-dispatch pair (finding 5, 9).
- Wrong or unsupported parts: whether the clamp's barrier is lighter (D) or heavier (O) than the title's is not measured; neither side is supported.
- If addressed, the draft should: add a variant with only a barrier between dispatches, in the title's commonest barrier shapes.

## 30

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: checking how many of the title's small dispatches are direct.
- Evidence: `batch_costs` uses `ExecuteIndirect` for all 2,355 (`indirect.rs:3864`). In the 125 in-play reports the listed small pipelines hold about 834 direct (groups column given) against about 121 record-sized dispatches a frame; `PERF-PLAN.md:299` gives 961 indirect dispatches of about 2,650. Most title dispatches are direct; whether a direct dispatch costs the same as an indirect one on this stack is not measured.
- Wrong or unsupported parts: M's "isolates the CP's `SET_BASE` + indirect argument fetch latency" overstates: step 12 shows the parser waiting for data only 2.7 % (`PERF-PLAN.md:219`), so the difference may be small.
- If addressed, the draft should: add a direct-dispatch variant of row 1 and row 2.

## 31

- Verdict: UNPROVEN
- Confidence: low
- Tried to disprove by: looking for evidence of non-additive costs on this card.
- Evidence: no combined variant is in the draft (line 75: "one change at a time"). No source here shows that the costs combine non-additively; M's "Hardware costs on GFX11 are non-additive" and G's "superlinear" are assertions.
- Wrong or unsupported parts: the non-additivity premise.

## 32

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: reading the draft's variant list for a chain or replay variant, and the translator for the chain.
- Evidence: draft line 75 has "loads that depend on each other", a generic chain. `crates/victory-shader/src/emit/lower.rs:11999-12057` (`record_range`: record load, then a dependent row of `records_table`, then the payload) and `:12077-12127` (`record_slot`: record, two hash probes into `records_places`, then the heap). No variant runs a real translated title shader in the harness, which is the one test that would split the 5 to 8 µs into the shader's own cost and the stack's.
- Wrong or unsupported parts: G's "has no variant for it" ignores "loads that depend on each other"; the generic chain covers the chain's depth if built to match.
- If addressed, the draft should: add a variant that runs two or three listed small pipelines' translated shaders in the harness with synthetic records.

## 33

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: asking whether depth and placement interact beyond a sum.
- Evidence: a dependent chain's latency is the sum of its hops; each hop's latency depends on where it reads. Measuring depth in one place and one load in each place gives both factors; the product is then computed. The draft already has both variants (line 75). A 2-D sweep is a refinement.
- Wrong or unsupported parts: O's "latency multiplies along the chain" is wrong: it adds.

## 34

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: reading what the draft's variant says it mirrors.
- Evidence: draft line 75: "root constants and tables set before every dispatch as `State::bind` does", i.e. at the game's sizes, which takes the game's upload path when the game does; line 68 names the push-data copy into an upload buffer. `draw.rs:1767-2085` shows `bind` setting root constants and views per bind. A split by kind is a refinement.
- Wrong or unsupported parts: none of the facts.

## 35

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: asking whether feeding could sit inside the stamped intervals.
- Evidence: both stamps of a pair are recorded in the same list around one dispatch (`draw.rs:4139-4164`), so a gap between submissions cannot be inside an interval; the 12.8 ms is a sum of intervals. In play the sender waits on the in-flight cap, ahead of the card (`PERF-PLAN.md:312`). Feeding cannot be part of this gap.
- Wrong or unsupported parts: G's "part of the gap is in feeding".

## 36

- Verdict: UNPROVEN
- Confidence: low
- Tried to disprove by: looking for the title shaders' group sizes and register use.
- Evidence: the worker is `numthreads(1,1,1)` (`indirect.rs:770-779`). The run already gives group counts (59 % one group, draft line 133). The thread counts per group and register counts of the listed small pipelines are not in any source I could read; O's "VKtory saw 120-144 VGPRs" is cited in the deep dive (`:877`) but not checked here.
- Wrong or unsupported parts: Q's "answers open question 7 without the game": the title's group counts are already measured; a floor sweep answers a different question.

## 37

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: checking what row 2 measures in isolation.
- Evidence: row 2 switches pipelines and sets root parameters, but always together with a second dispatch and two barrier groups (`indirect.rs:568-605`); its 2.9 µs does not tell what a pipeline switch or a root-parameter set costs in a stream without barriers, which is what the draft's variants would measure against row 1.
- Wrong or unsupported parts: "already measured by row 2" and "will show little" are not supported. The point that a pipeline variant should cycle many pipelines (the run has 179) is sound but secondary.

## 38

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: reading `bare_cost` and the draft.
- Evidence: `indirect.rs:3896-3912` (10,000 one-triangle draws, one timestamp pair per batch), `:3944-3966` (variants: nothing, pipeline, barrier pair, depth move, heaps, targets, compute, compute with waits), `:4466` (`DrawInstanced`): ordinary draws only, no mesh and no compute floor. The draft does not name it, but its variants are "variants of the same test" (line 75), not a new family. Which harness hosts them is an implementation choice.
- Wrong or unsupported parts: Q's "the mesh floor is cheaper than implied": `bare_cost` has no mesh variant; one must be written either way.

## 39

- Verdict: FALSE
- Confidence: high
- Tried to disprove by: reading the draft's order.
- Evidence: draft line 112: "Option B's variants of the floor test (first steps 2 and 3)". Step 3 (line 76) is the mesh floor. It is in the first round already.
- Wrong or unsupported parts: the claim's premise.

## 40

- Verdict: FALSE
- Confidence: low
- Tried to disprove by: asking what moving step 4 would change.
- Evidence: draft line 73: none of B's first steps needs the game; step 4 can run in parallel with the variants. Its place in the list decides nothing. Adding instruction and register counts is a reasonable widening, not a change of decision.
- Wrong or unsupported parts: none of the facts.

## 41

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: comparing the test's batch pass with the game's.
- Evidence: finding 7: in game the pass has no barrier before it, an indirect dispatch of about 1.7 groups, and its table in the list's upload scratch (`host.rs:5475-5500`), not a 4-group pass behind a barrier pair reading an L0 table. Row 3 minus row 2 also replaces the clamp dispatch, so it is not the price of a pass. The in-game pass is not stamped in this run.
- Wrong or unsupported parts: "row 3 puts our own batch pass at about 1 to 1.5 ms a frame".

## 42

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: reading what decides option A in the draft.
- Evidence: draft line 115: "A if the stretches are long"; line 102: "Decided by: Stretch lengths (one diagnostics run)"; line 61 counts stretch lengths per list. Line 50 itself says what matters is whether later draws depend on a stretch only at its end. A long stretch whose output the next draw reads gives no overlap, so length is necessary, not sufficient. A count of stretches also does not say how much time they hold.
- Wrong or unsupported parts: none.
- If addressed, the draft should: make the counter time-weighted, record what ends each stretch (barrier kind) and whether the draws beside it touch what it writes, and say a pass does not decide A.

## 43

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: looking for a reason the count median would track compute time in this title.
- Evidence: draft line 61: "If the median compute stretch is a handful of dispatches, this option is dead". A count median says nothing about where the time is: a few long stretches can hold most of the 18.4 ms while hundreds of one-dispatch stretches set the median. Nothing measured shows the two agree here.
- Wrong or unsupported parts: K's "alternating short compute and draw commands may still form two independent chains" is possible in principle, not shown for this title.
- If addressed, the draft should: replace the median rule with a time-weighted one (the share of compute time in stretches of N dispatches or more).

## 44

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: reading what the host keeps from a barrier.
- Evidence: `crates/victory-gpu/src/waits.rs:38-71`: `Asked::of` reads only the 16-byte `Scope` of each barrier (stride 16/64/40) and never the resource pointer behind it. No other place tracks resources per barrier. Draft line 61 asks "how often a draw follows a dispatch it can depend on" without saying whether that is a stage-level proxy or resource-level.
- Wrong or unsupported parts: O's "a stage-level counter will overstate the opportunity": a stage proxy assumes dependence wherever a barrier stands, so it would understate the opportunity, not overstate it.
- If addressed, the draft should: say how dependence is counted: either from the barriers' resource pointers, or as a stated conservative stage-level proxy.

## 45

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: checking how a cross-ring dependency is resolved under amdgpu's kernel queues.
- Evidence: Linux `drivers/gpu/drm/scheduler/sched_entity.c` (master, read via raw.githubusercontent.com), `drm_sched_entity_add_dependency_cb`: a fence from the same scheduler is waited for only until scheduled; a fence from another scheduler (gfx ring against a compute ring) is waited for until it signals, through `dma_fence_add_callback(..., drm_sched_entity_wakeup)`, which then wakes the scheduler to push the job. That is a round trip through the kernel on the CPU for every hand-over. The draft's mechanism (line 55) is right; its "tens to hundreds of microseconds" is unmeasured.
- Wrong or unsupported parts: K's and G's "done by the CP with timeline semaphores" is wrong for this stack. M's preamble-flush cost is an additional cost (not checked here).

## 46

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: looking for the title's own compute queue and for the draft mentioning it.
- Evidence: `crates/victory-gpu/src/queue.rs:766-776` ("The title's compute queue: `{COMPUTE, 0, pipe 1, queue 0}`"), `:277-281` (the queue `Wait`: "the title's compute queue waits for the depth the graphics queue draws"). `PERF-PLAN.md:77` (step 3: compute rings run about 5 jobs a frame). Draft lines 46-61 speak only of "separate compute rings". Knowing what the title already runs on its compute queue, and whether the host keeps it overlapped, bears directly on option A.
- Wrong or unsupported parts: O's "the ~2,650 dispatches are the ones the authors kept on the graphics queue" is not split by queue in any source; "on nearly the same RDNA2 hardware [for dependency or cost reasons]" is inference.
- If addressed, the draft should: state that the title already uses a compute queue, and add the cheaper first check: whether its work overlaps the graphics ring under the host.

## 47

- Verdict: UNPROVEN
- Confidence: medium
- Tried to disprove by: looking for a measurement of option A's gain.
- Evidence: the draft gives "0 to 17 ms" and "could be near zero" (line 52) and gates A on a counter. Step 13 (`PERF-PLAN.md:245`: nearly every barrier follows a dispatch) points to dependence but does not measure overlap. No source shows "likely about 0". O's survey of other projects was not checked.
- Wrong or unsupported parts: "likely about 0" as a figure.

## 48

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: weighing the parenthetical "(no gain within what one run can show)" against the gains seen.
- Evidence: `PERF-PLAN.md:56` (step 2: 4 to 7 % gain in busy bins, "close to the noise"), `:132` (step 6: 2 to 7 %, "within the noise of one run"), `:307` (2 to 3 ms run-to-run shift). Gains of 1 to 2 ms cannot be told from noise in one run, yet line 20 heads the table "Ruled out" and line 42 builds "That is used up" on it.
- Wrong or unsupported parts: none.
- If addressed, the draft should: rename the table to something like "not shown to gain in one run each" and mark rows by what bounds them.

## 49

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: looking for a measurement that bounds placement independently of frame rate.
- Evidence: `PERF-PLAN.md:56` (27.2 against 25.3 fps at 8 to 10k draws), `:132` (26.2 against 24.5 at 10 to 12k): same-direction gains in both runs. `:150-156` (step 9, the large heaps, unticked). `:186` (0.3 ms) covers only the 17 by-address dispatches. VRAM controller load at 7 % in all runs bounds bandwidth, not latency. One policy each was tested.
- Wrong or unsupported parts: O's VKtory figures (+16 to 21 %, 109 against 121 ms) not checked.
- If addressed, the draft should: take placement off the ruled-out list and leave it to option B's memory variants.

## 50

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: asking what a correct tracker could have found that the flickering one did not.
- Evidence: `PERF-PLAN.md:249`: the flicker came from writes the tracker missed, so it skipped or narrowed more waits than a correct tracker would; it still gained nothing (`:244`, drain share 34.9 against 35.6 %). A correct one would remove fewer. The one untested case, dispatches that store nothing, is stated at `:246` and expected rare. The draft's row is about stage-level waiting, which this covers.
- Wrong or unsupported parts: K's distinction (stage-level ruled out, resource-level not) is right but is not what the row claims. M's `VICTORY_WAR_BARRIERS` is another idea, not this row.

## 51

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: checking whether the nulls rest on something other than frame time.
- Evidence: `PERF-PLAN.md:266` (step 14: 35.4 ms against 33.8, 33.8), `:307` (step 15: 36.6 ms; both runs on the rebuilt driver 2 to 3 ms slower; a control run "is the next thing to do before any more changes are judged against the old baselines"). Draft line 113 repeats that no new number can be compared with an old one, but lines 26-27 rule out steps 14 and 15 on such comparisons. The register shares (`:267`, `:306`) give partial support but do not measure frame time. Step 15 changed three switches at once (`:280-287`). The join count (0 of 7,516, `:295-296`) is a counter, not a timing, and stands.
- Wrong or unsupported parts: none.
- If addressed, the draft should: mark rows 26 and 27 (steps 14 and 15) provisional until the control run, keeping the join count as settled.

## 52

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: checking which between-the-pieces items are still open in the session log.
- Evidence: `PERF-PLAN.md:134-156` (steps 7, 8 and 9 unticked), `:311` (lighter waits around placed copies "Still open"), `:312` (`VICTORY_LATE_MOST` "worth one A/B on its own"), `:225` (context rolls "worth a look after the barriers"). Deep dive `:619-620` (one execute per flight, REPLACE without whole-VM sync) and `:852-858` (root cache). Draft line 42 says "That is used up"; section 4 lists none of these.
- Wrong or unsupported parts: M's "25 to 64 placed buffer copies" (the log says 25 to 32, `PERF-PLAN.md:311`). O's VKtory −2.0 ms and ReVIctory 0.85 to 1.34 ms not checked; the deep dive (`:855`) records VKtory's bind caching as "measured no gain". Q's "1-5 ms" for one submission per flight not checked.
- If addressed, the draft should: say the measured levers between the pieces gave nothing, list the open ones (step 8, per-frame page-table edits, the in-flight cap, context rolls), and put them in section 4.

## 53

- Verdict: TRUE
- Confidence: low
- Tried to disprove by: searching the draft for context rolls, and asking whether option B would reach them.
- Evidence: `PERF-PLAN.md:217` (`GFX_CNTX_NOT_AVAIL_TO_ME` 7.5 %), `:225` ("worth a look after the barriers"). The draft never mentions context rolls. 7.5 % of a 32 ms frame is about 2.4 ms of samples, an upper bound like the drain share, not a cost.
- Wrong or unsupported parts: Q's "B's state-skipping reduces rolls": root constants and views are shader (SH) registers, not context registers, so skipping them would not reduce rolls [inference from the register classes]. "About 2.4 ms a frame" is a sample share, not removable time.
- If addressed, the draft should: list context rolls as a measured, open lead for draws, with `MESA_VK_TRACE=ctxroll` (deep dive `:798`) as its first measurement.

## 54

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: checking both clamps, whether `[x, 0, 0]` is a valid record for this title, and the draft's placement of the item.
- Evidence: `indirect/batch.rs:133-134` and `indirect.rs:155` (`min(g.y, 1u), min(g.z, 1u)`), so `[x, 0, 0]` runs zero groups. `local/research/VKtory/greenfield/vkback/shaders/clamp.comp:11-16`: "the console's are one-dimensional and its records carry only x ... [1593, 0, 0] is a filled record ... Before 2026-11-29 y and z were min(y, 1), min(z, 1), so a record with y or z 0 ran no group at all ... the mangrove bank, the sea of the boat intro and their shadows were never drawn". Deep dive `:41`, `:62` (rank 5, Hours). Draft lines 96 and 107 place it under F, "No frame rate", "Days". Fixing it adds work to every frame, which changes the scene every later measurement is taken on.
- Wrong or unsupported parts: G's "testable by counting the `dropped` figure" and D's "consistent with the 145–215 dropped draws" are wrong (finding 55). G's "every dropped draw was clamped and dispatched for nothing" understates: fixing it adds GPU work, it does not save any.
- If addressed, the draft should: take the clamp rule out of F as an early item (count zeroed mesh records, then fix), before the mesh measurements.

## 55

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: reading what increments `DROPPED`.
- Evidence: `crates/victory-gpu/src/draw.rs:541-545` ("Draws, mesh dispatches and dispatches recorded but not run on the host (no host pipeline)"); increments at `:4051-4090, 4857, 5078, 5184`, all on the CPU when a draw is not recorded. A record zeroed by the clamp is recorded and executed (`draw.rs:5325-5333`), so it is not counted. The diagnostics run's frame lines give a median `dropped` of 180; it measures something else. Draft line 96 places the figure next to the clamp rule as its lead.
- Wrong or unsupported parts: G, D and Q link the figure to the clamp rule; that link is wrong. The deep dive's "may explain part of the ~300 dropped draws" (`:41`) is wrong for the same reason.
- If addressed, the draft should: separate the two: `dropped` counts draws the host could not record; zeroed mesh records need their own count from the clamp.

## 56

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: asking what state "skip state that did not change" needs.
- Evidence: draft line 78; deep dive `:852-858` (`VICTORY_ROOT_CACHE`): keep the last root constants and views per parameter for the open list and invalidate on root signature change, list reset and heap change. That is binding state per list, not step 13's record of which stages wrote (`PERF-PLAN.md:228-249`). The step 13 tracker gap does not carry over.
- Wrong or unsupported parts: "B's 'skip state that did not change' inherits the same tracker debt".

## 57

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: checking that the switch exists and what the draft says about D.
- Evidence: `README.md:35` (`CONSOLE=series-s`, "Series S profile"); `run.sh:66` (`--console "${CONSOLE:-series-x}"`); `run.conf` (`CONSOLE=series-x`). Draft lines 88 and 105: "whether such a setting exists in the title's menu", "Looking in the menu". A known switch turns D into one defined run with the `draws` counter. BuildWatch tests on the Series X profile (buildwatch.online, "How Scoring Works"), so D would not move that score.
- Wrong or unsupported parts: Q's "highest-certainty gain" is not shown; nothing here measures what series-s does to draws or fps. O's reports from other forks were not checked. G's "Lciarallo's fork sits at ~37 fps" not checked.
- If addressed, the draft should: name `CONSOLE=series-s` as option D's first run, measured by `draws` and fps.

## 58

- Verdict (a): FALSE
- Verdict (b): FALSE
- Confidence: high (a), medium (b)
- Tried to disprove by: (a) reading the draft's treatment of E; (b) reading the history of `run.sh`.
- Evidence: (a) draft line 92 ("with no change to how the title's frame is made") and line 106 ("Shown frames, not real ones"): E is already marked as shown frames. BuildWatch confirms frame generation is off in its tests. (b) `git show 3d99785:run.sh` has no `DISABLE_LSFGVK`; `git log -S DISABLE_LSFGVK -- run.sh` gives `2773fdf` ("some offline mining", lobomfz, 2026-11-29), which adds `DISABLE_LSFGVK=1`, the `unset MLFG_UPGRADE FSR_FG_WATERMARK` and `nosam` together.
- Wrong or unsupported parts: (b) M's "present since the squashed initial import (`3d99785`)" and G's "in the initial commit" are wrong. The commit message gives no reason, so the history does not answer "why", but it does say when and alongside what.

## 59

- Verdict: FALSE
- Confidence: high
- Tried to disprove by: checking whether anything before step 3 compares game numbers.
- Evidence: draft line 112: step 2 is the floor variants, "No game needed"; line 113: step 3, with "until that is explained, no new number can be compared with an old one". The order already puts the control run before any game comparison; recording driver build and pipeline-cache identity is a refinement.
- Wrong or unsupported parts: none of the facts.

## 60

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: checking whether this tree has already taken VKtory's clamp lesson.
- Evidence: `PERF-PLAN.md:106` ("The current code already batches the way VKtory does (`indirect/batch.rs`)"); step 15 cut clamp passes from 174 to 116 with no change in drain share or frame time (`:302, 306`). The lesson that clamp scheduling can dominate is applied and tested here; option C's paragraph is about whether a native backend removes the row, which this does not touch.
- Wrong or unsupported parts: none checked beyond the above; VKtory's 62 → 34 ms was not opened.

## 61

- Verdict: FALSE
- Confidence: high
- Tried to disprove by: checking whether the cited levers already exist in this tree.
- Evidence: myokex's README (raw.githubusercontent.com/myokex/victory-amd/victory-amd/README.md, line 107) confirms its clean-up passes and the 43 % / about 20 ms claim. This tree already has them, on by default: `crates/victory-shader/src/emit/mod.rs:192-211` (`VICTORY_SHADER_OPT`, unset = every pass but one), `bitcode/opt.rs:65-70`. It also has the native legacy multiply: `emit/mod.rs:214-228` (`VICTORY_RDNA_FLOAT`, all bits by default, "18.4 -> 17.6 ms, 0.4 of it without `rdna::LEGACY`"), switched on for AMD RDNA hosts at `crates/victory-gpu/src/host.rs:835-838`. The cited gains are already in the baseline.
- Wrong or unsupported parts: the claim's premise that this is a missing lever.

## 62

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: checking what "upstream main" would differ in from this branch on this machine.
- Evidence: `README.md:11` (44 fps at 1080p, RX 9070 XT). `git log perf..origin/main` is empty: `perf` contains upstream main and adds 33 commits (FSR output, switches off by default, diagnostics). A run of upstream main on this card uses the same Mesa, vkd3d and nosam, so it cannot show whether "the stack" lost speed; against this branch it differs by little more than the control run of draft line 113.
- Wrong or unsupported parts: ReVIctory's 10.84 ms in 2,947 commands not checked. Q's "upstream is ~1 fps" refers to Marvisak's VIctory (`local/research/VIctory-upstream/README.md:25`), not lobomfz's `origin`.

## 63

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: searching the draft for a target, and checking the bar.
- Evidence: the draft states no frame-time target (sections 1, 4, 5). `PERF-PLAN.md:19` (30 fps cap for normal play), buildwatch.online ("We need a stable 30 FPS experience"; Series X profile; frame generation disabled). Draft line 18: 25 fps at 9,000 draws (40 ms) and about 27 fps (37 ms) typical, so a stable 33.3 ms needs about 4 to 7 ms. A target that size changes how options weigh: option A's weeks need not be paid if B or D reach it.
- Wrong or unsupported parts: "only about 4 to 5 ms" understates the busiest bins (about 7 ms at 25 fps). That BuildWatch is "the bar the project is compared by" is the reviews' framing; the repo's own evidence for 30 is the play cap. O's note that BuildWatch figures differ from projects' own was not checked.
- If addressed, the draft should: state a target (a steady 30 fps in the busy area, frame time under 33.3 ms at 9,000 to 10,000 draws) and what each option would need to contribute.

# Verdicts of reviewer A

| # | Verdict | Confidence | In one line |
|---|---|---|---|
| 1 | TRUE | high | A resolve with a bottom-of-pipe wait follows every stamped dispatch; the floor test has none. |
| 2 | TRUE | high | Section 1's table is step 11's 18 fps run under an "about 27 fps" heading, and the sum is set against another run's frame. |
| 3 | TRUE | medium | The table (step 11 run) and section 6 (the 02:35 run) are different runs; the table has no source. |
| 4 | TRUE | high | Row 1 has a clamp pass with barriers every 48 dispatches, state set once per 48, and is a rate, not a latency. |
| 5 | TRUE | high | One iteration of row 2 is two dispatches, two pipeline and root-signature switches, six root parameters and two barrier calls. |
| 6 | TRUE | high | The worker adds one to a shared word with `InterlockedAdd`; the draft says "empty" once. |
| 7 | TRUE | high | Row 3 changes pass kind, bindings, group count, barriers and table memory at once, and its pass is heavier than the game's. |
| 8 | TRUE | high | The 830 are step 13's waits over the whole frame (660 behind compute, 169 behind draws); their spread over small dispatches is assumed. |
| 9 | TRUE | medium | Row 2 holds a clamp dispatch; a title barrier has none. The mix charges one for each of 830 waits, which raises the floor. |
| 10 | FALSE | medium | The draft already gives this caveat and already writes "up to" and "[inference, with the caveats given there]". |
| 11 | TRUE | medium | The 10 ms is the top of an uncertain range and the draft calls it "a measured gap"; it never says the gap is not the gain. |
| 12a | TRUE | medium | With every small dispatch taken as serialized the gap is 5.3 to 9.3 ms; the arithmetic holds. |
| 12b | TRUE | medium | Below the cut: 5.4 ms in about 1,630 dispatches, 3.3 microseconds each; the excess is in the 976 listed small ones. |
| 13 | FALSE | medium | The draft's own data bound the tail: each pipeline under 0.03 ms a frame, 3.3 microseconds a dispatch on average. |
| 14 | TRUE | high | Line 24 rules memory placement out; line 150 names descriptor records and title memory in system RAM as where the gap sits. |
| 15 | FALSE | medium | The draft cites the samples at line 17, right behind the claim; "same order as the gap" compares two different quantities. |
| 16 | FALSE | medium | One pipeline of 6 groups and 18 dispatches a frame is the title's own cost, not the stack's floor; it cannot raise the floor element. |
| 17 | FALSE | high | Row 3 is slow because of the test's own pass (4 groups, two barrier calls, 7 views), so it says nothing about how efficient the title is. |
| 18 | TRUE | high | `run.sh` adds `nosam` for every game run; with it RADV puts command buffers and the push-data upload buffer in GTT. The floor test was started without `run.sh`. |
| 19a | TRUE | medium | The floor test runs alone on an idle card with nothing keeping the clocks up; the repository documents the effect. |
| 19b | FALSE | high | Stamp ticks come from a fixed crystal clock, not from the shader clock. |
| 20 | TRUE | high | The floor is CPU wall time over submit and wait, best of six; `bare_cost` times one stamp pair around a batch. |
| 21 | TRUE | medium | The draft relies on a bottom-of-pipe stamp and cites only `rtstamps.rs`; the fact checks out in the draft's favour. |
| 22 | TRUE | high | Two stamped title dispatches cannot overlap; a near-zero interval is a dispatch that finished no later than the previous resolve's copy dispatch, or an empty one. |
| 23 | TRUE | high | `end.saturating_sub(start)` goes straight into `least`. |
| 24 | TRUE | high | A direct dispatch with a zero dimension is stamped, passes `groups = 0`, enters `least` and not `counted`. |
| 25 | TRUE | medium | An interval also holds what vkd3d-proton emits at the dispatch, a cache the resolve invalidated, and only the tail where the dispatch outlasts what is ahead. |
| 26 | TRUE | medium | A shortest and a mean cannot tell the readings of 22 to 25 apart. |
| 27 | TRUE | medium | The tiles timeline exists, stamps without a drain per operation and resolves once per list; the draft does not name it. |
| 28 | TRUE | high | Without a floor stamped the same way, or a title run with the resolve deferred, the two sides are not comparable. |
| 29 | TRUE | high | No row and no proposed variant has a barrier without a clamp dispatch, and the test's barrier is a legacy one, not the title's. |
| 30 | TRUE | low | The floor is all `ExecuteIndirect`; most title dispatches are direct. |
| 31 | TRUE | medium | The draft changes one thing at a time and has no check that the single costs add up to the title's. |
| 32 | TRUE | low | The draft has a generic dependent-load variant but neither the translator's real chain nor a real translated shader run in the harness. |
| 33 | TRUE | low | Location and chain depth are proposed as separate variants; their product is the candidate. |
| 34 | TRUE | medium | RADV uploads push data only for a shader that reads beyond its inline registers; setting constants in front of the trivial worker does not take that path. |
| 35 | FALSE | medium | The gap is a sum of intervals inside lists; how submissions are fed cannot be in it. |
| 36 | TRUE | medium | The floor is one group of one thread; 41 % of sized title dispatches ask for more than one group. |
| 37 | TRUE | medium | Row 2 already alternates two pipelines and sets six root parameters per iteration within 2.9 microseconds. |
| 38 | TRUE | high | `bare_cost` exists with eight variants and card-side timing; the draft does not mention it. |
| 39 | FALSE | low | Section 5 step 2 already puts the mesh test in the same round as the compute variants. |
| 40 | TRUE | medium | The variants cannot be made title-like without knowing what the listed shaders do; reading them is desk work and needs no run. |
| 41 | FALSE | medium | The test's pass is not the game's (4 groups against 1.4, barriers the game's has not), so row 3 less row 2 is not its cost. |
| 42 | TRUE | high | Sections 4 and 5 decide option A by stretch length alone. |
| 43 | TRUE | medium | A median over stretches counts a one-dispatch stretch like a 300-dispatch one. |
| 44 | TRUE | high | `Asked::of` reads the 16-byte scope of each barrier and no resource. |
| 45 | FALSE | medium | On this stack a dependency between queues is a kernel job held by the scheduler; the draft's mechanism is right, only its figure is an estimate. |
| 46 | TRUE | high | The title creates its own compute queue and orders it by fence; the draft's option A does not mention it. |
| 47 | UNPROVEN | low | Nothing measured says option A's gain is about zero. |
| 48 | TRUE | medium | "Ruled out" is stronger than the log behind three of the five rows. |
| 49 | TRUE | medium | Four of four bins moved up by 2 to 7 % and were called noise; other placements were not run. |
| 50 | FALSE | medium | The run's own counters show the stage-level idea has almost nothing to remove; the flicker means it waited too little, which cannot hide a gain. |
| 51 | TRUE | high | Both runs were on the rebuilt driver that is 2 to 3 ms slower for a reason not yet known. |
| 52 | TRUE | high | Steps 7, 8 and 9 are unticked and step 15 lists two more items as open. |
| 53 | TRUE | medium | Step 12 measured 7.5 % and said "worth a look"; no option takes it up. |
| 54 | TRUE | high | The batch clamp still has `min(v, 1)` for mesh y and z; VKtory documents `[1593, 0, 0]` as a filled record and what went missing. |
| 55 | TRUE | high | `dropped` is counted on the CPU when a draw or dispatch is not recorded; a zeroed record is still executed and not counted. |
| 56 | FALSE | high | Skipping unchanged root state has nothing to do with step 13's writer tracker. |
| 57 | TRUE | medium | `CONSOLE=series-s` is a documented launch setting and `run.sh` defaults to Series X. |
| 58a | FALSE | medium | The draft already marks option E as shown frames, not real ones. |
| 58b | TRUE | medium | The history gives no reason, but the lines came in `2773fdf`, not in the first commit. |
| 59 | FALSE | medium | In the draft's order nothing compares a game number before the control run; the step ahead of it needs no game. |
| 60 | FALSE | medium | What the draft says of VKtory's capture is accurate, and the clamp lesson is already built here. |
| 61 | TRUE | medium | Measured gains from cheaper translated arithmetic exist elsewhere; the draft names only loads and checks, and writes the large dispatches off. |
| 62 | FALSE | low | `perf` holds all of `origin/main`, so the planned control run already is that check; the README's figure is from another card. |
| 63 | TRUE | medium | The draft names no target; 30 fps is the cap of normal play and the bar others are scored by. |

## 1

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: Looked for batching of the resolve in vkd3d-proton (inline query heaps are resolved late) and for a RADV path that copies timestamps without a wait.
- Evidence: `crates/victory-gpu/src/host/rtstamps.rs:249-257`: `EndQuery` then `ResolveQueryData(…, 2 * pair, 2, …)` per pair. `deps/vkd3d/libs/vkd3d/vkd3d_private.h:1941-1945`: only OCCLUSION and SO_STATISTICS heaps are inline, so a timestamp heap takes `command.c:17906-17914`: `end_current_render_pass`, `vkCmdCopyQueryPoolResults(… VK_QUERY_RESULT_64_BIT | VK_QUERY_RESULT_WAIT_BIT)`. `deps/mesa/src/amd/vulkan/radv_query.c:1701-1704`: `flush_bits |= AC_BARRIER_INV_VMEM`, and with the wait bit `get_query_flush_bits()` = `AC_BARRIER_SYNC_BOTTOM_OF_PIPE` (lines 40-56), then `radv_unaligned_dispatch(count, 1, 1)` (the copy is itself a compute dispatch). `ac_barrier.c:415-438`: that bit emits a `BOTTOM_OF_PIPE_TS` event and waits for it. `indirect.rs:3800-3877` (`batch_costs`) records no query. Log `local/run/play-20261201-023547.log` prints `(VICTORY_RT_STAMPS=1)` lines with real sums, so the switch was on in the section 6 run. `docs/RESEARCH-PERF-DEEP-DIVE.md:764, 820-826` says the same and the fix (resolve once per list) is not in `rtstamps.rs`.
- Wrong or unsupported parts: O's "the next one starts on an empty card": the resolve's own copy dispatch is launched after the wait and nothing waits for it, so the next title dispatch can run beside that copy (see 22). Q's "25 against 27 fps" is the deep dive's figure for port stamps only; the run with every dispatch stamped was 18 fps (`PERF-PLAN.md` step 11). G's "overlap survived the stamps" does not hold for two title dispatches. Whether the sum is too high or too low for a normal frame is not shown by the code; "upper bound" is the deep dive's reading.
- If addressed, the draft should: Say that the 12.8 ms was taken with a drain after every dispatch and the floor without, call the difference an upper bound, and resolve once per list before the figure is used as a target.

## 2

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: Checked whether the table could come from a normal run, and whether the draft keeps step 11's own hedge.
- Evidence: `docs/PERF-PLAN.md` step 11: "18 fps, slower than normal because the timestamps add stalls"; its table has the draft's exact figures (2,860 / 18.9 ms, 8,150 / 15.4, 1,350 / 3.9, FSR 1.25). Same step: "The sum of the title's work run alone is about 38 ms. A normal frame at the same draw count is about 37 ms … This fits the deep dive's first explanation and does not prove it: a status-register sample (M2) would." Draft line 16 drops the hedge: "So the card runs these roughly 12,000 pieces one after another, with little overlap."
- Wrong or unsupported parts: "About 16 to 17 ms of the instrumented frame is unexplained" is not a defect of the argument: time outside the intervals in the stamped run says nothing about the normal one. An inflated run-alone sum would not by itself argue for more overlap in the normal frame.
- If addressed, the draft should: Name the run the table is from and its frame rate, restore step 11's hedge, and rest "in a row" on step 12's register samples.

## 3

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: Looked for a sentence in the draft that names the table's run.
- Evidence: Draft lines 7-14: no run named. Line 30 names "the step 11 log" only for the breakdown below the table; line 119 names the section 6 log. I recomputed section 6 from `play-20261201-023547.log`: 125 reports in play, sampled compute 18.4 ms in 2,650 (median), listed 13.1 ms in 1,016.
- Wrong or unsupported parts: A careful reader can tell from lines 30 and 32 that two runs are involved; what is missing is the attribution of the table itself.
- If addressed, the draft should: Give the run and step behind each set of figures.

## 4

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: Read the loop for `run = 48` for anything that would make each dispatch stand alone.
- Evidence: `indirect.rs` `batch_costs`: `for run in [0u32, 2355 / 49, 5, 1]`; with `run != 0`, `batch::record` runs when `i % run == 0`, and root signature, pipeline and UAV are set only `if run == 0 || i % run == 0`. `indirect/batch.rs` `record_sized`, `Around::States`: `ResourceBarrier([uav_barrier(), transition(dst, before, UNORDERED_ACCESS)])` before and a transition to `INDIRECT_ARGUMENT` after. Timing: `Instant::now(); gpu.submit_and_wait();` over the whole list.
- Wrong or unsupported parts: none
- If addressed, the draft should: Describe row 1 as the sustained rate of 48 identical dispatches between two clamp passes.

## 5

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: Checked whether `record_clamp_as` skips anything when called with one record.
- Evidence: `indirect.rs` `record_clamp_as`, `Around::States`: `ResourceBarrier([uav_barrier(), transition(…UNORDERED_ACCESS)])`; `SetComputeRootSignature`, `SetPipelineState`, `SetComputeRoot32BitConstants(0, 6, …)`, two root SRVs, two root UAVs, `Dispatch(records.div_ceil(64), 1, 1)`; `ResourceBarrier([uav_barrier(), transition(…INDIRECT_ARGUMENT)])`. Then in the test: worker root signature, pipeline, UAV, `ExecuteIndirect`.
- Wrong or unsupported parts: "1.45 microseconds per serialized dispatch" is half of the row and assumes the clamp dispatch and the worker cost the same; it is an estimate. O's and M's counts agree: one block of 6 constants plus 4 views for the clamp, one view for the worker.
- If addressed, the draft should: Describe row 2 as what it records and stop using 2.9 microseconds as "one dispatch behind one barrier".

## 6

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: Looked for a second, empty worker used by `batch_costs`.
- Evidence: `indirect.rs:770-779` `WORKER_CS`: `hits.InterlockedAdd(0, 1, prev);`, `numthreads(1, 1, 1)`. `batch_costs` uses `gpu.worker`. The test's own comment says "an empty dispatch"; draft line 69 says "an empty dispatch", line 152 "a trivial shader".
- Wrong or unsupported parts: Small in effect: one thread, one atomic. It matters only as an exact description.
- If addressed, the draft should: Say what the worker does.

## 7

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: Compared the test's `batch::record` with what the game records, in code and in the run log.
- Evidence: `indirect/batch.rs` `record` (test only) calls `record_sized(…, Around::States(..), …, None)`: barrier before and after, 5 root SRVs and 2 root UAVs, `Dispatch(JOBS.div_ceil(64), 1, 1)` with `JOBS = 256` (`batch.rs:17`), so 4 groups of 64 threads. The game: `indirect.rs` `open_batch` passes `around(list, || before, false)`, which is `Around::Named(precise, 0)` on a precise list (`indirect.rs:51-60`), and `Some((signature, &upload, offset))`, an indirect dispatch sized by the table. Log `play-20261201-023547.log`: "waits per frame (precise true) … clamp passes: 0 after a wait of their own, 162 as recorded" and "sized indirect batches per frame: 161.9 passes, 223.6 of 647.5 GPU groups": 1.4 groups a pass in the game against 4 in the test.
- Wrong or unsupported parts: The draft says "five root views"; the pass sets seven (five SRVs, two UAVs).
- If addressed, the draft should: Keep row 3 as a lead and state how its pass differs from the game's.

## 8

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: Looked in `PERF-PLAN.md` and the logs for a count of waits per dispatch kind.
- Evidence: `PERF-PLAN.md` step 13: "About 169 groups a frame really wait for draws. Those and the roughly 660 waits for compute are where the 35 % goes." No counter relates a wait to the size of the dispatch behind it. Draft line 150 writes "about 830 waits for about 2,600 small dispatches".
- Wrong or unsupported parts: none
- If addressed, the draft should: State the assignment as an assumption; the 169 waits behind draws do not belong to it.

## 9

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: Checked whether the title's waits come with a dispatch of ours.
- Evidence: Row 2 as in finding 5. Log: 152 to 180 clamp passes a frame against 868 to 989 title barrier group calls. A title wait is one barrier and the title's dispatch behind it.
- Wrong or unsupported parts: "Net ambiguous" is Q's judgement, not a measurement. This is the same fact as finding 5 seen from the other side.
- If addressed, the draft should: Name this bias (floor too high for a title wait) next to the one of finding 1.

## 10

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: Read every place the 10 ms appears for a missing bound.
- Evidence: Draft line 152: "The title changes pipeline and bindings before nearly every dispatch (step 15: 4,458 of 7,516 … 1,710 …) … Which of these makes up the gap is what the variants in option B measure." Line 71: "[inference, with the caveats given there]". Line 103: "Up to about 10 ms". Section 1 does not mention 10 ms at all, against G's citation. The step 15 counts are of all indirect executions (mesh draws included), not of compute dispatches.
- Wrong or unsupported parts: G: "headlines 'about 10 ms' in §1 … and the §4 table without the bound". Binding and pipeline changes are part of what the draft sets out to explain, not part of its floor; that is a choice of definition, not an error.

## 11

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: Looked for wording that already makes it a ceiling.
- Evidence: For the draft: line 103 "Up to about 10 ms", the [inference] tags. Against: line 112 "it has a measured gap behind it"; line 71 gives the figure under "Gain:"; no sentence says part of the gap is the title's own work that stays. The two sides are not measured alike (findings 1, 5, 18, 19), so the point value is not supported; with the draft's own numbers it is 5 to 10 ms (finding 12).
- Wrong or unsupported parts: "Could be close to zero" (K) is not supported either: row 2 bounds the stack's share from above, the title's dispatches are well above it.
- If addressed, the draft should: Give a range, say it is a ceiling on what option B could remove, and drop "measured gap".

## 12

- Verdict (a): TRUE
- Verdict (b): TRUE
- Confidence: (a) medium, (b) medium
- Tried to disprove by: (a) Redid the sums from the log. (b) Recomputed the below-cut average from the log instead of taking O's figure.
- Evidence: (a) From `play-20261201-023547.log`, 125 reports: sampled compute 18.4 ms in 2,650; less 5.6 ms in 44 large leaves 12.8 ms in about 2,606. 2,606 × 1.45 µs = 3.8 ms (gap 9.0); × 2.9 µs = 7.6 ms (gap 5.2). The premise (no title dispatch overlapped another in that run) follows from finding 1. (b) Same log: listed (non-port) pipelines 13.1 ms in 1,016 a frame; sampled 18.4 ms in 2,650; difference 5.4 ms in 1,631 = 3.3 µs each. Listed small: 976 at 7.9 µs = 7.7 ms; above 1.45 to 2.9 µs that is 4.9 to 6.3 ms, against 0.7 to 3.0 ms for the 1,631 below the cut.
- Wrong or unsupported parts: (a) Both floor elements are themselves estimates (finding 5), so the ends of the range are not measured. (b) "Already at the serialized floor" holds only against the 2.9 µs element.
- If addressed, the draft should: (a) State the gap as about 5 to 10 ms with the assumption behind each end. (b) Say that most of the gap is in the roughly 120 listed small pipelines.

## 13

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: Checked whether a large dispatch could hide below the cut and move the total.
- Evidence: `rtstamps.rs`: `top.sort_unstable_by_key(Reverse(per.ticks))` then `.take(96)`, so every pipeline below the cut takes less time a frame than the 96th. Log: the tail is 5.4 ms in 1,631 dispatches, 3.3 µs each. A dispatch of the large kind (126 µs) once a frame would be 0.126 ms and inside the list. Draft line 123 states the cut, calls it the author's, and plans uncut totals.
- Wrong or unsupported parts: M's "small 1-group steps" is not what the draft assumes.

## 14

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: Looked for wording that would reconcile the two.
- Evidence: Draft line 24 against line 150. `PERF-PLAN.md` step 6: "the records' trip to RAM is not what keeps the card waiting"; step 11: reads of title memory by address 0.3 ms a frame, "memory placement is not the cost"; step 14: "Refilling the L2 after a barrier is not what makes the small steps slow."
- Wrong or unsupported parts: none
- If addressed, the draft should: Decide one way: either take load source out of section 6's candidates or take the row off the ruled-out list (see 49).

## 15

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: Checked whether the samples are missing from the draft.
- Evidence: Draft line 17: "The card's command processor is held at a barrier in a third of all samples, and at an end-of-pipe event in another 12 %." `PERF-PLAN.md` step 12 calls the 35.6 % "an upper bound on what removing barriers can gain": time the command processor waits for any earlier work, large dispatches and draws included. That it is about 11 ms and the gap about 10 ms is no corroboration of the gap.
- Wrong or unsupported parts: G and M: "an independent measurement of the same order as the inferred gap".

## 16

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: Checked the pipeline's figures and what the floor element stands for.
- Evidence: Log: `512416d975ace48b` 0.59 ms in 18.0 a frame. The floor element is what a trivial dispatch costs on this stack; what a title shader costs above it is the gap by definition. 59 % of sized dispatches ask for one group (draft line 133), this one asks for 6.
- Wrong or unsupported parts: G's whole inference.

## 17

- Verdict: FALSE
- Confidence: high
- Tried to disprove by: Checked whether row 3 resembles a title dispatch.
- Evidence: As finding 7: the test's batch pass dispatches 4 groups of 64 threads behind legacy barriers; it is our clamp pass, not a title shader, and heavier than the same pass in the game (1.4 groups, no wait before).
- Wrong or unsupported parts: D's inference that the removable share is "well under 10 ms" for this reason.

## 18

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: Looked for `nosam` anywhere else, for an override in `run.conf`, and for how the floor test was started.
- Evidence: `run.sh:35`: `export RADV_PERFTEST="${RADV_PERFTEST:+$RADV_PERFTEST,}nosam"`, added in `2773fdf` (lobomfz, 2026-11-29, "some offline mining", no body). `deps/mesa/src/amd/vulkan/radv_instance.c:132` `{"nosam", RADV_PERFTEST_NO_SAM}`; `winsys/amdgpu/radv_amdgpu_cs.c:205-222`: `use_sam` false with that flag, domain GTT; `radv_cmd_buffer.c:1517`: the upload buffer is created in `device->ws->cs_domain(…)`. `grep` finds `nosam` only in `run.sh`; `run.conf` and `env.sh` do not set `RADV_PERFTEST`. The session's own record of the floor test: `build.sh test indirect::tests::batch_costs` with `env.sh`, no `RADV_PERFTEST`. `RESEARCH-PERF-DEEP-DIVE.md:720` says the upload buffer is in VRAM "because resizable BAR is on", which is wrong for runs through `run.sh`.
- Wrong or unsupported parts: "In every game run … the per-dispatch push-data spill is a load over PCIe" holds only for shaders that read push data beyond their inline registers (`radv_cmd_buffer.c:7066`, `need_upload`).
- If addressed, the draft should: Add the `nosam` difference to section 6, one game run without it to the order, and correct the deep dive's sentence.

## 19

- Verdict (a): TRUE
- Verdict (b): FALSE
- Confidence: (a) medium, (b) high
- Tried to disprove by: (a) Checked whether the test keeps the card busy and whether the clock drop is documented here. (b) Read how RADV reports the timestamp period.
- Evidence: (a) `crates/victory-gpu/src/host/awake.rs:1-7`: "The driver takes that for a light load and lowers the clocks, and what comes next starts slow: a captured frame whose lists take 30 ms sent in one go takes 38-40 ms with waits of 1.2-2.4 ms between its submissions". `awake::start` is called only from `replay/play.rs:3136`. `local/perf/samples-20261201-000027.csv`: sclk 10 to 42 MHz idle, 2,735 MHz in play. ReVIctory `docs/card-time.md:16-18` (read through the GitHub API): 49-51 ms against 33.9 ms. `batch_costs` takes the best of six bursts. (b) `deps/mesa/src/amd/vulkan/radv_physical_device.c:1918`: `.timestampPeriod = 1000000.0 / pdev->info.clock_crystal_freq`. `rtstamps.rs` converts with `GetTimestampFrequency()` once. A lower shader clock makes work take longer in fact; it does not distort the conversion.
- Wrong or unsupported parts: (a) The size of the effect on the floor figures is not measured; best of six may hide part of it. (b) G's "cycles→µs over a run with clock swing".
- If addressed, the draft should: (a) Run every floor variant with the card kept awake, or after a warm-up.

## 20

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: Checked both tests' timing code.
- Evidence: `batch_costs`: `let t = Instant::now(); gpu.submit_and_wait(); best = best.min(…)` in `for _ in 0..6`. `bare_cost` (doc comment at `indirect.rs` above `mod bare_cost`): "timed on the card by one pair of timestamps around the whole batch (not one per command, which would time the stamps)"; `EndQuery` at `indirect.rs:4411` and `4479`, one `ResolveQueryData`.
- Wrong or unsupported parts: The draft does say the CPU figures are upper bounds (line 151); what it lacks is the plan to time the variants on the card.
- If addressed, the draft should: Time the variants with one stamp pair around the batch and report a median over several runs.

## 21

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: Looked for a top-of-pipe write, which would have broken the reading.
- Evidence: `deps/vkd3d/libs/vkd3d/command.c:17787-17788`: `vkCmdWriteTimestamp2(…, VK_PIPELINE_STAGE_2_ALL_COMMANDS_BIT, …)`. `radv_query.c:2657-2671`: only `TOP_OF_PIPE_BIT` gives a copy-data timestamp; any other stage emits `BOTTOM_OF_PIPE_TS`. `radv_query.c:2708`: `radv_emit_cache_flush` runs before the stamp, so a pending barrier's wait is ahead of the start stamp.
- Wrong or unsupported parts: G's worry (a top-of-pipe stamp) does not apply.
- If addressed, the draft should: Cite the stage next to the reading.

## 22

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: Tried to find a path by which dispatch N+1 could start before dispatch N's end stamp is written.
- Evidence: Order in the list per dispatch (finding 1): start stamp, dispatch, end stamp, then the resolve: bottom-of-pipe wait, then RADV's copy as a compute dispatch (`radv_query.c:1701-1708`). Nothing waits after that copy, and the next start stamp is a bottom-of-pipe event (`radv_query.c:2667`) that fires when the copy is done. So the next title dispatch is launched while the copy may still run, and its interval is counted from the copy's end. The copy writes into `ring.back`, a read-back buffer in CPU-visible memory (`rtstamps.rs` `make_rt_ring`).
- Wrong or unsupported parts: The draft's "runs beside the one before it"; G's "overlap survived the stamps" for title dispatches; quantization as a cause is not needed. D's "harmless" is too kind: the overlapped partner is the instrument's own dispatch.
- If addressed, the draft should: Present "near zero" as overlap with the stamp's own copy dispatch or an empty dispatch, not as overlap with the title's previous dispatch.

## 23

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: Looked for a guard on `end < start`.
- Evidence: `rtstamps.rs:304`: `let took = end.saturating_sub(start).saturating_mul(p.weight);` and `:317-319`: `if p.weight == 1 { e.least = e.least.min(took); }`. Only `start == 0 || end == 0` is filtered (`:288`).
- Wrong or unsupported parts: Whether such pairs occur is not known.
- If addressed, the draft should: Count pairs with `end <= start` apart and keep them out of the shortest.

## 24

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: Looked for a skip of empty dispatches before the stamps.
- Evidence: `draw.rs:4139-4163`: `Dispatch(x, y, z)` is recorded and stamped whatever the sizes; `rtstamps::after(…, u64::from(x) * u64::from(y) * u64::from(z))`. `rtstamps.rs:320-323`: `if p.groups > 0 { e.counted += 1; … }`. Indirect dispatches pass 0 (`draw.rs:5345-5352`); a record the clamp or the title left at zero groups is stamped the same way.
- Wrong or unsupported parts: How many dispatches are empty is not known; "common in GPU-driven culling" is not shown for this title.
- If addressed, the draft should: Count zero-group dispatches before reading any spread.

## 25

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: Checked where the start stamp sits relative to binding, and what the resolve leaves behind.
- Evidence: `draw.rs:4094-4139`: `self.bind` runs before `rtstamps::before`, but vkd3d-proton writes dirty push data and descriptor state at the dispatch itself, after the start stamp (deep dive section 5, `command.c:8005-8019, 8172-8182`). `radv_query.c:1701`: `AC_BARRIER_INV_VMEM` before every copy. An unbarriered dispatch is counted from the end of the copy ahead of it (finding 22), so its interval is its tail.
- Wrong or unsupported parts: G's "submission starvation": both stamps are in one list, so the queue cannot run dry between them. G's "absorbs interleaved draw time": the interval starts when the work ahead is done.
- If addressed, the draft should: Present the long-interval reading as one interpretation and assign no microsecond cost to barrier latency from it.

## 26

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: Asked whether the present output could separate an empty dispatch, a backward pair and an overlapped one.
- Evidence: `rtstamps.rs` `Per` keeps `dispatches`, `ticks`, `least`, `counted`, `groups`: no distribution, no record of what preceded a dispatch.
- Wrong or unsupported parts: K's full list (heap changes, submission identity) is more than the question needs.
- If addressed, the draft should: Add a small histogram per pipeline, the counts of 23 and 24, and whether a barrier preceded the dispatch.

## 27

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: Checked that the tool exists and how it resolves.
- Evidence: `host/tiles.rs:760`: one `ResolveQueryData` in `finish`. `RESEARCH-PERF-DEEP-DIVE.md:797`: "resolved once per list at `Close`", "This is the frame timeline RGP was meant to give", with the caveats: about 240 waits a frame in sampled frames, barriers not hooked, no analysis script. `PERF-PLAN.md` step 10 names it. The draft does not.
- Wrong or unsupported parts: "Settles this cheaply" (G) overlooks that there is no analysis script yet.
- If addressed, the draft should: Name `VICTORY_CARD_TILES` as the check on the interval reading.

## 28

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: Asked whether any proposed variant already calibrates the instrument.
- Evidence: Follows from finding 1. Draft line 75 lists four variants, none stamps the floor test.
- Wrong or unsupported parts: none
- If addressed, the draft should: Make it the first variant: `batch_costs` through `rtstamps` as it is, then with the resolve deferred.

## 29

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: Looked through the rows and line 75 for a barrier-only case.
- Evidence: Rows as in findings 4, 5 and 7. The test harness is `WarpHarness::on(false)` and takes the `Around::States` path (legacy `ResourceBarrier`); the game is on precise lists (`waits per frame (precise true)` in the log) and records `waits::after(stages)` and `waits::CLAMPED`. `bare_cost` has `ComputeWithWaits` and `BarrierPair`, but between draws.
- Wrong or unsupported parts: D's "narrow" against O's "may be heavier": neither is measured.
- If addressed, the draft should: Add a variant with only a barrier between dispatches, in the kinds the title sends.

## 30

- Verdict: TRUE
- Confidence: low
- Tried to disprove by: Checked how many title dispatches are indirect, and whether existing data already bound the difference.
- Evidence: `batch_costs`: every dispatch is `ExecuteIndirect`. Draft line 135: 134 of the 976 listed small dispatches a frame take their size from a record. `PERF-PLAN.md` step 15: 961 executions "kept alone (dispatches and the like)" of about 2,650 dispatches. Against the need for it: row 1 shows an indirect dispatch at 0.2 µs when pipelined, and step 12 has the parser waiting for data in 2.7 % of samples.
- Wrong or unsupported parts: The gain in knowledge is bounded: a direct floor can only be lower than the indirect one.
- If addressed, the draft should: Add a direct `Dispatch(1, 1, 1)` variant so the floor matches what it is compared with.

## 31

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: Looked for a combined case in line 75.
- Evidence: Draft line 75: "one change at a time". Without a combined case a remainder between the sum of the variants and 5 to 8 µs cannot be told from interaction.
- Wrong or unsupported parts: "Superlinear" and "non-additive on GFX11" are asserted, not shown.
- If addressed, the draft should: Add one variant with the title's mix and compare it with the sum of the single ones.

## 32

- Verdict: TRUE
- Confidence: low
- Tried to disprove by: Checked whether "loads that depend on each other" already is this variant, and that the chain exists as described.
- Evidence: Draft line 75 ends with "loads that depend on each other", which G and Q overlook. `crates/victory-shader/src/emit/lower.rs:11940` `record_load`, `:11999` `record_range`, `:12077` `record_slot` with `for hash in [x, y]` at `:12110`: a record load, then a table row or two hash probes, then the payload. Step 4 of option B reads translated shaders but does not run them.
- Wrong or unsupported parts: "Has no variant for it" is too strong. M's byte sizes and the 64 MiB figure were not checked.
- If addressed, the draft should: Shape the dependent-load variant after `record_range` and `record_slot`, and run two or three real translated shaders in the harness.

## 33

- Verdict: TRUE
- Confidence: low
- Tried to disprove by: Asked whether the two marginal variants would already give the product.
- Evidence: Draft line 75. A chain of n dependent loads costs n times the latency of one at that location; a one-hop load from shared memory and a chain in card memory do not show a chain in shared memory. With `nosam` (finding 18) the push-data block is one more hop in system memory.
- Wrong or unsupported parts: O's four locations are a proposal; "cached host memory of the title-memory kind" may not be reachable in a test.
- If addressed, the draft should: Vary depth and location together.

## 34

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: Read RADV's condition for the upload.
- Evidence: `deps/mesa/src/amd/vulkan/radv_cmd_buffer.c:7066`: `if (push_constants->need_upload)`, set from `radv_shader_need_push_constants_upload(shader)` (`:14467`). The worker reads no constants. `RESEARCH-PERF-DEEP-DIVE.md` section 5: up to 64 dwords per stage, not compared with the last values, views re-set on every draw.
- Wrong or unsupported parts: K's split into four binding kinds is finer than needed for a first round.
- If addressed, the draft should: Give the binding variant a shader that reads its constants, at the size `State::bind` sets.

## 35

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: Asked whether pacing can change a stamped interval.
- Evidence: Both stamps of a pair are recorded in one list (`draw.rs:4139-4163`), so nothing between submissions lies inside an interval. `PERF-PLAN.md` step 15: "the sender is ahead of the card and waits for it". Submission cost is the deep dive's section 4 item (one `ExecuteCommandLists` per flight), which finding 52 covers.
- Wrong or unsupported parts: G: "part of the gap is in feeding".

## 36

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: Checked the worker's size against the draft's own figures.
- Evidence: `WORKER_CS`: `numthreads(1, 1, 1)`, records of one group. Draft line 133: 59 % one group, 83 % 64 or fewer. A floor of one thread under-states what any shader of the title's shape needs.
- Wrong or unsupported parts: "Answers open question 7": that question (line 158) is already answered by line 133. VKtory's 120 to 144 registers are from its own translator (`perf-spikes.md:487`).
- If addressed, the draft should: Add a sweep over group counts with a 64-thread shader.

## 37

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: Checked what row 2 sets per iteration.
- Evidence: As finding 5. So a two-pipeline switch plus small root sets is bounded by row 2; it cannot explain 5 to 8 µs.
- Wrong or unsupported parts: "Will probably show little" holds for the pipeline variant with two pipelines; for bindings at `State::bind`'s size it is open (finding 34). The need for 100 pipelines is a reasoned guess.
- If addressed, the draft should: Cycle many distinct pipelines in the pipeline variant and say what row 2 already bounds.

## 38

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: Read the module.
- Evidence: `indirect.rs` `mod bare_cost`: `enum Between { Nothing, Pipeline, BarrierPair, DepthMove, Heaps, Targets, Compute, ComputeWithWaits }`, 10,000 one-triangle draws, one stamp pair. `RESEARCH-PERF-DEEP-DIVE.md:521`: "The `bare_cost` harness … can get it with a mesh-indirect variant".
- Wrong or unsupported parts: It times draws, so the compute variants still belong in `batch_costs` or a compute twin of it.
- If addressed, the draft should: Name `bare_cost` for the mesh floor and take its timing method for the compute variants.

## 39

- Verdict: FALSE
- Confidence: low
- Tried to disprove by: Read the order.
- Evidence: Draft line 112: "Option B's variants of the floor test (first steps 2 and 3). No game needed." Step 3 is "The same test for small indirect mesh draws."
- Wrong or unsupported parts: "Behind a long sequence of compute-only variants" is not what section 5 says. The numbered list inside option B does put it after them.

## 40

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: Asked what step 4 depends on.
- Evidence: Finding 12b puts most of the gap in the listed small pipelines. Step 4 (draft line 77) needs only the list, which exists. `RESEARCH-PERF-DEEP-DIVE.md` safe measurement 7: `RADV_DEBUG=shaderstats` prints registers and waves per shader.
- Wrong or unsupported parts: none
- If addressed, the draft should: Do the reading before or beside the variants and include instruction count and registers.

## 41

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: Checked whether the estimate transfers.
- Evidence: As finding 7. Row 2 also holds a clamp dispatch of its own, so the difference is not "the batch pass". In the game the table is in "the list's own upload memory" (`indirect.rs`, `open_batch`), which with `nosam` is not on the card either; what that costs is unmeasured.
- Wrong or unsupported parts: The 1 to 1.5 ms.

## 42

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: Looked for dependency in the draft's decision rule.
- Evidence: Draft line 102: "Decided by: Stretch lengths"; line 115: "A if the stretches are long". Line 61 does ask "how often a draw follows a dispatch it can depend on", so the draft knows the point but does not decide by it. `PERF-PLAN.md` step 13: nearly every barrier follows a dispatch.
- Wrong or unsupported parts: none
- If addressed, the draft should: Say that long stretches are needed but do not decide, and report time-weighted lengths and how a stretch ends.

## 43

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: Built a counter-example to the kill rule.
- Evidence: 1,000 stretches of one dispatch and 5 of 300: median 1, yet 60 % of the dispatches are in long stretches. Draft line 61 kills the option on that median.
- Wrong or unsupported parts: K's "alternating short compute and draw commands may still form two independent chains" is possible in principle and not shown for this title.
- If addressed, the draft should: Kill on the share of compute time in long stretches, not on the median.

## 44

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: Read the function.
- Evidence: `crates/victory-gpu/src/waits.rs:38-71`: `.cast::<Scope>().read_unaligned()` with strides 16, 64, 40; `Scope` is four `u32` (`:24-30`). No resource pointer is read anywhere in the file's wait logic.
- Wrong or unsupported parts: The offset of `pResource` (16) was not checked.
- If addressed, the draft should: Say how dependence is counted: resource pointers read from the barriers, or a named proxy.

## 45

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: Checked whether a cross-queue wait can be resolved on the card without the kernel.
- Evidence: `RESEARCH-PERF-DEEP-DIVE.md` solution 10: "cross-queue waits add kernel jobs"; its section 5 trace method lists `drm_sched_job_add_dep` as the event for a job waiting on another ring. `PERF-PLAN.md` step 3 shows graphics jobs waiting for `sdma1` jobs the same way. A D3D12 `Wait` splits the submission (M), and each part is a kernel job that the scheduler releases after the other ring's fence.
- Wrong or unsupported parts: K: "do not inherently require a CPU wait"; G: "done by the CP with timeline semaphores". Neither describes amdgpu. M's `radv_queue.c` lines were not checked.

## 46

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: Read the queue code and the trace result.
- Evidence: `crates/victory-gpu/src/queue.rs:766`: "The title's compute queue: `{COMPUTE, 0, pipe 1, queue 0}`"; `:277-282`: "how the console orders work between queues (the title's compute queue waits for the depth the graphics queue draws)". `queue/behind.rs` exists. `PERF-PLAN.md` step 3: compute rings carry about 5 jobs a frame.
- Wrong or unsupported parts: Why the remaining dispatches are on the graphics queue is O's inference.
- If addressed, the draft should: State it in option A and check first that this existing queue's work overlaps drawing under the host.

## 47

- Verdict: UNPROVEN
- Confidence: low
- Tried to disprove by: Looked for a measurement of dependency or slack, and for the cited ReVIctory statement.
- Evidence: No counter of the kind exists yet (finding 44). ReVIctory `docs/card-time.md` and `README.md` (GitHub API): no match for a second queue under "not worth it". The draft already says the gain "could be near zero" and gates the option behind a run.
- Wrong or unsupported parts: "ReVIctory lists a second drawing queue under measured and not worth it": not found.

## 48

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: Read the heading's own qualifier and each step's result.
- Evidence: Draft line 20 does add "(no gain within what one run can show)". `PERF-PLAN.md`: steps 2 and 6 "within the noise of one run"; step 15: both runs on the rebuilt driver are 2 to 3 ms slower, "A run on this build with every test switch off … is the next thing to do before any more changes are judged against the old baselines."
- Wrong or unsupported parts: Not every row is weak: the join count is settled, and step 13's null is sound (finding 50).
- If addressed, the draft should: Rename the table and mark each row with how firm it is.

## 49

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: Checked the bins and what else is untested.
- Evidence: `PERF-PLAN.md` step 2: 27.8 against 26.8 and 27.2 against 25.3 fps; step 6: 27.7 against 27.2 and 26.2 against 24.5. Step 9 (the 2.3 GB of committed heaps) is unticked. `nosam` (finding 18) was on in all of them. 2 to 7 % of 37 ms is 0.7 to 2.6 ms.
- Wrong or unsupported parts: Against a large effect stand step 11 (reads by address 0.3 ms) and the 7 % memory-controller load. VKtory's +16 to 21 % was not found in `memory-placement.md`; 109 against 121 ms is there (`:145-146`).
- If addressed, the draft should: Word the row as "small at most: 2 to 7 %, within one run's noise" and leave the decision to the memory variants.

## 50

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: Asked whether the flicker could have masked a gain.
- Evidence: `PERF-PLAN.md` step 13: "The case that was meant to pay, a barrier after draws that store nothing, happens 1.5 times a frame"; drain share 34.9 % against 35.6 %; "tracking by stage alone finds almost nothing to remove". A tracker that misses writers skips or narrows more waits than a correct one, so a correct one gains less. The row names exactly the stage-level idea. What stays open is tracking by resource, which the row does not claim.
- Wrong or unsupported parts: G: "a correctness failure, not a refutation". M's write-after-read barriers are a different idea, and step 11 bounds all barrier flushes at 0.76 ms a frame.

## 51

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: Read the two results.
- Evidence: `PERF-PLAN.md` step 14: 35.4 ms against 33.8 and 33.8; step 15: 36.6 ms, three switches in one run, "0 and 0" joined of 7,516.
- Wrong or unsupported parts: none
- If addressed, the draft should: Mark the frame-time results of 14 and 15 as open until the control run; keep the join count.

## 52

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: Read the plan's boxes and the deep dive's ranks.
- Evidence: `PERF-PLAN.md`: steps 7, 8, 9 all `[ ]`; step 15 "Not in this run": lighter waits around placed copies "Still open", `VICTORY_LATE_MOST` "Worth one A/B on its own". Deep dive fix ranks 6 to 8 and solutions 6 to 8 are unbuilt: no `VICTORY_ROOT_CACHE`, `VICTORY_BARRIER_MERGE`, `VICTORY_ONE_EXECUTE` in `crates/`. Elsewhere: ReVIctory `card-time.md:108, 342` merged barriers 0.85 and 1.34 ms; PedroRBC README line 173 `VICTORY_BIND_FILTER=1`.
- Wrong or unsupported parts: VKtory's −2.0 ms is for dynamic state its own Vulkan backend re-recorded (`gpu-time.md:28, 76`); vkd3d-proton owns that here, so it does not transfer. M's counts of heavy drains were not checked.
- If addressed, the draft should: Replace "that is used up" and list the open items with the plan's own estimates in section 4.

## 53

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: Looked for context rolls in the draft.
- Evidence: `PERF-PLAN.md` step 12: `GFX_CNTX_NOT_AVAIL_TO_ME` 7.5 %, "Context rolls hold the engine 7.5 % of the time: worth a look after the barriers." 7.5 % of 32 ms is 2.4 ms. The draft does not mention them.
- Wrong or unsupported parts: Q: "B's state-skipping reduces rolls". Root constants and views are SH registers and "do not roll the context" (deep dive section 5); rolls come from pipeline changes and render-pass restarts, on the draw side.
- If addressed, the draft should: Name context rolls as a target to count (`MESA_VK_TRACE=ctxroll`) with the mesh-draw floor.

## 54

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: Checked the shader here and the fix elsewhere.
- Evidence: `crates/victory-gpu/src/indirect/batch.rs:133-134`: `record[1] = min(record[1], 1u); record[2] = min(record[2], 1u);`. `local/research/VKtory/greenfield/vkback/shaders/clamp.comp:11-16`: "the console's are one-dimensional and its records carry only x … [1593, 0, 0] is a filled record … Before 2026-11-29 y and z were min(y, 1), min(z, 1), so a record with y or z 0 ran no group at all, uncounted: the mangrove bank, the sea of the boat intro and their shadows were never drawn (… port of VIctory-NVIDIA 216bca964 …)". Deep dive fix rank 5: "Hours".
- Wrong or unsupported parts: The 145 to 215 `dropped` draws are not these (finding 55). After the fix the frame has more to draw, so it gets longer, not shorter.
- If addressed, the draft should: Take it out of option F: count the zeroed records, run them as (x, 1, 1), and do it before the mesh-draw measurements.

## 55

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: Read every place the counter is raised.
- Evidence: `crates/victory-gpu/src/draw.rs:4047-4091`: `DROPPED.fetch_add` for a skipped pipeline, a stage of the ray-tracing builder while it is off, a dispatch without a host pipeline, a dispatch that could not be bound; `:4859, 5080, 5186` for draws. The clamp runs on the card (`batch.rs`) and writes no CPU counter. With `VICTORY_BVH_BUILDER=0`, as in the test runs, builder stages count as dropped.
- Wrong or unsupported parts: G, D, Q and the deep dive's section 1.3 link the figure to the clamp rule.
- If addressed, the draft should: Separate the two in the text: `dropped` is CPU-side, the clamp's zeroed records need their own count.

## 56

- Verdict: FALSE
- Confidence: high
- Tried to disprove by: Checked what each mechanism tracks.
- Evidence: Deep dive solution 6: keep the last root-constant block and view per parameter and skip an equal set. Step 13's tracker (`drew`, `buffers_written`) records which stages ran a storing shader, for barrier waits.
- Wrong or unsupported parts: Q's premise.

## 57

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: Checked the setting exists and what the draft says about timing.
- Evidence: `README.md:35`: "`CONSOLE=series-s` | Series S profile". `run.sh:66`: `--console "${CONSOLE:-series-x}"`; `run.conf`: `CONSOLE=series-x`. Draft line 88 asks "whether such a setting exists in the title's menu". BuildWatch (read today): "tested … using the same Xbox Series X profile".
- Wrong or unsupported parts: Its worth is unknown here: Q's "highest-certainty gain" and O's "little or no gain" are both unmeasured on this card. The draft already allows D "at any point"; it must come after the control run.
- If addressed, the draft should: Name the console profile in option D as a one-run check with the `draws` figure, and note that Series X is the profile comparisons use.

## 58

- Verdict (a): FALSE
- Verdict (b): TRUE
- Confidence: (a) medium, (b) medium
- Tried to disprove by: (a) Read what the draft says about E. (b) Ran the history.
- Evidence: (a) Draft line 92: "with no change to how the title's frame is made"; line 106: "Shown frames, not real ones". BuildWatch does test with "frame generation disabled" (read today), which agrees with the draft's label. (b) `git log -S DISABLE_LSFGVK -- run.sh`: only `2773fdf` (lobomfz, 2026-11-29, "some offline mining", no body). `git show 3d99785:run.sh | grep LSFG`: nothing. Five commits touch `run.sh`.
- Wrong or unsupported parts: (a) G's "pull forward … a doubled shown rate" against the scoring; HioShan's fork returns 404 on GitHub. (b) G and M: "in the initial commit" (`3d99785`). G: "four commits".
- If addressed, the draft should: (b) Drop the history check and the open question; say the switch came with upstream commit `2773fdf` without a reason.

## 59

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: Looked for a comparison scheduled before step 3.
- Evidence: Draft lines 111-113: step 1 done, step 2 "No game needed", step 3 the control run with the sentence "until that is explained, no new number can be compared with an old one".
- Wrong or unsupported parts: The one loose end: line 115 lets D and E be tried "at any point", which should read "after the control run".

## 60

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: Checked VKtory's own notes and this tree.
- Evidence: `local/research/VKtory/docs/learnings/perf-spikes.md:479-482`: the chain of small mesh draws one at a time. `gpu-time.md:4`: "clamp prologue, 62 -> 34 ms". Deep dive solution 12: that win "came from batching clamps … which our tree already does (`indirect/batch.rs`)". K concedes it "does not prove a native backend is necessary".
- Wrong or unsupported parts: An added sentence would complete the paragraph but changes no judgement of option C.

## 61

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: Checked the cited numbers and whether this tree already has the passes.
- Evidence: ReVIctory `docs/card-time.md:262-299` (GitHub API): `v_mul_legacy` products, `data` mode 28.20 ms (−1.46, −5 %), 759,000 to 531,000. myokex README line 304: clean-up passes, instruction count −43 %. This tree: `crates/victory-shader/src/emit/mod.rs:196-211`, `VICTORY_SHADER_OPT` on by default (63), so myokex's passes are already here; no `LEGACY_MUL` switch in `crates/`. Draft line 132: "Nothing to gain there short of changing the shaders."
- Wrong or unsupported parts: Q's "a lever the draft omits" for the clean-up passes: they are on in this tree.
- If addressed, the draft should: Add the arithmetic of translated shaders (the legacy product first) as a named part of option B.

## 62

- Verdict: FALSE
- Confidence: low
- Tried to disprove by: Checked the README claim and how far `perf` is from main.
- Evidence: `README.md:11-12`: "About 44 fps at 1080p (Series X profile, ray tracing off) … RX 9070 XT". `git log perf..origin/main`: 0 commits. ReVIctory `card-time.md:60`: title compute 10.84 ms in 2,947 on a 9070 XT in a replay with the card kept awake. Deep dive 1.1 and step 14: this card lacks what RDNA4 has at barriers.
- Wrong or unsupported parts: Q's "about 1 fps" is the README of `local/research/VIctory-upstream`, a different project.

## 63

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: Looked for a target in the draft and for a source of 30.
- Evidence: Draft: none. `run.conf`: "cap to ~30 FPS … put 33 back for normal play". BuildWatch (read today): "We need a stable 30 FPS experience without constant frame drops". 37 ms to 33.3 ms is 3.7 ms; from 40 ms (25 fps at 9,000 draws) it is 6.7 ms.
- Wrong or unsupported parts: D: the 10 ms gap "is literally the difference between the current ~27 fps and the stable 30 bar"; that difference is 3.7 ms. O's caveat on BuildWatch's figures was not checked.
- If addressed, the draft should: State the target (33.3 ms at the busy draw counts) and what it needs: about 4 to 7 ms.

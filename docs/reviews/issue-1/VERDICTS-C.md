# Verdicts of reviewer C

| # | Verdict | Confidence | In one line |
|---|---|---|---|
| 1 | TRUE | high | Every stamped dispatch is followed by `ResolveQueryData` → `vkCmdCopyQueryPoolResults(WAIT_BIT)` → RADV bottom-of-pipe wait + `INV_VMEM` + a meta dispatch; the floor test has none of it. |
| 2 | TRUE | high | Section 1's table is the 18 fps stamped run of step 11, shown under "about 27 fps"; sum ≈ normal frame across two runs does not show serialization. |
| 3 | TRUE | medium | Section 1's 2,860/18.9 (step 11) and section 6's 2,650/18.4 (`play-20261201-023547.log`) are different runs; the table is not attributed. |
| 4 | TRUE | medium | Row 1 runs `batch::record` (barriers both sides) every 48 dispatches and sets worker state once per 48; it is a stream rate, not "nothing between". |
| 5 | TRUE | high | One row-2 iteration = two barrier groups, two root-signature/PSO switches, 6 root parameters, two dispatches. |
| 6 | TRUE | medium | `WORKER_CS` does `hits.InterlockedAdd(0, 1, prev)`; "trivial", not "empty". |
| 7 | TRUE | high | Row 3 changes clamp shader, 7 root views, 4 groups, two-hop CPU-memory reads and barriers at once; the in-game pass differs on several of these. |
| 8 | TRUE | high | The ~830 waits are step 13's frame-wide title barrier groups (another run, switch on); nothing assigns them one per three small dispatches. |
| 9 | TRUE | medium | Row 2 charges two dispatches and two barrier groups per title wait; a title wait has one of each, so the floor is overstated and the gap understated. |
| 10 | FALSE | medium | §4 already says "Up to"; the cited 4,458/1,710 counts are indirect executions (mostly mesh draws), and binding costs are part of what B targets, not floor. |
| 11 | TRUE | medium | §3B lists "about 10 ms" under "Gain:" and §5 calls it "a measured gap"; it is an inferred ceiling that includes the title's own shader work. |
| 12a | UNPROVEN | medium | Arithmetic holds, but under the per-pair resolve no floor element is known to be "like for like" (intervals can overlap the resolve's copy dispatch). |
| 12b | UNPROVEN | medium | 5.3 ms / 1,634 ≈ 3.2 µs holds, but "already at the serialized floor" rests on an unknown floor and on empty/overlapped intervals in the tail. |
| 13 | TRUE | medium | 18.4 − 5.6 treats the unlisted 5.3 ms / ~1,634 dispatches as small; the draft does not say so, and the cut is ~0.05 ms, not 0.03. |
| 14 | TRUE | high | §1 rules out "where title memory lives"; §6 names "title memory that stays in system RAM" as where the gap sits; B tests it again. |
| 15 | FALSE | medium | The draft already cites the drain share (line 17) for serialization; the drain share is not a measure of the gap. |
| 16 | FALSE | high | `512416d975ace48b` is a title-side cost (6 groups, 31.7 µs mean); it says nothing about the stack's floor element. |
| 17 | FALSE | high | Row 3 is two dispatches, two barrier groups and four groups per iteration; comparing it with the title's single-dispatch mean does not hold. |
| 18 | TRUE | high | `run.sh:35` adds `nosam`; RADV then puts command buffers and the push-data upload buffer in GTT; the floor test does not go through `run.sh`. |
| 19a | UNPROVEN | medium | No clock data for the floor test exists; direction and size are unknown. |
| 19b | FALSE | high | Stamps tick at the fixed reference clock (`GetTimestampFrequency`, RADV `clock_crystal_freq`), not at sclk; conversion adds no spread. |
| 20 | FALSE | medium | Premise holds, but the draft already calls the floors upper bounds and CPU overhead is ≤ tenths of a ms; no conclusion changes. |
| 21 | FALSE | high | The stage is a completion stage: `vkCmdWriteTimestamp2(ALL_COMMANDS)` → RADV `BOTTOM_OF_PIPE_TS`; the draft's "from the end of the work ahead" holds. |
| 22 | TRUE | high | Under the per-pair resolve, consecutive stamped dispatches cannot overlap; near-zero means overlap with the resolve's copy dispatch or unstamped work. |
| 23 | FALSE | medium | Code is as stated, but no path makes a backward pair (one queue, in-order EOP stamps, slots zeroed and zero pairs skipped). |
| 24 | TRUE | medium | `least` takes every pair, `groups` only those > 0, and zero-size direct dispatches are not filtered; an empty dispatch reads as near zero. |
| 25 | TRUE | high | Every long interval sits behind the previous pair's drain and `INV_VMEM`; "behind a barrier" cannot be told from "behind the stamp's drain". |
| 26 | TRUE | medium | `Per` keeps only sum, least, counted, groups; the readings of 22, 24 and 25 cannot be separated without per-interval context and a distribution. |
| 27 | TRUE | medium | The draft names no drain-free timeline; `VICTORY_CARD_TILES` (per-list resolve) exists and SQTT shows overlap; the stamps alone cannot. |
| 28 | TRUE | high | The floor is unstamped and the title side stamped with a drain per pair; a stamped floor or a deferred-resolve title run is the needed control. |
| 29 | TRUE | high | No row or variant has a barrier without a clamp dispatch, yet 830 × 2.9 µs is 2.4 of the 3 ms floor; a barrier-only variant splits it. |
| 30 | FALSE | medium | Premise holds (most listed small dispatches are direct), but a direct variant can only lower the floor slightly; no decision changes. |
| 31 | TRUE | medium | "One change at a time" cannot tell non-additive stack costs from shader content if each single variant shows little. |
| 32 | FALSE | medium | The draft has "loads that depend on each other" (line 75); the record chain is a shape of that variant, not a missing one. |
| 33 | FALSE | medium | Total chain latency is depth × per-hop latency, which two 1-D variants already give; the 2-D sweep is a refinement. |
| 34 | FALSE | medium | The variant says "as `State::bind` does", which is the real push-data size; line 68 already names the upload path. |
| 35 | FALSE | high | Both stamps of an interval sit in one list, back to back; submission pacing cannot be inside the 12.8 ms the gap is computed from. |
| 36 | FALSE | low | Wave shape is plausible but unmeasured for this translator; the open question it claims to answer is already answered by the run (59 % one group). |
| 37 | FALSE | medium | Row 2 does not isolate pipeline or root cost (barriers serialize it) and sets far less than `State::bind`; "will show little" is not supported. |
| 38 | FALSE | medium | `bare_cost` exists as described, but which harness to extend is an implementation choice; no conclusion of the draft changes. |
| 39 | FALSE | high | §5 step 2 already runs B's steps 2 and 3 (compute and mesh) together, before anything else. |
| 40 | FALSE | medium | Moving step 4 rests on 12b (unproven); instruction count / VGPRs is a nice-to-have for one-group dispatches. |
| 41 | FALSE | medium | The test's pass (L0 custom heap, 4 groups, pre-barrier) is not the game's (UPLOAD heap, ~1.4 groups, no pre-wait on precise lists); the estimate does not transfer. |
| 42 | TRUE | medium | §4 and §5 decide A by stretch lengths alone ("A if the stretches are long"); dependency slack decides it. |
| 43 | TRUE | high | A count-weighted median can be one dispatch while a few long stretches hold most compute time; the kill rule is unsound as written. |
| 44 | TRUE | high | `Asked::of` reads only the 16-byte scope of each barrier; the host has no resource identities to tell a dependent draw. |
| 45 | FALSE | medium | On amdgpu kernel queues a cross-ring dependency is resolved by the kernel scheduler after a fence callback: a kernel round trip, as the draft says. |
| 46 | TRUE | medium | The title creates `{COMPUTE, pipe 1}` and orders it with fences; the host runs every title queue through one line onto one DIRECT queue; the draft does not say so. |
| 47 | FALSE | medium | "0 to 17 ms … could be near zero" already includes zero; finding 46 points to a cheaper form of A, not to "likely about 0". |
| 48 | TRUE | medium | One run each at 4–7 % run noise cannot rule out 1–2 ms; "ruled out" overstates even with the parenthesis. |
| 49 | TRUE | medium | Steps 2 and 6 tested one policy each with 2–7 % differences called noise; step 9 and `nosam` never ran. |
| 50 | FALSE | medium | Missed writers make the tracker skip more, not less; even so it found 1.5 skippable groups a frame. The stage-level idea is refuted by its counts. |
| 51 | TRUE | medium | Steps 14 and 15 both ran on the rebuilt Mesa that is 2–3 ms slower; the table does not carry the caveat §5 states. |
| 52 | TRUE | high | Steps 7, 8 and 9 are unticked and step 15 lists open items (copy barriers, `LATE_MOST`); "that is used up" is too strong. |
| 53 | TRUE | low | Context rolls held the engine 7.5 % of samples; no option or measurement names them. |
| 54 | TRUE | medium | Both clamps keep `min(y,1)`, `min(z,1)`; VKtory confirmed `[x,0,0]` is a filled record of this title; the draft calls it a suspicion under "F: no frame rate". |
| 55 | TRUE | high | `DROPPED` counts host-side drops only; clamp-zeroed records run on the card and are never counted. |
| 56 | FALSE | medium | B's "skip state that did not change" diffs root parameters; it does not need step 13's writer tracker. |
| 57 | TRUE | medium | `CONSOLE=series-s` exists (README, `run.sh:66` defaults to series-x); option D searches the title's menu instead. |
| 58a | FALSE | medium | The draft already labels E "Shown frames, not real ones" and "no change to how the title's frame is made". |
| 58b | FALSE | medium | The variables were added by upstream `2773fdf` (29 Nov, with `nosam`), not the initial commit; history narrows the question. |
| 59 | FALSE | high | Step 2 of the order needs no game; the control run gates game-number comparisons, and the draft already places it before any. |
| 60 | TRUE | medium | VKtory's "same picture" capture was taken before its clamp fix cut GPU time 61.9 → 34.4 ms; the draft cites it without that. |
| 61 | FALSE | medium | This tree already ships translator clean-up (`VICTORY_SHADER_OPT`, default on) and native legacy-mul (`VICTORY_RDNA_FLOAT`, default on). |
| 62 | TRUE | low | Upstream's README (`3d99785`) claims 44 fps at 1080p, Series X, RT off, RX 9070 XT; the draft has no run reconciling that. |
| 63 | TRUE | medium | The draft states no target; BuildWatch's bar is stable 30 fps, but at worst-10 % of 23–24 fps that needs ~9–10 ms, not 4–5. |

## 1

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: looking for a deferred or batched resolve in `rtstamps`, for a vkd3d path that resolves timestamps inline without a wait, and for a RADV path that copies timestamps without a drain.
- Evidence: `crates/victory-gpu/src/host/rtstamps.rs:249-258` (`EndQuery` of the second stamp, then at once `ResolveQueryData` of the pair, in every `after_weighted`). `deps/vkd3d/libs/vkd3d/command.c:17788-17789` (timestamp `EndQuery` → `vkCmdWriteTimestamp2(ALL_COMMANDS)`); `vkd3d_private.h:1941-1945` (timestamp heaps are not "inline"), so `command.c:17904-17914` ends the render pass and calls `vkCmdCopyQueryPoolResults(..., VK_QUERY_RESULT_64_BIT | VK_QUERY_RESULT_WAIT_BIT)`. Mesa 26.3.1 (`deps/mesa` at `fec8830`, `VERSION` 26.3.1): `radv_query.c:2452` → `radv_copy_timestamp_query_result` → `radv_query_shader`, which sets `AC_BARRIER_INV_VMEM` (1701), adds `get_query_flush_bits(TIMESTAMP)` = `AC_BARRIER_SYNC_BOTTOM_OF_PIPE` when the wait bit is set (1703-1704, 40-56), then `radv_unaligned_dispatch` (1710). The floor test `indirect.rs:3800-3877` records no queries. The section 6 run had `VICTORY_RT_STAMPS=1` (161 report lines) and `VICTORY_PASS_SAMPLE` (the `game: compute/mesh/draw` lines), and ran at 16.6–23 fps (frame lines of `play-20261201-023547.log`, median 21.2 fps). The draft's section 6 never mentions the drain (`grep -i "resolve\|drain"` on the draft: no hit).
- Wrong or unsupported parts: Q's "25 against 27 fps" is the deep dive's figure for port stamps only (`RESEARCH-PERF-DEEP-DIVE.md:822`); with every dispatch stamped the runs ran at 18 fps (step 11, `PERF-PLAN.md:169`) and ~21 fps (section 6 run). M's "explains the drop from about 27 fps to 18 fps" is an inference: the sampled draw stamps also drain. G's reading that near-zero intervals show overlap "survived the stamps" is wrong about what overlapped (see 22). "Upper bound" is the direction of this bias only; other biases (8, 9) go the other way.
- If addressed, the draft should: say that every stamped dispatch in the section 6 run followed a full drain, a vector-cache invalidate and a copy dispatch, which the floor test does not have, so the 12.8 ms and the "about 10 ms" are measured under a serialization the floor lacks; label the figure a biased upper bound until a run with the resolve deferred to list close.

## 2

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: looking for a normal-frame source for the section 1 table, and checking whether the step 11 log itself drew the conclusion.
- Evidence: draft lines 7-16 introduce the table under "about 27 fps" and conclude "The sum is about the length of the frame. So the card runs these … one after another". The same four rows are step 11's table (`PERF-PLAN.md:171-178`), run at 18 fps (`PERF-PLAN.md:169`). Step 11 itself compares "about 38 ms" with "a normal frame at the same draw count is about 37 ms" and adds "This fits … and does not prove it" (`PERF-PLAN.md:183`); the draft drops that qualifier. The pieces are each measured after a drain (finding 1), so the sum is of inflated pieces and its closeness to a frame of another run cannot separate "serial" from "overlapped plus idle".
- Wrong or unsupported parts: M's "~16 ms of the stamped 55.6 ms frame was instrumentation overhead" is not established; the remainder also holds unstamped copies, ports, the resolve copies and any idle. Q's "normal-frame overlap is bounded by step 12's drain share" mixes two different quantities.
- If addressed, the draft should: say the table is from the step 11 stamped diagnostics run at 18 fps, drop "so the card runs these one after another" as a conclusion from the sum, and rest the serialization claim on the step 12 register samples it already quotes in line 17.

## 3

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: looking for a statement of each figure's run in the draft.
- Evidence: draft line 7 says only "Measured on this machine"; the table matches step 11 (`PERF-PLAN.md:171-178`); section 6 names `play-20261201-023547.log` (line 119). From that log I get a median sampled `game: compute` of 17.65 ms in 2,663 over all 159 lines, consistent with section 6, not with 18.9/2,860.
- Wrong or unsupported parts: none.
- If addressed, the draft should: name the run behind section 1's table (step 11) next to it; this folds into the fix of finding 2.

## 4

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: reading which loop iterations set state and record a pass in `batch_costs`.
- Evidence: `indirect.rs:3815` runs `for run in [0, 2355/49, 5, 1]`; for run 48, `i % run == 0` records `batch::record` (`indirect.rs:3833-3847`), which emits a UAV barrier plus a transition before, 4 groups of the batch shader, and a transition after (`indirect/batch.rs:379-423`); worker root signature, PSO and UAV are set only on those iterations (`indirect.rs:3857-3861`). Timing is wall time around `submit_and_wait` (`indirect.rs:3865-3868`). Row 3 puts one such pass with its worker dispatch at ~12 µs, so the 50 passes of row 1 may account for a large share of its 0.48 ms [inference].
- Wrong or unsupported parts: D's "partly offsetting finding 1" overstates the size: at most 1,800 × 0.2 µs = 0.36 ms of the mix rests on this row.
- If addressed, the draft should: describe row 1 as a stream rate with one batch pass and its barriers per 48 dispatches and state set once per 48, not "nothing between the dispatches".

## 5

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: reading `record_clamp_as` / `record_clamp` and the row-2 loop.
- Evidence: `indirect.rs:3820-3829` calls `record_clamp_as` for every dispatch; `record_clamp` (`indirect.rs:569-598`) records `ResourceBarrier[uav, transition → UNORDERED_ACCESS]`, clamp root signature and PSO, one 6-constant root parameter plus four root views, `Dispatch(1,1,1)`, then `ResourceBarrier[uav, transition → INDIRECT_ARGUMENT]`; the loop then sets the worker's root signature, PSO and one UAV and calls `ExecuteIndirect` (`indirect.rs:3857-3862`). The clamp also reads its record from a CPU-shared L0 buffer (`dispatch_records` → `shared_buffer`, `indirect.rs:3079-3081, 862-867`). The draft partly says so ("a second small dispatch and a barrier", line 149) but uses 3 µs per title wait (line 150).
- Wrong or unsupported parts: none. On the disagreement: both counts are right in their own units (O counts root parameters: 1 constants block + 4 views + the worker's UAV = 6; M counts 6 constant words and 4 views).
- If addressed, the draft should: describe row 2 as two dispatches, two pipeline switches and two barrier groups per iteration (~1.45 µs per serialized dispatch), and not use 2.9 µs as "one dispatch behind one barrier".

## 6

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: reading the worker shader.
- Evidence: `indirect.rs:770-779`: `[numthreads(1,1,1)]`, `hits.InterlockedAdd(0, 1, prev)`. The draft says "an empty dispatch" (line 69) and "a trivial shader" (line 152).
- Wrong or unsupported parts: none; the effect is small (one atomic per one-thread dispatch makes the floor, if anything, slightly higher).
- If addressed, the draft should: say the floor's worker is a one-thread shader doing one atomic add on one word.

## 7

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: comparing the row-3 path with the in-game batch pass.
- Evidence: row 3 = run 1, `batch::record` before every dispatch (`indirect.rs:3833-3847`) → `record_sized` with `Around::States` (pre-barrier, `batch.rs:392-397`), 4 source SRVs + jobs SRV + 2 UAVs = 7 root views (`batch.rs:405-410`), `Dispatch(JOBS.div_ceil(64)=4)` (`batch.rs:414`), post transition (`batch.rs:417-421`); the job table and the records sit in a `CUSTOM`/`WRITE_BACK`/`L0` buffer (`indirect.rs:3833, 862-867`), read as a two-hop chain (job → record, `batch.rs:103-108`). In game, `open_batch` (`indirect.rs:686-730`) takes the table from list scratch made by `upload_buffer` = `D3D12_HEAP_TYPE_UPLOAD` (`host.rs:2000-2007, 6917-6945`), which vkd3d may place in ReBAR VRAM (`deps/vkd3d/libs/vkd3d/memory.c:808-817`); it dispatches indirectly by the table's group count (`batch.rs:411-412`, log: "139.3 passes, 197.8 … GPU groups", ~1.4 groups a pass); and `around()` gives `Around::Named(precise, 0)`, no pre-wait, on precise lists (`indirect.rs:51-59`). Note row 2's clamp also reads from CPU-shared memory, so "reads its input from memory shared with the CPU" (line 153) is not even the difference from row 2.
- Wrong or unsupported parts: the draft's "five root views" (line 145) is seven. M's "averaging 1.6 groups" is ~1.4 in the lines I read.
- If addressed, the draft should: keep row 3 as a lead only and say it changes clamp shader, bindings, group count, memory and a second dependent load at once.

## 8

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: looking for a count of waits in front of small dispatches.
- Evidence: the ~830 is step 13's "about 169 groups a frame really wait for draws. Those and the roughly 660 waits for compute" (`PERF-PLAN.md:248`), title barrier groups over the whole frame, in a run with `VICTORY_WAIT_FOR_WRITERS=1`. Nothing in the plan, the log or `rtstamps` records what follows each wait. The draft states the one-per-three mapping as fact (line 150), tagged only "[inference]" on the result.
- Wrong or unsupported parts: none.
- If addressed, the draft should: state the mapping of ~830 waits to the small dispatches as an assumption, or count waits in front of small dispatches.

## 9

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: checking whether a title wait carries as much as a row-2 iteration (barrier kind, pipeline switch).
- Evidence: a row-2 iteration is two dispatches behind two barrier groups (finding 5); line 150 charges one such iteration (~3 µs) per title wait, where a title wait precedes one dispatch. Clamp passes in play: 116–174 a frame (`PERF-PLAN.md:302`). Whether the title's barrier (full L2 write-back and invalidate on this card, per the deep dive) is heavier than the clamp's is not measured, so the size of the overstatement is open.
- Wrong or unsupported parts: the reason given ("only 116 to 174 clamp passes exist") is beside the point; the overstatement comes from two dispatches and two barrier groups per iteration.
- If addressed, the draft should: say that row 2 charges two serialized dispatches per title wait, which biases the floor up and the gap down, next to the stamp bias of finding 1 that biases it the other way.

## 10

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: checking what the cited counts count and where the draft states the number without a bound.
- Evidence: the 4,458 and 1,710 are of 7,516 indirect executions (`PERF-PLAN.md:293-299`), of which ~5,650 are mesh draws (step 4) and 961 "kept alone (dispatches and the like)"; they do not show that the title's dispatches mostly follow a binding change. §4 already says "Up to about 10 ms … [inference]" (line 103); §3B points at the caveats (line 71); §1 never states 10 ms. Binding and pipeline costs are what option B step 5 ("skip state that did not change") would remove, so counting them as floor redefines the gap rather than correcting it.
- Wrong or unsupported parts: G's "headlines 'about 10 ms' in §1" (it is not in §1); "the floor of the title's own mix is above 3 ms" is unmeasured.

## 11

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: reading every use of the number for ceiling wording.
- Evidence: §4 says "Up to about 10 ms" (line 103), a ceiling. But §3B puts "about 10 ms … above that floor" under "Gain:" (line 71), and §5 says "it has a measured gap behind it" (line 112), while §6 tags it "[inference]" and says it sits in "what its shader loads" (line 150): real work, part of which no fix removes. With findings 1, 8, 9 and 13, the figure is an uncalibrated ceiling.
- Wrong or unsupported parts: O's "probably 5 to 9 ms" and G's "roughly 5–10 ms" are not established (see 12a).
- If addressed, the draft should: word the number everywhere as a ceiling on the gap over a synthetic floor, not as gain; replace "measured gap" by "inferred gap".

## 12

- Verdict (a): UNPROVEN
- Confidence (a): medium
- Verdict (b): UNPROVEN
- Confidence (b): medium
- Tried to disprove by: redoing the arithmetic from the draft's figures and the log, and checking whether a "serialized floor" is the like-for-like element.
- Evidence: (a) 12.8 − 2,600 × 1.45 µs = 9.0 ms; 12.8 − 2,600 × 2.9 µs = 5.3 ms; arithmetic holds. But under the resolve, a stamped dispatch's interval starts when the previous pair's copy dispatch completes and the dispatch itself can run beside that copy (`radv_query.c:1701-1710`, no wait after the copy), so a title interval is neither a full serialized latency nor comparable to a row-2 half. (b) From the log, the 96-entry list without `port:` scopes averages 13.18 ms in ~1,013 dispatches per report (126 reports), matching the draft's 13.1/1,016; 18.4 − 13.1 = 5.3 ms over ~1,634 dispatches ≈ 3.2 µs. Whether that tail is "at the serialized floor" depends on the unknown floor and on how many of its intervals are empty dispatches (24) or overlapped the resolve copy (22).
- Wrong or unsupported parts: O's "already at the serialized floor"; the range "5.3 to 10" as a like-for-like gap.

## 13

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: checking the cut value; a cut low enough would exclude large dispatches from the tail.
- Evidence: `rtstamps.rs:367-370` filters and takes 96 by time. In the log the smallest listed title entry per report has median 0.05 ms a frame (mean 0.046), not "under 0.03" (draft line 123); the 96 also include `port:` scopes (`port: alias copy`, `port: external upscale`, `port: prelude barriers`), which take list slots. A pipeline dispatched once every few frames at tens of µs, or a medium one, can sit below the cut. Line 150 subtracts only the 5.6 ms of the listed large ones and calls the rest "small dispatches" without stating it.
- Wrong or unsupported parts: none.
- If addressed, the draft should: state that 12.8 ms assumes every unlisted dispatch is small, correct the cut to about 0.05 ms, and get uncut totals (excluding `port:` scopes) from the next run.

## 14

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: reading whether section 1's row and section 6's sentence refer to different things.
- Evidence: line 24 rules out "Where title memory lives (page moves, a VRAM copy of the descriptor records)"; line 150 says the gap sits in "what its shader loads and from where (descriptor records, title memory that stays in system RAM)"; line 75 tests "loads from memory the CPU shares, against card memory". On which side the evidence lies: steps 2 and 6 gave 4–7 % and 2–7 % differences called noise of one run (`PERF-PLAN.md:56, 132`); step 11's by-address reads cost 0.3 ms (`PERF-PLAN.md:187`) but cover 17 dispatches only; step 9 and `nosam` never ran. The evidence does not settle placement either way; it supports O's side (not ruled out) more than G/Q's.
- Wrong or unsupported parts: G's "the surviving candidates are per-dispatch setup and intrinsic latency … not load source" goes beyond the evidence.
- If addressed, the draft should: reconcile the two: move memory placement to "bounded, not ruled out" (49) and keep it as a variant, or drop it from section 6's candidates; not both.

## 15

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: checking whether the draft uses step 12 for the serialization claim and whether the drain share measures the gap.
- Evidence: line 17 already says "The card's command processor is held at a barrier in a third of all samples", directly under the serialization bullet (line 16). `ME_WAITING_ON_PARTIAL_FLUSH` (`PERF-PLAN.md:215`) is the time the CP may not start new work while earlier work drains; the section 6 gap is per-dispatch cost above a synthetic floor. Same order, different quantities; "independent support of the same size" for the gap does not hold.
- Wrong or unsupported parts: G and M's "independent measurement of the same order as the inferred gap" as support for the gap's size.

## 16

- Verdict: FALSE
- Confidence: high
- Tried to disprove by: checking what `512416d975ace48b` measures.
- Evidence: draft line 134: 6 groups, never under 9.6 µs, 31.7 µs mean; in the log its shortest per report is ~16–19 µs (e.g. `0.57/17.1/33.4/16.6/6`). It is a title pipeline's own cost, not the stack's cost for a trivial step, so it does not change the floor element; it is the kind of title cost the gap is made of. It is also a 6-group pipeline, not a 1-group step.
- Wrong or unsupported parts: G's "pushes the serialized-cost element of the floor model up".

## 17

- Verdict: FALSE
- Confidence: high
- Tried to disprove by: checking whether row 3 is title-like per dispatch.
- Evidence: one row-3 iteration is a 4-group batch pass plus the worker dispatch, behind a pre-barrier and a post-transition (finding 7), i.e. two serialized dispatches; the title's 5–8 µs is a per-dispatch mean that mixes near-zero and full intervals (draft line 134). The two are not comparable, so "slower than the title" supports nothing about the removable share.
- Wrong or unsupported parts: D's "most title-like floor configuration" and the inference that the removable share is well under 10 ms on this basis.

## 18

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: looking for `nosam` outside `run.sh`, for test runners that set it, and for RADV ignoring it.
- Evidence: `run.sh:35` `export RADV_PERFTEST="…nosam"`, added by `2773fdf` "some offline mining" (lobomfz, 2026-11-29); no other occurrence outside `deps`/`local` (`rg nosam`); `run.conf` sets no `RADV_PERFTEST`; tests run through `build.sh`, whose runner is plain wine (`build.sh:9`). Mesa 26.3.1: `radv_instance.c:132` maps `nosam` → `RADV_PERFTEST_NO_SAM`; `radv_amdgpu_cs.c:205-222` returns `RADEON_DOMAIN_GTT` under it; `radv_cmd_buffer.c:1516-1518` creates the upload buffer in that domain. The deep dive's "The upload buffer is in VRAM on this machine because resizable BAR is on" (`RESEARCH-PERF-DEEP-DIVE.md:720`) is therefore wrong for game runs. The draft never mentions `nosam`.
- Wrong or unsupported parts: "most likely ran with these in VRAM" is an inference (no record of the shell environment of the floor run).
- If addressed, the draft should: state that game runs use `nosam` (command buffers and push-data upload buffer in GTT) while the floor test did not, as a named confound of the gap, and add one game run without it and the floor with it.

## 19

- Verdict (a): UNPROVEN
- Confidence (a): medium
- Verdict (b): FALSE
- Confidence (b): high
- Tried to disprove by: (a) looking for clock records of the floor run or a warm-up in the test; (b) checking what the stamp counter counts.
- Evidence: (a) `batch_costs` has no warm-up and no keep-awake (`indirect.rs:3800-3877`); `host/awake.rs` exists; no clock data for the floor run exists in the repo; best of six repeated submissions partly warms the card. ReVIctory's `docs/card-time.md` not checked. (b) `rtstamps.rs:136` converts with `GetTimestampFrequency()`; RADV's `timestampPeriod = 1000000.0 / clock_crystal_freq` (`radv_physical_device.c:1918`), `clock_crystal_freq = gpu_counter_freq` (`ac_gpu_info.c:1237`): a fixed reference counter, not sclk cycles. Clock swing changes real durations, which is behaviour, not conversion error.
- Wrong or unsupported parts: G's "intervals are device cycles … cycles→µs over a run with clock swing adds spread".

## 20

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: estimating how much CPU timing could move the floor and whether that changes a conclusion.
- Evidence: premise holds: `indirect.rs:3865-3868` times `submit_and_wait` on the CPU, best of six; `bare_cost` times on the card with one stamp pair around the batch (`indirect.rs:3884-3891`). The draft already says the floors are upper bounds for this reason (line 151). Submission and fence overhead is a fixed cost per submission, a fraction of 0.48 ms and a small share of 6.77 and 28.2 ms; the floor mix moves by at most ~0.3 ms, and the variants to come differ by µs × 2,355 = ms. No conclusion changes.
- Wrong or unsupported parts: G's "so the numbers stop being 'upper bounds' by construction" (GPU timing removes one bias only).

## 21

- Verdict: FALSE
- Confidence: high
- Tried to disprove by: finding the stage at the emission site.
- Evidence: `command.c:17788-17789` writes `vkCmdWriteTimestamp2(VK_PIPELINE_STAGE_2_ALL_COMMANDS_BIT)`; RADV writes a `BOTTOM_OF_PIPE_TS` end-of-pipe event for every stage but `TOP_OF_PIPE` (`radv_query.c:2660-2670`), after `radv_emit_cache_flush` (2713). The draft's "counted from the end of the work ahead" (line 134) is what the stage gives. Citing it is a nicety.
- Wrong or unsupported parts: none of the stage facts; the premise that the reading might be top-of-pipe is refuted.

## 22

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: tracing the command order between two consecutive stamped dispatches.
- Evidence: after dispatch i: end stamp (EOP), resolve = bottom-of-pipe wait for all earlier work, `INV_VMEM`, the copy dispatch (`radv_query.c:1701-1710`); then dispatch i+1's start stamp (EOP, written when the copy completes) and dispatch i+1, with no wait after the copy. Dispatch i+1 can never overlap dispatch i; its near-zero interval means it finished no later than the copy dispatch or unstamped work recorded between (draws are stamped 1 in 32). The order is the same in `draw.rs:4139-4165` and `5306-5355`. The draft says near zero means the dispatch "runs beside the one before it" (line 134). Log: 1,531 of 12,096 listed pipeline-report entries show a shortest of 0.0 µs.
- Wrong or unsupported parts: G's "overlap survived the stamps" read as overlap with the previous title dispatch; D's "harmless". Q's "same-tick writes" and "asynchronous TS event" are not needed to explain it.
- If addressed, the draft should: say that in this run no stamped dispatch could overlap the previous one, that near-zero intervals mean overlap with the resolve's copy dispatch, unstamped work or empty dispatches, and that the reading needs a run with the resolve deferred.

## 23

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: looking for any path that yields `end < start` or a reset value in a pair.
- Evidence: the code is as quoted (`rtstamps.rs:304, 317-319`). But both stamps are EOP writes on one queue in order (`radv_query.c:2667`), resolved together with a wait, slots read only for frames ≥ 3 old (`rtstamps.rs:281`), zeroed after reading (299-303), pairs with a zero word skipped or counted lost (292-297), and the ring of 131,072 pairs is read every ~4,096 pairs (`rtstamps.rs:271-273`), far before it wraps. Query resets are hoisted to list start (`command.c:7073-7083`). Exact zeros come from EOP events retiring in the same 10 ns tick, which are real.
- Wrong or unsupported parts: K and M's "out-of-order/reset pairs" entering `least`: no path produces them.

## 24

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: looking for a filter of zero-size dispatches before stamping.
- Evidence: `rtstamps.rs:317-323` updates `least` for every weight-1 pair and `counted`/`groups` only when `groups > 0`; `draw.rs:4156-4163` passes `x*y*z`, indirect passes 0 (`draw.rs:5345-5352`); `dispatch_now` (`draw.rs:4046-4100`) has no zero-size check. So an empty direct dispatch is stamped, reads as ~0, enters `least` and the mean, and is invisible in the groups column. How many there are is unknown.
- Wrong or unsupported parts: O's "common in GPU-driven culling" for this title is unverified.
- If addressed, the draft should: list empty dispatches as one reading of a near-zero shortest, and count zero-group dispatches in the next run.

## 25

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: checking whether any interval can start without the previous pair's drain.
- Evidence: as in 22, every stamped dispatch starts after a bottom-of-pipe wait and `INV_VMEM` (`radv_query.c:1701-1704`), with command buffers and push data in GTT (`nosam`, finding 18), and vkd3d emits push data at dispatch time after the start stamp. So "behind a barrier" and "behind the stamp's drain" give the same picture; partial overlap with the copy dispatch yields mid-range values too. Draft line 134 reads a long interval as "its whole latency … behind a barrier".
- Wrong or unsupported parts: G's "submission starvation" inside an interval (both stamps are in one list, recorded around the dispatch, `draw.rs:4139-4165`); G's "interleaved draw time" (the start stamp waits for earlier draws to complete).
- If addressed, the draft should: present the long/short reading as one interpretation and not assign µs costs to barrier latency from these intervals.

## 26

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: checking what `rtstamps` keeps per pipeline.
- Evidence: `Per` holds `dispatches`, `ticks`, `least`, `counted`, `groups` (`rtstamps.rs:77-87`); `line` prints ms, count, mean, least, groups (`rtstamps.rs:379-385`). With 22, 24 and 25, a min and a mean cannot tell empty, overlapped-with-copy and drained dispatches apart, and the draft's own open question ("does the same work take longer some of the time?", line 157) needs a distribution.
- Wrong or unsupported parts: none.
- If addressed, the draft should: extend the stamp report in the next diagnostics run with a per-pipeline histogram, zero-group counts and the preceding operation, along with the deferred resolve.

## 27

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: checking whether the draft names a timeline and whether one exists.
- Evidence: no mention of tiles, RGP or SQTT in the draft (`grep -i`). `host/tiles.rs` stamps every draw, dispatch, copy, barrier and more (`tiles.rs:25-42`) and resolves once per list at close (`tiles.rs:741-770`), giving a drain-free completion timeline; the deep dive lists it (`RESEARCH-PERF-DEEP-DIVE.md:797, 844-849`). Completion stamps alone show increments, not starts; only SQTT shows wave overlap.
- Wrong or unsupported parts: G's "settles this cheaply": tiles give a drain-free timeline but end-of-pipe stamps only, so overlap is still inferred.
- If addressed, the draft should: name a drain-free timeline (`VICTORY_CARD_TILES`) as the check on the stamp reading, and SQTT as the only direct view of overlap.

## 28

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: looking for any calibration of the stamp mechanism in the draft or the tests.
- Evidence: the floor is unstamped (`indirect.rs:3800-3877`), the title side stamped with a drain per pair (finding 1); B's variants (line 75) are all unstamped; §5 step 4 (line 114) adds an uncut list but no change to the resolve. Without a stamped floor or a deferred-resolve title run the two sides of the gap are measured differently.
- Wrong or unsupported parts: none.
- If addressed, the draft should: add as the first variant the floor run through the same `rtstamps` path (per-pair resolve, then deferred), and a title run with the resolve deferred to list close.

## 29

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: checking rows and variants for a barrier without a clamp dispatch.
- Evidence: rows 1–3 (draft lines 143-145, `indirect.rs:3815-3862`) and the variants (line 75) have none. In the mix, 830 × ~3 µs ≈ 2.5 of the 3 ms floor (line 150) rests on row 2, which bundles a clamp dispatch, two barrier groups and pipeline switches. The clamp's barrier is a legacy UAV barrier plus a buffer transition (`indirect.rs:571-575, 592-598`); title barriers are enhanced barrier groups (`waits.rs:36-71`).
- Wrong or unsupported parts: on the disagreement, neither D ("narrow") nor O ("may be heavier") is supported by a measurement; both barrier kinds' cost on this card is unknown.
- If addressed, the draft should: add a barrier-only variant (no clamp dispatch) with a title-shaped barrier, and one with an execution-only barrier.

## 30

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: checking how vkd3d runs the floor's indirect dispatch and whether a direct variant could change a decision.
- Evidence: premise holds: the floor is all `ExecuteIndirect` (line 139); of the listed small dispatches, 134 a frame take their size from a record (line 135). vkd3d turns a one-dispatch signature without count buffer into a plain `vkCmdDispatchIndirect` (`command.c:18947-18951, 19022-19037`); the extra is the CP's 12-byte argument fetch, and step 12 shows the parser waiting for data in 2.7 % of samples (`PERF-PLAN.md:219`). A direct variant can only lower the floor a little, which widens the gap without changing B's direction.
- Wrong or unsupported parts: M's "~961 … are indirect (`PERF-PLAN.md:299`)": that row counts executions "kept alone (dispatches and the like)", not indirect dispatches.

## 31

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: checking whether the draft's plan has a step that would catch non-additivity.
- Evidence: line 75 "one change at a time"; steps 4-5 read shaders and fix. If each single variant shows little, the plan has no way to tell "the stack's costs compound" from "the gap is in the title's shader content", which decides between B's two kinds of fix (line 78).
- Wrong or unsupported parts: M's exact combined recipe (64 dwords, 6 root views, 3-hop load, barrier every 3) is a proposal, not a measured title regime.
- If addressed, the draft should: add one combined variant shaped like the title's regime after the single-change ones.

## 32

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: checking whether a chain variant is in the draft and whether the chain is as described.
- Evidence: the chain exists as M describes (`crates/victory-shader/src/emit/lower.rs:11999-12057` record → table row → payload; `12077-12127` record → two hash probes into `records_places`). The draft already plans "loads that depend on each other" (line 75) next to "the indirection through descriptor records" (line 67) and step 4 reads translated shaders (line 77). The chain's shape is a parameter of that variant, not a missing one. A replay of real translated shaders would be stronger, but the draft's plan does not preclude it and no conclusion depends on adding it now.
- Wrong or unsupported parts: G's "has no variant for it".

## 33

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: checking whether two 1-D variants miss the product.
- Evidence: for a chain of dependent loads total latency ≈ depth × per-hop latency of the location; a depth variant and a location variant give both factors. A 2-D sweep tests non-linearity (caches), a refinement. Warm/cold cases are likewise refinements.
- Wrong or unsupported parts: O's "latency multiplies along the chain, so testing the two separately misses that".

## 34

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: reading the variant's wording.
- Evidence: line 75: "root constants and tables set before every dispatch as `State::bind` does" — the real binding set, which per the deep dive sets up to 64 dwords and re-sets root views (`RESEARCH-PERF-DEEP-DIVE.md:715-716`); line 68 names RADV's upload-buffer copy. A split by kind is a refinement once the variant shows a cost.
- Wrong or unsupported parts: none of the RADV facts; the premise that the variant would not take the upload path.

## 35

- Verdict: FALSE
- Confidence: high
- Tried to disprove by: asking whether feeding gaps can sit inside the measured 12.8 ms.
- Evidence: both stamps of a pair are recorded in the same list around the dispatch (`draw.rs:4139-4165`), so a gap between submissions cannot fall inside an interval; the gap is computed from those intervals (line 150). Step 15 also shows the sender waiting on the card 11.7 ms a frame (`PERF-PLAN.md:312`): the card is not starved.
- Wrong or unsupported parts: G's "part of the gap is in feeding".

## 36

- Verdict: FALSE
- Confidence: low
- Tried to disprove by: checking what the variant would decide and the open question it claims to answer.
- Evidence: the floor shader is `numthreads(1,1,1)` (`indirect.rs:774`); the title's thread counts and register use on this translator are not in the repo's measurements (VKtory's 120–144 VGPRs is another backend on RDNA4, `perf-spikes.md:487-488`). Open question 2 (line 158) asks how many groups the title asks for, which section 6 already answers (59 % one group, line 133); a group sweep does not answer that. Wave shape is plausible but no evidence makes it decision-changing ahead of the loads the draft already tests.
- Wrong or unsupported parts: Q's "answers open question 7 without the game".

## 37

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: checking what row 2 isolates.
- Evidence: row 2 switches between two pipelines and sets 6 root parameters behind two barrier groups (finding 5); it does not isolate pipeline or binding cost from barrier cost, and sets far less than `State::bind` (64 dwords plus root views, `RESEARCH-PERF-DEEP-DIVE.md:715-716`). The draft's variant does not say "two pipelines". Cycling many pipelines is a fair design detail (179 title pipelines), not evidence the variants will show little.
- Wrong or unsupported parts: O's "Already covered … will probably show little".

## 38

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: checking the harness and any results of it.
- Evidence: `bare_cost` (`indirect.rs:3896-4577`) has the variants K lists (`indirect.rs:4527-4558`) and times on the card (`indirect.rs:3884-3891`); no result of it on this card is recorded (`rg` over `docs`, `reports`, `local/run`). Which harness hosts the variants is an implementation choice; nothing the draft concludes changes.
- Wrong or unsupported parts: none of the facts.

## 39

- Verdict: FALSE
- Confidence: high
- Tried to disprove by: reading the proposed order.
- Evidence: line 112: "Option B's variants of the floor test (first steps 2 and 3). No game needed." Step 3 is the mesh test (line 76); both are in the same first item of the order.
- Wrong or unsupported parts: K and M's premise that mesh waits behind compute variants.

## 40

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: checking what moving the step rests on.
- Evidence: the move rests on 12b (unproven). Step 4 already reads three listed small pipelines (line 77). For one-group dispatches occupancy is not the limit (deep dive's caveat, `RESEARCH-PERF-DEEP-DIVE.md:879`); instruction count and VGPRs are a nice-to-have in that reading.
- Wrong or unsupported parts: none.

## 41

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: checking whether row 3 models the game's pass.
- Evidence: test pass: `CUSTOM`/`L0` write-back table, 4 groups, pre-barrier (finding 7); game pass: `UPLOAD` heap table (`host.rs:2000-2007, 6917-6945`; vkd3d may use ReBAR VRAM, `memory.c:808-817`), ~1.4 groups, no pre-wait on precise lists (`indirect.rs:51-59`). The 9 µs difference of rows 3 and 2 does not price the game's pass, and the table may already sit in VRAM. Step 15 cut passes from 174 to 116 with no drain-share change (`PERF-PLAN.md:306`).
- Wrong or unsupported parts: O's "about 1 to 1.5 ms a frame".

## 42

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: reading how the draft decides A.
- Evidence: line 61 includes "how often a draw follows a dispatch it can depend on", but §4 decides A by "Stretch lengths (one diagnostics run)" (line 102) and §5 says "A if the stretches are long" (line 115). Line 52 concedes the real figure "depends on the dependencies". A stretch that ends in an indirect-argument barrier feeds the next draws (`waits.rs:94-106` already detects such "finals").
- Wrong or unsupported parts: K's full dependency graph from barrier resources is not possible as the host stands (44).
- If addressed, the draft should: say long stretches are necessary, not sufficient, and have the counter report time-weighted stretch lengths and how each stretch ends (a barrier naming indirect arguments final, or not).

## 43

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: checking whether "median compute stretch" could mean a time-weighted median.
- Evidence: line 61: "If the median compute stretch is a handful of dispatches, this option is dead". A median over stretches counts each stretch once; many one-dispatch fix-ups can set it while a few long stretches hold most compute time. Nothing in the draft weights it by time.
- Wrong or unsupported parts: K's "alternating short compute and draw commands may still form two independent chains" is possible in principle but unmeasured.
- If addressed, the draft should: replace the median rule with a time-weighted one (share of compute time in stretches of N or more dispatches).

## 44

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: reading what `Asked::of` reads.
- Evidence: `waits.rs:36-71` reads only the 16-byte `Scope` of each barrier (strides 16/64/40) and never the resource pointer; step 13's tracker was stage-level (`PERF-PLAN.md:233, 252`). "A dispatch it can depend on" (line 61) cannot be counted from that.
- Wrong or unsupported parts: none.
- If addressed, the draft should: say how dependence is counted: a stated stage-level proxy (dispatch then draw with a barrier naming compute → draw between), or resource identities read from the barriers.

## 45

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: checking how a cross-queue dependency is resolved on amdgpu kernel queues.
- Evidence: Linux `drivers/gpu/drm/scheduler/sched_entity.c` (master, read online), `drm_sched_entity_add_dependency_cb`: a fence from the same scheduler only waits for "scheduled"; from another scheduler (gfx vs compute ring) the job waits for the fence's completion via `dma_fence_add_callback(..., drm_sched_entity_wakeup)`, a CPU-side wake-up in the kernel. That is the "kernel round trip" the draft names (line 55). The figure "tens to hundreds of microseconds" has no source in the draft, but the mechanism is stated and right.
- Wrong or unsupported parts: K and G's "done on the card … does not need a CPU wait"; M's RADV preamble cost not checked. The kernel source I read is current master, not the 7.3.5 build.

## 46

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: checking whether the title's compute queue is mapped to a host compute queue.
- Evidence: `queue.rs:766-773`: the title's compute queue is `{COMPUTE, 0, pipe 1, queue 0}`; `queue.rs:277-282`: "the title's compute queue waits for the depth the graphics queue draws". `queue/behind.rs:10-11`: "one line for all queues, kept in the order of the title's calls"; the host creates one `D3D12_COMMAND_LIST_TYPE_DIRECT` queue for title work (`host.rs:856-859`; other compute queues only in `host/awake.rs:94-95` and `host/node_test.rs:157-158`), and submits flights on it (`host.rs:4163`). So the title's own async compute runs on the host's one direct queue. The draft's option A (lines 46-61) does not mention any of this.
- Wrong or unsupported parts: O's "the ~2,650 dispatches in the direct lists are the ones the title's authors kept on the graphics queue" (the stamps cover every title list, the compute queue's included); O's "check from the kernel trace that the existing compute-queue work overlaps the graphics ring" (the code already says it cannot: one host queue); "the compute rings in the step 3 trace fit that" (those are not the title's queue).
- If addressed, the draft should: say the title already splits compute onto its own queue ordered by fences, and the host serializes it onto one direct queue; the cheapest first form of option A is to give that queue a host compute queue, before splitting the graphics queue's dispatches.

## 47

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: weighing the evidence for "likely about 0".
- Evidence: line 52 already says "could be near zero" and the range starts at 0 (line 102); A's only scheduled step is a counter in a run needed anyway (line 114). Finding 46 shows a cheaper form of A exists that uses the title's own fences. Other projects lacking a second queue is not evidence of zero gain. ReVIctory's "measured and not worth it" not checked.
- Wrong or unsupported parts: O's "likely about 0".

## 48

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: checking the run noise the plan itself states.
- Evidence: step 2: 4–7 % "close to the noise of a 2-minute run" (`PERF-PLAN.md:56`); step 6: "2 to 7 % that is within the noise of one run" (`PERF-PLAN.md:132`); steps 14/15 against a baseline that moved 2–3 ms (`PERF-PLAN.md:307`). The heading (line 20) says "Ruled out" with "(no gain within what one run can show)", and line 42 builds "That is used up" on it.
- Wrong or unsupported parts: none.
- If addressed, the draft should: head the table "Not shown by one run each (bounded, not ruled out)" and give each row its bound.

## 49

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: checking what steps 2 and 6 tested and what stays untested.
- Evidence: step 2 tested main's page moves (27.2 vs 25.3 fps at 8–10k draws, `PERF-PLAN.md:56`); step 6 a VRAM copy of the records only (26.2 vs 24.5 at 10–12k, `PERF-PLAN.md:132`); step 9 (committed GPU heaps, ≥ 2.3 GB) is unticked (`PERF-PLAN.md:150-156`); `nosam` placement never varied (18). VKtory: title memory in GTT write-combined 121 ms (+11 %) (`local/research/VKtory/docs/learnings/memory-placement.md:146`).
- Wrong or unsupported parts: K's XaviFortes benchmark and O's "+16–21 %" not checked. G and O's "gains of 2–7 %" are measured differences within noise, not established gains.
- If addressed, the draft should: move memory placement from "ruled out" to "bounded by one run each", and let B's memory variants decide it.

## 50

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: asking whether a correct tracker could have found more to remove.
- Evidence: step 13's counts: skipped because nothing that stores ran: 1.5 a frame; narrowed groups saved nothing because no draw was pending; drain share 34.9 vs 35.6 % (`PERF-PLAN.md:240-248`). Missed writers make the tracker skip or narrow too much (hence the flicker), so a correct tracker finds at most this little. The one untested part is dispatches that store nothing (`PERF-PLAN.md:246`), which the plan calls unusual. The stage-level idea is refuted by its own counts; resource-level tracking is a different idea and not on the row.
- Wrong or unsupported parts: G and Q's "not a refutation"; M's `VICTORY_WAR_BARRIERS` is a different idea (execution-only barriers), not this row.

## 51

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: looking for measures in those steps that do not depend on the frame-time baseline.
- Evidence: step 14 frame time 35.4 ms against 33.8 ms on the old driver, the first run on the rebuilt Mesa (`PERF-PLAN.md:266`); step 15 36.6 ms, three switches at once (`PERF-PLAN.md:280-307`). Baseline-independent measures exist (step 14: L2 kept across 95 % of barriers, drain share 33.8 %; step 15: 116 passes, drain share 33.9 %) but bound only the mechanism, not a 1–2 ms frame-time gain. §5 says no new number can be compared with an old one (line 113); the table (lines 26-28) does not carry it.
- Wrong or unsupported parts: none.
- If addressed, the draft should: mark the frame-time results of steps 14 and 15 inconclusive until the control run; keep the join count (0 of 7,516) as settled.

## 52

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: checking which items between the pieces are done.
- Evidence: steps 7, 8, 9 all unticked (`PERF-PLAN.md:138-156`); step 15 lists "Lighter waits around our own placed buffer copies (step 8) … Still open" and a `VICTORY_LATE_MOST` A/B (`PERF-PLAN.md:311-312`); the deep dive's step 7 rework (edits once per frame, 0.5–2 ms) is open (`PERF-PLAN.md:85`). VKtory measured −2.0 ms GPU from not re-recording unchanged dynamic state (`local/research/VKtory/docs/learnings/gpu-time.md:28`).
- Wrong or unsupported parts: M's "25 to 64 placed copies" (in-play lines give 25 to 32, `PERF-PLAN.md:311`); ReVIctory's 0.85–1.34 ms and PedroRBC's `BIND_FILTER` not checked.
- If addressed, the draft should: replace "That is used up" with what was tried and what stays open (steps 7–9, copy barriers, one submission per flight, `LATE_MOST`), and list those in section 4 with their estimates.

## 53

- Verdict: TRUE
- Confidence: low
- Tried to disprove by: looking for context rolls in the draft and for what would reduce them.
- Evidence: step 12: `GFX_CNTX_NOT_AVAIL_TO_ME` 7.5 % of samples (`PERF-PLAN.md:217, 225`); no mention in the draft (`grep -i "context roll"`). The deep dive's `ctxroll` trace is a CPU-only measurement (`RESEARCH-PERF-DEEP-DIVE.md:798`). 7.5 % is an upper bound like the drain share.
- Wrong or unsupported parts: Q's "B's state-skipping reduces rolls": root constants and views are SH registers, which "do not roll the context" (`RESEARCH-PERF-DEEP-DIVE.md:722`); rolls come from pipeline/context state and render-pass restarts.
- If addressed, the draft should: name context rolls (7.5 % of samples) as a measured, untargeted cost and the `ctxroll` trace as its cheap measurement.

## 54

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: checking the clamp code and whether `[x,0,0]` is a valid record for this title.
- Evidence: `indirect/batch.rs:131-134` and `indirect.rs:155`: `min(record[1], 1u)`, `min(record[2], 1u)`, so y or z of 0 stays 0 and the draw runs no group; the direct path already runs `DispatchMesh(x.min(65_535), 1, 1)` (`draw.rs:4847`). VKtory, same title: "[1593, 0, 0] is a filled record … Before 2026-11-29 y and z were min(y, 1), min(z, 1), so a record with y or z 0 ran no group at all … the mangrove bank, the sea of the boat intro and their shadows were never drawn" (`local/research/VKtory/greenfield/vkback/shaders/clamp.comp:11-16`); 136 such records in one frame, fix verified (`docs/learnings/shore-jar.md:7-14`). The draft calls it something the deep dive "suspects" under "F: no frame rate" (lines 96, 107).
- Wrong or unsupported parts: G's "every dropped draw was clamped and dispatched for nothing" as a perf item (fixing adds work); the link to the `dropped` figure (55).
- If addressed, the draft should: take the mesh-record rule out of F as its own early item (run such records as `(x, 1, 1)` as the direct path does, after counting them), done before the control run so later frame times are of the complete scene.

## 55

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: finding every increment of `DROPPED`.
- Evidence: `DROPPED.fetch_add` only at host-side refusals: skipped/builder/no host pipeline/unbound dispatches (`draw.rs:4051-4090`) and draws whose host path did not run (`draw.rs:4857, 5078, 5184`). The clamp zeroes records on the card (`batch.rs:131-134`), after which `ExecuteIndirect` still runs; nothing counts that on the CPU. The draft joins the two in one paragraph (line 96), as does the deep dive (`RESEARCH-PERF-DEEP-DIVE.md:41`).
- Wrong or unsupported parts: G's "testable by counting the dropped figure"; D's "consistent with the frame line's 145–215".
- If addressed, the draft should: separate the two: `dropped` counts draws the host refuses; clamp-zeroed mesh records are not in it and need their own count.

## 56

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: checking what "skip state that did not change" needs.
- Evidence: line 78 and line 68 refer to root constants and views re-set per draw "not compared with the last values" — a diff of root parameters per list. Step 13's tracker recorded which stages wrote since the last wait (`PERF-PLAN.md:233`); the two are unrelated. The relevant hazard of skipping re-sets is shadow-copy refresh at set time (step 15 risk, `PERF-PLAN.md:317`), not writer tracking.
- Wrong or unsupported parts: Q's "inherits the same tracker debt".

## 57

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: checking whether the console profile exists and how option D is phrased.
- Evidence: `README.md:35` "`CONSOLE=series-s` | Series S profile"; `run.sh:66` defaults `--console "${CONSOLE:-series-x}"`; `run.conf:25` `CONSOLE=series-x`. Draft line 88: "To check: whether such a setting exists in the title's menu". BuildWatch scores "using the same Xbox Series X profile" (buildwatch.online, "How Scoring Works"), so D would not move that score.
- Wrong or unsupported parts: that Series S lowers draws on this host is unmeasured; Q's "highest-certainty gain"; "should come early" (the draft already allows D at any point, line 115). G's Lciarallo figure, VIctory-AMD's and PedroRBC's findings not checked.
- If addressed, the draft should: name `CONSOLE=series-s` as option D's first try, read with the `draws` counter, and say BuildWatch scores the Series X profile.

## 58

- Verdict (a): FALSE
- Confidence (a): medium
- Verdict (b): FALSE
- Confidence (b): medium
- Tried to disprove by: (a) reading how the draft labels E; (b) running `git log -S` on `run.sh`.
- Evidence: (a) line 92 "with no change to how the title's frame is made"; line 106 "Shown frames, not real ones". BuildWatch tests "with … frame generation disabled" (buildwatch.online). The draft already keeps E apart in substance. (b) `git log -S DISABLE_LSFGVK -- run.sh` and `-S FSR_FG_WATERMARK` → only `2773fdf` (lobomfz, 2026-11-29, "some offline mining"), the same commit that added `nosam` (`git show 2773fdf -- run.sh`); `3d99785:run.sh` has neither. No reason is written, but history tells who added it, when, and with what.
- Wrong or unsupported parts: G and M's "in the initial commit" / "since the squashed initial import (`3d99785`)".

## 59

- Verdict: FALSE
- Confidence: high
- Tried to disprove by: checking whether step 2 of the order produces game numbers that need the control.
- Evidence: line 112: "Option B's variants of the floor test … No game needed"; line 113: the control gates comparing new game numbers with old ones. Nothing before step 3 compares a game number with the pre-rebuild baselines.
- Wrong or unsupported parts: the premise that the variants depend on the control run.

## 60

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: checking when VKtory's capture was taken relative to its clamp fix.
- Evidence: `local/research/VKtory/docs/learnings/perf-spikes.md:478-484`: the RGP capture ("a long chain of small `vkCmdDrawMeshTasksIndirectEXT` … one at a time") is of "main 9fa32428", where every ExecuteIndirect recorded "clamp dispatch -> CS-to-indirect barrier -> end of render pass -> … a full graphics drain". The fix 507d892c (clamps into epoch prologues) took GPU ms per present from 61.9/60.6 to 34.4/35.6, after which the frame was "renderer-CPU-bound" (`perf-spikes.md:509-523`). The draft cites the capture as showing "the same picture as ours" (line 84) without saying it predates that fix.
- Wrong or unsupported parts: none of the figures; D and M are right that this tree already batches clamps (`indirect/batch.rs`), so option C's "not proposed" stands.
- If addressed, the draft should: say VKtory's capture predates its clamp fix, which cut its GPU time by 27 ms by removing the serialization around clamps, and that its bottleneck then moved to the CPU; keep C not proposed.

## 61

- Verdict: FALSE
- Confidence: medium
- Tried to disprove by: checking whether this tree already has translator-side ALU work.
- Evidence: `crates/victory-shader/src/emit/bitcode/opt.rs:39-71`: dead code, folding, reuse, facts and load passes, `DEFAULT = ALL & !WIDE`, on unless `VICTORY_SHADER_OPT` says otherwise (`emit/mod.rs:196-212`); `VICTORY_RDNA_FLOAT` writes the legacy multiply as one host operation on RDNA hosts, all bits on when unset, measured 18.4 → 17.6 ms on an RX 7900 XTX (`emit/mod.rs:214-231`, `lower.rs:6023-6026`). The levers the reviews cite already ship here. The draft's B names "what the translator adds to each shader" (line 67).
- Wrong or unsupported parts: myokex's 43 % / 20 ms and ReVIctory's 759k / 1.46 ms not checked.

## 62

- Verdict: TRUE
- Confidence: low
- Tried to disprove by: checking the README claim and whether this branch already contains upstream.
- Evidence: `git show 3d99785:README.md:11-12`: "About 44 fps at 1080p (Series X profile, ray tracing off) on the one machine tested: Ryzen 9 5950X, 32 GB, RX 9070 XT"; kept after `2773fdf`. `origin/main` (lobomfz/VIctory-xmem) is an ancestor of `perf` (33 commits ahead). The draft has no run reconciling 44 fps there with ~27 fps here. Different card and resolution explain an unknown share.
- Wrong or unsupported parts: ReVIctory's 10.84 ms in 2,947 commands not checked. Q's "Upstream is ~1 fps in the world" refers to `Marvisak/VIctory` (`local/research/VIctory-upstream/README.md:25-26`), not this repo's origin.
- If addressed, the draft should: add one run of `origin/main` (and of `3d99785`, before `nosam`) at the README's settings on this card, to tell card differences from branch or driver losses.

## 63

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: looking for a target in the draft and checking the bar and the worst-frame figures.
- Evidence: no target in the draft (`grep -i "30 fps\|target"`: none). BuildWatch: "We need a stable 30 FPS experience without constant frame drops"; scoring with the Series X profile and frame generation off (buildwatch.online). PERF-PLAN results: worst 10 % at 23.3, 23.9, 24.4 fps (`PERF-PLAN.md:346-348`), i.e. 41–43 ms against 33.3 ms.
- Wrong or unsupported parts: D and M's "only ~4–5 ms": that closes the mean, not "stable"; the worst-10 % frames need about 8–10 ms. D's "the ~10 ms gap is literally the difference between 27 fps and stable 30".
- If addressed, the draft should: state the target (stable 30 fps: worst frames at 33.3 ms) and what it needs from today's 35–40 ms mean and 41–43 ms worst-10 %, and weigh the options against it.

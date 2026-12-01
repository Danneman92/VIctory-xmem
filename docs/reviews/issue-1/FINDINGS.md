# Review findings on `DRAFT-ARCHITECTURE-PERF.md`, merged

Source: the six reviews in <https://github.com/Tim-van-Oudheusden/VIctory-xmem/issues/1>, all against the draft at commit `08b1ab1`.

This file collects every finding. Where several reviews made the same point it appears once, with what each review said kept under it. Nothing is judged here: a finding listed below is a claim by a reviewer, not a fact.

## Reviews

| Key | Model | Verdict | Stated confidence |
|---|---|---|---|
| K | Kimi K3.1 Pro (`opencode-go/kimi-k3.1-pro`) | Request changes | 90 % |
| G | GLM-5.3 (`opencode-go/glm-5.3`) | Accept with revisions | 0.75 |
| D | DeepSeek v4 Pro (`opencode-go/deepseek-v4-pro`) | Sound, two amendments | 80 % |
| Q | Qwen4 Max (`opencode-go/qwen4-max`) | Accept with revisions | about 0.8 |
| O | Claude Opus 5.5 (`anthropic/claude-opus-5-5`) | Revise sections 6 and 5 before option B | 80 % on method, 50 % on the corrected gap |
| M | Gemini-4-argon (`opencode-go/gemini-4-argon`) | Accept with revisions | 88 % |

## How to read a finding

- **Draft**: the place in `docs/DRAFT-ARCHITECTURE-PERF.md` the finding is about (line numbers of the draft at `08b1ab1`).
- **Claim to judge**: the one statement a verdict is given on.
- **Who said what**: each review's own version, with its evidence and citations as given. Citations are the reviewers' and are unchecked here.
- **Asked change**: what the reviews want done to the draft.
- **Reviews disagree**: where reviews contradict each other on this point.

Index:

| Part | Findings |
|---|---|
| A. The central claim (sections 1 and 6) | 1 to 20 |
| B. How the intervals are read | 21 to 27 |
| C. Option B | 28 to 41 |
| D. Option A | 42 to 47 |
| E. The ruled-out table and section 2 | 48 to 53 |
| F. Ranking, missing options, order | 54 to 63 |

---

## A. The central claim (sections 1 and 6)

### 1. The stamps resolve after every dispatch, and that drain inflates the title's side of the gap

- **Draft**: section 6, lines 119, 133, 134, 150; the "about 10 ms" in lines 71, 103, 112.
- **Claim to judge**: `rtstamps::after_weighted` records a `ResolveQueryData` after every stamped dispatch; through vkd3d-proton and RADV that is a wait for end of pipe after each one; the floor test carries no such stamps; so the 12.8 ms is measured under a serialization the floor side does not have, and "about 10 ms" is an upper bound, not a like-for-like gap.
- **Who said what**:
  - D: `after_weighted` does `EndQuery` then at once `ResolveQueryData` for every pair. The deep dive (section 5, solution 2) says the resolve carries `VK_QUERY_RESULT_WAIT_BIT`, so each pair adds a bottom-of-pipe drain that serializes the dispatches after the second stamp. The floor test is timed on the CPU over the whole submission, with no stamps. "The '10 ms' includes instrumentation drain, not just real work." Calls it "the one the draft doesn't name".
  - Q: same code (`rtstamps.rs` lines 248 to 258). Quotes the deep dive: section 5 finding 5 ("the existing timestamp switches insert a full drain per measured pair, which skews them"), the caveat on safe measurement 1 ("sums are upper bounds and good for ranking"), and solution 2 (resolve once per list, as `host/tiles.rs` does). Says the fix is not in the code at `08b1ab1`. Calls the 12.8 ms "a serialized upper bound, not the normal-frame cost". Gives the diagnostics slowdown as 25 against 27 fps.
  - O: traces the chain: `rtstamps.rs:249-257`; vkd3d-proton turns the resolve into `vkCmdCopyQueryPoolResults(..., VK_QUERY_RESULT_WAIT_BIT)` (`libs/vkd3d/command.c` about line 17912 at `71cae09`), timestamps go through `vkCmdWriteTimestamp2(ALL_COMMANDS)` (about 17788); in RADV 26.3.1 the wait bit on a timestamp copy adds `AC_BARRIER_SYNC_BOTTOM_OF_PIPE`, a full drain, plus `INV_VMEM`, then a meta compute dispatch (`radv_query.c:1700-1706`, `get_query_flush_bits` at 39-56). Concludes that **every** one of the about 2,650 stamped dispatches is followed by a drain and a cache invalidate and the next starts on an empty card with cold vector caches, so "in that run all ~2,600 were serialized" and the draft's model of 830 waiting and 1,800 overlapped "does not describe the run the 12.8 ms came from". Adds that the 18 against 27 fps of step 11 is the cost of those drains (about 17 ms of the about 55 ms instrumented frame lies outside every interval), and that VKtory saw the same with its own marks: 40.8 ms in marked spans against 33.5 ms unmarked (`docs/learnings/gpu-time.md`).
  - M: `rtstamps.rs:248-258`; the deep dive lines 764 and 820 to 826, vkd3d-proton `command.c:17904-17913`, RADV `radv_query.c:39-56, 1700-1716`. About 2,650 extra bottom-of-pipe waits a frame, which explains the drop from about 27 fps to 18 fps. The resolve sits after the end stamp, but waiting for dispatch i before dispatch i+1 runs "prevents dispatch i+1 from hiding its command-processor fetch, state setup, and initial memory latency under dispatch i's tail". `batch_costs` (`indirect.rs:3800-3877`) records no stamps or resolves.
  - G: "The measured side may be inflated": every dispatch was stamped in a run at 18 fps against 25 to 27 normal; "the stamps add drains"; if stamping forces serialization the unstamped frame does not have, part of the 12.8 ms is measurement-induced. "The near-zero shortest intervals show overlap survived the stamps, but the means are suspect."
  - K: "The timestamp instrumentation changing the overlap being measured" (listed as an alternative reading); "the same log explicitly says timestamps slowed the diagnostics run by adding stalls".
- **Asked change**: resolve once per list at close, as `host/tiles.rs` does (D, Q, O, M), then measure section 6 again before treating 10 ms as a target; until then label the number an upper bound with this bias named.
- **Reviews disagree**: G reads the near-zero intervals as proof that overlap survived the stamps. Q and O say overlap between two consecutive stamped dispatches is impossible under a drain per pair (see finding 22). Q gives the slowdown as 25 against 27 fps; G, K, O and M give 18 against about 27.

### 2. "The sum is about the length of the frame, so the pieces run in a row" compares two different runs

- **Draft**: section 1, lines 7 to 16.
- **Claim to judge**: the table's figures come from the stamped diagnostics run of step 11 (18 fps, about 55.6 ms a frame), but the table is introduced under "about 27 fps" and its sum (about 39.5 ms) is compared with the frame of a normal run (about 37 ms); that closeness does not show serialization in the normal frame.
- **Who said what**:
  - K: 18.9 + 15.4 + 3.9 + 1.25 is about 39.45 ms, but the diagnostics run was at 18 fps, about 55.6 ms a frame. "The draft instead compares the 39.45 ms sum with an approximately 37 ms frame from another normal run." About 16 ms of the instrumented frame is unexplained by the listed work. "The status-register evidence independently supports serialization and low occupancy, so the broader diagnosis remains plausible. The timestamp-sum coincidence is simply not proof of it."
  - G: section 1's table "presents the 18.9 ms / 2,860-dispatch figures under 'about 27 fps' without noting they come from the 18 fps stamped run".
  - O: step 11's "the stamped sum (38 ms) is about the normal frame (37 ms), so the card runs the pieces in a row" compares numbers from two runs and does not show serialization.
  - M: "a table mix-up in §1": lines 9 to 14 are introduced under "about 27 fps" (37 ms) but come from step 11's 18 fps (55.6 ms) run; the coincidence of the sum with a normal frame "is partly coincidence because ~16 ms of the stamped 55.6 ms frame was instrumentation overhead".
  - Q: the claim of little overlap "rests on stamped-sum ≈ frame-time, but that equality is partly the stamps imposing serialization. Normal-frame overlap is bounded by step 12's drain share (35.6 % `ME_WAITING_ON_PARTIAL_FLUSH`), not by the stamp sum."
- **Asked change**: say which run the table is from; drop or weaken "the sum is about the length of the frame, so …"; rest the serialization claim on the status-register samples of step 12 instead.

### 3. Section 1's table and section 6's totals are different runs, and the draft does not say so

- **Draft**: lines 11 to 13 (2,860 dispatches, 18.9 ms; 8,150 mesh draws, 15.4 ms) against line 119 (2,650, 18.4 ms; 6,377, 13.2 ms).
- **Claim to judge**: the two sets of figures come from different runs and the draft never states that.
- **Who said what**:
  - G (smaller points): "§1's table (2,860 dispatches / 18.9 ms) and §6 (2,650 / 18.4) are different runs; the draft never says so."
- **Asked change**: name the run behind each set.

### 4. Floor row 1 (0.2 microseconds) is not "nothing between the dispatches", and it is a throughput figure

- **Draft**: lines 143, 149, 150.
- **Claim to judge**: row 1 amortizes a clamp pass (with its barriers) over every 48 dispatches, sets root signature, pipeline and view only once per 48, and measures the sustained rate of a pipelined stream; it is not the latency of one isolated dispatch.
- **Who said what**:
  - K: "The approximately 0.2 µs case amortizes one batched clamp over 48 indirect dispatches."
  - D: "The floor's '0.2 µs, nothing between' isn't barrier-free. `batch::record` emits a UAV barrier + `COMMON→UNORDERED_ACCESS` transition before the clamp dispatch and an `UNORDERED_ACCESS→INDIRECT_ARGUMENT` transition after, and run 48 puts that pass in every 48 dispatches." So the floor is a slight over-estimate of an empty floor, which pushes the true floor down, partly offsetting finding 1.
  - Q: 0.48 ms for 2,355 dispatches is "a sustained pipelined rate (48 dispatches between clamps, one pipeline, no state changes, CPU wall over `submit_and_wait`), not the isolated latency of one dispatch".
  - M: row 1 "skips `SetComputeRootSignature`, `SetPipelineState`, and `SetComputeRootUnorderedAccessView` on 47 of every 48 dispatches (`if run == 0 || i % run == 0`, lines 3858–3862)".
- **Asked change**: describe the row as what it is.

### 5. Floor row 2 (2.9 microseconds) is two dispatches, two pipeline switches, root bindings and two barrier groups

- **Draft**: lines 144, 149, 150 ("about 3 with a second small dispatch and a barrier in front of it").
- **Claim to judge**: one iteration of row 2 holds a clamp dispatch and a worker dispatch, a pipeline and root-signature switch each way, several root parameters set, and barriers before and after the clamp; so 2.9 microseconds is not the cost of one trivial dispatch behind one barrier, and a serialized dispatch with its binding changes costs about half of it.
- **Who said what**:
  - K: the 2.9 µs case "includes a single-record clamp dispatch, barrier, indirect dispatch, associated state setup, and the worker's atomic—not merely 'a trivial dispatch behind a barrier'".
  - G: "The 2.9 µs floor element bundles a clamp dispatch and a barrier."
  - O: "Each iteration is two barrier groups, two pipeline switches (clamp ↔ worker), two dispatches, and six root parameters set (`indirect.rs:569-601`, `3858-3863`). That is ~1.45 µs per serialized dispatch, binding changes included."
  - M: row 2 calls `record_clamp_as` (`indirect.rs:3825-3834`) before every dispatch: a legacy `ResourceBarrier` (`uav_barrier()` plus `COMMON → UNORDERED_ACCESS`), `clamp.root`, `clamp.pso`, 6 root constants and 4 root views, `Dispatch(1, 1, 1)` of `indirect::SOURCE`, `UNORDERED_ACCESS → INDIRECT_ARGUMENT`, then `worker.root`, `worker.pso` and `hits_gpu` before `ExecuteIndirect`. "2.9 µs measures two compute dispatches, two PSO/root-signature switches, root bindings, and two barriers."
- **Asked change**: describe the row as what it is; do not use 2.9 µs as "one dispatch behind a barrier" in the mix.
- **Reviews disagree**: on the count of root parameters (O: six root parameters; M: 6 root constants and 4 root views).

### 6. The floor test's worker shader is not empty

- **Draft**: lines 69 ("an empty dispatch"), 139, 152 ("a trivial shader").
- **Claim to judge**: the worker performs an `InterlockedAdd` on one shared word, so it is not an empty shader.
- **Who said what**:
  - K: "The worker performs `InterlockedAdd` on the same address, so it is not literally empty."
  - M: `WORKER_CS` (`indirect.rs:770-779`) "executes `hits.InterlockedAdd(0, 1, prev)` on the same UAV word".
- **Asked change**: say what the worker does.

### 7. Floor row 3 (12 microseconds) changes several things at once and differs from the batch pass in the game

- **Draft**: lines 145, 153.
- **Claim to judge**: row 3 differs from row 2 in clamp implementation, bindings, table memory and batching at the same time, and its batch pass is heavier than the one the game records (four full thread groups, a barrier before and after, a job table read from system memory); so its 12 microseconds cannot be put down to "binds more and reads its input from memory shared with the CPU".
- **Who said what**:
  - K: "The third configuration changes the clamp implementation, bindings, table memory, and batching together. Its 12 µs result is a useful lead, but cannot attribute the increase to shared-memory reads or extra root views independently."
  - M: row 3 calls `batch::record` (`indirect.rs:3837-3844`, `indirect/batch.rs:358-376`) with `dispatch: None` before every dispatch. "Unlike in-game `open_batch` (`indirect.rs:721-730`)—which uses `Around::Named(precise, 0)` (no pre-barrier) and an indirect dispatch averaging 1.6 groups across 116–172 passes/frame—`batch::record` in the test emits a pre-barrier, dispatches `JOBS.div_ceil(64) = 4` full workgroups (256 threads) (`batch.rs:414`) reading `jobs` from `WRITE_BACK` `L0` system RAM, and emits a post-barrier before every worker dispatch." It "confounds batch size (4 groups vs. 1), dual legacy barriers, root views, and `L0` memory reads in a single jump".
- **Asked change**: keep row 3 as a lead only; do not read it as evidence for one cause.
- **Reviews disagree**: O (finding 41) and D (finding 17) both build conclusions on row 3 that M's reading would undercut.

### 8. The floor mix assigns about 830 waits to the small dispatches without evidence for it

- **Draft**: line 150 ("about one waiting barrier per three dispatches (about 830 waits for about 2,600 small dispatches)").
- **Claim to judge**: the about 830 waits of step 13 are counted over the whole frame (compute and draw waits, large dispatches and mesh draws included); nothing measured says they sit one per three small dispatches.
- **Who said what**:
  - K: "the calculation assumes roughly 830 waiting barriers map onto the small-dispatch stream in the same shape as the synthetic clamp-plus-barrier case. The documented counts do not establish that joint distribution. Total barrier counts include different sources, destinations, and merged barriers; they cannot simply be assigned one per three small dispatches."
  - M: "Step 13's ~830 waits (~660 compute + ~169 draw waits) span the entire frame (including the 44 large dispatches and 6,377–8,150 mesh draws), not just the small-compute subset."
  - G: confirms where the number is from ("830 waits (step 13: ~660 compute + ~169 draw waits)") and says the arithmetic checks out; raises no objection to the assignment.
  - G (finding 22): the count of truly serialized steps "can't be recovered from interval distributions alone".
- **Asked change**: state the assignment as an assumption, or measure it.

### 9. The floor mix charges a clamp dispatch for every wait, but the title has only 116 to 174 clamp passes a frame

- **Draft**: line 150.
- **Claim to judge**: using row 2 (a clamp dispatch plus barriers before every dispatch) for all about 830 waits over-states the floor, because only 116 to 174 clamp passes a frame exist; this error makes the gap look smaller, not larger.
- **Who said what**:
  - Q: "the 2.9 µs row charges a clamp dispatch + barrier before every dispatch, but the title has only ~116–174 clamp passes/frame, not ~830. So the floor mix over-attributes clamp cost (understates the gap) while stamp inflation overstates it. Net ambiguous."
- **Asked change**: name both biases next to the number.

### 10. The floor mix prices about 1,800 dispatches at 0.2 microseconds although the title changes bindings and pipeline before most of them

- **Draft**: lines 150, 152; headline uses in lines 71, 103, 112.
- **Claim to judge**: the 0.2 microsecond element holds only for dispatches with no state change between them; the title's dispatches mostly follow a binding or pipeline change; so the floor of the title's own mix is above 3 ms and 10 ms is the upper edge of the gap; the draft gives this as a caveat in section 6 but states "about 10 ms" without the bound elsewhere.
- **Who said what**:
  - G: "The floor model omits the title's dominant regime." 4,458 of 7,516 indirect executions follow a binding change and 1,710 a pipeline change (step 15); step 12 shows context rolls holding the engine 7.5 % of samples. "The true floor of the title's actual mix is higher than 3 ms, and 10 ms is the upper edge of the gap. The draft carries this as a caveat but then headlines 'about 10 ms' in §1, §3B, and the §4 table without the bound."
  - Q: the mix "applies it to ~1,800 no-barrier title dispatches that still change bindings (4,458/7,516) and pipeline (1,710/7,516) — the draft acknowledges this".
  - M: "Almost no title dispatch runs in the 0.2 µs back-to-back regime."
- **Asked change**: carry the bound wherever the number appears.

### 11. "Above the floor" is not "available": the number should be worded as a ceiling

- **Draft**: lines 71, 103, 112, 150.
- **Claim to judge**: the gap between the title's small dispatches and a synthetic floor still contains the title's real shader work, its loads and its needed dependencies; the draft's wording ("a measured gap behind it", "up to about 10 ms") lets it be read as recoverable time, and the evidence supports only a ceiling.
- **Who said what**:
  - K: correct wording: "Small title dispatches cost about 10 ms more in aggregate than a synthetic lower-bound workload under an assumed barrier distribution." Incorrect implication: "About 10 ms is available to optimization." "The recoverable amount could be substantial or close to zero." Closing: the strongest conclusion is "not '10 ms has been found'", the floor is "a useful experimental starting point, not a measured frame-time prize".
  - G: "the honest statement is 'a real gap of roughly 5–10 ms', not 'about 10 ms'"; "Both directions are live; the number is not settled."
  - D: "a valid upper bound"; "at most ~10 ms, possibly less"; "still safe as a ceiling, which is all Option B really needs to justify itself".
  - Q: "Directionally plausible as an order-of-magnitude motivator; not a budget." "Keep the number labelled [inference] with both biases named."
  - O: "The real gap is probably 5 to 9 ms."
  - M: "10 ms is a ceiling on the gap, not a like-for-like measurement of recoverable frame time"; "an uncalibrated upper bound rather than established recoverable headroom".
- **Asked change**: reword every use; give a range or a ceiling.

### 12. With the draft's own numbers and every small dispatch serialized, the gap is 5 to 9 ms and sits in the 118 listed small pipelines

- **Draft**: lines 123, 130, 150; option B step 4 (line 77).
- **Claim to judge**: (a) comparing like with like gives a gap between 5.3 and 10 ms depending on the floor element used; (b) the about 1,634 dispatches below the cut average about 3.2 microseconds, already at the serialized floor, so most of the gap (5 to 6 ms) is in the 976 listed small dispatches at 7.9 microseconds.
- **Who said what**:
  - O: table: floor per serialized small dispatch of the draft's mix gives 2.8 ms for about 2,600 and a gap of 10.0 ms; 1.45 µs (half of row 2) gives 3.8 ms and 9.0 ms; 2.9 µs (whole row 2) gives 7.5 ms and 5.3 ms. "The ~1,634 dispatches below the cut average 5.3 ms / 1,634 ≈ 3.2 µs, already at the serialized floor. The listed small group (976 dispatches at 7.9 µs, 7.7 ms) holds roughly 5 to 6 ms of the gap. So the gap sits in a bounded set of pipelines, which makes B step 4 (read those shaders) more valuable and moves it up."
- **Asked change**: state the range and where the gap sits; move option B's step 4 up.

### 13. The 12.8 ms assumes that everything below the cut of 96 pipelines is small

- **Draft**: lines 123, 150.
- **Claim to judge**: the list classifies only 13.1 of 18.4 ms; taking 18.4 less 5.6 as "small dispatches" assumes the unclassified 5.3 ms and about 1,600 dispatches are all small, and the draft does not say so.
- **Who said what**:
  - G: "the 96-pipeline cut classifies only 13.1 of 18.4 ms — the unclassified ~5 ms / ~1,600 dispatches are assumed small without saying so. If some are large, the small-dispatch gap shrinks."
  - M: "Subtracting 18.4 − 5.6 = 12.8 ms implicitly assumes all ~1,634 dispatches below `.take(96)` are small 1-group steps. Any medium or record-sized dispatches in that tail reduce the small-dispatch total." (`rtstamps.rs:370`)
- **Asked change**: state the assumption; print uncut session totals in the next run (the draft already plans that).

### 14. Sections 1 and 6 contradict each other on where title memory lives

- **Draft**: line 24 (ruled out: "where title memory lives (page moves, a VRAM copy of the descriptor records)") against line 150 (the gap sits in "what its shader loads and from where (descriptor records, title memory that stays in system RAM)").
- **Claim to judge**: the draft rules memory placement out in section 1 and names it as a likely cause of the gap in section 6.
- **Who said what**:
  - G: "The draft's own step 6 undercuts one of its gap candidates." The VRAM records copy gained nothing beyond noise, and the deep dive ranks "reads of system memory" at rank 5, "within noise". "The surviving candidates are per-dispatch setup and intrinsic latency of serialized steps, not load source; the draft should say so."
  - Q: "step 6 (records → VRAM) already gave no in-game gain, so placement is largely ruled out — yet §6 still lists 'title memory that stays in system RAM' as a gap candidate. Reconcile: the interesting variant is the chain, not where the record sits."
  - O: "Section 6 now names title memory in system RAM as a likely cause, which contradicts section 1." Resolves it the other way: re-open memory placement (finding 49).
- **Asked change**: reconcile the two sections.
- **Reviews disagree**: G and Q would drop load source from section 6's candidates; O would take memory placement off the ruled-out list.

### 15. The status-register samples of step 12 are independent support of the same size, and the draft does not use them

- **Draft**: line 17 mentions the samples; section 6 does not.
- **Claim to judge**: step 12 found the command processor held at a drain in 35.6 % of samples (about 11 ms of a 32 ms frame), an independent measurement of the same order as the inferred gap, which the draft could cite for the serialization claim.
- **Who said what**:
  - G: "What does support the claim, and the draft could lean on harder: step 12's register sampling found the CP held at a drain 35.6 % of samples (~11 ms of a 32 ms frame) — an independent measurement of the same order as the inferred gap."
  - M: step 12's sample "confirms a real serialization gap of the same order".
  - K: "The status-register evidence independently supports serialization and low occupancy."
  - Q: the 35.6 % drain share bounds normal-frame overlap, and is "the overlap upper bound" for option A.
- **Asked change**: cite step 12 where the serialization claim is made.

### 16. `512416d975ace48b` shows a small step that runs alone costs about 10 microseconds, not "several"

- **Draft**: line 134 ("a small step that runs alone costs more than its pipeline's mean: several microseconds [inference]").
- **Claim to judge**: the draft's own clean case (never under 9.6 microseconds) puts the cost of a serialized small step near 10 microseconds, which raises the serialized element of the floor model and cuts the gap.
- **Who said what**:
  - G: "`512416d975ace48b` (never under 9.6 µs) shows a small step that runs alone costs ~10 µs, not 'several' — which pushes the serialized-cost element of the floor model up, i.e. cuts the gap the other way."
  - D: keeps the pipeline as "the honest exception … worth keeping as the model for what a real 'always-serialized' pipeline looks like"; draws no number from it.
- **Asked change**: none stated beyond "the number is not settled".

### 17. Row 3 costs more than the title's own average, so the title's small dispatches are already near the efficient end

- **Draft**: lines 145, 150, 153.
- **Claim to judge**: because the most title-like floor row (12 microseconds) is slower than the title's 5 to 8 microsecond average, the gap over the bare floor is likely the title's own shader work, and the removable share is well under 10 ms.
- **Who said what**:
  - D: "If the most title-like floor configuration is slower than the title itself, then the title's small dispatches are already near the efficient end of what this stack can do, and the gap over the bare 0.2 µs floor is likely dominated by the title's own shader work (loads, bounds checks) rather than translator overhead. … it's the strongest reason to expect the removable share to be well under 10 ms."
- **Asked change**: none stated; supports wording the number as a ceiling.
- **Reviews disagree**: M (finding 7) says row 3 is heavy for reasons of the test itself (four groups, two barriers), which would void this inference.

### 18. The floor test and the game ran in different driver environments (`nosam`)

- **Draft**: section 6 as a whole; option B's variants.
- **Claim to judge**: `run.sh` adds `nosam` to `RADV_PERFTEST`; in Mesa 26.3.1 that puts command buffers and the upload buffer for push data in GTT (system memory); the floor test is not run through `run.sh`, so it most likely ran with these in VRAM; the deep dive's sentence that the upload buffer is in VRAM is wrong for game runs.
- **Who said what**:
  - O: `run.sh:35` exports `RADV_PERFTEST=…nosam`, from upstream `2773fdf` "some offline mining" (29 Nov), no reason given. `nosam` makes `radv_amdgpu_cs_domain` return GTT (`radv_amdgpu_cs.c:205-222`); that domain is used for command buffers and for the upload buffer that holds push data beyond the inline SGPRs (`radv_cmd_buffer.c:1505-1517`). "In every game run of this session, the per-dispatch push-data spill is a load over PCIe from system RAM, and command buffers are fetched from GTT." Nothing outside `run.sh` sets `nosam`. `RESEARCH-PERF-DEEP-DIVE.md:720` ("The upload buffer is in VRAM on this machine because resizable BAR is on") is wrong for game runs. "A free one-run A/B, and it fits the draft's own hypothesis."
- **Asked change**: one game run without `nosam`; run every floor variant with and without it.

### 19. Clocks are not controlled on either side

- **Draft**: section 6.
- **Claim to judge**: (a) the floor test runs bursts of 0.5 to 28 ms on an idle card, whose clocks are low, so the floor looks higher than it is; (b) the intervals are device cycles turned into microseconds with a clock that was not pinned, so clock swing adds spread that the draft reads as behaviour.
- **Who said what**:
  - O: "The floor test runs 0.5 to 28 ms bursts on an idle card. ReVIctory measured the same replayed frame at 49-51 ms with idle clocks against 33.9 ms with the card kept awake (`docs/card-time.md`). This repo has `host/awake.rs` for exactly this. Use it, or a warm-up, for every floor variant. This error makes the floor look higher, so the real gap is larger than measured, not smaller."
  - G: "Clock conversion: intervals are device cycles; the median sclk was 2,720 MHz but not pinned — cycles→µs over a run with clock swing adds spread that the draft reads as behavioral."
- **Asked change**: keep the card awake or warm it up for every floor variant.

### 20. The floor is timed on the CPU, best of six; it should be timed with a stamp pair around the batch and reported as a distribution

- **Draft**: lines 139, 151.
- **Claim to judge**: timing a whole submission on the CPU and taking the best of six is a weaker method than one GPU timestamp pair around the batch with medians over repeated, interleaved runs; the repository's own `bare_cost` already times that way.
- **Who said what**:
  - K: separate "CPU recording time, CPU submit-and-wait time, and whole-batch GPU timestamps"; "Use repeated interleaved runs and medians/distributions rather than relying principally on best-of-six values."
  - G: "time the variants with GPU timestamp pairs around the batch rather than CPU wall over submit+wait, so the numbers stop being 'upper bounds' by construction."
  - Q: "adopt GPU-timestamp timing for the compute floor too (`bare_cost` does; `batch_costs` uses CPU wall)."
  - M: `bare_cost::bare_command_cost` "already brackets a batch of 10,000 operations with a single GPU timestamp pair (`indirect.rs:4411, 4479-4508`), avoiding both CPU `submit_and_wait()` variance and per-operation `ResolveQueryData` drains".
- **Asked change**: time the variants on the card.

---

## B. How the intervals are read

### 21. The reading rests on which pipeline stage the stamps are written at, and that must be confirmed

- **Draft**: line 134 ("an interval is counted from the end of the work ahead of it").
- **Claim to judge**: the "from the end of the work ahead" meaning holds only if the first stamp is written at a completion stage; this is a fact outside `rtstamps.rs` that the draft relies on without citing it.
- **Who said what**:
  - G: the doc comment "is only literally true if the first stamp is emitted at a completion stage (e.g. `VK_PIPELINE_STAGE_2_COMPUTE_SHADER_BIT`); a top-of-pipe write would measure from when the CP reaches the stamp, changing the meaning of every near-zero interval. Confirm the stage at the emission site; it's the single fact the whole §6 interpretation rests on."
  - O: gives the stage: `vkCmdWriteTimestamp2(ALL_COMMANDS)` (vkd3d-proton `command.c` about 17788).
  - M: confirms the draft's reading for the case behind a barrier: `EndQuery(D3D12_QUERY_TYPE_TIMESTAMP)` becomes `vkCmdWriteTimestamp2(ALL_COMMANDS)` (`command.c:17788`), which RADV lowers to `radv_emit_cache_flush` followed by `BOTTOM_OF_PIPE_TS` (`radv_query.c:2657-2671, 2708-2723`). RADV holds a barrier's flush bits until the next command or timestamp (`radv_cmd_buffer.c:16525-16588`), so `rtstamps::before` forces a preceding barrier's partial flush and L2 work to complete before `start` is written. "A dispatch behind a barrier genuinely measures its standalone cold-start latency from an empty pipe."
- **Asked change**: cite the stage in the draft.

### 22. A shortest interval near zero has other readings than "ran beside the dispatch before it"

- **Draft**: lines 133, 134; open questions line 157.
- **Claim to judge**: the draft's reading of near-zero intervals is one of several that fit the same numbers, and the draft presents it as the meaning.
- **Who said what**:
  - K: alternatives: "Different inputs, early exits, resource accesses, or cache states between dispatches using the same pipeline"; "Timestamp quantization and scheduling effects"; "The timestamp instrumentation changing the overlap being measured".
  - G: "Shared-stall attribution: if the CP stalls before dispatch N−1 and then issues N−1 and N in one burst, N rides N−1's shadow. Near-zero then says 'N overlapped whatever drained', not 'N overlapped its logical predecessor' — fine for the totals, but it means the count of truly serialized steps (the 830 used in the floor model) can't be recovered from interval distributions alone."
  - D: "A near-zero interval can equally mean the dispatch's work was absorbed into the wave-launch tail of its predecessor without a barrier — the draft actually concludes the same thing from it, so this is harmless."
  - Q: under the drain per pair (finding 1) "consecutive stamped dispatches are serialized, so true overlap between them is impossible under the measurement. Near-zero then needs another explanation: timestamp quantization / same-tick writes; the bottom-of-pipe TS event firing asynchronously after the CP already launched (or finished) the dispatch; or the interval measuring something other than own-latency." The overlap reading "sits against the repo's own drain analysis".
  - O: the reading "cannot be true for two consecutive stamped dispatches". Other explanations: empty dispatches (finding 24); "overlap with work that is not stamped: the previous resolve's meta copy dispatch, unsampled draws, or our own port passes".
  - M: fixed-size dispatches "can still early-exit on uniform/buffer flags".
- **Asked change**: present the reading as one interpretation; settle it with the deferred resolve or a stamped floor test (finding 28).
- **Reviews disagree**: G takes near-zero as showing that overlap survived the stamps; Q and O say overlap of consecutive stamped dispatches cannot happen; D finds the alternative harmless.

### 23. `saturating_sub` turns a backward stamp pair into zero and lets it into `least`

- **Draft**: line 133 ("a shortest near zero").
- **Claim to judge**: `rtstamps.rs` computes the interval with `end.saturating_sub(start)` and folds the result into the pipeline's shortest, so a pair read out of order or reset counts as a valid zero.
- **Who said what**:
  - K: "For exact zeroes, `saturating_sub(start)` silently converts any backward timestamp pair into zero. Those cases should be counted separately rather than entering `least` as valid zero-duration work."
  - M: "`end.saturating_sub(start)` (`rtstamps.rs:304`) clamps any out-of-order/reset timestamp pair to 0 and folds it into `e.least = e.least.min(took)` (`rtstamps.rs:318`); count `end <= start` separately."
- **Asked change**: count such pairs apart; keep them out of `least`.

### 24. Empty dispatches enter `least` but not `groups`

- **Draft**: line 133.
- **Claim to judge**: `least` takes every stamped dispatch while `groups` counts only those with a group count above zero, so a dispatch of zero groups (a zero dimension, or an indirect record of zero) gives an interval near zero and a pipeline's mean then mixes empty and real dispatches.
- **Who said what**:
  - O: "`least` takes every dispatch, but `groups` counts only those with groups > 0 (`rtstamps.rs:317-323`). A direct dispatch with a zero dimension, or an indirect record of zero groups (common in GPU-driven culling), gives an interval of EOP to EOP, close to 0. A pipeline's mean then mixes empty and real dispatches, not overlapped and alone ones." "Find out how many dispatches are empty before reading any spread."
- **Asked change**: count zero-group dispatches.

### 25. A long interval has other readings than "ran alone behind a barrier, its whole latency"

- **Draft**: lines 132, 134.
- **Claim to judge**: a long interval, and the mean of a "steady" pipeline, can contain costs other than the dispatch's own latency behind a barrier, and the draft does not separate them.
- **Who said what**:
  - K: "a shortest interval comfortably above zero does not prove that the mean represents 'the shader's own work.' It can still contain launch, barrier, timestamp, cache, and driver costs."
  - G: "Submission starvation: a long interval can be the queue running dry waiting for the CPU sender (step 15: the sender waits 11.7 ms/frame on the in-flight cap), not barrier latency." "Same-queue cross-stage work: draws and dispatches share the gfx ring; a dispatch's interval can absorb interleaved draw time the doc comment only partially excludes."
  - D: "The long intervals are conflated with the previous pair's `ResolveQueryData` drain. A dispatch 'behind a barrier' and a dispatch 'behind the previous stamp's drain' are indistinguishable in this data." The reading "shouldn't be used to assign hard µs costs to barrier latency".
  - Q: "a long interval ≠ necessarily 'behind a barrier.' A dispatch that overlaps a long predecessor but outlasts it shows interval = its tail beyond the predecessor, not its whole latency. And every interval carries stamp/resolve overhead absent in a normal frame."
  - O: a long interval also includes "the cold vector L0/L1 that the resolve left behind (`INV_VMEM`), the push-data load from GTT, whatever vkd3d-proton records at dispatch time between the start stamp and the dispatch (push data, descriptor offsets, and for executions with a count buffer, possibly its own ExecuteIndirect processing)".
  - M: "Partial overlap with a shorter predecessor produces a mid-range interval without a barrier": if unbarriered dispatch N−1 takes 2 µs and N takes 8 µs beside it, the interval is 6 µs, "which the draft's binary reading misreads as running alone behind a barrier". "Same-queue graphics tail absorption: … an unbarriered compute dispatch recorded after a mesh or pixel draw has its `start` stamp anchored to the bottom-of-pipe completion of that draw." (`host.rs:843-846`)
- **Asked change**: present the reading as one interpretation; do not assign microsecond costs to barrier latency from it.

### 26. The instrument should keep context for each interval and report distributions

- **Draft**: section 6; proposed order step 4.
- **Claim to judge**: a shortest and a mean per pipeline cannot separate the readings of findings 22 and 25; the instrument needs per-interval context and a distribution.
- **Who said what**:
  - K: for each interval keep: previous operation and barrier type; direct or indirect dispatch; pipeline, root-signature, descriptor-heap and binding changes; exact group count and list/submission identity; counts of zero, negative/saturated and lost stamps. "Compare matched dispatches—same pipeline, group count, and workload shape—conditioned on the preceding operation. Report distributions, not only minimum and mean."
  - O: "Replace the min/mean pair with a small histogram per pipeline. Count zero-group dispatches."
  - M: "print uncut session pipeline totals (`rtstamps.rs:370`)".
- **Asked change**: extend `rtstamps` before the next diagnostics run.

### 27. An arbiter other than the intervals is needed: a per-frame timeline

- **Draft**: section 6, section 7.
- **Claim to judge**: per-dispatch stamps cannot by themselves establish overlap in the original stream; a timeline (the card-tiles timeline already described in the deep dive, or an SQTT/RGP capture) can, and the draft does not name one.
- **Who said what**:
  - K: "A minimally instrumented SQTT/RGP timeline is ultimately needed to establish original-stream overlap; per-dispatch timestamps cannot prove it by themselves."
  - G: "The M4 per-frame timeline (`VICTORY_CARD_TILES`, already listed in the deep dive) settles this cheaply; the draft should name it as the arbiter rather than the intervals alone."
- **Asked change**: name the arbiter.

---

## C. Option B

### 28. Missing first variant: a calibration of the instrument

- **Draft**: lines 73 to 78.
- **Claim to judge**: the variants compare stamped title figures with an unstamped floor; a floor test stamped exactly as `rtstamps` stamps (and again with the resolve deferred), or the title measured without per-dispatch resolves, is needed before the other variants can close the gap figure.
- **Who said what**:
  - D: "Missing: run the floor test with per-dispatch timestamps, or equivalently run the title without them. Otherwise the variants compare stamped title data against unstamped floor data and can't close the 10 ms figure. This is the control run that makes every other variant interpretable."
  - Q: "Stamped-floor / batched-resolve calibration — the most important; it calibrates the title-side numbers themselves." "run a stamped floor test to calibrate what a known-0.2 µs dispatch reads as under the same mechanism".
  - O: "Calibration: the floor stamped exactly as `rtstamps` stamps it, then with the resolve deferred." "Run `batch_costs` through the same `rtstamps` path once, so the instrument's own floor is known."
- **Asked change**: add as the first variant.

### 29. Missing variant: a barrier alone, and a barrier of the title's kind

- **Draft**: line 75; rows 1 and 2 of the floor table.
- **Claim to judge**: no row or proposed variant has a barrier between dispatches without a clamp dispatch, and the clamp's barrier is not the title's barrier; a barrier-only variant with the title's barrier kinds is needed to split barrier cost from dispatch cost.
- **Who said what**:
  - K: decompose the baseline: "1. Direct trivial dispatch, no clamp. 2. Indirect form of exactly the same dispatch. 3. Add barrier only. 4. Add clamp only. 5. Add each state change independently." Separate "clamp barriers from ordinary title UAV barriers".
  - G: "Barrier-only decomposition. … A variant with only a UAV/execution barrier between dispatches separates barrier cost from second-dispatch cost — this is the split the whole §6 model turns on."
  - D: "a title-equivalent barrier variant. The floor's barrier is the clamp's narrow `COMPUTE→INDIRECT` pair; the title's is `ALL_SHADING/UAV→ALL_SHADING/UAV` with a full L2 WB+INV on this card (deep dive §2). A variant that inserts a title-shaped barrier every N dispatches would isolate barrier cost from dispatch cost."
  - Q: "Barrier-only floor (barrier before each, no clamp dispatch) — separates the title-barrier cost from the clamp cost in the 2.9 µs row."
  - O: "The title's actual barrier mix: UAV barrier against a transition to `INDIRECT_ARGUMENT`, which on RDNA also syncs the command processor's prefetch parser. The clamp's barrier may be heavier than most of the title's."
  - M: "no clamp pass between dispatches, only a title-shaped barrier (`waits::after(COMPUTE)`: `CS_PARTIAL_FLUSH` + `GL2_WB | GL2_INV` on RX 7900 XT where `tcc_rb_non_coherent = 1`), and a second sub-variant with `AccessBefore = AccessAfter = NO_ACCESS` (write-after-read execution-only barrier: `CS_PARTIAL_FLUSH` with no L2 flush)".
- **Asked change**: add the variants.
- **Reviews disagree**: D calls the clamp's barrier "narrow" against the title's; O says the clamp's may be the heavier one.

### 30. Missing variant: direct against indirect dispatch

- **Draft**: line 139 (all 2,355 are indirect), line 75.
- **Claim to judge**: the floor uses `ExecuteIndirect` for every dispatch while most of the title's small dispatches are direct `Dispatch` calls; a direct variant is missing.
- **Who said what**:
  - K: "1. Direct trivial dispatch, no clamp. 2. Indirect form of exactly the same dispatch."
  - Q: "the floor uses `ExecuteIndirect` for all; most title small dispatches are direct `Dispatch`. A direct variant removes the argument-fetch cost."
  - M: "Only ~961 of the ~2,650 compute dispatches per frame are indirect (`PERF-PLAN.md:299`); ~1,700 are direct `Dispatch` calls (`draw.rs:4145`). Comparing direct `Dispatch(1,1,1)` against `ExecuteIndirect` isolates the CP's `PKT3_SET_BASE` + indirect argument fetch latency."
- **Asked change**: add the variant.

### 31. Missing variant: the factors combined

- **Draft**: line 75 ("one change at a time").
- **Claim to judge**: single-change variants can each look small while the combination is not additive; one variant with the title's regime (pipeline and binding change and a load per dispatch, a barrier every third) is missing.
- **Who said what**:
  - K: "6. Recombine factors using the title's measured frequencies."
  - G: "Combined factors. Single-change variants can each look small while the combination is superlinear (context roll + rebind + cold L2). One variant with pipeline and binding changes and a load per dispatch approximates the title's regime directly."
  - M: "Hardware costs on GFX11 are non-additive. … Include one combined variant (`PSO switch + 64-dword root constants + 6 root views + 3-hop record load + barrier every 3 dispatches`)."
- **Asked change**: add the variant.

### 32. Missing variant: the translator's descriptor-record chain, or the title's real translated shaders

- **Draft**: lines 67, 75, 77.
- **Claim to judge**: the draft names the indirection through descriptor records as a shared cost but has no variant for it; "loads from memory the CPU shares" covers only raw loads; the chain (record, table, payload) or a replay of a real translated shader should be a variant.
- **Who said what**:
  - G: "Descriptor-record indirection in the shader. The draft names 'the indirection through descriptor records' as a shared cost of translated shaders but has no variant for it; the shared-memory-load variant only covers raw loads."
  - Q: "Descriptor-record indirection chain (record → table → descriptor → data, the translator's two-hop dependent load), isolating chain depth/latency rather than placement."
  - O: "The decisive test: run the translated shader of 2-3 listed small pipelines (for example `512416d975ace48b`) in the harness, with synthetic records in VRAM and then in GTT. That tests the real prologue (the record indirection) rather than a stand-in."
  - M: step 6 only moved the first hop (the 16-byte view record) to VRAM. Even with all tables in VRAM every translated shader runs a chain: buffer views (`record_range`, `lower.rs:11999-12057`): load of the 16-byte view record, dependent load of the 16-byte row in `records_table`, chunk selection, payload load; texture views (`record_slot`, `lower.rs:12077-12127`): load of the view record, two cuckoo-hash probes (`for hash in [x, y]`, lines 12110 to 12119) into `records_places` (64 MiB), `heap_handle_at`, image load. "Add a floor variant whose 1-group shader executes that exact 2- to 3-hop chain from VRAM buffers (both L2-warm and after an `INV_L2` barrier)."
  - K: "followed by representative translated shader/data replays".
- **Asked change**: add the variant.

### 33. The two memory variants should be one sweep in two dimensions

- **Draft**: line 75 ("a shader that loads from memory the CPU shares, against card memory; loads that depend on each other").
- **Claim to judge**: latency multiplies along a chain of dependent loads, so chain depth and memory location must be varied together; testing them as two separate variants misses the product.
- **Who said what**:
  - O: "A memory sweep in two dimensions instead of two separate variants: dependent-load chain depth {1, 2, 4, 8} × location {VRAM, ReBAR VRAM, GTT write-combined, cached host memory of the title-memory kind}. Latency multiplies along the chain, so testing the two separately misses that. Your own row 3 already points here."
  - K: "Warm-cache and deliberately cold/working-set-varying memory cases."
  - M: run the chain "both L2-warm and after an `INV_L2` barrier".
- **Asked change**: replace the two variants with the sweep; add warm and cold cases.

### 34. Missing variant: push data beyond the inline registers, and bindings split by kind

- **Draft**: lines 68, 75.
- **Claim to judge**: "root constants and tables set before every dispatch" does not ensure that the driver's upload path for push data is taken, and it lumps binding kinds together; a variant of the size `State::bind` really sets (up to 64 words of root constants plus root views), and a split by kind, are missing.
- **Who said what**:
  - K: separate "Pipeline changes sharing a root signature from changes across root signatures" and "Root constants, root views, descriptor tables, and descriptor-heap changes".
  - Q: "Push-data / upload-buffer path (root constants vs push descriptors vs tables) — §5 'what one draw costs' describes RADV copying the push block into an upload buffer when the shader reads beyond inline SGPRs."
  - O: "Push data larger than the inline SGPRs, so that RADV's upload path is taken."
  - M: "`State::bind` calls `Set*Root32BitConstants` (up to 64 dwords, never diffed against previous values) plus per-slot `Set*RootConstantBufferView` / `Set*RootShaderResourceView` / `root_srv_table` on every dispatch and draw. In vkd3d's `VK_EXT_descriptor_heap` path, dirty root parameters emit `vkCmdPushDataEXT`, and when push data exceeds inline user SGPRs, RADV copies the push block into the upload buffer and loads it via an SH register pointer. Test setting 64 root constants + 6 root views per dispatch." (`draw.rs:1914-2085`, `radv_cmd_buffer.c:7031-7090`)
- **Asked change**: add the variant.

### 35. Missing variant: the title's submission pacing

- **Draft**: line 139 (one submission, one wait).
- **Claim to judge**: the floor test submits one recorded buffer and waits once, while the title feeds 55 to 70 submissions a frame under a cap on lists in flight; whether the floor's rate survives that feeding is untested, and if it does not, part of the gap is in feeding and cheaper pieces will not recover it.
- **Who said what**:
  - G: "Realistic submission pacing. The floor test submits one pre-recorded buffer and waits once. The title feeds the card ~55–70 submissions per frame under an in-flight cap. Replaying the same 2,355 dispatches in frame-sized chunks answers whether the 0.2 µs throughput survives the way the title actually eats — if not, part of the gap is in feeding, not in the pieces, and B's 'cheaper pieces' won't recover it."
- **Asked change**: add the variant.

### 36. Missing variant: thread-group count and a wave shape like the title's

- **Draft**: line 139 (one thread group, trivial shader); open question line 158.
- **Claim to judge**: a sweep over group counts and a shader shaped like the title's (thread count per group, register count, local data store) are missing, and would answer the draft's open question on latency against throughput without the game.
- **Who said what**:
  - Q: "Group-count sweep (1/4/16/64) — answers open question 7 (latency vs throughput) without the game."
  - O: "Title-like wave shape: numthreads 64/256 rather than 1, a title-like VGPR count (VKtory saw 120-144 VGPRs on this title's compute), and LDS."
- **Asked change**: add the variant.

### 37. Two of the draft's variants are already measured by row 2; a pipeline variant needs a hundred pipelines, not two

- **Draft**: line 75 ("another pipeline for every dispatch; root constants and tables set before every dispatch").
- **Claim to judge**: row 2 already switches pipeline and sets root parameters for every dispatch at about 1.45 microseconds a dispatch, so these two variants will show little as proposed; to mean something the pipeline variant must cycle through a hundred or more distinct pipelines.
- **Who said what**:
  - O: "Already covered: row 2 already includes a pipeline switch and root parameters set per dispatch, at ~1.45 µs per serialized dispatch. Those two variants will probably show little. If you keep the pipeline variant, cycle through ≥100 distinct pipelines (the title uses 179) rather than two, so the instruction cache and shader prefetch go cold."
- **Asked change**: reorder; change the pipeline variant.
- **Reviews disagree**: G, D, Q and M call the four proposed variants the right core ("the right four", "map exactly to the three known deltas from step 15", "a good core").

### 38. The variants should extend the existing `bare_cost` harness, and the mesh floor is cheaper than the draft implies

- **Draft**: lines 73 to 76.
- **Claim to judge**: `indirect.rs` already holds a second benchmark, `bare_cost` / `bare_command_cost`, with variants (pipeline changes, barrier pairs, descriptor-heap and render-target changes, compute between draws, several lists) and timing by GPU timestamps; the draft does not mention it and implies a new set of tests.
- **Who said what**:
  - K: "The same pinned file already contains `bare_command_cost`, with variants for: Pipeline changes. Barrier pairs and depth transitions. Descriptor-heap changes. Render-target changes. Compute between draws, with and without waits. Multiple command lists. The draft should extend this existing harness with indirect mesh draws and missing binding factors rather than implicitly starting another benchmark family."
  - Q: "the mesh floor (step 3) is cheaper than implied — the `bare_cost` harness already exists (`indirect.rs:3896+`) with draw variants and GPU-timestamp timing, and deep-dive §3 open questions explicitly says it can get the mesh-indirect cost. Run it now."
  - M: "reuse `bare_cost` (`indirect.rs:3896-4577`) rather than timing `batch_costs` on the CPU."
- **Asked change**: name the harness; build the variants in it.

### 39. The mesh-draw floor should be measured with the compute floor, not after it

- **Draft**: lines 76, 112; line 71 ("Mesh draws have not been measured this way yet").
- **Claim to judge**: mesh draws take 13.2 ms a frame, as much as the small compute dispatches, so their floor belongs in the first round of tests, not behind the compute variants.
- **Who said what**:
  - K: "Mesh work deserves equal initial priority. Mesh draws account for approximately 13.2 ms, comparable to the 12.8 ms assigned to small compute. They should not wait behind a long sequence of compute-only variants." VKtory's RGP investigation (`docs/learnings/perf-spikes.md`) "directly found long sequences of small, low-occupancy mesh draws. That makes an indirect-mesh floor and representative translated-mesh replay one of the strongest first experiments."
  - M: "Run the indirect mesh draw (`vkCmdDrawMeshTasksIndirectEXT`, ~5 groups) floor test alongside compute, not after it: mesh draws take 13.2–15.4 ms/frame (matching compute) and VKtory's RGP capture (`perf-spikes.md:476-482, 584`) specifically flagged ~20 µs serialized indirect mesh draws with hardware context rolls."
  - Q: "Run it now."
  - G: "the mesh-draw floor gap matters most, since 13.2 ms a frame is second only to compute and B's gain estimate explicitly excludes it."
  - D: "The mesh-draw floor (step 3) is correctly sequenced: 13.2 ms/frame of mesh draws is entirely unmeasured, and it's plausibly the larger remaining lever than compute."
- **Asked change**: give the mesh floor equal rank in option B's first steps and in section 5.
- **Reviews disagree**: D finds the present sequence correct.

### 40. Option B's step 4 (reading translated shaders) should move up and also look at instruction count and register pressure

- **Draft**: line 77.
- **Claim to judge**: reading the translated form of the listed small pipelines is worth more than its place as step 4 says, and should also compare instruction count and register use.
- **Who said what**:
  - O: the gap "sits in a bounded set of pipelines, which makes B step 4 (read those shaders) more valuable and moves it up" (rests on finding 12).
  - Q: "B step 4 (read three pipelines translated vs original) is the natural place to also check instruction count and register pressure."
- **Asked change**: move the step up; widen what it reads.

### 41. Row 3 says our own batch pass costs about 1 to 1.5 ms a frame; its job table could move to VRAM

- **Draft**: lines 145, 153; not among the options.
- **Claim to judge**: at 116 to 174 batch passes a frame, the difference between rows 3 and 2 puts the host's own clamp batch pass at about 1 to 1.5 ms a frame, and moving its job table into VRAM is a small change worth a test.
- **Who said what**:
  - O: "A finding you already have: at 116-174 batch passes a frame, row 3 puts our own clamp batch pass at about 1 to 1.5 ms a frame [inference from row 3 against row 2]. Moving its job table into VRAM is a small, low-risk change worth trying on its own."
- **Asked change**: add as a small item.
- **Reviews disagree**: M (finding 7) says the test's batch pass is heavier than the game's (four groups against 1.6, barriers the game's pass does not have), which would void the estimate.

---

## D. Option A

### 42. Long compute stretches would not show that option A works: what decides is dependency, not adjacency

- **Draft**: lines 50, 61, 102, 114.
- **Claim to judge**: a long compute stretch pays only if the draws that would run beside it read nothing it writes; the stretch counter as proposed measures adjacency in the command stream, so a "long stretches" result is necessary but not sufficient, and the counter should also report time-weighted stretch lengths, how a stretch ends, and resource overlap.
- **Who said what**:
  - K: "The decision variable is dependency-constrained overlappable time, not command adjacency." Build "a conservative dependency graph using resource identities from enhanced barriers and the read/write sets of intervening operations", and report: time-weighted compute-stretch distribution, independent compute milliseconds that can overlap graphics, required queue hand-offs per frame, cross-list dependencies, expected residual critical path after synchronization.
  - G: "A positive result is necessary, not sufficient. Long stretches pay only if the draws running concurrently read nothing the compute chain writes. … the counter should also record draw/compute aliasing, or a 'long stretches' verdict buys weeks of work on an option that still dies at the first missing dependency."
  - D: "stretch length alone doesn't matter; what matters is whether the stretch's output feeds the following draws. If the counter shows compute stretches are mostly 'write indirect args → draws read them,' Option A is dead at the cost of one run."
  - O: "Stretch length is necessary but not enough. A long stretch whose output the very next draw reads gives no overlap. The deciding quantity is slack: how many draws lie between the last producer of a stretch's inputs and the first consumer of its outputs."
  - M: "command-stream adjacency in a single list is neither necessary nor sufficient to prove dependency". A stretch of 100 dispatches that ends with an `ALL_SHADING/UAV → EXECUTE_INDIRECT/INDIRECT_ARGUMENT` barrier (116 a frame, `RESEARCH-PERF-DEEP-DIVE.md:121`) produces the arguments of the mesh draws right after it. Upgrade the counter to three things: time-weighted stretch distribution (milliseconds of the 18.4 in stretches of N or more dispatches, or of 100 µs or more); terminal barrier kind (stretches ending in `Asked::finals()`, `waits.rs:85-87, 102-110`); resource-pointer overlap.
- **Asked change**: widen the first step of option A; say that a pass does not decide it.

### 43. A short median stretch does not kill option A either

- **Draft**: line 61 ("If the median compute stretch is a handful of dispatches, this option is dead").
- **Claim to judge**: a count-weighted median can be small while a few long stretches hold most of the compute time, and alternating short compute and draw commands can still be two independent chains; so the draft's kill rule is unsound.
- **Who said what**:
  - K: "A small median compute stretch does not kill async compute: A few long stretches may contain most of the compute time. Consecutive compute commands are not necessarily independent of surrounding draws. Alternating short compute and draw commands may still form two independent dependency chains that can overlap."
  - M: the unweighted median "is easily skewed by 1-dispatch fixups"; adjacency is "neither necessary nor sufficient".
- **Asked change**: replace the median rule with a time-weighted one.
- **Reviews disagree**: G ("decisive in one direction"), Q ("the right kill filter and the median-stretch rule is sound"), D and M ("a good one-way kill test") accept the kill direction.

### 44. "How often a draw follows a dispatch it can depend on" cannot be counted as the host stands

- **Draft**: line 61.
- **Claim to judge**: the host tracks no resources at barriers (`waits.rs` reads only the barrier's scope), so the counter the draft describes cannot tell dependence; it needs resource identities read from the barriers or a stated proxy.
- **Who said what**:
  - G: "The host has no resource-level tracking (`waits.rs:36-66` ignores resources, as the deep dive's solution 8 concedes)."
  - Q: "'How often a draw follows a dispatch it can depend on' isn't decidable from the host without resource tracking — the step 13 tracker had gaps. Use a conservative proxy: dispatch→draw transitions with/without an intervening barrier."
  - O: "That needs resource-level tracking, which the host does not have: it ignores barrier resources (deep dive §2.8). Title barriers that are global UAV barriers make it impossible to measure at all. A stage-level counter will overstate the opportunity."
  - M: "`Asked::of` (`crates/victory-gpu/src/waits.rs:38-71`) reads only the 16-byte `Scope` header of `D3D12_TEXTURE_BARRIER` (stride 64) and `D3D12_BUFFER_BARRIER` (stride 40), ignoring the `pResource` pointer at byte offset 16. Reading `pResource` in the diagnostic counter tells whether the draws between compute stretches actually touch any resource named in their barriers."
- **Asked change**: say how dependence is to be counted.

### 45. The hand-over cost ("a kernel round trip, tens to hundreds of microseconds") is not established

- **Draft**: line 55.
- **Claim to judge**: ordering between queues is done on the card with fences or timeline semaphores and does not need a CPU wait for each hand-over; the draft's cost figure is unmeasured and its mechanism is wrong or at least unstated.
- **Who said what**:
  - K: "remove or qualify the assertion that every hand-over requires a CPU/kernel round trip costing tens to hundreds of microseconds. GPU fences or timeline semaphores do not inherently require a CPU wait for every hand-off. Measure the actual cost on this host's submission architecture with a small two-queue benchmark before assigning a threshold."
  - G: "The hand-over cost is overstated. Cross-queue ordering within one submission batch is done by the CP with timeline semaphores; a kernel round trip happens only if submissions are split per hand-over. The real costs are the correctness hazards the draft already names, plus making the host's global barriers queue-scoped — which is the actual weeks-scale item and should be listed as such."
  - M: "Cross-queue ordering uses GPU timeline semaphores (`ID3D12Fence`), not a blocking CPU wait. However, because `ID3D12CommandQueue::Wait` is a queue-level operation between `ExecuteCommandLists` calls, each hand-over splits the submission into a separate `vkQueueSubmit2` that waits on a semaphore—and on RADV GFX11, any `vkQueueSubmit2` with a semaphore wait runs the full-flush preamble (`radv_queue.c:1076-1090, 1687-1697`: ring-idle wait plus instruction, scalar, vector, and L2 cache invalidations)."
  - Q: accepts the kernel round trip and builds on it: "Handover count is bounded below by clamp-pass count, not stretch count. If clamps interleave with compute stretches (~116–174 passes/frame), each cross-queue handover is a kernel round trip (tens of µs) → ~2–9 ms/frame, potentially eating the theoretical gain." The counter should also count clamp boundaries within compute stretches and resource hand-overs between queues.
- **Asked change**: state the mechanism; measure it with a small two-queue test; list queue-scoped barriers as a hard part.
- **Reviews disagree**: K and G say the cost is overstated; M says a hand-over does split the submission and names a concrete cost; Q takes the draft's figure as given.

### 46. The title already runs its own compute queue

- **Draft**: lines 46 to 52.
- **Claim to judge**: the title creates a compute queue of its own and orders it against the graphics queue with a fence; the dispatches in question are the ones its authors left on the graphics queue; the draft does not mention this, and a cheaper first check is whether that existing queue's work overlaps the graphics ring under the host.
- **Who said what**:
  - O: "The title already has its own async compute queue. It is created as `{COMPUTE, pipe 1}` (`queue.rs:766`), and the compute queue waits on a fence for the depth the graphics queue draws (`queue.rs:277-282`); the compute rings in the step 3 trace fit that. The ~2,650 dispatches in the direct lists are the ones the title's authors kept on the graphics queue, on nearly the same RDNA2 hardware [inference: for dependency or cost reasons]. Splitting them works against the title's own scheduling." "Cheaper first: from the kernel trace, check that the title's existing compute-queue work actually overlaps the graphics ring, and that `queue/behind.rs`'s single ordered lane does not delay it."
  - D: mentions only that "separate compute rings exist; step 3's trace shows `comp_1.x` queues".
- **Asked change**: state it in option A; add the cheaper check.

### 47. Option A is ranked too high and its gain too wide

- **Draft**: lines 52, 102, 115.
- **Claim to judge**: given the dependency structure and that no comparable project has done it, option A's likely gain is about zero; it should be last among the real options and "0 to 17 ms" should read "likely about 0".
- **Who said what**:
  - O: "No reference project does it. Upstream, VKtory, Vesper, VIctory-AMD and ReVIctory have no second-queue work. ReVIctory lists 'a second drawing queue' under 'measured and not worth it', without numbers." "Rank A last among the real options. '0 to 17 ms' should read 'likely about 0'."
  - D: "nearly every title barrier follows a dispatch (step 13), so the compute chains are the title's culling/argument-writing — the work the next draws depend on. That's the worst possible workload for async compute." "Likely a small win." But: "ranked correctly (weeks, high risk, gated by one measurement)".
  - Q: "The 35.6 % drain share is the overlap upper bound; '0 to 17 ms' is honest. No fork has async compute (VKtory one queue, upstream one queue), so this path is unvalidated — 'weeks, high risk' is right."
  - G: adds a missing hard part: "making the host's global barriers queue-scoped — which is the actual weeks-scale item".
- **Asked change**: lower A; narrow its gain.
- **Reviews disagree**: O wants A last and "likely about 0"; D and Q find the present rank and range right.

---

## E. The ruled-out table and section 2

### 48. "Ruled out by a test run each" is too strong a heading

- **Draft**: lines 20 to 28.
- **Claim to judge**: single runs with a run-to-run noise of 2 to 3 ms cannot rule out effects of 1 to 2 ms; the table should say the ideas are deprioritized or bounded, not ruled out.
- **Who said what**:
  - K: "Rename the table 'Deprioritized by current measurements.'"
  - G: "Every single-run null sits inside the admitted noise. With post-rebuild runs 2–3 ms off baseline, 'no gain within what one run can show' cannot exclude a 1–2 ms effect — which is the realistic size of the page-move and records-copy gains (measured 2–7 %). §1's table should say 'provisionally' until the control run lands."
  - M: "Rename the table 'Deprioritized or bounded by single runs'."
  - Q, O: per row (findings 49 to 51).
- **Asked change**: rename the table; qualify the rows.

### 49. Memory placement (steps 2 and 6) is not ruled out

- **Draft**: line 24.
- **Claim to judge**: steps 2 and 6 each showed gains of a few percent that were put down to noise, tested one placement policy each, and leave other placements untested; they do not rule out "where title memory lives".
- **Who said what**:
  - K: "Steps 2 and 6 had gains within run noise and tested specific memory policies, not every possible memory placement." The RX 7900 XTX RDNA benchmark (`XaviFortes/VIctory-RDNA`, `docs/benchmarks/rx7900xtx-win10.md`) "found a solid CPU-preparation reduction from memory changes but only a small frame-time gain. That is not evidence that all memory work is exhausted."
  - G: the realistic size of the page-move and records-copy gains is "measured 2–7 %", inside the noise.
  - O: "One 2-minute run each. Gains of 4-7 % and 2-7 % were seen and called noise. At this noise level, gains under ~1.5-2 ms cannot be told apart from noise." "The `nosam` placement was never tested. VKtory measured +16-21 % from a VRAM copy of title pages the CPU does not touch, and 109 against 121 ms GPU time for title memory in VRAM against GTT. A copy of the descriptor records is not that. Re-open this, decided by the microbenchmark, not by game runs."
  - M: "Both gained +2 % to +7 % in high-draw bins (27.2 vs. 25.3 fps at 8–10k draws in Step 2; 26.2 vs. 24.5 fps at 10–12k draws in Step 6, `PERF-PLAN.md:56, 132`), and Step 9 (making the ≥ 2.3 GB committed `0x22004` GPU heaps movable, `PERF-PLAN.md:150-156`) has not been run yet."
- **Asked change**: take the row off "ruled out"; decide it by the memory variants of option B.
- **Reviews disagree**: G and Q (finding 14) treat step 6 as having largely ruled placement out.

### 50. Step 13 failed on correctness; it did not refute the idea

- **Draft**: line 25 ("Waiting only for stages that wrote something").
- **Claim to judge**: the step 13 run flickered because the writer tracking missed paths, and it counted every compute dispatch as storing; it was reverted for that, so the idea is not correctly implemented yet, not ruled out.
- **Who said what**:
  - K: "Step 13 had flickering and incomplete writer tracking; compute was conservatively always marked as storing. It rules out the tested stage-level optimization, not resource-level tracking."
  - G: "Step 13 is a correctness failure, not a refutation. The run flickered because the writer tracker missed paths (the draft's own step 13 analysis names the candidates: `light_probe`, clears, any draw path not calling `drew`). 'Waiting only for stages that wrote something' should move from 'ruled out' to 'not yet correctly implemented' — the deep dive's solutions 2/3 still rank it."
  - Q: "The run flickered (correctness gap), counted every compute dispatch as storing without checking the shader, and missed passes (clears, copies, twin draws). §1 presents it as ruled out; it should read 'confounded; tracker incomplete.'"
  - O: "Step 13. Confounded by incomplete tracking (the flicker)."
  - M: "Reverted (`397466c`) because of a correctness bug (flickering from internal host passes—`twin to depth plane draw`, `light_probe`, alias/placed copies, clears—that wrote without calling `drew` or `buffers_written`) and because `buffers_written` (`draw.rs:5194-5198`) marked every compute dispatch as storing unconditionally without checking `stores || image_stores` (`PERF-PLAN.md:246`). Moreover, Deep Dive Fix #1 (`VICTORY_WAR_BARRIERS=1`, `RESEARCH-PERF-DEEP-DIVE.md:58, 236-243`—sending the 692 write-after-read barriers/frame with `AccessBefore = NO_ACCESS` so RADV emits partial flushes without L2 invalidation) was never tested."
- **Asked change**: move the row to "not yet correctly implemented".

### 51. The frame-time nulls of steps 14 and 15 are confounded by the Mesa rebuild

- **Draft**: lines 26 to 28.
- **Claim to judge**: steps 14 and 15 ran on the rebuilt Mesa that is 2 to 3 ms slower for an unexplained reason, so a gain of that size would have been hidden; step 15 also changed three switches at once; only step 15's counter (0 of 7,516 can join) is settled.
- **Who said what**:
  - K: "Step 14 is confounded by the unexplained Mesa-rebuild regression. Step 15 combined three switches, so frame-time attribution is not strictly isolated, although its counters convincingly reject exact-match draw joining."
  - Q: "Steps 14/15 nulls are confounded by the Mesa rebuild regression (2–3 ms). The draft notes it in §5's control run, but the ruled-out table doesn't carry the caveat. Step 14's L2-warm null could hide a small gain masked by the regression."
  - O: "Steps 14 and 15. Both ran on the rebuilt Mesa that is 2-3 ms slower. A gain of the same size would have been hidden. Mark them inconclusive until the control run is done."
  - M: "Both ran after the Mesa rebuild that introduced an unexplained 2–3 ms/frame regression at 8,000 draws (33.8 ms → 35.4 ms and 36.6 ms, `PERF-PLAN.md:307`). A 1–2 ms gain … cannot be ruled out against a shifted baseline. (Only Step 15's counter showing 0 of 7,516 mergeable indirect draws is definitively settled.)"
- **Asked change**: mark both rows inconclusive until the control run; keep the join count as settled.

### 52. "What lies between the pieces is used up" leaves out items the plan itself still lists as open

- **Draft**: line 42; section 4.
- **Claim to judge**: several items between the pieces are unbuilt or unmeasured (in the session log's own steps 7 and 8 and in the deep dive), and other projects report gains on that axis; so "that is used up" is too strong and the items belong in section 4.
- **Who said what**:
  - K: open items "from its own log": heavy barriers around placed and alias copies; uncounted host texture transitions; once-per-frame page-table edits; submission batching; context-roll stalls. "They may individually be small, but they remain unmeasured or unfinished rather than ruled out."
  - D: "the two submission-level levers from the deep dive (§4) — one `ExecuteCommandLists` per flight (~0.3–1.5 ms) and kernel REPLACE-without-whole-VM-sync (~0.2–1.5 ms) — don't appear in Section 4. … That claim is slightly over-broad without them."
  - Q: "Step 7 (batch page-table edits, ~0.5–2 ms) and step 8 (lighter copy barriers + one submission per flight, ~0.3–1.5 + 1–5 ms) are untried (unchecked boxes). Deep-dive §5 solutions 6 (root cache), 7 (merge back-to-back barriers), 8 (`sched_hw_submission=4`) are also untried cheap items. Add them to §4."
  - O: "Per-draw state dedup was never tested here. VKtory measured −2.0 ms GPU per present from skipping unchanged dynamic state, in two same-binary A/B pairs (`gpu-time.md`). PedroRBC/RDNA2-proton-cherrypick ships `VICTORY_BIND_FILTER=1` ('skip root arguments the host list already holds', from klbf-lab). Port it, then A/B it. ReVIctory: merging barriers saved 0.85-1.34 ms."
  - M: three items from step 8 (`PERF-PLAN.md:144-149, 311`) and the deep dive (section 2 fixes 4 and 5, section 4 fixes 2 and 3) "remain unbuilt and unmeasured": (1) heavy `SYNC_ALL/COMMON` barriers around 25 to 64 placed buffer copies (`host/place.rs:177-191`) and about 84 alias copies (`texture.rs:281-353`) a frame, 2 to 5 `COMMON` transitions each, about 250 to 600 heavy drains a frame; (2) one `ExecuteCommandLists` per flight (`VICTORY_ONE_EXECUTE=1`), 55 to 70 submissions a frame (`host.rs:4134-4147`) into about 17 flights, removing about 38 preamble cache invalidations a frame (`radv_queue.c:1076-1090`); (3) host per-draw texture transitions (`ensure_state`), still uncounted.
- **Asked change**: weaken line 42; list the open items in section 4.

### 53. Context rolls are measured (7.5 % of samples) and no option names them as a target

- **Draft**: sections 3 and 4.
- **Claim to judge**: step 12 measured context rolls holding the engine in 7.5 % of samples (about 2.4 ms a frame); no option in the draft targets or tracks them, though option B's state skipping would reduce them.
- **Who said what**:
  - Q: "Context rolls (7.5 %, ~2.4 ms) are measured but no option targets them; B's state-skipping reduces rolls. Name them as a measurable target (`ctxroll` trace, §5 safe-measurement 5)."
  - K: lists "context-roll stalls" among the known unfinished costs.
  - G: cites the 7.5 % as evidence in finding 10.
- **Asked change**: name context rolls as a target under option B.

---

## F. Ranking, missing options, order

### 54. The clamp's rule for mesh records (`min(v, 1)`) should leave option F and move to the front

- **Draft**: lines 96, 107, 115.
- **Claim to judge**: the batch clamp sets `y, z = min(v, 1)`, so a valid mesh record `[x, 0, 0]` becomes zero groups and draws nothing; counting and fixing that is an hours-scale change with frame-rate relevance (wasted work now, more real work once fixed), and the draft hides it inside "option F: no frame rate, days" at the end of the order.
- **Who said what**:
  - G: "The clamp `min(v, 1)` fix should leave option F. The deep dive §1.3 correction (valid `[x, 0, 0]` mesh records drawn as nothing) is an hours-scale fix for 145–215 dropped draws a frame, it's testable by counting the `dropped` figure, and it's also a perf item: every dropped draw was clamped and dispatched for nothing. It's ranked 5 in the deep dive's own fix table but vanishes inside 'Option F: no frame rate' in the draft's comparison."
  - D: "Under-ranked: Option F. The deep dive (§3) documents a concrete inherited bug: the batch clamp does `y, z = min(v, 1)`, so a filled mesh record `[x, 0, 0]` clamps to zero groups and the draw is silently dropped — VKtory fixed exactly this ('mangrove bank, the sea of the boat intro and their shadows were never drawn'). This is consistent with the frame line's 145–215 dropped draws/frame. It's a one-line fix (`max(1, min(v,1))`) plus a one-run count of `y==0 || z==0` records. … It should be near the top, not last."
  - Q: "the dropped-draws clamp `min(v,1)` lead (deep dive §1.3/§3, ranked #5, hours/low risk) is also correctness."
  - K: "Correctness affects the validity of the performance baseline. With 145–215 dropped draws per frame and suspected valid mesh records being rejected, the current workload may be cheaper than the correct workload. Quantify or fix this before presenting frame-time gains as progress toward the correct renderer."
  - M: `indirect/batch.rs:133-134` (`record[1] = min(record[1], 1u); record[2] = min(record[2], 1u);`) and `indirect.rs:155`. `trustno1-coder/VIctory-NVIDIA` (`216bca964`) and `vktory6/VKtory` (`greenfield/vkback/shaders/clamp.comp:10-15`) confirmed that the title writes `[x, 0, 0]` records and that this clamp drops valid geometry. "A two-line, 1-hour change (`RESEARCH-PERF-DEEP-DIVE.md:62` ranked it #5 at Hours), not Days, and should run before Option B's mesh-draw benchmarks so performance is measured on a complete scene." Once fixed, the records "will render the missing geometry (adding real GPU work while fixing visual bugs)".
- **Asked change**: take the clamp rule out of option F as its own early item (count, then fix), before the mesh measurements.
- **Reviews disagree**: on what the `dropped` figure counts (finding 55). G expects fewer wasted dispatches; M and K expect the correct frame to cost more.

### 55. The frame line's `dropped` figure does not count the records the clamp zeroes

- **Draft**: line 96 ("the frame line's `dropped` figure is 145 to 215 draws a frame. The deep dive (section 1.3) suspects the clamp's rule for mesh records of dropping valid ones").
- **Claim to judge**: `dropped` counts draws the host rejects on the CPU (when `State::prepare` returns false: a missing pipeline or view); records zeroed on the card by the clamp are not in it; so the draft joins two different mechanisms, and the 145 to 215 figure is not evidence for the clamp rule.
- **Who said what**:
  - M: "The frame line's `dropped` counter (145 to 215 draws a frame, `draw.rs:5184`) counts draws rejected on the CPU when `State::prepare` returns `false` (missing pipeline or descriptor view). Mesh records zeroed on the GPU by `min(v, 1)` in `batch::SOURCE` are not in that `dropped` counter—they still execute on the GPU as `(x, 0, 0)` indirect mesh draws, paying full CPU `State::bind` cost, clamp-job cost, and CP `DISPATCH_MESH_INDIRECT_MULTI` packet cost while rendering nothing." Count `record[1] == 0 || record[2] == 0` in the budget buffer's diagnostic words instead.
- **Asked change**: separate the two in option F; count the zeroed records on their own.
- **Reviews disagree**: G ("testable by counting the `dropped` figure"), D ("consistent with the frame line's 145–215 dropped draws/frame") and Q link the figure to the clamp rule, as the draft does.

### 56. Option F is a precondition of option B's fix phase

- **Draft**: lines 78, 115.
- **Claim to judge**: option B's "skip state that did not change" needs the correct tracker that step 13 lacked, so correctness work must come before B's fixes and is not independent of them.
- **Who said what**:
  - Q: "F is a prerequisite for B's fix phase, not independent. Skip-unchanged-state needs a correct tracker; the dropped-draws clamp `min(v,1)` lead is also correctness. Sequence F before B's fix phase." And under step 13: "This matters because B's 'skip state that did not change' inherits the same tracker debt."
- **Asked change**: order F before B's step 5.

### 57. Option D is concrete and should be tried at once

- **Draft**: lines 88, 105, 115.
- **Claim to judge**: a setting that lowers the load already exists (`CONSOLE=series-s`; `run.sh` defaults to `series-x`), so option D is one run with the `draws` counter, not a search in the title's menu, and should come early in the order.
- **Who said what**:
  - K: "Try title settings in parallel because Option D is cheap; report the resulting native workload and graphics differences."
  - G: "D and E should be pulled forward, not parked as 'any time'." "Lciarallo's fork sits at ~37 fps from config tuning alone, which bounds D's value as small but nonzero."
  - D: "D and E are worth doing immediately because they cost one run each and don't block anything else."
  - Q: "D should be first, not last. fps follows draws (31–37 at 5k vs 25 at 9k); an hour, no risk, highest-certainty gain. The draft calls it 'the cheapest gain there is' but orders B/A first."
  - O: "D is concrete already: `CONSOLE=series-s` is in the README. VIctory-AMD recommends Series S; ReVIctory and PedroRBC measured little or no gain. One run with the `draws` counter. BuildWatch scores on the Series X profile, so D does not move that number."
  - M: "`run.sh:66` defaults to `--console "${CONSOLE:-series-x}"`. Since BuildWatch's #1 AMD build (`VIctory-AMD`) and #7 build (`PastiiJay/klbf-lab`) specifically use `series-s` … testing `CONSOLE=series-s` (alongside in-game detail settings) is a zero-code, single-run check that should happen immediately."
- **Asked change**: name the console profile in option D; move D up.
- **Reviews disagree**: on what it is worth: Q "highest-certainty gain"; O "little or no gain" measured elsewhere, and not counted by BuildWatch.

### 58. Option E is not a frame-rate option, and the history of `run.sh` holds no answer

- **Draft**: lines 92, 106, 115, 161.
- **Claim to judge**: (a) generated frames do not change the title's frame rate and are switched off in the scoring the project is compared by, so option E should be kept apart from the frame-rate options; (b) `DISABLE_LSFGVK=1` and the cleared variables are in the first commit of `run.sh` with no reason recorded, so the draft's "to check first: why it was turned off (the history of `run.sh`)" and the open question cannot be answered from history.
- **Who said what**:
  - K: "Option E can improve displayed smoothness, but must not count as native frame-rate or readiness progress. Vesper likewise explicitly defers frame generation until native 30 fps is reached."
  - D: "Option E (frame gen) buys perceived smoothness but nothing on buildwatch's score, so it should be ranked against the real goal."
  - Q: "`run.sh` sets `DISABLE_LSFGVK=1` and unsets `MLFG_UPGRADE`/`FSR_FG_WATERMARK` with no comment why. Buildwatch benchmarks with FG disabled and bars stable 30 fps — FG is cosmetic and doesn't count toward playable. Fine as an experiment, not a real gain."
  - O: "BuildWatch scores with frame generation off, and generated frames from a 27 fps base do not meet 'stable 30'. Keep it as a comfort toggle and remove it from the frame-rate table."
  - M: "Checking `git log` confirms `DISABLE_LSFGVK=1` and `unset MLFG_UPGRADE FSR_FG_WATERMARK` (`run.sh:33-34`) have been present since the squashed initial import (`3d99785`) with no recorded rationale. Under BuildWatch's scoring rules, frame generation is disabled during verification, so Option E buys perceived smoothness for local play but zero native-FPS progress. Treating it as a separate one-run check is right."
  - G: "on 'why is FG off in `run.sh`': checked — `DISABLE_LSFGVK=1` and the cleared FSR-FG variables are in the initial commit, with no recorded reason anywhere in the four commits touching `run.sh`. The history holds no answer; skip the archaeology and spend the one run." HioShan's fork "already demonstrates frame generation working on RDNA with its own presentation thread (with a known lock issue, which partially answers the draft's 'does the layer work with this presentation path': it needs the single-call serialization fix)".
- **Asked change**: take E out of the frame-rate comparison or mark it as shown frames only; drop the history check and the open question.
- **Reviews disagree**: G wants E pulled forward ("E is one run for a doubled shown rate", scored on "perceived playable fps"); K, D, Q, O and M say it does not count.

### 59. The control run comes first and blocks every comparison

- **Draft**: line 113 (step 3 of 5).
- **Claim to judge**: until the 2 to 3 ms shift after the Mesa rebuild is explained, no new game number can be compared with an old one, as the draft itself says; so the control run must be the first step, not the third, and should record the driver build and pipeline-cache state.
- **Who said what**:
  - K: "Run the clean post-Mesa control first, followed by interleaved A/B controls with driver and pipeline-cache identity recorded."
  - G: "The draft's proposed step 3 (control run before any comparison) is the right call and should be step 1."
  - D: "the control gates every comparison … it just deserves 'blocking,' not 'step 3 of 5.'"
  - M: "Run the clean post-Mesa-rebuild control (Proposed Order #3 → #1)."
  - O: places it second, after the changes that need no game.
  - Q: places it third, "before any further A/B".
- **Asked change**: move the control run to the front of section 5 and call it blocking.

### 60. The evidence from VKtory is read too narrowly in option C

- **Draft**: line 84.
- **Claim to judge**: VKtory cut its measured GPU time from about 62 ms to 34 to 36 ms by moving clamps into epoch prologues; the draft cites VKtory only as showing "the same picture", and leaves out the lesson that clamp scheduling and serialization can dominate GPU time and that the bottleneck then moves to the CPU.
- **Who said what**:
  - K: "VKtory reduced measured GPU time from approximately 62 ms to 34–36 ms by moving clamps into epoch prologues and removing associated render-pass breaks. That does not prove a native backend is necessary, because the current tree already batches clamps. But it also cannot be cited merely as evidence that a backend change leaves the same row of work. The transferable lesson is that clamp scheduling and serialization can dominate GPU time—and that once fixed, the bottleneck can migrate to the CPU."
  - D: "VKtory's big win (clamp-per-epoch batching, 62→34 ms) is already implemented in this tree (`indirect/batch.rs`), so Option C's residual value is correctly judged."
  - Q: "The draft's dismissal of C is well-grounded." VKtory is slower today (17 to 23 fps) with a 33 to 65 ms CPU renderer wall.
  - M: VKtory's "big GPU win (61.9 ms → 34.4 ms from epoch-level clamp batching) is already captured by `indirect/batch.rs`"; its 33 to 65 ms CPU renderer thread shows option C "is rightly rejected for frame rate".
- **Asked change**: state what VKtory's result does and does not show.
- **Reviews disagree**: D, Q and M find the draft's treatment of option C well founded as it is.

### 61. A missing option: making the translated shaders themselves cheaper

- **Draft**: section 3; line 67 touches it only as "what the translator adds to each shader".
- **Claim to judge**: other projects report measured gains from translator-side shader work (clean-up passes, cheaper emulation of single instructions); the draft has no option or step that names instruction count or arithmetic cost of translated shaders.
- **Who said what**:
  - Q: "`myokex/victory-amd`: `VICTORY_SHADER_OPT` cleanup passes cut host instruction count ~43 %, worth ~20 ms GPU/frame on its machine. This is a lever the draft omits — translator-side shader optimization (instruction count / VGPR pressure / occupancy). Deep-dive §5 solution 9 covers part of it, but §3 has no option for it. Caveat: tiny grids can't fill the card, so occupancy alone won't help much; but shortening each small dispatch's alone-latency is exactly the claimed gap. … myokex's number is on a different, NVIDIA-focused GPU/state — not directly transferable."
  - O: "G, translator ALU cost. ReVIctory found 759k `v_mul_legacy` emulations a frame. `VICTORY_LEGACY_MUL=data` saved 1.46 ms (−5 %) on the card."
- **Asked change**: add it as an option or as a named part of option B.

### 62. A missing option: one run of upstream on this card, to see whether the stack or the branch has lost speed

- **Draft**: not present.
- **Claim to judge**: upstream's README claims 44 fps at 1080p (Series X, ray tracing off, RX 9070 XT) and ReVIctory times all title compute at 10.84 ms in 2,947 commands against 18.4 ms here; one run of upstream `main` at its README settings on this card is a cheap check the draft lacks.
- **Who said what**:
  - O: "H, reconcile with upstream. Upstream's README (27 Nov, before `nosam`) claims 44 fps at 1080p, Series X, ray tracing off, on an RX 9070 XT. ReVIctory's replay times all title compute at 10.84 ms in 2,947 commands (RX 9070 XT, native D3D12), against 18.4 ms here. Different cards, OS and area, but one run of upstream `main` at the README's settings on this card is the cheapest way to learn whether the stack or branch has lost speed."
- **Asked change**: add the run.
- **Reviews disagree**: Q says "Upstream is ~1 fps in the world; xmem's batching + patched RADV + page moves is far ahead."

### 63. The draft states no target; against the common bar of a stable 30 fps only 4 to 5 ms are needed

- **Draft**: sections 1, 4 and 5.
- **Claim to judge**: the draft never says what frame time it is aiming for; the bar the project is compared by is a stable 30 fps (33.3 ms), so from 35 to 40 ms a frame only about 4 to 5 ms have to be found, which changes how the options weigh.
- **Who said what**:
  - D: "the draft's ~10 ms gap is literally the difference between the current ~27 fps and the 'stable 30' bar — closing even half of it clears the bar, which is the strongest practical justification for the whole session."
  - M: "sustaining 25–28 fps (35–40 ms) in dense open-world play on an RX 7900 XT … means you only need ~4–5 ms/frame (~10–15 %) to clear BuildWatch's stable 30 FPS bar. Even if only a third to half of the §6 gap is recoverable, it is enough to cross 30 fps." BuildWatch tests with upscaling on and frame generation off and scores FPS, stability, graphics and story.
  - K: "BuildWatch's methodology is relevant here: FPS, graphics, and stability are separate measures."
  - Q: BuildWatch's bar is "stable 30 fps without constant drops".
  - O: caveat: "BuildWatch figures do not always match the projects' own numbers. Vesper is listed at ~38 fps on an RX 9070 XT, but its README gives about 20 fps p50 in its driving benchmark. … Use the repos' own measurements, not the ranking, for targets."
- **Asked change**: state the target and what it needs.

---

## Appendix 1. Statements of agreement with the draft (no change asked, not judged)

Kept so that nothing from the reviews is lost. Where a review agrees with the draft on a point another review attacks, that is recorded under "Reviews disagree" in the finding.

- The diagnosis (a serial row of about 12,000 small pieces; no single hot shader) is right: G, D, Q, O, M; K finds it "plausible", supported by the status registers.
- Option B is the best lead: K, G, D, Q, O, M.
- Option B's four proposed variants are the right core: G, D, Q, M; K "appropriate".
- The arithmetic of section 6 is internally consistent: G, D, M.
- The 14 pipelines of steady size show a per-dispatch cost that varies at fixed size, whatever the reading: Q.
- `512416d975ace48b` is a clean case worth keeping: D.
- The stretch counter is a good first measurement for option A in the kill direction: G, D, Q, M.
- "Weeks, high risk" for option A is right: D, Q.
- Option C is rightly not proposed: D, Q, M.
- Step 15's count (0 of 7,516 can join) settles draw joining: K, G, D, M.
- The self-flagged weak points in the issue (the cut at 96, the Mesa rebuild, mesh draws unmeasured, local logs) are real: G.
- The measured nulls are a result in themselves: G, Q.

## Appendix 2. The order of work each review proposes

| Step | K | G | D | Q | O | M |
|---|---|---|---|---|---|---|
| 1 | Clean control run after the Mesa rebuild, then interleaved A/B with driver and pipeline-cache identity | Control run first | Resolve stamps once per list, or a control run without stamps | Batched resolve in `rtstamps` and a stamped floor calibration; measure section 6 again | No game: deferred resolve, histogram, zero-group count; stamped calibration of `batch_costs`; every floor variant with and without `nosam`, card awake | Control run after the Mesa rebuild |
| 2 | Quantify dropped or wrong work | D and E pulled forward | Count and fix the `min(v,1)` rule | D: one run | One control run, every test switch off | Count and fix the `[x,0,0]` clamp rule; test `CONSOLE=series-s` |
| 3 | Correct the stamp analysis: context, uncut totals, saturated intervals apart | Clamp `min(v,1)` fix out of F | Option B's variants with the two additions | Control run | One run without `nosam` (and one of upstream `main`) | `rtstamps` resolve once per list; uncut session totals |
| 4 | Extend both existing benchmarks: decomposed compute and indirect mesh, then translated replays | Option B's variants with the four additions | A stays gated by the stretch counter | B's variants with the missing ones; `bare_cost` mesh floor now | One diagnostics run with deferred resolve, uncut list, empty-dispatch counts; derive the gap again | Expanded floor matrix in `bare_cost`, compute and mesh |
| 5 | Title settings in parallel | Option A's counter with aliasing | D and E at once | F's tracker correctness before B's fixes | B: memory sweep and replay of real shaders; then batch-table move, `BIND_FILTER`, per-draw dedup | Option A's upgraded stretch counter |
| 6 | Dependency graph and two-queue microbenchmark before option A | | | A's stretch and clamp-handover counter | D at any point; A only if slack is large; E off the list | The winning path: B's fixes, step 8's items, A only if the counter shows it |
| 7 | Choose by measured critical-path impact | | | Untried cheap items into section 4 | | |

(G and D give no numbered order; their columns list their recommendations in the order they weigh them.)

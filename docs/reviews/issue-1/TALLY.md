# Tally of the three verdicts

Findings: `FINDINGS.md`. Verdicts: `VERDICTS-A.md` (the main agent), `VERDICTS-B.md` and `VERDICTS-C.md` (two sub-agents working alone from `VERDICT-BRIEF.md`). A finding is worked into `docs/ARCHITECTURE-PERF.md` when at least two of the three verdicts are TRUE. UNPROVEN counts as not true.

Result: 37 of 66 accepted, 29 not.

| # | Finding | A | B | C | TRUE | Decision |
|---|---|---|---|---|---|---|
| 1 | The stamps resolve after every dispatch, and that drain inflates the title's side of the gap | TRUE | TRUE | TRUE | 3 of 3 | Addressed |
| 2 | "The sum is about the length of the frame, so the pieces run in a row" compares two different runs | TRUE | TRUE | TRUE | 3 of 3 | Addressed |
| 3 | Section 1's table and section 6's totals are different runs, and the draft does not say so | TRUE | TRUE | TRUE | 3 of 3 | Addressed |
| 4 | Floor row 1 (0.2 microseconds) is not "nothing between the dispatches", and it is a throughput figure | TRUE | FALSE | TRUE | 2 of 3 | Addressed |
| 5 | Floor row 2 (2.9 microseconds) is two dispatches, two pipeline switches, root bindings and two barrier groups | TRUE | TRUE | TRUE | 3 of 3 | Addressed |
| 6 | The floor test's worker shader is not empty | TRUE | FALSE | TRUE | 2 of 3 | Addressed |
| 7 | Floor row 3 (12 microseconds) changes several things at once and differs from the batch pass in the game | TRUE | TRUE | TRUE | 3 of 3 | Addressed |
| 8 | The floor mix assigns about 830 waits to the small dispatches without evidence for it | TRUE | TRUE | TRUE | 3 of 3 | Addressed |
| 9 | The floor mix charges a clamp dispatch for every wait, but the title has only 116 to 174 clamp passes a frame | TRUE | TRUE | TRUE | 3 of 3 | Addressed |
| 10 | The floor mix prices about 1,800 dispatches at 0.2 microseconds although the title changes bindings and pipeline before most of them | FALSE | FALSE | FALSE | 0 of 3 | Not addressed |
| 11 | "Above the floor" is not "available": the number should be worded as a ceiling | TRUE | FALSE | TRUE | 2 of 3 | Addressed |
| 12a | With the draft's own numbers and every small dispatch serialized, the gap is 5 to 9 ms and sits in the 118 listed small pipelines | TRUE | UNPROVEN | UNPROVEN | 1 of 3 | Not addressed |
| 12b | With the draft's own numbers and every small dispatch serialized, the gap is 5 to 9 ms and sits in the 118 listed small pipelines | TRUE | TRUE | UNPROVEN | 2 of 3 | Addressed |
| 13 | The 12.8 ms assumes that everything below the cut of 96 pipelines is small | FALSE | TRUE | TRUE | 2 of 3 | Addressed |
| 14 | Sections 1 and 6 contradict each other on where title memory lives | TRUE | TRUE | TRUE | 3 of 3 | Addressed |
| 15 | The status-register samples of step 12 are independent support of the same size, and the draft does not use them | FALSE | FALSE | FALSE | 0 of 3 | Not addressed |
| 16 | `512416d975ace48b` shows a small step that runs alone costs about 10 microseconds, not "several" | FALSE | FALSE | FALSE | 0 of 3 | Not addressed |
| 17 | Row 3 costs more than the title's own average, so the title's small dispatches are already near the efficient end | FALSE | FALSE | FALSE | 0 of 3 | Not addressed |
| 18 | The floor test and the game ran in different driver environments (`nosam`) | TRUE | TRUE | TRUE | 3 of 3 | Addressed |
| 19a | Clocks are not controlled on either side | TRUE | UNPROVEN | UNPROVEN | 1 of 3 | Not addressed |
| 19b | Clocks are not controlled on either side | FALSE | FALSE | FALSE | 0 of 3 | Not addressed |
| 20 | The floor is timed on the CPU, best of six; it should be timed with a stamp pair around the batch and reported as a distribution | TRUE | FALSE | FALSE | 1 of 3 | Not addressed |
| 21 | The reading rests on which pipeline stage the stamps are written at, and that must be confirmed | TRUE | FALSE | FALSE | 1 of 3 | Not addressed |
| 22 | A shortest interval near zero has other readings than "ran beside the dispatch before it" | TRUE | TRUE | TRUE | 3 of 3 | Addressed |
| 23 | `saturating_sub` turns a backward stamp pair into zero and lets it into `least` | TRUE | FALSE | FALSE | 1 of 3 | Not addressed |
| 24 | Empty dispatches enter `least` but not `groups` | TRUE | TRUE | TRUE | 3 of 3 | Addressed |
| 25 | A long interval has other readings than "ran alone behind a barrier, its whole latency" | TRUE | TRUE | TRUE | 3 of 3 | Addressed |
| 26 | The instrument should keep context for each interval and report distributions | TRUE | TRUE | TRUE | 3 of 3 | Addressed |
| 27 | An arbiter other than the intervals is needed: a per-frame timeline | TRUE | TRUE | TRUE | 3 of 3 | Addressed |
| 28 | Missing first variant: a calibration of the instrument | TRUE | TRUE | TRUE | 3 of 3 | Addressed |
| 29 | Missing variant: a barrier alone, and a barrier of the title's kind | TRUE | TRUE | TRUE | 3 of 3 | Addressed |
| 30 | Missing variant: direct against indirect dispatch | TRUE | TRUE | FALSE | 2 of 3 | Addressed |
| 31 | Missing variant: the factors combined | TRUE | UNPROVEN | TRUE | 2 of 3 | Addressed |
| 32 | Missing variant: the translator's descriptor-record chain, or the title's real translated shaders | TRUE | TRUE | FALSE | 2 of 3 | Addressed |
| 33 | The two memory variants should be one sweep in two dimensions | TRUE | FALSE | FALSE | 1 of 3 | Not addressed |
| 34 | Missing variant: push data beyond the inline registers, and bindings split by kind | TRUE | FALSE | FALSE | 1 of 3 | Not addressed |
| 35 | Missing variant: the title's submission pacing | FALSE | FALSE | FALSE | 0 of 3 | Not addressed |
| 36 | Missing variant: thread-group count and a wave shape like the title's | TRUE | UNPROVEN | FALSE | 1 of 3 | Not addressed |
| 37 | Two of the draft's variants are already measured by row 2; a pipeline variant needs a hundred pipelines, not two | TRUE | FALSE | FALSE | 1 of 3 | Not addressed |
| 38 | The variants should extend the existing `bare_cost` harness, and the mesh floor is cheaper than the draft implies | TRUE | FALSE | FALSE | 1 of 3 | Not addressed |
| 39 | The mesh-draw floor should be measured with the compute floor, not after it | FALSE | FALSE | FALSE | 0 of 3 | Not addressed |
| 40 | Option B's step 4 (reading translated shaders) should move up and also look at instruction count and register pressure | TRUE | FALSE | FALSE | 1 of 3 | Not addressed |
| 41 | Row 3 says our own batch pass costs about 1 to 1.5 ms a frame; its job table could move to VRAM | FALSE | FALSE | FALSE | 0 of 3 | Not addressed |
| 42 | Long compute stretches would not show that option A works: what decides is dependency, not adjacency | TRUE | TRUE | TRUE | 3 of 3 | Addressed |
| 43 | A short median stretch does not kill option A either | TRUE | TRUE | TRUE | 3 of 3 | Addressed |
| 44 | "How often a draw follows a dispatch it can depend on" cannot be counted as the host stands | TRUE | TRUE | TRUE | 3 of 3 | Addressed |
| 45 | The hand-over cost ("a kernel round trip, tens to hundreds of microseconds") is not established | FALSE | FALSE | FALSE | 0 of 3 | Not addressed |
| 46 | The title already runs its own compute queue | TRUE | TRUE | TRUE | 3 of 3 | Addressed |
| 47 | Option A is ranked too high and its gain too wide | UNPROVEN | UNPROVEN | FALSE | 0 of 3 | Not addressed |
| 48 | "Ruled out by a test run each" is too strong a heading | TRUE | TRUE | TRUE | 3 of 3 | Addressed |
| 49 | Memory placement (steps 2 and 6) is not ruled out | TRUE | TRUE | TRUE | 3 of 3 | Addressed |
| 50 | Step 13 failed on correctness; it did not refute the idea | FALSE | FALSE | FALSE | 0 of 3 | Not addressed |
| 51 | The frame-time nulls of steps 14 and 15 are confounded by the Mesa rebuild | TRUE | TRUE | TRUE | 3 of 3 | Addressed |
| 52 | "What lies between the pieces is used up" leaves out items the plan itself still lists as open | TRUE | TRUE | TRUE | 3 of 3 | Addressed |
| 53 | Context rolls are measured (7.5 % of samples) and no option names them as a target | TRUE | TRUE | TRUE | 3 of 3 | Addressed |
| 54 | The clamp's rule for mesh records (`min(v, 1)`) should leave option F and move to the front | TRUE | TRUE | TRUE | 3 of 3 | Addressed |
| 55 | The frame line's `dropped` figure does not count the records the clamp zeroes | TRUE | TRUE | TRUE | 3 of 3 | Addressed |
| 56 | Option F is a precondition of option B's fix phase | FALSE | FALSE | FALSE | 0 of 3 | Not addressed |
| 57 | Option D is concrete and should be tried at once | TRUE | TRUE | TRUE | 3 of 3 | Addressed |
| 58a | Option E is not a frame-rate option, and the history of `run.sh` holds no answer | FALSE | FALSE | FALSE | 0 of 3 | Not addressed |
| 58b | Option E is not a frame-rate option, and the history of `run.sh` holds no answer | TRUE | FALSE | FALSE | 1 of 3 | Not addressed |
| 59 | The control run comes first and blocks every comparison | FALSE | FALSE | FALSE | 0 of 3 | Not addressed |
| 60 | The evidence from VKtory is read too narrowly in option C | FALSE | FALSE | TRUE | 1 of 3 | Not addressed |
| 61 | A missing option: making the translated shaders themselves cheaper | TRUE | FALSE | FALSE | 1 of 3 | Not addressed |
| 62 | A missing option: one run of upstream on this card, to see whether the stack or the branch has lost speed | FALSE | FALSE | TRUE | 1 of 3 | Not addressed |
| 63 | The draft states no target; against the common bar of a stable 30 fps only 4 to 5 ms are needed | TRUE | TRUE | TRUE | 3 of 3 | Addressed |

## Accepted: where each is worked in

| # | Where in `docs/ARCHITECTURE-PERF.md` | Statements under the finding that were left out, because a verdict showed them wrong or unchecked |
|---|---|---|
| 1 | Section 6, "How the stamps were taken"; option B step 2; section 5 step 2. `PERF-PLAN.md` step 16 note. | O's "starts on an empty card" (the resolve's copy dispatch is in flight); Q's 25 against 27 fps; any statement that the sums are too high by a known amount. |
| 2 | Section 1: the table names its run and frame rate; the sum is kept with its hedge; the claim rests on step 12. | "16 ms of instrumentation overhead" as a measured figure. |
| 3 | Section 1 (table: step 11; pipeline list: step 16) and section 6 (run named, with its frame rate). | none |
| 4 | Section 6, floor table row 1 and its reading. | none |
| 5 | Section 6, floor table row 2 and its reading (1.45 microseconds marked as an inference). | none; the two counts of root parameters agree. |
| 6 | Section 6, description of the floor test; option B says "a trivial dispatch". | none |
| 7 | Section 6, floor table row 3 (seven views, 4 groups) and the reading "a lead and no more". | "1.6 groups": the run shows about 1.4. |
| 8 | Section 6, "What that figure rests on", first point. | none |
| 9 | Section 6, "What that figure rests on", second point. | Q's reason (the number of clamp passes); the cause is the second dispatch and barrier in each iteration. |
| 11 | Option B "Gain", section 4 row B, section 5 step 2, section 6 ("a ceiling for option B"); "measured gap" removed. No range given: 12a did not pass. | The ranges "5 to 9" and "5 to 10 ms" (12a: 1 of 3). |
| 12b | Section 6, "Where the cost is"; option B step 5. | "Already at the serialized floor". |
| 13 | Section 6, "The pipelines": the assumption stated, the cut corrected from 0.03 to about 0.05 ms, `port:` scopes named; uncut totals in the next build. | none |
| 14 | Section 6, "Where it can sit", and the first row of section 1's table: title memory is a small candidate at most, the driver's buffers are untested. | G's "the surviving candidates are … not load source". |
| 18 | Section 6, "The driver setting"; section 5 steps 2 and 4; section 7. Deep dive line corrected. | "Every dispatch loads its push data over the bus": only shaders that read beyond their inline registers. |
| 22 | Section 6, "How to read a pipeline's shortest dispatch and its mean". `PERF-PLAN.md` step 16 note. | G's "overlap survived the stamps", D's "harmless", quantization as a cause. |
| 24 | Section 6 (reading of a near-zero shortest; what the next build prints); section 7. | "Common in GPU-driven culling" for this title. |
| 25 | Section 6 (reading of a long interval; the large pipelines' "shader's own work" marked as an inference). | G's submission starvation and interleaved draw time inside an interval; partial overlap between two title dispatches. |
| 26 | Section 6, "What the next diagnostics build should print"; section 5 steps 2 and 5. | none |
| 27 | Section 6, "What checks this", with the limits both verdicts named. | "Settles this cheaply". |
| 28 | Option B step 2; section 5 step 2. | none |
| 29 | Option B step 3, second variant. | Which barrier is heavier (D against O): not measured. |
| 30 | Option B step 3, first variant. | M's count of 961 indirect dispatches. |
| 31 | Option B step 3, last variant. | M's exact recipe; "superlinear". |
| 32 | Option B step 3 (the chain built like `record_range` and `record_slot`) and step 5 (real translated shaders run in the harness). | "The draft has no variant for it". |
| 42 | Option A, counters and "What the counters decide"; section 4 row A; section 5 step 6. | K's full dependency graph (not possible as the host stands). |
| 43 | Option A, "What the counters decide": time-weighted share in place of the median. | "Two independent chains" as a fact about this title. |
| 44 | Option A, the dependence counter with its stated proxy. | O's "a stage-level counter will overstate the opportunity" (it understates). |
| 46 | Option A, "What the title does itself" and form 1; section 7. | O's "kept on the graphics queue by the authors"; O's check from the kernel trace (the host has one queue, so the answer is known). |
| 48 | Section 1: the table renamed, with a column for how firm each row is. | none |
| 49 | Section 1, first row of that table. | VKtory's +16 to 21 %; "gains" where one run shows differences within noise. |
| 51 | Section 1, rows for steps 14 and 15. | none |
| 52 | Section 2, last paragraph; section 4, second table. | VKtory's −2.0 ms from dynamic state (its own backend re-recorded it; it does not transfer); M's 25 to 64 placed copies (the log says 25 to 32); the uncounted texture transitions (not checked). |
| 53 | Section 4, second table, last row. | Q's "B's state skipping reduces rolls". |
| 54 | New option G; section 4 row G; section 5 steps 3 and 4. | The link to the `dropped` figure; "dispatched for nothing" as a saving. |
| 55 | Option F rewritten; option G ("not in any counter"). Deep dive section 1.3 corrected. | none |
| 57 | Option D; section 4 row D; section 5 step 4. | "Highest-certainty gain"; figures from other forks. |
| 63 | Section 1, first paragraph; section 2; section 5 step 6. | D's "the 10 ms gap is the difference between 27 fps and 30"; "only 4 to 5 ms" for the worst frames. |

## Not accepted

Nothing from these went into the document. The one-of-three cases are listed with what the single TRUE rested on, in case one of them is worth a second look.

| # | Finding | The TRUE verdict and its ground |
|---|---|---|
| 12a | With the draft's own numbers and every small dispatch serialized, the gap is 5 to 9 ms and sits in the 118 listed small pipelines | A: With every small dispatch taken as serialized the gap is 5.3 to 9.3 ms; the arithmetic holds. |
| 19a | Clocks are not controlled on either side | A: The floor test runs alone on an idle card with nothing keeping the clocks up; the repository documents the effect. |
| 20 | The floor is timed on the CPU, best of six; it should be timed with a stamp pair around the batch and reported as a distribution | A: The floor is CPU wall time over submit and wait, best of six; `bare_cost` times one stamp pair around a batch. |
| 21 | The reading rests on which pipeline stage the stamps are written at, and that must be confirmed | A: The draft relies on a bottom-of-pipe stamp and cites only `rtstamps.rs`; the fact checks out in the draft's favour. |
| 23 | `saturating_sub` turns a backward stamp pair into zero and lets it into `least` | A: `end.saturating_sub(start)` goes straight into `least`. |
| 33 | The two memory variants should be one sweep in two dimensions | A: Location and chain depth are proposed as separate variants; their product is the candidate. |
| 34 | Missing variant: push data beyond the inline registers, and bindings split by kind | A: RADV uploads push data only for a shader that reads beyond its inline registers; setting constants in front of the trivial worker does not take that path. |
| 36 | Missing variant: thread-group count and a wave shape like the title's | A: The floor is one group of one thread; 41 % of sized title dispatches ask for more than one group. |
| 37 | Two of the draft's variants are already measured by row 2; a pipeline variant needs a hundred pipelines, not two | A: Row 2 already alternates two pipelines and sets six root parameters per iteration within 2.9 microseconds. |
| 38 | The variants should extend the existing `bare_cost` harness, and the mesh floor is cheaper than the draft implies | A: `bare_cost` exists with eight variants and card-side timing; the draft does not mention it. |
| 40 | Option B's step 4 (reading translated shaders) should move up and also look at instruction count and register pressure | A: The variants cannot be made title-like without knowing what the listed shaders do; reading them is desk work and needs no run. |
| 58b | Option E is not a frame-rate option, and the history of `run.sh` holds no answer | A: The history gives no reason, but the lines came in `2773fdf`, not in the first commit. |
| 60 | The evidence from VKtory is read too narrowly in option C | C: VKtory's "same picture" capture was taken before its clamp fix cut GPU time 61.9 → 34.4 ms; the draft cites it without that. |
| 61 | A missing option: making the translated shaders themselves cheaper | A: Measured gains from cheaper translated arithmetic exist elsewhere; the draft names only loads and checks, and writes the large dispatches off. |
| 62 | A missing option: one run of upstream on this card, to see whether the stack or the branch has lost speed | C: Upstream's README (`3d99785`) claims 44 fps at 1080p, Series X, RT off, RX 9070 XT; the draft has no run reconciling that. |

None of three: 10, 15, 16, 17, 19b, 35, 39, 41, 45, 47, 50, 56, 58a, 59.

## Final round on three findings

Asked for by the owner after the first tally: findings 19a, 34 and 58b, each 1 of 3 in the first round, judged again by five reviewers working alone from `final/BRIEF.md`: A (the main agent) and four new sub-agents D, E, F and G. The claims were restated to the part that bears on the draft; for 58b that removed the detail "in the first commit", which the first round had found false. Accepted at 3 of 5 TRUE. Verdicts: `final/VERDICTS-*.md`.

| # | Finding | A | D | E | F | G | TRUE | Decision |
|---|---|---|---|---|---|---|---|---|
| 19a | The floor test's clocks are not controlled | TRUE | TRUE | TRUE | TRUE | TRUE | 5 of 5 | Addressed |
| 34 | The binding variant does not reach the driver's upload path | TRUE | TRUE | TRUE | TRUE | TRUE | 5 of 5 | Addressed |
| 58b | The history of `run.sh` does not say why frame generation is off | TRUE | TRUE | TRUE | TRUE | TRUE | 5 of 5 | Addressed |

| # | Where in `docs/ARCHITECTURE-PERF.md` | Statements left out, because a verdict showed them wrong or unchecked |
|---|---|---|
| 19a | Section 6: the description of the floor test and one more point under "What that figure rests on"; option B step 3 and section 5 step 2 (every variant with the clocks held up and recorded). | ReVIctory's 49-51 against 33.9 ms (another card and driver; the repository's own `awake.rs` figures are used); any direction for the gap as a whole; "`awake.rs` is for exactly this" (its own load joins the measurement, which the text says). |
| 34 | Option B step 3, the binding variant: its shader must read its constants, with one case past RADV's register limit, and with `nosam`. | "64 root constants + 6 root views" (cannot be built: a root signature holds 64 dwords); the trigger stated as the size of what the host sets (it is what the compiled shader reads). |
| 58b | Option E, section 4 row E and the last open question: the lines came with upstream commit `2773fdf`, no reason recorded. | "In the initial commit" and "four commits" (it is `2773fdf`, the fourth of five); "skip the archaeology" as a conclusion about whether the layer works. |

With these three, 40 of the 66 verdict units are worked into the document.

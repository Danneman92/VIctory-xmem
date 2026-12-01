# Draft: what is left for frame rate, and what each option would take

Status: a draft for discussion, written in the night of 2026-12-01 on branch `perf`, at the end of the measurement session recorded in `docs/PERF-PLAN.md` (steps 1 to 15). Nothing in it is built. Where a statement is an inference and not a measurement, it says so.

## 1. Where we are

Measured on this machine (RX 7900 XT, FSR quality at 1440p, ray tracing off, 7,500 to 10,000 draws a frame, about 27 fps):

| Work in one frame | Count | Time when run alone | Each |
|---|---|---|---|
| Title compute dispatches | 2,860 | 18.9 ms | 6.6 microseconds |
| Title mesh draws | 8,150 | 15.4 ms | 1.9 microseconds |
| Title ordinary draws | 1,350 | 3.9 ms | 2.9 microseconds |
| FSR | 1 | 1.25 ms | |

- The sum is about the length of the frame. So the card runs these roughly 12,000 pieces one after another, with little overlap.
- The card's command processor is held at a barrier in a third of all samples, and at an end-of-pipe event in another 12 %. A shader stage is busy in 80 % of samples. Board power is 57 %.
- Render resolution barely changes the frame rate. Draws per frame do: about 31 to 37 fps at 5,000 draws, about 25 at 9,000.

Ruled out by a test run each (no gain within what one run can show):

| Idea | Step |
|---|---|
| Where title memory lives (page moves, a VRAM copy of the descriptor records) | 2, 6 |
| Waiting only for stages that wrote something | 13 |
| The barrier's own cache flush, and the cold cache it leaves | 11, 14 |
| Fewer clamp passes (116 instead of 174) | 15 |
| Joining consecutive indirect draws (0 of 7,516 can join) | 15 |

What the compute time is made of, from the step 11 log: no single pipeline matters. The largest one takes 0.86 ms of the 18.8. The six to eight that the log names per report add up to about 4 ms. The rest, about 2,300 dispatches and 15 ms, sits in pipelines that each take less than the twelfth entry of the list, about 0.45 ms. That means at least 30 more pipelines, none above 2.5 % of the compute time [inference from the list's cut-off]. A dispatch costs between 2 and 40 microseconds depending on the pipeline. The cheapest frequent one costs 2.0 microseconds, 424 times a frame.

The diagnostics run of tonight lists every pipeline with its count, its time, its shortest single dispatch and, where the title gives them directly, its thread groups. Section 6 has the place for those numbers.

## 2. What an option has to change

The frame is a sum of small pieces in a row. Three things can make that sum smaller:

1. Fewer pieces in the row: run some of them beside the others.
2. Cheaper pieces: less time for each dispatch or draw.
3. Fewer pieces at all: ask the title for less.

Everything tried so far worked on what lies between the pieces (waits, flushes, clamps, caches). That is used up.

## 3. Options

### A. Run the title's compute beside its drawing (a second queue)

What: send stretches of the title's compute dispatches to a compute queue of their own, so the card works on them while the graphics queue draws. The card has separate compute rings for this.

What we know: nearly every title barrier follows a dispatch (step 13), so the compute steps depend on each other in chains. What we do not know is how the chains and the draws interleave: whether compute comes in a few long stretches that later draws depend on only at their end, or in thousands of short ones between draws.

Gain: at most the overlap of 19 ms of compute with 19 ms of drawing, so a frame of about 20 ms in the ideal case. The real figure depends on the dependencies and could be near zero.

Hard parts:
- A hand-over between queues costs a kernel round trip (tens to hundreds of microseconds), so it only pays for long stretches.
- Every resource a stretch touches must be safe to use from two queues at once. Title memory read in place and the clamp's scratch buffers are in that set.
- An order mistake means a draw reads arguments before they are written. The clamp bounds the values, but the clamp pass itself has to be ordered too. This is the kind of mistake that hung the card before, so it needs a verify mode from the first day.

Effort: weeks. Risk: high.

First step, no risk: a counter in the diagnostics build for the lengths of compute-only and draw-only stretches per list, and how often a draw follows a dispatch it can depend on. If the median compute stretch is a handful of dispatches, this option is dead and we know it for the price of one run.

### B. Make every piece cheaper

Because no pipeline stands out, a fix has to be something every translated dispatch or draw has in common:

- What the translator adds to each shader: the indirection through descriptor records, bounds checks, the way title memory is addressed.
- What each dispatch and draw sets before it runs: a block of root constants per stage on every draw, not compared with the last values; root views set again on every draw; and in the driver a copy of the push data into an upload buffer whose address the shader then has to load.
- The floor of the stack itself: what an empty dispatch followed by a barrier costs through vkd3d-proton and RADV on this card.

Gain: section 6 has the first numbers. The stack's floor for a small dispatch is far below what the title's small dispatches cost: about 10 ms of the 18 ms of compute a frame is above that floor [inference, with the caveats given there]. Mesh draws have not been measured this way yet.

First steps, none needs the game:
1. Done: the floor on the card (section 6).
2. Find what lifts a dispatch from the floor to the title's 5 to 8 microseconds, with variants of the same test, one change at a time: another pipeline for every dispatch; root constants and tables set before every dispatch as `State::bind` does; a shader that loads from memory the CPU shares, against card memory; loads that depend on each other.
3. The same test for small indirect mesh draws.
4. From the run's list, read three pipelines of the small frequent kind in translated form next to the title's original: loads from memory per thread and what depends on what.
5. Then fix what the variants point at: skip state that did not change, or change how translated shaders reach their data.

Effort: days per finding. Risk: low to medium, and of the visual kind.

### C. A native Vulkan backend

VKtory does this. It owns barriers, render passes and indirect draws directly. But its own capture of this title on an RDNA4 card shows the same picture as ours: long chains of small mesh draws running one at a time with almost no waves in flight. So a different backend alone does not remove the row of pieces. It is a different project, measured in months. Not proposed. Worth watching.

### D. Ask the title for less

Frame rate follows draws per frame. If the title has a mode or setting that lowers how much it draws or computes (a performance mode, a detail distance), that is the cheapest gain there is. To check: whether such a setting exists in the title's menu, and what it does to the `draws` figure of the frame line.

### E. Frame generation

`run.sh` turns the frame generation layer off (`DISABLE_LSFGVK=1`) and clears the FSR frame generation variables. Shown frames could double at the cost of latency and artifacts, with no change to how the title's frame is made. To check first: why it was turned off (the history of `run.sh`), and whether the layer works with this presentation path. One test run.

### F. Stop here for frame rate, fix what is seen

Every run tonight showed late textures, flicker and odd shadows, all older than this session. One concrete lead from the logs: the frame line's `dropped` figure is 145 to 215 draws a frame. The deep dive (section 1.3) suspects the clamp's rule for mesh records of dropping valid ones. Dropped draws would look like missing or late objects.

## 4. How the options compare

| Option | Possible gain | Effort | Risk | Decided by |
|---|---|---|---|---|
| A. Second queue | 0 to 17 ms a frame | Weeks | High, hangs | Stretch lengths (one diagnostics run) |
| B. Cheaper pieces | Up to about 10 ms a frame in compute [inference], mesh draws not measured | Days per finding | Low to medium | The variants of the floor test |
| C. Native backend | Unknown, not the row itself | Months | High | Not proposed |
| D. Title settings | Whatever fewer draws give | An hour | None | Looking in the menu |
| E. Frame generation | Shown frames, not real ones | One run to try | Low | Why it is off |
| F. Correctness | No frame rate | Days | Low | Your priority |

## 5. Proposed order

1. Done: tonight's diagnostics run and the floor test are in section 6.
2. Option B's variants of the floor test (first steps 2 and 3). No game needed. This is now the lead: it has a measured gap behind it.
3. One control run of the normal build with every test switch off. The two runs since the Mesa rebuild were 2 to 3 ms slower at 8,000 draws than the two before it; until that is explained, no new number can be compared with an old one.
4. The stretch counter of option A and the uncut pipeline list, in the next diagnostics run that is needed anyway.
5. Then choose: B as far as the variants carry, A if the stretches are long, otherwise F. D and E can be tried at any point; each costs one run.

## 6. Numbers from the diagnostics run of 2026-12-01

Run `local/run/play-20261201-023547.log`, 125 reports of 5 s in play. The sampled totals a frame: compute 18.4 ms in 2,650 dispatches, mesh draws 13.2 ms in 6,377, ordinary draws 3.8 ms in 1,256.

### The pipelines

The new line lists 96 pipelines per report, 179 different ones over the run. They add up to 13.1 ms in 1,016 dispatches a frame. The other 5 ms and 1,600 dispatches are in pipelines below the cut of 96, each under 0.03 ms a frame, so there are several hundred of those [inference; the cut was mine, and the next diagnostics run should print session totals without one]. Half of the compute time takes 39 pipelines.

Two kinds stand apart:

| Kind | Pipelines | Dispatches a frame | Time a frame | Each |
|---|---|---|---|---|
| Large, about once a frame (thousands to 51,360 thread groups) | 61 | 44 | 5.6 ms | 126 microseconds |
| Small and frequent | 118 | 976 | 7.7 ms | 7.9 microseconds |

- The large ones are steady: for the 27 with a fixed size the mean is 1.18 times the shortest. That is the shader's own work, on a full card. Nothing to gain there short of changing the shaders.
- The small ones are not. Of the dispatches whose size the title gives directly, 59 % ask for one thread group and 83 % for 64 or fewer. Among the 14 pipelines with a steady size (609 dispatches a frame) the median mean is 6.2 microseconds and the median shortest 1.9; in 10 of the 14 the shortest is under a third of the mean. The most frequent pipeline of all (`e30970f1727063fd`, 424 times a frame, one group) has a mean of 2.0 microseconds and a shortest near zero.
- What the swing means: an interval is counted from the end of the work ahead of it (`host/rtstamps.rs`). A small dispatch with no barrier in front runs beside the one before it and finishes no later, so its interval is near zero. One behind a barrier runs alone, and its interval is its whole latency: launch, what the shader loads, done. A pipeline's mean mixes both. So the rows with a shortest near zero say nothing about their shaders, and a small step that runs alone costs more than its pipeline's mean: several microseconds [inference]. `512416d975ace48b` is a clean case: 6 groups, never under 9.6 microseconds, 31.7 on average.
- 26 small pipelines (134 dispatches a frame) take their size from a record; for those the spread decides nothing.

### The floor of the stack

`indirect::tests::batch_costs` on the card: 2,355 indirect dispatches of one thread group, all of one small pipeline, through our host list, vkd3d-proton and RADV. Wall time of the whole submission, best of six.

| How | Whole | Each |
|---|---|---|
| Nothing between the dispatches (one clamp pass per 48) | 0.48 ms | 0.2 microseconds |
| A clamp dispatch and a barrier before every one | 6.77 ms | 2.9 microseconds |
| A batch pass (five root views, a job table in memory shared with the CPU) and a barrier before every one | 28.2 ms | 12 microseconds |

Reading:

- A small dispatch costs 0.2 microseconds when nothing separates it from its neighbours, and about 3 with a second small dispatch and a barrier in front of it.
- The title's small dispatches cost 5 to 8 microseconds each on average, with about one waiting barrier per three dispatches (about 830 waits for about 2,600 small dispatches). At the floor that mix would take about 830 times 3 plus 1,800 times 0.2 microseconds, 3 ms a frame. It takes about 12.8 ms (18.4 less the 5.6 of the large ones). So about 10 ms of compute a frame is above the floor [inference]. It sits in what a small step of the title does when it runs alone and the test's trivial one does not: what its shader loads and from where (descriptor records, title memory that stays in system RAM), and what is set before it.
- The floor figures are timed on the CPU over the whole submission, with its sending and the wait for it, so they are upper bounds.
- The caveats: the floor test repeats one pipeline with a trivial shader and sets nothing between dispatches. The title changes pipeline and bindings before nearly every dispatch (step 15: 4,458 of 7,516 indirect executions follow a binding change, 1,710 a pipeline change), and its shaders load from memory. Which of these makes up the gap is what the variants in option B measure.
- The third row is a hint in that direction: the same dispatch count costs four times as much when the dispatch in front binds more and reads its input from memory shared with the CPU.

## 7. Open questions

- Is the shortest dispatch of each pipeline close to its mean? If yes, the cost is the shader's own. If not, is it because its dispatches differ in size (the thread groups column), or does the same work take longer some of the time? Only the second would change option B. Pipelines dispatched from a record have no group count and stay undecided.
- How many thread groups does a typical dispatch ask for? A handful means each dispatch is one or two waves and its time is latency, not throughput.
- Do the 961 executions the joining kept alone and the 2,860 dispatches come in stretches?
- Did the rebuilt Mesa driver or its remade pipelines cost 2 to 3 ms, or was it the area?
- Why is frame generation off in `run.sh`?

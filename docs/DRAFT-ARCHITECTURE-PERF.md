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

Gain: unknown until the floor is known. If the floor is the 2 microseconds of the cheapest frequent dispatch, then about 13 ms of the 19 ms of compute is work above the floor, spread over all shaders [inference]. Taking a quarter off that would be 3 ms a frame.

First steps, none needs the game:
1. Measure the floor on the card with the existing ignored test `indirect::tests::batch_costs` (empty dispatches through a host list), and a variant with a barrier after each one.
2. From tonight's run, pick three pipelines in the middle of the list (10 to 40 microseconds each) and read their translated code next to the title's original: instruction count, loads from memory per thread, what depends on what.
3. Count what one draw records on the host (`Draw::bind`) and skip what did not change, if step 2 or the floor says the per-draw state matters.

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
| B. Cheaper pieces | 0 to about 5 ms a frame [inference] | Days per finding | Low to medium | The floor test and three shaders read |
| C. Native backend | Unknown, not the row itself | Months | High | Not proposed |
| D. Title settings | Whatever fewer draws give | An hour | None | Looking in the menu |
| E. Frame generation | Shown frames, not real ones | One run to try | Low | Why it is off |
| F. Correctness | No frame rate | Days | Low | Your priority |

## 5. Proposed order

1. Read tonight's diagnostics run into section 6.
2. One control run of the normal build with every test switch off. The two runs since the Mesa rebuild were 2 to 3 ms slower at 8,000 draws than the two before it; until that is explained, no new number can be compared with an old one.
3. The floor test of option B on the card. No game needed.
4. The stretch counter of option A, in the same diagnostics run as anything else that needs one.
5. Then choose: A if the stretches are long, B if the floor leaves room, otherwise F. D and E can be tried at any point; each costs one run.

## 6. Numbers from the diagnostics run of 2026-12-01

To fill in: every stamped pipeline with dispatches a frame, time, microseconds each, the shortest single dispatch and thread groups; how many pipelines make up half and 90 % of the compute time; the spread between a pipeline's shortest dispatch and its mean.

## 7. Open questions

- Is the shortest dispatch of each pipeline close to its mean? If yes, the cost is the shader's own. If not, is it because its dispatches differ in size (the thread groups column), or does the same work take longer some of the time? Only the second would change option B. Pipelines dispatched from a record have no group count and stay undecided.
- How many thread groups does a typical dispatch ask for? A handful means each dispatch is one or two waves and its time is latency, not throughput.
- Do the 961 executions the joining kept alone and the 2,860 dispatches come in stretches?
- Did the rebuilt Mesa driver or its remade pipelines cost 2 to 3 ms, or was it the area?
- Why is frame generation off in `run.sh`?

# Performance plan

Step-by-step work plan for making VIctory-xmem faster on a PC with separate system RAM and VRAM. The reasoning behind each step is in `reports/PERF-FINAL-VERDICT.md` (the verdict and its order) and `reports/PERF-SPLIT-MEMORY.md` (code references and estimates). Item numbers such as P1 and E2 refer to those reports.

Each step lists what you do (play, rebuild, run root commands) and what I do (code, builds, reading logs). Tick the boxes as we go. A step ends with a check, and the result of that check decides whether the next step is worth doing or what it should change.

Work happens on a branch `perf`, cut from `fsr-output`, one commit per step. Every code change ships behind an environment switch that is off by default until its check passes, so `main` and `fsr-output` stay playable.

After steps 1 to 10, `docs/RESEARCH-PERF-DEEP-DIVE.md` re-examined every result here against the code, the drivers and the kernel. It corrects four statements below (marked "Corrected") and sets the order of what comes next: three measurements that need no new code, then the fixes it ranks.

## How every test run works

These conditions apply to every run in steps 1 to 9, so that two runs can be compared.

- Settings: FSR quality at 2560x1440, ray tracing off (`VICTORY_BVH_BUILDER=0`).
- No frame cap while measuring. The 30 fps cap in `run.conf` hides any gain above 30, so test runs use `VICTORY_FRAME_INTERVAL_MS=10` (the default) and you can put 33 back for normal play.
- One fixed spot. You pick a save and a place where the frame rate dropped before, and write it below. Each run is: load the save, stand still at the spot for 60 seconds, walk the same short route for 60 seconds, then drive the same route through a busy street for 60 seconds. Standing scenes overstate playable fps: fps falls as draws per frame rise (see `docs/RESEARCH-VICTORY-ISSUE-3703.md` §3.4), so I also report fps per band of draws per frame.
- A sampler (`local/perf/sample.sh`) records GPU load, VRAM controller load, power and clocks twice a second for as long as the game runs. Tell me roughly when you started standing, walking and driving, so I can line the samples up with the game log.

Test spot (you fill this in):

```
Save: any; return to the main character's house after loading
Place: in front of the main character's house (signal = start of standing)
Walking route: about 5 s after the signal, walk a short way around the house
Driving route: from the house to the main road and back to the house, then quit
```

## Step 0: merge main (done)

- [x] Me: merged main `baf0468` into `fsr-output` (commit `6feb2c5`), resolved the README conflict as agreed, built it and ran the FSR and resolution tests.

## Step 1: rebuild the patched drivers (done)

The new main can move title memory between RAM and VRAM while the game runs, and can test ray-tracing nodes on the card's hardware. Both need the new Mesa and vkd3d patches built.

- [x] You: rebuilt Mesa and vkd3d with `./setup.sh mesa vkd3d prefix`.
- [x] You: started the game and let it prepare pipelines.
- [x] Me: checked the log. Page moves are on (`page residency:` shows 13,717 pages moved up in one run), and the hardware node test passes its self-test. It broke world textures on this card until upstream PR #41 (`a185b1e`) moved its startup probe into its own process; with that merged it runs fine.

Check: passed.

## Step 2: baseline, with and without page moves (P0)

This is the measurement the later steps compare against. It also shows whether main's page moves already help.

- [x] Me: set the test settings in `run.conf` (no frame cap, FSR quality, `VICTORY_PAGES=1`) and started the sampler.
- [x] You: do one test run at the spot (2026-11-30, about 2 min 20 s of play after the signal).
- [x] Me: switch to `VICTORY_PAGES=0`.
- [x] You: do a second test run.
- [x] Me: compare fps, time waiting on the GPU, GPU load, VRAM controller load and power, and read how much of each memory pool the `page residency:` line puts on the card, including how much of the 185 MB descriptor pool is struck (kept in RAM because the CPU keeps touching it).
- [ ] Optional, if you care about ray tracing: one run each with `VICTORY_BVH_BUILDER=1` and `VICTORY_BVH_HARDWARE=1`, then `=0`.

Check: if page moves raise fps and VRAM controller load, memory placement is the right lever and step 6 gets priority. If most of the descriptor pool is struck, step 6 is required.

Result: page moves help a little where it is busy (fps by draws per frame, page moves on against off: 27.8 against 26.8 at 6 to 8k draws, 27.2 against 25.3 at 8 to 10k), about 4 to 7 %, close to the noise of a 2-minute run. GPU load, VRAM controller load (7 %) and power (180 W) do not move at all. So moving title pages as main does is not the big lever. The card reports itself busy 93 to 97 % of the time at full clock but draws only about 57 % of its 315 W board power (it is an RX 7900 XT, not the XTX the earlier notes assumed) and barely uses its VRAM bandwidth: it is mostly waiting, not computing. Most of the descriptor pool stays in RAM (52 of 185 MB on the card, 80 MB touched by the CPU), so step 6 is still required, and steps 3 to 5 should show where the waiting comes from.

## Step 3: count the GPU drains from page-table edits (E2)

The kernel makes a submission wait for the whole GPU to finish whenever the page tables changed just before it. This step counts how often that happens. `trace-cmd` is not installed, so the command uses the kernel's trace files directly and needs root.

- [x] You: during gameplay at the spot, run (the script holds the trace commands; a pasted one-liner breaks across lines):
  ```sh
  sudo sh ~/Git/VIctory-xmem/local/perf/trace-vmflush.sh
  ```
- [x] Me: count VM flushes per GPU job on the graphics ring and jobs per frame from `local/perf/amdgpu-trace.txt`.

Check: if close to every job carries a VM flush, step 7 is worth a lot. If few do, step 7 drops down the list.

Result (5 s at the house, about 26 fps and 10,500 draws a frame):

| Ring | Jobs | Per frame | VM flushes |
|---|---|---|---|
| graphics (`gfx_0.0.0`) | 7,131 | about 54 | 1,892 (27 % of its jobs, about 14 a frame) |
| `sdma1` | 13,827 | about 105 | none |
| `sdma0` | 422 | about 3 | 101 |
| compute (4 queues) | 674 | about 5 | 338 (half of their jobs) |

About one graphics job in four waits for a VM flush, so about 14 times a frame the card drains before going on. That is not "close to every job", but it is not few either. The bigger surprise is `sdma1`: about 105 jobs a frame on a copy engine. They are most likely the kernel's page-table updates for the patched Mesa's map and unmap calls (the game log counts over half a million maps and 150,000 unmaps in a few minutes); the kernel runs page-table updates on the SDMA rings, but which ring these are is not confirmed. Graphics jobs that need those updates wait for them. Step 7 batches exactly these edits, so it stays in the plan at its place; it is worth more than the flush count alone suggests.

Corrected by the deep dive (section 4): the last sentence is wrong. The edits already arrive in about 9 bursts a frame, fewer than the 17 flights, and the kernel makes every submission wait for a page-table job whatever it reads, so batching per submission (step 7 as written) saves almost nothing. Only applying edits once per frame cuts the count. The whole cost is estimated at 0.5 to 2 ms a frame.

## Step 4: diagnostics build for the counts the normal build hides (E5)

- [x] Me: build the diagnostics version (`PROFILE=diag ./build.sh` in the distrobox) and point `run.conf` at it with `EXE=`, plus `VICTORY_PORT_TIMES=1`.
- [x] You: do one test run.
- [x] Me: read the number of indirect-argument clamp passes per frame, the barrier counts, what the GPU spends on uploads and copies, and which texture causes waits. Then switch `run.conf` back to the release build.

Check: the clamp pass count decides whether step 5 is a small or a large win.

Result (medians over the 2 min 20 s run; the diagnostics build ran at 25 fps and 10,300 draws a frame):

- Indirect-argument clamp passes: about 172 a frame, covering about 9,500 indirect executions, every one of them clamped. 5,650 of those are mesh draws.
- The title's barrier calls: about 920 a frame, 710 of them making draws wait.
- The card's time on our own port dispatches: 2.4 ms a frame in 177 dispatches (by their own timestamps), plus 1.3 ms for FSR. Corrected by the deep dive (sections 3 and 5): this does not include the clamp passes or the title's own dispatches, which were not timed (`VICTORY_RT_STAMPS` was not set; the log line names the switch either way). What the clamp passes and the drains around them cost is unmeasured.
- Uploads and copies: nothing moves over the bus during play (0 MB of host copies a frame, 40 KB of title buffer copies in place).
- The CPU side waits about 8.5 ms a frame for the card (the cap of 256 lists in flight), and the thread that lands finished work sits idle 33 to 40 ms a frame waiting for the card. The game is GPU-bound, as in step 2.
- Texture waits: late textures arrive in about 0.2 s at the median, but the slowest take seconds. That is pop-in, not frame time.

So step 5 should be a large win: 172 drains a frame is the biggest stall count found so far.

## Step 5: indirect-draw clamp (P3)

About 9,000 indirect draws per frame have their arguments checked by a compute pass, and each batch of checks ends with a barrier that stalls the GPU's command processor.

The current code already batches the way VKtory does (`crates/victory-gpu/src/indirect/batch.rs`): one pass clamps every single-record execution between two points where their arguments may change, and the step 4 run shows every clamp going through such batches (0 clamped alone, about 172 passes a frame). A batch ends whenever a title barrier waits for a draw or dispatch whose shaders can store to buffers, whether or not they could have touched the arguments. So what is left to try is fewer batch ends, and the first question is how much the clamp costs at all.

- [x] Me: fix the counter that always reported every in-place execution as clamped alone (`draw.rs:294`; it now counts only those clamped alone), and add `VICTORY_INDIRECT_CLAMP=0`, which skips the clamp and reads the title's arguments as they are. Branch `perf`.
- [x] You: one test run with `VICTORY_INDIRECT_CLAMP=0`.
- [x] Me: compare.

Check: clamp-off shows whether the 172 passes a frame are worth working on.

Result: clamp-off cannot be measured. Two seconds into the first world draws (about 530 a frame, still in the loading screen) the graphics ring timed out, its reset failed, and the kernel reset the whole GPU (VRAM lost), which took the GNOME session down with it. The title's arguments do need the clamp, even at load. I removed the switch again; the counter fix stays.

Step 5 is parked. The cost of the 172 passes a frame can still be measured without running unclamped, from a GPU capture (step 10, RGP): the gaps around the clamp passes show what the drains cost. If that shows a large share, the next change is to end batches only where the written buffers can hold arguments.

## Step 6: keep a VRAM copy of the descriptor records (P1)

Every translated shader reads the title's descriptor records before touching a texture or buffer, and those records live in system RAM. VKtory measured a dependent read from system RAM at about 45 times slower than from VRAM.

- [x] Me: keep a copy of the records in VRAM, update only the slots that changed before each submission, and point the shaders at it. Behind a switch, off by default: `VICTORY_RECORDS_COPY=1` (branch `perf`).
  - The copy is ours, on the card, in the title's address space low enough that the shaders reach it the way they reach the records today. It covers the view heap whose slots the title's stores mark (`port_descriptors`), copied whole once, then by the marked runs and the audit runs in every round of the heaps' records, which a submission waits for.
  - Shaders read the copy's place from one more row of the records' table; a record outside the copied heap is read in title memory as before. With the switch off the shaders and their cache key are as they were.
  - Checked: all 26,084 programs in `shaders.rpf` translated with the copy on validate exactly as with it off (14,247 vertex and pixel, 2,682 compute, 8,694 of 8,765 mesh; the 71 mesh programs that fail, fail the same way without it), and about 1.3 million record reads went through the copy path.
  - Risk: a slot the title changes without its stores marking it is read stale from the copy until the audit sweep reaches it (the whole heap about every 150 rounds, a few tenths of a second). Today such a slot would also miss its place in the slot table, so the marks are expected to be complete.
- [x] You: a test run with the switch on, plus two minutes in a busy area: no wrong, missing or flickering textures.
- [x] Me: compare and check that the submit thread did not become the new limit.

Check: fps and VRAM controller load go up with no visual errors. This is the step expected to win the most, 10 to 30 % of GPU frame time by the estimate in the report.

Result: no visual errors and no GPU faults, but no clear gain either. The copy was live from loading on (38 MB, on the card). By draws per frame, against step 2 with page moves on: 27.7 against 27.2 fps at 8 to 10k draws, 26.2 against 24.5 at 10 to 12k, a gain of 2 to 7 % that is within the noise of one run. VRAM controller load (7 %), power (181 W) and GPU load did not move. The submit thread did not become the limit (30.5 ms busy a frame against 34.4). So the records' trip to RAM is not what keeps the card waiting, and the report's 10 to 30 % estimate does not hold on this card. The switch stays on the branch, off by default.

## Step 7: batch the page-table edits (P2)

Today the patched Mesa applies pending page-table edits before every GPU submission. It should apply them only before a submission that needs them, and skip edits that change nothing.

- [ ] Me: change the Mesa patch and rebuild Mesa (`./setup.sh mesa` in the distrobox; I run it).
- [ ] You: one test run, plus the step 3 trace command again during it.
- [ ] Me: compare VM flushes per job and fps against step 3.

Check: far fewer VM flushes per job, no missing or corrupt geometry or textures.

## Step 8: fewer full barriers and fewer GPU jobs (P4)

- [ ] Me: replace the 2 to 3 full barriers around each placed buffer copy with one narrow pair per run of copies, and send one submission per batch of lists instead of one per cut part (55 to 70 a frame today). Each behind its own switch.
- [ ] You: test runs with each switch on, then both.
- [ ] Me: compare and keep what helps.

## Step 9: let the large GPU heaps move too, and tune the move rate (P5)

Main's page moves skip the committed GPU heaps (at least 2.3 GB) and move at most 8 MiB per second.

- [ ] Me: make those heaps movable behind `VICTORY_PAGES`, and raise the move rate if step 2 showed promotion lagging.
- [ ] You: two test runs, and a few minutes of normal play to watch for stutters. A page the CPU still touches while it sits in VRAM shows up as CPU-side hitches.
- [ ] Me: compare and check the residency log.

## Step 10: see what is left (E4)

- [x] Me: add the capture settings to `run.conf` (`MESA_VK_TRACE=rgp`, `MESA_VK_TRACE_TRIGGER=/tmp/trigger`, instruction timing off, `RADV_PROFILE_PSTATE=none` because the game makes several Vulkan devices and only one may hold the profiling clocks).
- [x] You: installed Radeon GPU Profiler (now in `~/.local/opt/rdts`, `RadeonGPUProfiler` on the path).
- [x] Capture: RADV first refused it ("hang condition", the card was not in a profiling power mode). With the card in `profile_peak` and the capture asked again, the game stopped drawing within seconds (hang watch at 23:20:27), lost its device and the whole PC crashed hard.

Result: step 10 is off for now. The capture settings are out of `run.conf`. Corrected by the deep dive (section 5): RADV did write a capture to `/tmp` (22:20:22 UTC); the card hung about 5 s later during normal frames, and the file was lost with `/tmp` at reboot. The most likely cause is forcing `profile_peak` while the game ran. A retry is possible under the conditions listed there, as the last measurement to try. What the capture was to show can be measured first with the card's own timestamps in the diagnostics build (`VICTORY_RT_STAMPS=1`, `VICTORY_PASS_SAMPLE=1`, `VICTORY_CARD_TILES`).

## Step 11: time the title's work with the card's own timestamps (deep dive M1)

- [x] Me: diagnostics build of `perf` with `VICTORY_RT_STAMPS=1` (every title dispatch timed), `VICTORY_PASS_SAMPLE=1` (one in 32 draws, mesh draws, dispatches and barriers timed, scaled by 32) and `VICTORY_PORT_TIMES=1`.
- [x] You: one run at the spot (2 min 25 s of play, 9,400 draws a frame; 18 fps, slower than normal because the timestamps add stalls).

Result, medians per frame. Each figure is the time of that work when the card runs it alone, so it is an upper bound on what it costs in a normal frame.

| Work | A frame | Time | Each |
|---|---|---|---|
| Title compute dispatches | 2,860 | 18.9 ms | 6.6 microseconds |
| Title mesh draws | 8,150 | 15.4 ms | 1.9 microseconds |
| Title ordinary draws | 1,350 | 3.9 ms | 2.9 microseconds |
| FSR | 1 | 1.25 ms | |
| Title barriers, their own flush | 990 | 0.76 ms | 0.8 microseconds |
| Dispatches that read title memory by address | 17 | 0.3 ms | |

- The two ways of timing compute agree: sampled 18.9 ms in 2,860 dispatches, every dispatch timed about 18.8 ms in about 2,980.
- The sum of the title's work run alone is about 38 ms. A normal frame at the same draw count is about 37 ms. So the normal frame behaves as if the card already runs these pieces one after another, with little overlap. This fits the deep dive's first explanation and does not prove it: a status-register sample (M2) would.
- Title compute is the largest part, about half. It is a long tail: 24 pipelines seen, the six listed per report cover only about 4 ms (the top one, `e30970f1727063fd`, runs 430 times a frame at 2 microseconds each; a few cost 25 to 35 microseconds each).
- A barrier's own flush is small: under 1 ms a frame for all of them. So the RADV change to skip the L2 flush at barriers moves down. What a barrier still costs is that work before it and after it cannot overlap, and a cold cache for the draws after it; neither shows in this figure.
- Reads of title memory by address cost 0.3 ms a frame, which agrees with steps 2 and 6: memory placement is not the cost.

## Step 12: what the card's "busy" is made of (deep dive M2)

- [x] Me: `local/perf/gpu-status.py`, which samples the card's status registers about 460 times a second through the kernel's read-only register query (the one radeontop uses).
- [x] You: 60 s of normal play with the release build (a different area: 6,000 to 10,000 draws a frame, 25 to 38 fps).

Result, share of 27,731 samples in which each part was busy:

| Part | Busy |
|---|---|
| Graphics engine has anything to do (`GUI_ACTIVE`) | 90.4 % |
| Shader launch, pixel and compute waves (`SPI_BUSY`) | 83.9 % |
| Texture addressing and texture cache | 57 % |
| Geometry engine, primitive assembly, rasteriser | 31 to 34 % |
| Depth block / colour block | 35 % / 13 % |
| Command processor: parser, queue, micro engine | 90 %, 77 %, 89 % |
| Command processor waiting on a surface or cache sync | 0.0 % |
| Address translation (page tables) / copy engines | 11.6 % / 5.1 % |

- The card is launching or running shader waves in 84 % of samples, and is active with no shading or geometry stage busy in only 5.7 %. So "busy" is real shader work, not a command processor waiting with the shader stages idle. That rules out the command processor alone as the limit.
- Together with 57 % board power and step 11, the reading is: something is running almost all the time, but little of the card at once. The registers say a stage is busy, not how many of the 84 compute units are.
- The geometry and raster stages are busy about a third of the time; the rest of the shader-busy time has no geometry stage busy, which fits step 11's compute at about half of the frame.
- Page-table work is visible but small (copy engines 5 %), as the trace analysis estimated.

Second sample, same area, with the command processor's stall registers (27,638 samples; the figures above repeated within 2 points):

| What the command processor was held by | Share of samples |
|---|---|
| Waiting for earlier shaders to finish, a barrier's drain (`ME_WAITING_ON_PARTIAL_FLUSH`) | 35.6 % |
| An end-of-pipe event pending (`QU_STALLED_ON_EOP_DONE_PULSE`) | 13.7 % |
| No free state context, a context roll waiting for earlier draws (`GFX_CNTX_NOT_AVAIL_TO_ME`) | 7.5 % |
| Register writes waiting for the pipeline | 5.5 % |
| Parser waiting for command or argument data | 2.7 % |
| Waiting for a memory read, or on a cache sync | 0.0 % |

- The card is held at a drain in more than a third of the samples: about 11 ms of a 32 ms frame. During that time earlier work is still running, but nothing new may start, so pieces cannot overlap. This is the first direct measurement of what the barriers cost, and it matches the deep dive's estimate of 4 to 11 ms.
- This is an upper bound on what removing barriers can gain: the work being waited for still has to run. How much comes back depends on how much the next work can overlap with it.
- Fetching indirect arguments is not the cost (parser waiting for data 2.7 %), and the engine never waits on memory reads.
- Context rolls hold the engine 7.5 % of the time: worth a look after the barriers.
- The same script gives a before-and-after figure for any barrier change: this share should fall.

## Step 13: wait at a title barrier only for what was written since the last wait (deep dive fix)

- [x] Me: `VICTORY_WAIT_FOR_WRITERS=1` (commit `b24208d`): per host list, track which stages ran anything and which ran a shader that can store since the last wait; a title barrier group then waits only for the stages that still have something to wait for.
- [x] You: one run with the switch on, same area, with the status sampler.

Result: no gain, and flickering. Reverted (`397466c`).

| Per frame (medians over the sampled minute) | |
|---|---|
| Title groups that name stages | 697 |
| Have to wait for every stage they name | 156 |
| Narrowed to fewer stages | 492 |
| Skipped, nothing ran since the last wait | 59 |
| Skipped, something ran but nothing that stores | 1.5 |
| Still wait for draws | 169 |

- The share of time held at a drain did not move: 34.9 % against 35.6 %. fps at the same draw counts was no better.
- The case that was meant to pay, a barrier after draws that store nothing, happens 1.5 times a frame. Nearly every barrier follows a compute dispatch.
- What was not measured: every dispatch was counted as storing without looking at its shader (`buffers_written` marked compute as stored unconditionally), so the "nothing that stores" count covers draws only. A dispatch that writes nothing would be unusual, but whether some barriers follow only such dispatches was not tested. Checking the dispatch's pipeline (`stores || image_stores`) would measure it.
- About 490 groups a frame were narrowed from "compute and draws" to "compute only", which saved nothing: when no draw is pending, waiting for draws costs nothing.
- About 169 groups a frame really wait for draws. Those and the roughly 660 waits for compute are where the 35 % goes.
- The flickering is a correctness gap, not only a null result. Only about 60 groups a frame were skipped and about 490 narrowed, so some shader work or write did not pass through the tracker (`drew`, `buffers_written`). Candidates: passes our own code inserts ("twin to depth plane draw", `light_probe`, alias copies), render-target and depth clears, and any draw path that does not call `drew`. Any later attempt to skip, narrow or defer waits has to account for these first.

What this shows: tracking by stage alone finds almost nothing to remove, because a dispatch precedes nearly every barrier. It does not prove every wait is needed. What is left is knowing which resource each barrier names and which work touched it, making each small compute step finish sooner, or running compute beside drawing.

## Step 14: keep the card's L2 cache across barriers on this card (deep dive, barriers option 1)

Why this came back: step 11 timed a barrier's own flush as cheap, and step 13 showed the waits are real steps of the title's compute chains. What neither measured is what the flush leaves behind. On this card (RX 7900 XT: 20 cache blocks, 24 render backends) RADV treats every barrier that names no image as "invalidate the whole L2". So about 1,000 times a frame the next small compute step or draw starts with an empty L2 and reads everything again: descriptor records, tables, title data. On cards where the render backends are coherent with the L2 (the XTX, RDNA4) our Mesa patch already avoids this, and this card was left out.

- [x] Me: `RADV_LAZY_L2_WRITEBACK=2` in `patches/mesa.patch` (`radv_cmd_buffer.c`, `radv_l2_tracks_rb_only`). On a card like this one, a barrier that names no image writes back what shaders stored and keeps the L2's other lines. The L2 is still invalidated when a render backend wrote a pipe-misaligned image, which RADV already tracks (`rb_noncoherent_dirty`) and which is the only case the shader side is not coherent with. Unset, or 1, is as before on every card.
- [x] Me: Mesa rebuilt; the four on-card shader tests pass with the mode on.
- [x] You: one run with the mode on, same area, with the status sampler.
- [x] Me: compared frame time by draws and the status registers.

Result: no gain. The mode stays in the patch, off unless asked for.

| | before (two runs) | with the mode |
|---|---|---|
| frame time at 8,000 draws (fit over the run) | 33.8 ms, 33.8 ms | 35.4 ms |
| engine held at a barrier's drain | 35.6 % | 33.8 % |
| shader launch busy | 83 % | 80.4 % |

The mode did apply. RADV's counts for the run: 3.67 million barriers only wrote back; of the reads after them 3.76 million kept the L2 and 0.19 million (5 %) still invalidated it because a render backend had written a misaligned image. So the L2 stayed warm across about 95 % of these barriers and the frame did not get shorter. Refilling the L2 after a barrier is not what makes the small steps slow.

Seen in the run: some texture pop-in, a little flicker and oddities around shadows. All three were there before this change, so the run neither blames nor clears the mode.

Cost found on the way: the prepared pipelines belong to one driver build. Each Mesa rebuild means making all 94,290 again (`./run.sh warm`, 9 minutes here) before the game starts.

Check: fps up at the same draw counts with no visual errors. If it works, a diagnostics run can show the time per compute step falling.

Risk: if a render backend path writes a misaligned image without marking it, shaders read stale texels (wrong colours, depth or shadows). No hang is expected: nothing about ordering or indirect arguments changes.

## Step 15: fewer and larger pieces, three switches in one run

Why: steps 11 to 14 say a frame is about 12,000 small pieces of work that the card runs one after another, and that neither the waits between them nor the cache behind them can simply be taken away. What is left on the host side is recording fewer pieces. This step turns on three changes at once and reads their own counters; if the run is faster or shows faults, they are split afterwards.

- [x] Me: `VICTORY_INDIRECT_MERGE=1`. An indirect draw of one record that follows another with the same pipeline and bindings, with no other title call between, is recorded with it as one execution of more records. The rules and counters are from trustno1-coder's VIctory-NVIDIA by way of the fxceless fork (`indirect/merge.rs`). What holds the first draw back is ours: the list's recorder (`host/rec.rs`) records it before anything else is recorded into the list, so no later call can overtake it. Compute dispatches are never held back.
- [x] Me: `VICTORY_BATCH_FINAL=1` (deep dive, indirect option 2). A clamp batch ends only at a title barrier that names indirect arguments final, not at every barrier after a storing shader. Fewer clamp passes, each with its own wait.
- [x] Me: `VICTORY_DSTORAGE_WORKERS=16` (issue 3703 notes). More reading threads for streaming. Aimed at late textures, not at frame rate.
- [x] Me: the frame lines `indirect executions per frame` and `clamp batches per frame` are printed in the normal build too, with the switches on or off.
- [x] You: one run with all three on, same area, with the status sampler.
- [x] Me: read the counters, frame time by draws and the status registers.

Result: no gain. Nothing joins in this title.

| Per frame, mid-session | |
|---|---|
| Indirect executions | 7,516 |
| Could join the one before, and joined | 0 and 0 |
| After the title changed their binding (a table, view or buffer, not only root constants) | 4,458 |
| Of another kind or pipeline than the one before | 1,710 |
| Kept alone (dispatches and the like) | 961 |
| After another title call | 314 |
| After a change of root constants only | 11 |
| Clamp batches opened (a pass each); before this step about 174 | 116 |
| Batches kept across a barrier that named no arguments final | 170 |

- Joining is settled for this title: between two executions the title changes a table, a view or a buffer almost every time. The larger version that carries root constants per record would reach 11 executions a frame. Not worth building. The switch is off again; the code can go.
- `VICTORY_BATCH_FINAL` did what it was meant to: a third fewer clamp passes. The share of time held at a drain did not move (33.9 %; 33.8 to 35.6 % before), nor did the end-of-pipe stalls (12.3 %).
- Frame time at 8,000 draws was 36.6 ms (fit over the run). The two runs before the Mesa rebuild gave 33.8 ms each; the step 14 run, the first on the rebuilt driver, 35.4 ms. So both runs on the rebuilt driver are 2 to 3 ms slower than the two before it, with different switches on. That can be the area or the night's spread, or the driver build or something else both runs share. A run on this build with every test switch off tells which, and is the next thing to do before any more changes are judged against the old baselines.

Not in this run, with the in-play numbers (mid-session lines; a first reading used lines from the menu at the end of a log and was wrong):

- Lighter waits around our own placed buffer copies (step 8). There are 25 to 32 such copies a frame, each between two or three of the heaviest barriers (wait for everything, flush colour and depth). Still open. The barrier before a copy can be narrowed on the host. The one after cannot from the host alone: RADV flushes colour and depth for any barrier after a transfer write that names no image (`radv_src_access_flush`), so that half needs a Mesa change and with it a remake of the prepared pipelines.
- A higher limit of lists in the air: `VICTORY_LATE_MOST=<n>` exists now, default 256 as before, and is off in this run. In play the sender waits on that limit 3.2 times a frame for 11.7 ms in all, which is the `gpu_wait_ms` of the frame line: the sender is ahead of the card and waits for it. Raising the limit lets it run further ahead; it does not give the card more to do, and it holds more descriptor slots, which ran out before. Worth one A/B on its own, not mixed into this run.
- The reused buffer between copies from dakisback's commit: saves making a buffer on the CPU side per copy, no card time.

What is expected: honestly unknown, and possibly nothing from the joining. Two mesh draws with exactly the same bindings would draw the same thing twice, so most of the 8,150 mesh draws a frame probably differ in a root constant and cannot join. The counter line says so either way ("after it changed root constants only"), and that number decides whether the larger version (constants carried per record) is worth building.

Risk: none of the three changes how records are clamped, so no hang is expected. Joining draws that did differ would show as wrong or missing objects; so would the shortcut the joining takes, that a joined draw is not bound again and so sees descriptors and refreshed memory as the run's first draw found them. Keeping a batch across a write the title did not announce would show as objects that flicker or lag a frame. More reading threads could change the order in which textures appear.

## Step 16: every compute pipeline's time, and where to go from here

Why: fifteen steps ruled out everything around the frame's pieces. What is left is inside them. The step 11 log already says no single pipeline matters (the largest takes 0.86 ms of 18.8, and at least 30 pipelines hide below the list's cut-off of 12). This run completes that list and adds two figures per pipeline that decide what kind of cost it is.

- [x] Me: the diagnostics build prints one more line per report: every stamped pipeline with its time a frame, its dispatches a frame, microseconds each, the shortest single dispatch, and the thread groups it asks for where the title gives them directly.
- [x] You: one run of the diagnostics build, about two minutes of play in the usual area.
- [x] Me: read the list into `docs/ARCHITECTURE-PERF.md` section 6 (then the draft), and ran the floor test `indirect::tests::batch_costs` on the card.

Result, in short (the tables are in the draft):

- The compute time has two parts. About 44 large dispatches a frame take 5.6 ms and are steady: the shader's own work. About 2,600 small ones take about 12.8 ms; most ask for one thread group. Their intervals swing between near nothing and several times their mean: near nothing when a dispatch ran beside the one before it, its whole latency when it ran alone behind a barrier.
- The stack itself can run a small dispatch in 0.2 microseconds when nothing separates it from the next, and in about 3 with a second dispatch and a barrier in front (timed on the CPU over the whole submission, so upper bounds). The title's small dispatches take 5 to 8 each on average. At the floor they would take about 3 ms a frame, not 12.8. This is the first measured gap of the session: about 10 ms a frame that a trivial dispatch on this stack does not need. It sits in the title's small shaders themselves (what they load, and from where) or in what is set before each one [inference; the floor test repeats one trivial pipeline and sets nothing between dispatches].
- Next: variants of the floor test, one change at a time (pipeline switch, bindings set, loads from shared memory), to find what the gap is made of. No game needed.

How to read it: an interval is counted from the end of the work ahead of the first stamp to the end of the dispatch's own (`host/rtstamps.rs`). A dispatch that ran beside the one before it and finished no later shows an interval near zero; one that ran alone behind a barrier shows its whole latency. So a shortest near zero says the pipeline is sometimes overlapped, nothing about its shader, and its mean mixes both cases. Only pipelines whose shortest is clearly above zero can be read as "shortest close to mean, so the cost is the shader's". Different sizes spread the intervals too (the thread groups column), and pipelines whose groups the card reads from a record show no group count.

Corrected by the review of the draft (`docs/ARCHITECTURE-PERF.md` section 6, `docs/reviews/issue-1/`): three statements of this step do not hold as written.

- A near-zero interval is not a dispatch that ran beside the title's dispatch before it. `rtstamps` resolves every pair at once, and that resolve waits for the end of the pipe, so no two stamped title dispatches overlapped in this run. A near-zero interval is a dispatch that was done no later than the resolve's own copy dispatch ahead of it, or an empty one.
- "About 3 with a second dispatch and a barrier in front" is two dispatches, two changes of pipeline and two barrier calls. A title wait has one barrier and no clamp dispatch.
- "The first measured gap" is an inferred one. The title's side was timed with a wait after every dispatch and with `nosam`, the floor's side with neither, and the share of waits among the small dispatches is assumed. The figure is a ceiling for what cheaper pieces can gain, not calibrated in either direction.

The options after that, with what each would take, are in `docs/ARCHITECTURE-PERF.md`.

## Later

- Async compute: run the title's compute work on its own GPU queue. Large and risky, so only once the steps above have shown how much GPU time is still idle.
- Look at VKtory again if it gets its renderer thread under its GPU time, supports RDNA3 cards and gains an FSR path on Vulkan.

## Results

| Step | Run | fps (mean / worst 10 %) | GPU wait ms | GPU busy | VRAM controller | Power | Notes |
|---|---|---|---|---|---|---|---|
| 2 | pages on | 27.0 / 23.3 | 8.6 | 93 % (log: 97 %) | 7 % | 182 W | 7,660 draws a frame; sclk 2,720 MHz median. Descriptor pool (7): 52 of 185 MB on the card, 80 MB touched by the CPU |
| 2 | pages off | 28.8 / 23.9 (median 27.2) | 8.7 | 93 % (log: 97 %) | 7 % | 180 W | 7,070 draws a frame; the mean is lifted by two low-draw windows (63 and 45 fps) at the start and end |
| 6 | records copy on | 26.5 / 24.4 (median 26.7) | 13.9 | 94 % (log: 97 %) | 7 % | 181 W | 10,130 draws a frame (a busier run than step 2: compare by draws); 4 min incl. 2 min in a busy area; no visual errors |

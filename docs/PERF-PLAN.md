# Performance plan

Step-by-step work plan for making VIctory-xmem faster on a PC with separate system RAM and VRAM. The reasoning behind each step is in `reports/PERF-FINAL-VERDICT.md` (the verdict and its order) and `reports/PERF-SPLIT-MEMORY.md` (code references and estimates). Item numbers such as P1 and E2 refer to those reports.

Each step lists what you do (play, rebuild, run root commands) and what I do (code, builds, reading logs). Tick the boxes as we go. A step ends with a check, and the result of that check decides whether the next step is worth doing or what it should change.

Work happens on a branch `perf`, cut from `fsr-output`, one commit per step. Every code change ships behind an environment switch that is off by default until its check passes, so `main` and `fsr-output` stay playable.

## How every test run works

These conditions apply to every run in steps 1 to 9, so that two runs can be compared.

- Settings: FSR quality at 2560x1440, ray tracing off (`VICTORY_BVH_BUILDER=0`).
- No frame cap while measuring. The 30 fps cap in `run.conf` hides any gain above 30, so test runs use `VICTORY_FRAME_INTERVAL_MS=10` (the default) and you can put 33 back for normal play.
- One fixed spot. You pick a save and a place where the frame rate dropped before, and write it below. Each run is: load the save, stand still at the spot for 60 seconds, then walk the same short route for 60 seconds.
- Tell me when you start the 60 seconds of standing. I sample GPU load, VRAM controller load and power from sysfs while you play, and read the game log afterwards.

Test spot (you fill this in):

```
Save:
Place:
Walking route:
```

## Step 0: merge main (done)

- [x] Me: merged main `baf0468` into `fsr-output` (commit `6feb2c5`), resolved the README conflict as agreed, built it and ran the FSR and resolution tests.

## Step 1: rebuild the patched drivers

The new main can move title memory between RAM and VRAM while the game runs, and can test ray-tracing nodes on the card's hardware. Both need the new Mesa and vkd3d patches built.

- [ ] You: run this and wait for it to finish (it builds Mesa and vkd3d, which takes a while):
  ```sh
  distrobox enter development -- bash -c 'export PATH=$HOME/.cargo/bin:$PATH; cd ~/Git/VIctory-xmem && ./setup.sh mesa vkd3d prefix'
  ```
- [ ] You: start the game from Steam once and let it prepare pipelines. The shader translator changed in main, so the first start rebuilds the cache and is slow.
- [ ] Me: check the log for the `page residency:` line and for the hardware node test passing its self-test, and confirm nothing regressed.

Check: the game reaches gameplay and the log shows page moves are enabled. If it says pages do not move, the Mesa build did not take and we redo this step.

## Step 2: baseline, with and without page moves (P0)

This is the measurement the later steps compare against. It also shows whether main's page moves already help.

- [ ] Me: set the test settings in `run.conf` (no frame cap, `VICTORY_PAGES=1`).
- [ ] You: do one test run at the spot.
- [ ] Me: switch to `VICTORY_PAGES=0`.
- [ ] You: do a second test run.
- [ ] Me: compare fps, time waiting on the GPU, GPU load, VRAM controller load and power, and read how much of each memory pool the `page residency:` line puts on the card, including how much of the 185 MB descriptor pool is struck (kept in RAM because the CPU keeps touching it).
- [ ] Optional, if you care about ray tracing: one run each with `VICTORY_BVH_BUILDER=1` and `VICTORY_BVH_HARDWARE=1`, then `=0`.

Check: if page moves raise fps and VRAM controller load, memory placement is the right lever and step 6 gets priority. If most of the descriptor pool is struck, step 6 is required.

## Step 3: count the GPU drains from page-table edits (E2)

The kernel makes a submission wait for the whole GPU to finish whenever the page tables changed just before it. This step counts how often that happens. `trace-cmd` is not installed, so the command uses the kernel's trace files directly and needs root.

- [ ] You: during gameplay at the spot, run:
  ```sh
  sudo sh -c 'cd /sys/kernel/tracing && echo 0 > tracing_on && echo > trace && echo 1 > events/amdgpu/amdgpu_vm_flush/enable && echo 1 > events/amdgpu/amdgpu_sched_run_job/enable && echo 1 > tracing_on && sleep 5 && echo 0 > tracing_on && cat trace > /tmp/amdgpu-trace.txt && echo 0 > events/amdgpu/amdgpu_vm_flush/enable && echo 0 > events/amdgpu/amdgpu_sched_run_job/enable'
  ```
- [ ] Me: count VM flushes per GPU job on the graphics ring and jobs per frame from `/tmp/amdgpu-trace.txt`.

Check: if close to every job carries a VM flush, step 7 is worth a lot. If few do, step 7 drops down the list.

## Step 4: diagnostics build for the counts the normal build hides (E5)

- [ ] Me: build the diagnostics version (`PROFILE=diag ./build.sh` in the distrobox) and point `run.conf` at it with `EXE=`, plus `VICTORY_PORT_TIMES=1`.
- [ ] You: do one test run.
- [ ] Me: read the number of indirect-argument clamp passes per frame, the barrier counts, what the GPU spends on uploads and copies, and which texture causes waits. Then switch `run.conf` back to the release build.

Check: the clamp pass count decides whether step 5 is a small or a large win.

## Step 5: indirect-draw clamp (P3)

About 9,000 indirect draws per frame have their arguments checked by a compute pass, and each batch of checks ends with a barrier that stalls the GPU's command processor.

- [ ] Me: fix the counter that always reports every draw as clamped (`draw.rs:294`), add a switch that skips the clamp for an upper-bound measurement, then batch all clamps between two of the title's barriers behind one barrier, the way VKtory does.
- [ ] You: three test runs: as before, clamp off (only for measuring, it can hang the GPU on bad data), new batching on.
- [ ] Me: compare and decide whether the new batching stays on.

Check: the new batching keeps the game stable and recovers a useful part of what clamp-off shows.

## Step 6: keep a VRAM copy of the descriptor records (P1)

Every translated shader reads the title's descriptor records before touching a texture or buffer, and those records live in system RAM. VKtory measured a dependent read from system RAM at about 45 times slower than from VRAM.

- [ ] Me: keep a copy of the records in VRAM, update only the slots that changed before each submission, and point the shaders at it. Behind a switch, off by default.
- [ ] You: two test runs, switch off and on. Also play a few minutes in a busy area and look for wrong, missing or flickering textures.
- [ ] Me: compare and check that the submit thread did not become the new limit.

Check: fps and VRAM controller load go up with no visual errors. This is the step expected to win the most, 10 to 30 % of GPU frame time by the estimate in the report.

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

- [ ] Me: add these two lines to `run.conf`:
  ```sh
  MESA_VK_TRACE=rgp
  MESA_VK_TRACE_TRIGGER=/tmp/trigger
  ```
- [ ] You: install Radeon GPU Profiler from AMD's site. Start the game, stand at the spot, run `touch /tmp/trigger` to capture one frame, then open the capture in RGP.
- [ ] You and me: go through the capture together (you share screenshots or the views I ask for: barriers, gaps between submissions, wave occupancy, slowest passes).
- [ ] Me: pick the next items from the rest of the report (texture upload waits, barrier translation, early depth, readbacks, the VRAM sweep) by what the capture shows, and add them here as new steps.

## Later

- Async compute: run the title's compute work on its own GPU queue. Large and risky, so only once the steps above have shown how much GPU time is still idle.
- Look at VKtory again if it gets its renderer thread under its GPU time, supports RDNA3 cards and gains an FSR path on Vulkan.

## Results

| Step | Run | fps (mean / worst 10 %) | GPU wait ms | GPU busy | VRAM controller | Power | Notes |
|---|---|---|---|---|---|---|---|
| 2 | pages on | | | | | | |
| 2 | pages off | | | | | | |

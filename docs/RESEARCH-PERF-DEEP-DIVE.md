# Research: why the card is busy but slow, and what would fix it

Written 2026-11-30 on branch `perf`. Desk research in four parts, each by its own agent, from primary sources: our Rust host code, the patched Mesa (RADV) and vkd3d-proton trees in `deps/`, the upstream kernel amdgpu driver (tag v7.3), today's run logs in `local/run/`, and the kernel trace in `local/perf/amdgpu-trace.txt`. Nothing was built or run for it. Every gain below is an estimate until measured; the sections say where a statement is an inference.

It builds on `docs/PERF-PLAN.md` (the measured results of steps 1 to 10) and corrects it in a few places, listed in section 1.3.

Sections 2 to 5 are the four parts in full, with citations at each step. Section 1 is the merged reading.

## 1. Summary

### 1.1 The card

The card is an RX 7900 XT, not an XTX: 20 GB, 84 compute units, about 315 W board power (the driver and the game logs both say so). The earlier notes called it an XTX. Two things follow:

- 180 W in play is about 57 % of board power, not half.
- On this card RADV's `can_skip_buffer_l2_flushes()` is false (20 memory channels against 24 render backends). The part of our Mesa patch that skips cache flushes at barriers (`RADV_LAZY_L2_WRITEBACK`) depends on that function, so it does nothing here. Every barrier after a shader write writes back and empties the card's whole L2 cache.

### 1.2 What limits the frame

The frame is about 29 ms that grows with neither draws nor resolution, plus about 1 microsecond per extra draw. `gpu_busy_percent` means "the engine had work queued", not "shaders were busy" (it is the power firmware's own average), so 93 % busy at 57 % power fits a card that is mostly waiting between small pieces of work.

Ranked by how well each explanation fits the evidence. None is measured on this card yet.

| Rank | Explanation | Evidence | Section |
|---|---|---|---|
| 1 | Small, low-occupancy title work (compute on tiny grids, mesh draws of about 5 groups) run one piece at a time between full-drain barriers | Busy but low power and 7 % VRAM activity; fps does not follow resolution; VKtory's capture of the same title found the same pattern. The title's own compute has never been timed here | 5 |
| 2 | The barriers themselves: about 812 title barriers and 170 clamp barriers a frame, each stopping the card until earlier work is done and flushing the L2 | Every waiting barrier becomes a global barrier; none is cheap on this path; about 692 a frame only order a read before a write and need no flush by the spec. Estimate 4 to 11 ms a frame for the stalls, flushes extra | 2 |
| 3 | About 9,500 tiny indirect executions a frame, each fetched by the command processor | Fits the 1 microsecond per draw slope | 3, 5 |
| 4 | Page-table edits and many small submissions | Real but small: 0.5 to 2 ms a frame by one reading of the trace, 5 to 9 ms as an upper bound | 4, 5 |
| 5 | Reads of system memory by shaders | Steps 2 and 6 of the plan gained 2 to 7 %, within noise | 5 |
| 6 | Pixel work or VRAM bandwidth | Ruled out: resolution barely matters, VRAM activity 7 % | 5 |

Ranks 1 and 2 overlap: a drain costs most when the work between two drains is small.

### 1.3 Corrections to the earlier notes

- `PERF-PLAN.md` step 4 said the card's 2.4 ms a frame on compute dispatches included the clamp passes. It does not. That figure covers only our own port work: `VICTORY_RT_STAMPS` was not set, and the log line prints "(VICTORY_RT_STAMPS=1)" either way. The title's dispatches and the clamp passes have never been timed.
- Step 5 concluded that the title's indirect arguments are bad because the unclamped run hung. That is not proven. With the clamp off nothing made the card wait for the title's culling compute to finish writing the arguments (our barrier translation drops the indirect-argument stage), so the card may have read records before they were written.
- Step 3 said step 7 (batching page-table edits per submission) was worth more than the flush count suggests. The trace says the opposite: edits already arrive in about 9 bursts a frame, fewer than the 17 flights, and the kernel makes every submission wait for a page-table job whatever the submission reads. Only batching once per frame cuts the count. VM flushes are on 26 % of graphics jobs, not on nearly all as `PERF-FINAL-VERDICT.md` assumed.
- Step 10 said no capture was written. RADV did save one to `/tmp` at 22:20:22 UTC; the card hung about 5 s later, during normal frames, and the file went with `/tmp` at reboot. The most likely cause is forcing `profile_peak` while the game ran. A retry is possible later under strict conditions (section 5), but it is the last measurement to try, not the next.
- The clamp may drop valid mesh draws: the batch shader bounds y and z with `min(v, 1)`, so a record of the form `[x, 0, 0]` draws nothing. VKtory found such records in this title. This may explain part of the roughly 300 "dropped" draws a frame. Not confirmed.
  - Corrected by the review of `docs/ARCHITECTURE-PERF.md` (option F and G there): the "dropped" figure cannot hold these records. It counts draws and dispatches the host does not record at all (`draw.rs`); a record the clamp zeroes is still executed and is in no counter.

### 1.4 What to do, in order

Measure first. Three measurements need no new code and no capture mode, and between them they decide which fixes are worth building.

| Step | What | Cost and risk | What it decides |
|---|---|---|---|
| M1 | One run of the diagnostics build with `VICTORY_RT_STAMPS=1` and `VICTORY_PASS_SAMPLE=1` | No code. Ordinary GPU timestamps. The sums are upper bounds, because each stamp pair adds a drain | How much of the frame is the title's compute (rank 1), and what one barrier's flush costs (rank 2) |
| M2 | A small script that samples the card's status registers during play (same reads as radeontop, no root) | No code in the game. Very low risk | Splits "busy" into shader work, command-processor work and waiting |
| M3 | A second kernel trace with job-done and dependency events (root, tracing only, like step 3) | One script run | Exact idle time on the graphics queue and what each job waited for (rank 4) |
| M4 | `VICTORY_CARD_TILES` in the diagnostics build: a per-frame timeline of every draw, dispatch and copy | No code. Low risk | Most of what the RGP capture was meant to show |

Then the fixes, in the order the evidence supports today. M1 and M2 can change this order.

| Rank | Fix | Where | Effort | Expected gain | Main risk |
|---|---|---|---|---|---|
| 1 | Send barriers that only order a read before a write as ordering-only, with no cache flush | Host (`waits.rs`) | Hours | Unknown until M1; applies to up to about 692 barriers a frame | Low; allowed by the spec |
| 2 | Skip or lighten a barrier when nothing was written since the last one | Host | Hours to two days | Unknown until M1 | Low to medium; a missed writer means stale reads |
| 3 | RADV: no full L2 flush for barriers between shaders on this card, kept where a misaligned render target was written | Mesa patch, rebuild | A day or two | At most the flush time from M1 times about 1,000 barriers | Wrong colours or depth if the rule is wrong; low hang risk |
| 4 | End a clamp batch only where the title marks its arguments final (about 108 barriers a frame against 172 passes), with a verify mode | Host | A day or two | 0.5 to 2 ms a frame if a pass costs 7 to 30 microseconds | Low; a mistake gives a stale but still clamped record |
| 5 | Fix the clamp's `min(v, 1)` rule for y and z if the dropped draws are real | Host | Hours | Correctness, not speed | Low |
| 6 | Fewer and lighter barriers around our own alias and placed copies | Host | A day or two | Unknown; about 84 copies a frame with 3 to 5 heavy transitions each | Medium |
| 7 | One submission per flight (about 55 kernel jobs a frame become about 17) | Host | A day or two | 0.3 to 1.5 ms a frame | A wrong order at a cut can hang the card |
| 8 | Apply page-table edits once per frame, early only on demand | Mesa patch and host | A day or two | 0.3 to 2 ms a frame | Silent corruption if the card uses an old page |
| 9 | Join runs of single-record indirect executions into one call | Host (port of fxceless `indirect/merge.rs`) | A day or two for the port with counters | Unknown; small if the draws differ in per-draw data | Low |

Large options, worth it only if the measurements point at them:

- Raise the wave occupancy of the slowest title shaders in the translator (if M1 shows a few compute pipelines dominate).
- Run the title's compute on its own queue (async compute), so it overlaps with drawing.
- vkd3d or RADV: do not end the render pass at every barrier; narrow the stages a barrier waits for.
- A kernel change so replacing a mapping does not wait for all earlier work of the process, or a batched mapping call.
- A native Vulkan backend as in VKtory, which controls barriers, render passes and indirect draws directly.

Each part lists more options and the ones it rejected, with reasons.

## 2. Barriers: what the title's ~920 barrier calls a frame cost on this card, and how to shrink it

### Summary

- The card is an RX 7900 XT, not an XTX. `RADV_DEBUG=info vulkaninfo --summary` (read-only) reports `marketing_name = AMD Radeon RX 7900 XT`, `vram_size = 20480 MB`, `num_cu = 84`, `memory_channels = 20 (TCC blocks)`, `num_rb = 24`, `tcc_rb_non_coherent = 1`. The game log agrees (`adapter="AMD Radeon RX 7900 XT (RADV NAVI31)"`). This matters for barriers: RADV's rule for `tcc_rb_non_coherent` is `!pow2(num_tcc) && num_rb != num_tcc` (`deps/mesa/src/amd/common/ac_gpu_info.c:1243-1245`). 20 channels against 24 render backends makes the flag 1 here. An XTX (24 and 24) would have 0.
- With the flag set, `can_skip_buffer_l2_flushes()` is false (`deps/mesa/src/amd/vulkan/radv_cmd_buffer.c:7933-7938`). So every barrier the host emits for the title does a writeback and invalidate of the whole 6 MB L2 (GL2 WB+INV plus GLM), on top of draining the vertex, pixel and compute shaders. The `RADV_LAZY_L2_WRITEBACK` part of `patches/mesa.patch` (lines 5-79) was meant to remove that flush, but it is gated on the same `can_skip_buffer_l2_flushes()` and does nothing on this card.
- Chain, in short: each title barrier group call that waits for anything becomes one enhanced global barrier `{VERTEX|PIXEL|COMPUTE}/UAV > ALL_SHADING/UAV` (`crates/victory-gpu/src/waits.rs:141-155`). vkd3d-proton turns it into one `vkCmdPipelineBarrier2` with a single `VkMemoryBarrier2` and ends the render pass first (`deps/vkd3d/libs/vkd3d/command.c:23040-23090`). RADV turns that into `VS_PARTIAL_FLUSH`, `PS_PARTIAL_FLUSH`, `CS_PARTIAL_FLUSH` and an `ACQUIRE_MEM` whose GCR flags write back and invalidate GL2, GLM, GL1, GLV and GLK (`deps/mesa/src/amd/common/ac_barrier.c:62-306`).
- There is no cheap barrier on this path. A buffer barrier drains exactly like a texture barrier: vkd3d folds buffer barriers into the global barrier (`command.c:22792-22801`), and the host never passes resources at all.
- Estimate: 1,300 to 1,600 such drains a frame (title, clamp, alias copies, placed copies; host texture transitions not counted yet), at 3 to 7 µs of lost overlap each, plus an unmeasured L2 flush each. That is 4 to 11 ms of the 37 ms frame from drains alone, more with the L2 flushes. This is an inference, not a measurement. It fits the measured profile: busy but low power, little memory traffic, and fps that barely moves with render resolution.
- First experiment, no code change: run the diagnostics build with `VICTORY_PASS_SAMPLE=1`. It already puts GPU timestamps around 1 in 32 host barriers (`waits.rs:168`, `host/rtstamps.rs:186-203`) and prints them as `port: named barrier`. Because of how RADV emits a timestamp, the interval measures the barrier's own flush time (details under "How to measure it safely").

### The chain, hop by hop

#### Hop 1: title barrier to host D3D12 calls

The title's barrier group call (the console's enhanced-barrier `Barrier`) arrives at `barrier_groups` (`crates/victory-gpu/src/list.rs:2168-2172`; the threaded recorder in `list/thin.rs:633-636` computes the same thing at record time and replays it through `groups_asked`, `list/thin.rs:881-887`).

1. `Asked::of` reads every barrier of every group as `(sync_before, sync_after, access_before, access_after)`, the first 16 bytes of the PC `D3D12_GLOBAL_BARRIER`, `D3D12_TEXTURE_BARRIER` and `D3D12_BUFFER_BARRIER` (strides 16, 64, 40: `waits.rs:36-66`). The resources, layouts, subresources and offsets are ignored.
2. `waited()` (`waits.rs:85-119`) gives each barrier a stage set, the "stages waited for" in the diagnostics line:
   - 0 if `sync_before` is NONE or `access_before` is NO_ACCESS (`:93-95`);
   - 0 if before and after are both read-only (`:96-100`);
   - for textures, 0 unless one side has UNORDERED_ACCESS or COMMON (`:101-107`). Render target, depth and copy transitions of textures are handled elsewhere, by the host's own state tracking (below);
   - `SHADERS | UNNAMED` (printed as 7) if `sync_before` has any bit outside draw, compute and shading stages, for example COPY (`:108-110`);
   - otherwise bit 1 (COMPUTE) for COMPUTE_SHADING, EXECUTE_INDIRECT, ALL_SHADING or NON_PIXEL_SHADING, and bit 2 (DRAWS) for DRAW, INDEX_INPUT, VERTEX, PIXEL, DEPTH_STENCIL, RENDER_TARGET, ALL_SHADING or NON_PIXEL_SHADING (`:111-118`). So "3" means "wait for compute and for draws".
3. The group's result is the OR over all its barriers. `groups_asked` (`list.rs:2174-2204`) then:
   - returns without any host call if the result is 0 and enhanced barriers are available (the "wait for nothing" count, 106 a frame);
   - for a named result, ends the open clamp batch if it wrote in those stages (`state.synced`, `draw.rs:5189-5193`) and records one global barrier `waits::after(stages)` (`waits.rs:141-155`): `SyncBefore = COMPUTE_SHADING` and/or `VERTEX_SHADING|PIXEL_SHADING`, `SyncAfter = ALL_SHADING`, `AccessBefore = AccessAfter = UNORDERED_ACCESS`;
   - for UNNAMED (28 a frame), records a legacy NULL UAV barrier (`list.rs:2197-2202`).

"Precise" is just the host's name for enhanced barriers being available (`waits.rs:121-138`; `precise true` in the log). The title's legacy `ResourceBarrier` path (`list.rs:812-851`) is not what this title uses during play (0 pipeline syncs, all 918 calls are groups in `local/run/play-20261130-220833.log` at 21:11:30).

What the top shapes mean, decoded against the D3D12 enums (`deps/vkd3d/include/vkd3d_d3d12.idl:2843-2891`; sync 0x40 RENDER_TARGET, 0x80 COMPUTE_SHADING, 0x200 COPY, 0x800 EXECUTE_INDIRECT, 0x1000 ALL_SHADING; access 0x8 RENDER_TARGET, 0x10 UNORDERED_ACCESS, 0x80 SHADER_RESOURCE, 0x200 INDIRECT_ARGUMENT, 0x400 COPY_DEST, 0x80000000 NO_ACCESS). The console uses the PC numbering as far as these counts show; the shapes are all coherent under it [inference]. Counts per frame at 21:11:30:

| Count | Shape | Meaning | Hazard | Host stages |
|---|---|---|---|---|
| 623 | buffer ALL_SHADING/UAV > ALL_SHADING/UAV | UAV barrier on a buffer | write then read or write | 3 |
| 547 | texture ALL_SHADING/UAV > ALL_SHADING/SRV | UAV writes then sampled reads | read after write | 3 |
| 434 | texture ALL_SHADING/UAV > ALL_SHADING/UAV | UAV barrier on a texture | write then read or write | 3 |
| 360 | texture ALL_SHADING/SRV > ALL_SHADING/UAV | reads then UAV writes | write after read only | 3 |
| 334 | texture NONE/NO_ACCESS > ALL_SHADING/UAV | first use, nothing to wait for | none | 0 |
| 327 | buffer ALL_SHADING/UAV > ALL_SHADING/SRV | read after write | read after write | 3 |
| 269 | texture ALL_SHADING/SRV > NONE/NO_ACCESS | end of use | none | 0 |
| 219 | buffer ALL_SHADING/SRV > ALL_SHADING/UAV | write after read | write after read only | 3 |
| 116 | buffer ALL_SHADING/UAV > EXECUTE_INDIRECT/INDIRECT_ARGUMENT | shader-written arguments | read after write | 3 |
| 113 | buffer EXECUTE_INDIRECT/INDIRECT_ARGUMENT > ALL_SHADING/UAV | arguments consumed, then rewritten | write after read only | 1 |
| 107 | texture RENDER_TARGET/RT > ALL_SHADING/SRV | render target then sampled | read after write, CB | 0 (host state tracking) |
| 57 | global COMPUTE/UAV > COMPUTE/UAV | compute UAV barrier | write then access | 1 |
| 34 | texture RENDER_TARGET/RT > ALL_SHADING/UAV | render target then UAV | CB write then access | 2 |

The question in the task, why "same sync/access before and after" still waits: 0x1000/0x10 > 0x1000/0x10 is not a no-op. In enhanced barriers, UNORDERED_ACCESS on both sides is the UAV barrier: earlier UAV writes must finish and be visible before later UAV accesses ([D3D12 enhanced barriers spec, "Unordered access barriers"](https://microsoft.github.io/DirectX-Specs/d3d/D3D12EnhancedBarriers.html)). It can only be skipped when nothing wrote the resource since the last barrier, which the host does not know.

Two rows are write-after-read only (360 + 219 + 113 = 692 barriers a frame, in an unknown number of groups). For those the spec needs only an execution dependency, no cache flush. The host still sends them as UAV to UAV with full access (`waits.rs:149-154`), which costs the full flush below.

Row "texture RENDER_TARGET > UAV = 2" shows a gap in `waits::after`: it waits with `SyncBefore = VERTEX|PIXEL_SHADING`, not RENDER_TARGET, so the global barrier does not flush colour writes. Correctness there comes from the host's own legacy transition RT to UAV at the next use (`draw.rs:5806-5814`, `list.rs:855-864`) [inference from the code; not a bug report].

#### Other barriers the host records itself

These are not in the 920 and not counted by the diagnostics build:

- Clamp passes: one `CLAMPED` global barrier `COMPUTE_SHADING/UAV > EXECUTE_INDIRECT/INDIRECT_ARGUMENT` after each pass (`waits.rs:158-163`, `indirect/batch.rs:382-389`), about 170 a frame ("170 as recorded"). No barrier before a batched pass when it is "as recorded" (`batch.rs:363-367`).
- Host texture state tracking: every draw brings each bound texture to the state its view needs with a legacy `ResourceBarrier` transition (`draw.rs:1714-1719` for targets, `draw.rs:5790` and `5813` for views, `list.rs:855-864`, `host.rs:4687-4711`). Each changed state is a separate `ResourceBarrier` call. Count unknown.
- Alias copies, about 84 a frame (`port: alias copy` stamps): up to five legacy transitions each, including a buffer `COMMON > COPY_DEST` and `COPY_DEST > COPY_SOURCE` (`texture.rs:281-353`).
- Placed title-buffer copies: 2 to 3 `SYNC_ALL/COMMON` global barriers per copy, 30 to 64 copies a frame (`host/place.rs:161-213`, prior note `reports/PERF-SPLIT-MEMORY.md` section 3.4).
- Per-list preludes (`host.rs:5100-5147`) and the budget renewal pass (`indirect.rs:646-660`).

#### Hop 2: vkd3d-proton to Vulkan

- `d3d12_command_list_Barrier` (`command.c:23029-23093`) skips the call if every global and buffer barrier has `SyncBefore = NONE` and there are no texture barriers (`:22987-23027`). Otherwise it flushes the DGC batch, **ends the current render pass** (`:23048`), ends the transfer batch, then processes each barrier into one batch and emits it once (`:23090`).
- A global barrier becomes one `VkMemoryBarrier2` OR-ed into the batch (`:22719-22790`, `:13697-13707`). A buffer barrier is converted into a global one; the comment says "We get very little out of buffer barriers" (`:22792-22801`). A texture barrier becomes a `VkImageMemoryBarrier2` with layouts (`:22933-22984`).
- Stage mapping (`:22418-22531`): VERTEX_SHADING gives `VERTEX_ATTRIBUTE_INPUT | PRE_RASTERIZATION_SHADERS`; PIXEL_SHADING gives `FRAGMENT_SHADER`; COMPUTE_SHADING gives `COMPUTE_SHADER`; ALL_SHADING expands to NON_PIXEL plus PIXEL, and NON_PIXEL adds compute and, on a queue with compute and ray tracing tier 1.0, `RAY_TRACING_SHADER` (`:22447-22464`); EXECUTE_INDIRECT gives `DRAW_INDIRECT | COMPUTE_SHADER` (`:22509-22515`).
- Access mapping (`:22533-22598`): UNORDERED_ACCESS gives `SHADER_READ | SHADER_WRITE`; INDIRECT_ARGUMENT gives `INDIRECT_COMMAND_READ | SHADER_READ`; COMMON gives `MEMORY_READ | MEMORY_WRITE`; NO_ACCESS gives none.
- So the host's title barrier reaches RADV as: src `VERTEX_ATTRIBUTE_INPUT | PRE_RASTERIZATION_SHADERS | FRAGMENT_SHADER | COMPUTE_SHADER`, `SHADER_READ | SHADER_WRITE`; dst the same shader stages plus ray tracing, `SHADER_READ | SHADER_WRITE`.
- Legacy path (`command.c:14052-14389`): also ends the render pass (`:14069`). A NULL UAV barrier adds acceleration-structure build stages and access when ray tracing is supported (`:14255-14300`). A transition from or to COMMON maps to `ALL_COMMANDS` with `MEMORY_READ | MEMORY_WRITE` (`vk_access_and_stage_flags_from_d3d12_resource_state`, the `state_mask == COMMON` case).
- Implicit barriers around ExecuteIndirect: none for simple signatures. vkd3d calls `vkCmdDraw*Indirect*` / `vkCmdDrawMeshTasksIndirect*EXT` directly (`command.c:18960-19035`). The forced compute barrier after dispatch is a per-shader workaround flag, off unless set (`:9339-9370`).
- Timestamps (`EndQuery` with TIMESTAMP) become `vkCmdWriteTimestamp2(ALL_COMMANDS)` (`command.c:17788-17789`).

#### Hop 3: RADV to gfx11 packets

`radv_CmdPipelineBarrier2` calls `radv_barrier` (`radv_cmd_buffer.c:16613-16779`). Flushes are not emitted there. They are OR-ed into `cmd_buffer->state.flush_bits` and emitted by `radv_emit_cache_flush` before the next draw, dispatch, copy or timestamp (`:16525-16588`). So several barriers with no work between them cost one flush.

For the host's title barrier on this card:

| Source in RADV | Rule | Bits |
|---|---|---|
| `radv_stage_flush` (`:7876-7920`) | src has pre-rasterization, fragment and compute stages | `SYNC_VS`, `SYNC_PS`, `SYNC_CS` |
| same | dst has no DRAW_INDIRECT or INDEX_INPUT | no `PFP_SYNC_ME` |
| `radv_src_access_flush` (`:7969-8047`) | `SHADER_WRITE` expands to `SHADER_STORAGE_WRITE` (`deps/mesa/src/vulkan/runtime/vk_synchronization.c:42-43`); no image, so not coherent; `can_skip_buffer_l2_flushes()` false, so the lazy patch branch is skipped (`:8005-8010`) | `INV_L2` |
| `radv_dst_access_flush` (`:8089-8213`) | `SHADER_READ` expands to sampled and storage read (`vk_synchronization.c:61-64`); `image_is_coherent |= can_skip && !rb_noncoherent_dirty` stays false (`:8136`) | `INV_VMEM`, `INV_SMEM` (ACO, no image, `:8181-8182`), `INV_L2_METADATA`, `INV_L2` |

`ac_gfx10_emit_barrier` (`deps/mesa/src/amd/common/ac_barrier.c:62-307`) turns that into, on the gfx ring:

- `EVENT_WRITE VS_PARTIAL_FLUSH`, `PS_PARTIAL_FLUSH`, `CS_PARTIAL_FLUSH` (`:276-294`). The command processor stops at each until every earlier wave of that kind has finished. Nothing after the barrier starts until then.
- `ACQUIRE_MEM` at the micro engine with `GCR_CNTL = GL2_INV | GL2_WB | GLM_INV | GLM_WB | GL1_INV | GLV_INV | GLK_INV` (`:86-122`, `:298-301`). The L2 is written back and emptied; the next work starts with cold L0, L1 and L2.
- The PWS path that lets a wait be deferred to the pixel stage is only used when CB or DB data is flushed (`:124-220`). Title barriers never get it.

Other barrier kinds:

- `CLAMPED` (COMPUTE/UAV > EXECUTE_INDIRECT/INDIRECT_ARGUMENT): `SYNC_CS`, `PFP_SYNC_ME` (dst `DRAW_INDIRECT`, `:7914-7919`), `INV_L2` on both sides, `INV_VMEM`, `INV_SMEM`. The `ACQUIRE_MEM` then runs at the prefetch parser (`ac_barrier.c:299-301`), so the CP front end stalls as well.
- `SYNC_ALL/COMMON` (placed copies) and legacy `COMMON` transitions (alias copies): `MEMORY_WRITE` on `ALL_COMMANDS` expands to colour, depth and transfer writes, so `SYNC_AND_INV_CB | SYNC_AND_INV_DB` (`:8019-8044`). On gfx11 that is a `CACHE_FLUSH_AND_INV_TS_EVENT` end-of-pipe release plus a PWS acquire (`ac_barrier.c:129-220`): the heaviest barrier there is, a full end-of-pipe wait with CB and DB flushed.
- Legacy NULL UAV barrier (UNNAMED groups): as the title barrier, plus acceleration-structure write access, also `INV_L2`.
- Image barriers: same flush rules with the image's own coherence. On gfx11 an image is L2-coherent unless its DCC, CMASK or HTILE metadata is pipe-misaligned (`radv_image.c:865-909`, `:1090-1112`). Layout changes can add decompress or fast-clear-eliminate passes (`radv_handle_image_transition_separate`, `:8264`); whether vkd3d's layouts for this title trigger them is not checked.

Answers to the direct questions:

- The cheapest barrier on this path still drains the shader stages it names. A barrier that only orders execution (no access before) emits only the partial flushes and an `ACQUIRE_MEM` without cache bits [inference from `ac_barrier.c:265-306`: with no GCR bits the acquire is skipped unless `PFP_SYNC_ME`].
- A buffer barrier drains exactly like any other. RADV treats `VkBufferMemoryBarrier2` the same as a memory barrier with no image (`radv_cmd_buffer.c:16643-16651`), and vkd3d never emits one for D3D12 buffer barriers anyway.
- An image barrier with no layout change still drains and still flushes; only the layout work is skipped.
- Gang (task shader) side effect: if any draws use amplification shaders, RADV runs them on a compute ring in a gang. A dst stage mask with `TASK_SHADER` (it is in `PRE_RASTERIZATION_SHADERS`) increments the leader semaphore, so the task-shader ring waits too (`radv_cmd_buffer.c:1765-1806`). The title has amplification stages (`crates/victory-gpu/src/pipeline.rs:893-904`); how many draws use them is not measured.

### What it plausibly costs

Drains a frame that reach the card, from the counts at 21:11:30 and the code above:

| Source | A frame | What each emits |
|---|---|---|
| Title groups that wait | 812 (61 compute only, 723 with draws, 28 all) | VS+PS+CS partial flush, full L2 WB+INV |
| Clamp `CLAMPED` | about 170 | CS partial flush, PFP sync, full L2 WB+INV |
| Alias copies | about 84, 3 to 5 transitions each | including CB+DB end-of-pipe flush and L2 |
| Placed copies | 60 to 190 (`PERF-SPLIT-MEMORY.md` 3.4) | CB+DB end-of-pipe flush and L2 |
| Host texture transitions | not counted | per state change |

Many of these sit next to each other with no work between, and RADV merges those (`radv_emit_cache_flush` runs once at the next draw). So distinct drains are fewer than the sum. 1,300 to 1,600 a frame is a reasonable range [inference].

Cost per drain, two anchors:

- VKtory on an RX 9070 XT (RDNA4, where L2 is always coherent and these L2 flushes do not happen, `radv_image.c:891-892`): moving clamps into one prologue per epoch and removing the render pass breaks cut GPU time per present from 61.9 ms to 34.4 to 35.6 ms while removing roughly 9,000 barriers per present (title 714, attachment 4,114, the rest clamp barriers), about 3 µs per barrier (`local/research/VKtory/docs/learnings/perf-spikes.md:478-520`). Their RGP capture put only 0.06 % of the frame "in barriers" yet near-zero wave occupancy for long stretches: the cost is the serialisation, not the packet.
- VKtory's 7900 XTX notes list "leaving out barriers: nothing to 0.1 ms each" (`local/research/VKtory/docs/findings.md:75`). It does not say which barriers; on an XTX the L2 flush does not happen.

So drains alone: 1,300 to 1,600 times 3 to 7 µs, about 4 to 11 ms a frame, 10 to 30 % of 37 ms [inference]. The 6 MB L2 writeback and invalidate per barrier is extra and unmeasured. Each one leaves the next draws with an empty L2, so their reads go to the 80 MB Infinity Cache or to VRAM. That fits the low `mem_busy_percent` (7 %): misses that hit the Infinity Cache do not show as DRAM load [inference]. It also fits "fps barely changes with resolution": a fixed cost per barrier does not scale with pixels.

### How to measure it safely

- `VICTORY_PASS_SAMPLE=1` on the diagnostics build. `waits::record` already wraps every title and clamp barrier in `rtstamps::sample` (`waits.rs:166-178`), which stamps 1 in 32 with weight 32 (`host/rtstamps.rs:186-203`) and reports `port: named barrier` in the `renderer port RT` lines. Why it measures the flush: vkd3d writes timestamps at `ALL_COMMANDS` (`command.c:17788`). RADV calls `radv_emit_cache_flush` before writing a timestamp (`radv_query.c:2713`) and writes it as an end-of-pipe `BOTTOM_OF_PIPE_TS` event (`radv_query.c:2663-2669`). So the first stamp lands when the work before is done. The second lands after the partial flushes and the L2 `ACQUIRE_MEM`. The difference is the barrier's own flush time. It does not include the ramp-up of the next work. Risk: timestamps only; no change to synchronisation. The draws are also sampled (`draw.rs:5133`).
- Drain cost versus flush cost (needs a small switch, off by default): a diagnostics-only `VICTORY_BARRIER_PROBE=drain|flush,N` that adds one extra host barrier every N draws where the title has none. `drain` uses `AccessBefore = AccessAfter = NO_ACCESS` with shader sync (partial flushes only). `flush` uses `waits::after(SHADERS)` (partial flushes and the L2 flush). The slope of frame time against added barriers is the cost per barrier. Adding synchronisation cannot corrupt data or hang the card; it only slows it.
- Counters to add to the diagnostics build: host `ResourceBarrier` transition calls a frame by state pair, and groups whose barriers that wait are all write-after-read (access before read-only). Both are counts only.
- A RADV-side counter (stderr, like the patch's existing range counter): flushes emitted a frame with `INV_L2`, with `SYNC_AND_INV_CB/DB`, and with `PFP_SYNC_ME`. Counting only.

### Other forks

- VKtory: every title barrier group sets `need_barrier` (`local/research/VKtory/greenfield/vkback/src/lib.rs:3524-3527`). Legacy title barriers that are read to read or the begin half of a split barrier are dropped (`lib.rs:3504-3522`). Barrier points start an epoch; the barrier itself is one global `VkMemoryBarrier2` whose source is narrowed to the stages and write accesses recorded since the last one (`greenfield/vkback/src/sync.rs:10-36`), destination always `ALL_COMMANDS`. All clamps of an epoch share one prologue and one `COMPUTE > DRAW_INDIRECT` barrier (`sync.rs:142-215`, `:300-312`). Indirect ops no longer end the render pass. That is the "writer tracking" idea below, applied without resource tracking.
- VIctory-upstream, SlaktarnVI-Fran, VIctory-Nvidia-Linux, fxceless: every group call becomes a legacy NULL UAV barrier (for example `local/research/VIctory-upstream/crates/victory-gpu/src/list.rs:1682-1702`). Three of them have a diagnostics switch `VICTORY_BARRIER_TEST=groups` that drops group barriers entirely (`local/research/SlaktarnVI-Fran/crates/victory-gpu/src/copystat.rs:320-331`). No recorded result of that test was found in any of the scratch clones.
- None of them merges title barriers beyond that.

### Solutions, ranked

Each switch below is off by default. "Hang risk" means risk of a GPU hang or reset; "data risk" means wrong or stale results.

#### 1. RADV: stop the full L2 flush for shader-only barriers on this card (M)

- Change: in `radv_src_access_flush` and `radv_dst_access_flush` (`radv_cmd_buffer.c:8005-8010`, `:8106-8118`, `:8136`), treat a barrier as L2-coherent when it involves only shader (TC and SQC) clients and the CP, unless the RB wrote a pipe-misaligned image since the last L2 flush. RADV already tracks that (`rb_noncoherent_dirty`, set by `radv_mark_noncoherent_rb`, `:10706-10738`, at end of rendering `:11431` and at barriers in a render pass `:16624-16625`). Keep `INV_L2` when the destination includes colour or depth attachment access, host, or other non-L2 clients. In practice: drop the `can_skip_buffer_l2_flushes()` gate from the lazy patch and, on non-coherent parts, add attachment accesses to the set that forces the writeback. Behind `RADV_TC_COHERENT_BARRIERS=1`.
- Why: removes one 6 MB L2 writeback and invalidate from each of about 1,000 barriers a frame (812 title, 170 clamp).
- Correctness rule: on gfx10 and later, GL2 is the coherence point for all TC, SQC and CP traffic; RADV already relies on this for indirect arguments (`:8138-8150` adds no `INV_L2`) and on coherent cards for everything. `tcc_rb_non_coherent` concerns RB traffic to metadata-misaligned images (`radv_image.c:1090-1112`). If DCC or HTILE images are pipe-misaligned and drawn to between barriers (likely after many render passes), `rb_noncoherent_dirty` still forces the flush. That narrows the gain: it helps compute-only stretches and draw stretches that do not render to misaligned images.
- Gain: unknown until measured. `VICTORY_PASS_SAMPLE=1` gives the flush time per barrier now; the gain is at most that times about 1,000, plus the cold-L2 refills. Guess 1 to 8 ms a frame [inference].
- Effort: M (Mesa patch, rebuild with `./setup.sh mesa`).
- Data risk: medium if the rule is wrong (stale DCC or HTILE metadata shows as wrong colours or depth). Hang risk: low; indirect arguments are already read through GL2 without an L2 flush.
- Test: A/B the switch at the same spot; compare screenshots and the RADV flush counter. Optional upper bound: also run `RADV_DEBUG=nodcc` so fewer images are misaligned (a bandwidth cost, but bandwidth is not the limit here at 7 %).
- Proven wrong if: the `port: named barrier` stamps show under about 1 µs per barrier, or the switch does not move fps.

#### 2. Host: send write-after-read groups as execution-only barriers (S)

- Change: in `Asked::of` (`waits.rs:36-66`), also record whether any barrier that waits has a write in `access_before` (UNORDERED_ACCESS, RENDER_TARGET, DEPTH_STENCIL_WRITE, COPY_DEST, RESOLVE_DEST, STREAM_OUTPUT, acceleration-structure write, or COMMON). If none does, `waits::after` uses `AccessBefore = AccessAfter = NO_ACCESS` (`waits.rs:141-155`). Encode it in a spare bit of `Asked` so the threaded recorder keeps it (`list/thin.rs:633-636`). Behind `VICTORY_WAR_BARRIERS=1`.
- Why: 692 barriers a frame are write-after-read only (360 + 219 + 113). Groups that contain only those would drain without any cache flush. vkd3d maps NO_ACCESS to no access (`command.c:22540-22541`), so RADV emits partial flushes only.
- Correctness rule: the D3D12 enhanced barriers spec: with a read-only `AccessBefore`, only execution must be ordered, no memory made visible. In-place title memory changes nothing here: the CPU's writes are ordered by submission, and the GPU writes that matter carry a write access in some earlier barrier, which still flushes. The clamp batch keeps ending as today (`state.synced`).
- Gain: unknown until the "all write-after-read groups" counter exists; at most the L2 flush time of those groups. With solution 1 in place it gains less.
- Effort: S. Data risk: low, only if the title's access masks under-declare a write (that would break on the console too). Hang risk: none known.
- Proven wrong if: the counter shows almost no groups that are write-after-read only (the WAR barriers ride with RAW ones).

#### 3. Host: skip or weaken barriers when nothing wrote since the last one (S to M)

- Change: keep a per-list "written since last host barrier" set of stages, filled where draws and dispatches are recorded (`draw.rs:5155-5181` already computes "can store" per pipeline for the clamp batch; unknown pipelines count as storing), and by copies, clears, resolves and render-target binds. In `groups_asked` (`list.rs:2174-2204`): if no draw, dispatch or copy at all was recorded since the last host barrier, record nothing; if only non-storing work ran, record an execution-only barrier (as solution 2). Behind `VICTORY_WRITER_TRACKING=1`.
- Why: a UAV barrier (623 + 434 + 57 a frame) waits for UAV writes. If the draws since the last barrier cannot store, the writes it orders were flushed by an earlier barrier. This is what VKtory does with its `since` scope (`sync.rs:21-36`).
- Correctness rule: a barrier with no write in its source scope needs no cache flush; with no work at all in its source scope it needs nothing. The host's "stores" flag must be complete; render-target and depth writes must count as writes (they are flushed by the host's own transitions today, `draw.rs:1714-1719`, and those stay).
- Gain: unknown until a counter shows how many barriers follow only non-storing work. Up to the L2 flush time of those barriers, and fewer clamp batch ends.
- Effort: S for the counter, M for the switch. Data risk: medium if a writer is missed (a shader whose stores the translator does not report). Hang risk: indirect arguments stay clamped, so low.
- Proven wrong if: most barriers follow storing work.

#### 4. Host: fewer and lighter barriers around alias and placed copies (M)

- Change: in `texture::alias` (`texture.rs:281-353`), keep the staging buffer in COPY_DEST/COPY_SOURCE across copies of one run and batch the transitions of a run into one `ResourceBarrier` call, or replace the two-step copy with a compute copy bracketed by one narrow barrier pair. For placed copies, the narrow pair per run of copies already planned as step 8 (`docs/PERF-PLAN.md:140-144`).
- Why: each `COMMON` transition and each `SYNC_ALL/COMMON` barrier is a CB+DB end-of-pipe flush with L2 (`radv_cmd_buffer.c:8019-8044`, `ac_barrier.c:129-220`): the heaviest barrier there is. Alias copies alone are about 84 a frame with 3 to 5 transitions each; their own GPU time is only 0.14 ms a frame by stamps, so the cost is the drain around them [inference].
- Gain: 0.5 to 3 ms a frame [inference; basis: 250 to 600 heavy drains at 2 to 5 µs]. Measure with the RADV flush counter and fps.
- Effort: M. Data risk: low to medium (a copy reading stale data shows as wrong textures). Hang risk: low.
- Proven wrong if: the alias copies turn out to be mostly the "nothing changed" early return (`texture.rs:294-296`).

#### 5. Count and batch the host's per-draw texture transitions (S to M)

- Change: count `ensure_state` barriers a frame by state pair (diagnostics). If they are many, collect the transitions a draw needs into one `ResourceBarrier` call per draw, and leave textures that are both read and written by shaders in one common state (UAV or COMMON with simultaneous access) instead of flipping between SRV and UAV.
- Why: every flip is its own vkd3d batch and render pass end, and an SRV/UAV flip pair shadows the title's own barrier (547 UAV to SRV, 360 SRV to UAV). RADV merges flushes with no work between, so the drain is shared, but the render pass end and the layout work are not.
- Gain: unknown until counted. Effort: S to count, M to change. Data risk: medium (layouts and DCC). Hang risk: low.

#### 6. vkd3d or RADV: avoid ending the render pass at every barrier (L)

- Change: in `d3d12_command_list_Barrier` (`command.c:23048`) and `ResourceBarrier` (`:14069`), keep the render pass open when the barrier touches no attachment. Vulkan does not allow a general pipeline barrier inside dynamic rendering, so this needs a RADV-private relaxation (our own extension, like the alias extension in `patches/mesa.patch`).
- Why: VKtory's largest gain came with removing render pass breaks together with the barriers (`perf-spikes.md:505-526`). Each break costs a `vkCmdEndRendering` and `vkCmdBeginRendering` with framebuffer state re-emitted (`radv_cmd_buffer.c:11420-11431`).
- Gain: unknown; most of the cost is likely the drain, which stays. Effort: L. Data risk: medium. Hang risk: medium (render state bugs).

#### 7. Narrow `SyncAfter` and use deferred (PWS) waits for all barriers (L)

- Change: pass the title's `sync_after` through instead of `ALL_SHADING` (`waits.rs:151`), and in `ac_gfx10_emit_barrier` use the gfx11 release/acquire pair (`ac_emit_cp_release_mem_pws` / `ac_emit_cp_acquire_mem_pws`, today only on the CB/DB path, `ac_barrier.c:164-220`) for plain shader barriers too, so a barrier whose destination is pixel shading lets the next draw's geometry work start before the earlier pixel waves finish.
- Why: today the partial-flush path stops the CP at the micro engine for every barrier (`ac_barrier.c:265-306`). Most title barriers name `ALL_SHADING` as the destination, so the gain applies only to the subset with a narrower `sync_after` (for example the 116 to EXECUTE_INDIRECT, which need the front end anyway).
- Gain: unknown, probably small for this title [inference]. Effort: L (RADV change, careful hardware testing). Hang risk: medium to high; PWS misuse can deadlock the CP. Low rank given today's two crashes.

#### 8. Whole-frame barrier scheduling or async compute (XL)

- Reorder independent draws so that barriers bunch, or move title compute to a second queue so that drains on one queue overlap work on the other. Needs resource-level dependency tracking the host does not have (it ignores resources in barriers, `waits.rs:36-66`). Gain unknown; risk high. Only after 1 to 3 show what is left.

#### Not worth doing

- Merging consecutive title barrier calls on the host: RADV already merges flushes with no work between (`radv_cmd_buffer.c:16525-16588`). It would only save CPU time and render pass ends.
- Narrowing `SyncBefore` further: the host already derives it from the title's `sync_before` (`waits.rs:111-118`); the title mostly says `ALL_SHADING`.

### First experiment

Run the diagnostics build at the usual spot with `VICTORY_PASS_SAMPLE=1` added (no code change, no Mesa change). Read `port: named barrier` from the `renderer port RT` lines: milliseconds a frame and count (weighted). Divided by about 980 it is the flush cost per title and clamp barrier on this card. If it is several milliseconds a frame, solution 1 is first. If it is small, the cost is the drain itself, and solutions 2 and 3 (fewer barriers, not lighter ones) come first, preceded by the `VICTORY_BARRIER_PROBE` slope measurement.

### Open questions

- How many host texture transitions a frame, and how many are layout changes that trigger DCC or HTILE work in RADV.
- Which render targets and depth buffers are pipe-misaligned on this card (it decides how much of solution 1 survives `rb_noncoherent_dirty`).
- How many title draws use amplification shaders, and so run as gangs that each `ALL_SHADING` barrier also stalls.
- Which barriers VKtory's XTX note "leaving out barriers: nothing to 0.1 ms" refers to.

## 3. Indirect execution: title records, the clamp, and what the card does with them

Card note: the host card is an RX 7900 XT (Navi31, 84 CUs, 20 GB), for which RADV sets `tcc_rb_non_coherent`, so `can_skip_buffer_l2_flushes()` is false (section 1.1; `deps/mesa/src/amd/vulkan/radv_cmd_buffer.c:7933-7937`). That matters for the clamp barrier below.

### Summary

- Every title `ExecuteIndirect` reads its record from a scratch copy that our compute clamp wrote. In gameplay the batch counter reads a median of 172 clamp passes a frame (range 7 to 222), 278 clamp groups of 690 reserved, and 7,254 mesh executions placed in batches (diagnostics log `play-20261130-220833.log`, 134 lines from 21:10:16 to 21:12:33). No execution was clamped alone: the waits line says "clamp passes: 0 after a wait of their own, 158 as recorded" (21:11:26).
- Each clamp pass costs the card one extra serial step: an indirect dispatch, then a global barrier that RADV turns into a compute drain, a PFP-to-ME sync, a scalar cache invalidate and, on this card, a full L2 writeback and invalidate. VKtory measured about 3 µs a pass on a GFX12 card without the L2 flush (VKtory `docs/learnings/gpu-time.md:60-62`). With the L2 flush the per-pass cost on this card is unknown; my estimate is 5 to 30 µs, so 1 to 5 ms a frame (3 to 14 % of 37 ms). That is an inference, not a measurement.
- The clamp passes are not in the 2.4 ms "all compute dispatches" figure. `batch::record_sized` records no timestamps (`crates/victory-gpu/src/indirect/batch.rs:323-367`); the stamps wrap only title dispatches (`crates/victory-gpu/src/draw.rs:4104`, `5484`) and `port:` labels. This contradicts `docs/PERF-PLAN.md:91` ("clamp passes included").
- The clamp-off hang does not prove the title's records are bad. The removed switch (commit `316b79f`) skipped the clamp and also skipped the only barrier that makes the command processor wait for the title's argument writes. Our translation of the title's barriers never names the indirect-argument stage (`crates/victory-gpu/src/waits.rs:141-156`). Unclamped, the CP could read records the title's culling compute had not written yet. Garbage records are a second, independent candidate. Both remain open.
- The per-execution cost on the command processor is a stronger suspect than the clamp for the "busy but idle" card: 9,500 tiny executions a frame (about 5 mesh groups each), each a `SET_BASE` plus an indirect packet with a dependent memory read in the CP. This is plausible but unmeasured (section "Per-execution cost on gfx11").

### The chain, hop by hop

#### 1. Title call to host state

- The title's `ExecuteIndirect` hook (`crates/victory-gpu/src/list.rs:1961-1995`) reads the console signature (one argument each: draw stride 16, indexed draw 20, dispatch 12, mesh dispatch 12, console dispatch type 105 run as a dispatch) and calls `State::execute_indirect(list, (kind, stride, max), address, counter)` (`crates/victory-gpu/src/draw.rs:5236`).
- `execute_indirect` finds the host pipeline, checks kind against pipeline (`draw.rs:5290-5310`), finds the host copy of the argument range (`crate::shadow::find`, `draw.rs:5311`), takes the cached one-argument host signature (`host_signature`, `draw.rs:5590-5640`: no root arguments, so no root signature, one per `(kind, stride)`), and counts in-place executions (`draw.rs:5326-5330`). In-place means the argument buffer is the title's own memory mapped as a host buffer (`shadow.rs:973-975`).

#### 2. Why the clamp exists and what it bounds

The module comment says it plainly (`crates/victory-gpu/src/indirect.rs:1-32`): a title pass we drop or translate wrongly leaves whatever the memory held, and "a draw of four billion vertices or a dispatch past the host's limits runs until the host resets the display driver". The kernel's default scheduler timeout is 2,000 ms for every ring (`drivers/gpu/drm/amd/amdgpu/amdgpu_drv.c:361-373`, torvalds/linux `19cc08c1a6a6`), which matches "two seconds into the first world draws".

What the batched clamp shader does per record (`indirect/batch.rs:28-260`, same rules as the single clamp at `indirect.rs:61-246`):

| Kind | Rule |
| --- | --- |
| Draw, indexed draw (0, 1) | count of 2^23 or more: record empty; instances capped so count times instances stays at or under 2^26 |
| Dispatch (2) | x up to 2^20 on AMD (`widest`, `indirect.rs:293-295`), else 65,535; y and z 65,535; over 2^20 groups in all: empty |
| Mesh (10) | x over 65,535: empty (the comment calls this "the all ones of a slot the title has not filled"); y and z set to `min(v, 1)` |
| Every record | charges a per-list budget of 2^27 units (groups count as 64, mesh groups as 128); past the budget, records run empty (`REST = 1`: the first record that does not fit takes the rest, `indirect.rs:311-316`) |

The budget word lives in a 256-byte device-local buffer per list (`HostList::budget`, `crates/victory-gpu/src/host.rs:5475-5520`), zeroed at each submission by a one-thread compute pass (`indirect::renew_budget`, `indirect.rs:646-661`) or `WriteBufferImmediate` (`host.rs:5531-5560`).

Shortcut to flag: `y, z = min(v, 1)` in the batch shader (`batch.rs:100-104`) runs no group at all for a filled mesh record of `[1593, 0, 0]`. VKtory fixed exactly this on 2026-11-29 ("a record with y or z 0 ran no group at all ... the mangrove bank, the sea of the boat intro and their shadows were never drawn", VKtory `greenfield/vkback/shaders/clamp.comp:10-15`, ported from VIctory-NVIDIA `216bca964`). If the title's mesh records here carry y or z of 0, some of the "300 dropped draws" may in fact be mesh executions clamped to nothing. This needs a check (count records with y or z of 0 in the batch shader's diagnostic words) before any perf change.

#### 3. Where clamped records live, and how a batch is recorded

- Jobs table: in the list's upload memory, `TABLE = 16 + 16 * 256` bytes (`batch.rs:17-19`, `indirect.rs:691-693`). The CPU writes a job (source, kind, words, times, source offset, destination) as each execution joins (`Table::place`, `batch.rs:218-272`). The header word 1 holds the dispatch's group count, so the pass is itself an indirect dispatch whose size the CPU fills in after recording it (`record_sized`, `batch.rs:352-356`; signature `host_signature(2, 12)`, `indirect.rs:694-696`).
- Clamped records: a device-local buffer per list (`D3D12_HEAP_TYPE_DEFAULT`, `host.rs:8013-8017`), 32 batches of 256 slots of 32 bytes (`BATCHES = 32`, `host.rs:1107`; `batch_place`, `host.rs:5623-5642`). The title's own buffers are never written.
- Sources: up to 4 host copies per pass (`SOURCES = 4`, `batch.rs:23`; `open_batch`, `indirect.rs:685-738`), the newest first (`argument_copies`, `draw.rs:349-374`). An execution repeating a record already in the table reads the same slot, up to 31 times (`TIMES`, `batch.rs:25`).
- Barriers around a pass, with enhanced barriers on (`precise true` in the log): nothing before it when the title's own barrier already waited (`Around::Named(_, 0)`, `indirect.rs:50-59`, `batch.rs:338-344`), and after it `waits::CLAMPED`, a global barrier `COMPUTE_SHADING/UNORDERED_ACCESS -> EXECUTE_INDIRECT/INDIRECT_ARGUMENT` (`waits.rs:158-163`). Then `State::batched` resets `host_pipeline` and the compute root so the next draw binds its pipeline again (`draw.rs:5219-5220`).

#### 4. What ends a batch, and why there are about 172 passes

A batch (`State::batch`, `draw.rs:339-344`) is dropped and the next execution opens a new pass when:

1. a title barrier group or pipeline sync names stages that a store-capable shader recorded since the pass ran: `synced(stages)` checks `wrote & stages` (`draw.rs:5189-5193`; callers `list.rs:818`, `1611`, `2194`, `2198`). `wrote` is set by every dispatch (`buffers_written`, `draw.rs:5158-5163`, called at `draw.rs:5530` and `4129`) and by every draw whose pipeline has any translated stage with `stores` (`drew`, `draw.rs:5167-5182`);
2. a buffer copy is placed in the list (`copied`, `draw.rs:5184-5187`; `list.rs:892`, `1499`);
3. the list is new or reset (`first_use(BATCH_USE)`, `draw.rs:5206-5209`);
4. the table is full (256 jobs, `batch.rs:255-257`) or the record's host copy is not one of the pass's 4 sources (`batch.rs:219`);
5. the execution is not one record without a count (`draw.rs:5341-5346`; those are clamped alone).

The log has no counter by reason, so the split of the 172 is unknown. What the counts allow: about 9,500 executions over 172 passes is about 55 a pass; 278 groups over 172 passes is 1.6 groups of 64, so 39 to 102 distinct jobs a pass. So the 256-job limit (reason 4) does not look binding on average. Reason 1 is very likely the main one: the title records about 880 barrier groups a frame, 669 of them wait for draws (21:11:26 waits line), and nearly every interval holds a store-capable shader. With about 240 host lists a frame (shared context), reason 3 alone can cost up to one pass per list that executes anything. [INFERENCE for the split.]

What the title tells us and we do not use: the barrier histogram has `108.5x buffer 0x1000/0x10>0x800/0x200` and `105.5x buffer 0x800/0x200>0x1000/0x10` a frame (21:11:26). In D3D12 enhanced-barrier numbering that is `ALL_SHADING/UNORDERED_ACCESS -> EXECUTE_INDIRECT/INDIRECT_ARGUMENT` and back. The title names, per buffer, the moment its records become final. `waits::waited` throws that away and keeps only the stages waited for (`waits.rs:84-121`).

#### 5. vkd3d-proton: what each host call becomes

Host `ExecuteIndirect` with our one-argument signatures (`deps/vkd3d/libs/vkd3d/command.c:18821-19085`):

- `requires_state_template` is false (no root arguments), so no DGC and no template patch pass (`command.c:18862-18869`). It calls `d3d12_command_list_end_transfer_batch` and `flush_dgc_batch` (`18860`, `18871`) and adds `VKD3D_COMMAND_COST_HIGH * max` to the list's cost estimate (`18852`).
- Draw: `begin_render_pass`, then `vkCmdDrawIndirect(buffer, offset, max, stride)` (`18968`); with a count buffer `vkCmdDrawIndirectCount` (`18962`).
- Indexed draw: `update_index_buffer`, `begin_render_pass`, strip-cut check, `vkCmdDrawIndexedIndirect` (`18993`) or the count variant (`18987`).
- Mesh: `begin_render_pass(MESH_GRAPHICS)`, `vkCmdDrawMeshTasksIndirectEXT(scratch.buffer, scratch.offset, max, stride)` (`19015`) or the count variant (`19007`).
- Dispatch: `update_compute_state`, then one `vkCmdDispatchIndirect` per record (`19024-19036`). With a count buffer, a vkd3d compute pass first unrolls the records into scratch (`emit_multi_dispatch_indirect_count`, `18929-18938`).
- vkd3d adds no barrier of its own on these paths. The dispatch path ends a render pass ("Non-drawing ExecuteIndirect called inside render pass", `19078-19080`).

Our clamp pass, as vkd3d sees it:

- `SetPipelineState(clamp)` flips `list->state` from graphics to compute: `invalidate_current_pipeline` and, as the pipeline type changes, `invalidate_root_parameters` (`command.c:13187-13212`). The next draw's `SetPipelineState(graphics)` flips back and rebinds and re-pushes the graphics root parameters. RADV returns early when the same Vulkan pipeline is bound again (`radv_cmd_buffer.c:9727`), so the GPU-side cost is the re-pushed constants and descriptors; the CPU cost is real but the CPU is not the limit.
- The pass's dispatch is `ExecuteIndirect` with a dispatch signature: `vkCmdDispatchIndirect` from upload memory (`19035`).
- `waits::CLAMPED` goes through `d3d12_command_list_Barrier`: it ends the current render pass (`23046`) and maps `COMPUTE_SHADING/UNORDERED_ACCESS -> EXECUTE_INDIRECT/INDIRECT_ARGUMENT` to src `COMPUTE_SHADER`, `SHADER_READ|SHADER_WRITE` and dst `DRAW_INDIRECT|COMPUTE_SHADER` (plus `COMMAND_PREPROCESS` when DGC is enabled), `INDIRECT_COMMAND_READ` (`22509-22515`, `22597-22610`, `22719-22770`).

So each pass also breaks the open dynamic-rendering pass. A pass opened after some plain draws of an interval splits that interval's render pass in two. How often that happens is not counted.

#### 6. RADV on gfx11: barrier and execution packets

The clamp barrier (`radv_cmd_buffer.c`):

- src `COMPUTE_SHADER` gives `AC_BARRIER_SYNC_CS` (CS partial flush); dst `DRAW_INDIRECT` gives `AC_BARRIER_PFP_SYNC_ME` (`radv_stage_flush`, `7877-7925`).
- src access `SHADER_WRITE` expands to storage write; with no image, `image_is_coherent` is false, and the lazy path from our patch requires `can_skip_buffer_l2_flushes()`, false on this card, so it sets `AC_BARRIER_INV_L2` (`7993-8010`). On gfx10 and later that is `GL2_INV | GL2_WB`, "writeback and invalidate everything in L2" (`deps/mesa/src/amd/common/ac_barrier.c:111-112`).
- dst `INDIRECT_COMMAND_READ` adds `INV_SMEM` when grid size is not loaded from user SGPRs (`8129-8133`). RADV adds no L2 invalidate on the dst side for indirect reads on GFX9 and later, which implies the CP reads through L2 [INFERENCE from `8129-8140`].
- Even our patch's lazy path lists `INDIRECT_COMMAND_READ` outside `through_l2`, so it would write back L2 for an indirect consumer anyway (`8106-8118`).

The title barrier that usually precedes the pass already drained and flushed L2 (`waits::after`, `waits.rs:141-156`, same source access), so the pass adds a second drain and a second L2 writeback and invalidate in a row, with little dirty data but a cold L2 for the draws after it.

The executions:

- Draw indirect: `radv_emit_indirect_buffer` (`PKT3_SET_BASE`, `12403-12411`) then `DRAW_INDIRECT` or `DRAW_INDEX_INDIRECT` (4 dwords), or the `_MULTI` form when count over 1, a count buffer, or draw id is used (`11827-11871`, `12497-12520`). `radv_invalidate_vertex_draw_state` after each (`11840`) makes the next direct draw re-emit its base SGPRs.
- Mesh indirect, no task shader: our pipelines have no amplification stage (only `D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_MS`, `crates/victory-gpu/src/pipeline/host.rs:1211`, `1245`), so no gang submit and no ACE ring. `SET_BASE`, then `PKT3_DISPATCH_MESH_INDIRECT_MULTI` with `RESET_FILTER_CAM` and `draw_count = 1` (`11878-11920`, `12414-12436`). There is no separate slow path, no per-draw cache flush and no per-draw CP sync. `radv_before_taskmesh_draw` flushes descriptors and push constants only when dirty and emits pending cache flushes (`14564-14660`).
- Dispatch indirect: `SET_BASE` plus `DISPATCH_INDIRECT` (`radv_CmdDispatchIndirect`, `15788`).

#### 7. Per-execution cost on gfx11

- Volume: about 9,500 executions a frame at 27 fps is about 260,000 a second. Mesh executions ask for 38,547 groups a frame in all (21:11:26 `indirect mesh dispatches` line), about 5 groups each (also `reports/PERF-SPLIT-MEMORY.md:161`). Each is far too small to fill 84 CUs.
- Each indirect packet makes the CP fetch the record from memory before it can launch. If the CP cannot overlap that fetch with the packets before it, each execution costs at least one memory round trip of CP time. At about 1 µs each that would be about 9.5 ms of a 37 ms frame. I found no source that gives the gfx11 CP's indirect fetch latency or overlap; the figure is an inference.
- The measured fps by draws fits a per-draw cost of this size: 34.5 ms at 4-6k draws, 36.4 ms at 6-10k, 40.8 ms at 10-12k, so 0.6 to 1.5 µs a frame per extra draw. Barriers grow with draws too, so this slope is an upper bound on any per-draw CP cost, not a measurement of it.
- VKtory's RGP capture of the same title (GFX12 card) saw "a long chain of small `vkCmdDrawMeshTasksIndirectEXT` (about 20 us, 48 waves each) running one at a time" with wave occupancy near 0 for 20 ms stretches, GPU idle 0.1 %, barriers 0.06 % of the frame (VKtory `docs/learnings/perf-spikes.md:476-482`), and "hardware context rolled" marked on the mesh indirect draws (`perf-spikes.md:584`). That fits our facts: 93 % busy, 180 W of about 315 W, render resolution barely matters.
- Verdict: a per-execution front-end cost is a plausible limit at this rate, and more likely larger than the clamp passes, but it is unmeasured on this card. It belongs to whoever owns draw state; from this slice the lever is fewer, larger executions (solution 4).

#### 8. Why unclamped execution hung the graphics ring

What the sources show:

- The switch (commit `316b79f`, `draw.rs` diff) made every execution read `args.buffer` at the title's offset directly, with no batch, window or pass, and so with no `CLAMPED` barrier.
- The title's barriers become `waits::after(stages)`: `SyncAfter = ALL_SHADING`, `AccessAfter = UNORDERED_ACCESS` (`waits.rs:141-156`), whatever the title asked. vkd3d maps `ALL_SHADING` to shader stages only (`command.c:22447-22466`), so RADV sets no `PFP_SYNC_ME` and no `INV_SMEM` for indirect reads (`radv_cmd_buffer.c:7920-7925`). The title's own `UAV -> EXECUTE_INDIRECT/INDIRECT_ARGUMENT` barriers (108.5 a frame) lose their meaning.
- With the clamp on, ordering is safe: the clamp is a compute shader, covered by `ALL_SHADING`, and `CLAMPED` orders the CP after it. With it off, nothing makes the PFP wait for the culling compute that writes the records.
- The clamp-off log (`local/run/play-20261130-221913.log`) shows 461 in-place executions a frame, nearly all mesh, at 21:20:00 (line 14907), 529 draws, then the device lost at 21:20:08 to 21:20:12.

So there are two candidate causes, and the sources cannot pick one:

1. Ordering: the CP read records before the producing compute finished, so it saw last frame's or never-written memory. Records not yet written in the first world frames are the likeliest garbage [INFERENCE].
2. Garbage the title really executes. The clamp comments report all-ones slots, but in look-ahead windows (records clamped ahead of the ones asked, `indirect.rs:425-434`, run 93: "the largest group count asked for 4294967295, 43 to 153 such records a frame"). The diagnostics run cannot tell whether executed records hold garbage: both shaders zero mesh x over 65,535 before recording "asked" (`batch.rs:96-101`, `indirect.rs:154-160`), and the largest seen in the whole run is 2,817 with no budget refusals.

What the console relies on that we do not provide: if the title's `UAV -> INDIRECT_ARGUMENT` barrier means a CP wait on the console (as D3D12 requires), cause 1 is ours alone. Whether the title also relies on zeroed memory for unfilled slots, its own count, or a console bound is not visible in the sources I read.

Practical consequence: any later unclamped experiment needs the indirect stage first (solution 7), and even then can still hang. Do not run it on the desktop session.

### How the other forks do it

| Tree | Clamp | Where | Batching |
| --- | --- | --- | --- |
| VIctory-upstream `63bcca4` | yes, every record | in line before each execution (`indirect.rs:1-17`, 420 lines) | none |
| SlaktarnVI-Fran `e5b0dc8`, VIctory-Nvidia-Linux `c22bd6e` | yes | as ours: `indirect/batch.rs`, windows (`WINDOW_MOST = 64`) | batch per barrier interval, as ours |
| fxceless `368967f` | yes | as ours | plus `indirect/merge.rs`: `VICTORY_INDIRECT_MERGE=1` joins consecutive one-record executions into one `ExecuteIndirect` of n records when nothing in between records or rebinds (`merge.rs:1-41`), with a counter line of why executions stay apart (`merge.rs:238-252`). No results found on disk |
| VKtory (native Vulkan) | yes, `clamp.comp` one `(1,1,1)` dispatch per record | one prologue command buffer per barrier epoch, before the epoch's body, one `COMPUTE -> DRAW_INDIRECT` barrier (`greenfield/vkback/src/sync.rs:218-273`) | per epoch. Moving clamps out of line took GPU time 62 to 34 ms, mainly by ending render-pass splits and attachment drains (`perf-spikes.md:459-519`). Batching inside the prologue was then measured as worth 0.03 ms (`gpu-time.md:60-62`) |

VKtory's argument for clamping once per epoch is the one this tree does not use: "D3D12 makes the arguments final at the epoch's barrier (a writer needs a transition to INDIRECT_ARGUMENT)" (`sync.rs:229-232`). VKtory also built a verify mode that re-clamps in line and reports records that changed after the prologue read them (`VKB_CLAMP_VERIFY=1`, `sync.rs:276-308`). That is the safety net solution 2 needs.

### Solutions, ranked

Ranked by expected gain over effort and risk. Every one keeps a clamp in front of every record, so none adds hang risk unless it says so.

#### 1. Measure the pass cost and why batches end (first experiment)

- Change: in `indirect/batch.rs::record_sized` and `draw.rs` (diagnostics build only): (a) a counter per batch-end reason (barrier stages, copy, new list, table full, source not in the 4, count or max over 1); (b) a `port: indirect clamp` stamp pair around each pass including `CLAMPED` (`host/rtstamps.rs::port`); (c) a switch `VICTORY_CLAMP_TWICE=1` that records every pass's dispatch and `CLAMPED` barrier twice. The second copy rewrites the same slots from the same sources, so it changes no result.
- Why: the clamp's cost has never been measured (stamps skip it), and clamp-off cannot be run. Doubling the passes is safe and gives the cost by difference: per-pass cost is the frame-time change divided by about 172.
- Expected gain: none; it decides whether solutions 2 and 3 are worth doing.
- Effort: S.
- Risk: none beyond a normal run. No hang risk: every record is still clamped and the duplicate is idempotent.
- Test: off by default; one run with and one without, same spot, median frame time.
- Proves the clamp unimportant: frame time grows by under 0.5 ms with twice the passes.

#### 2. End batches only where arguments become final

- Change: in `waits::Asked::of` / `waited` (`waits.rs:36-121`) add a bit for "this group makes arguments final": any buffer or global entry with `AccessAfter & 0x200` (INDIRECT_ARGUMENT) or `SyncAfter & 0x800` (EXECUTE_INDIRECT), any `UNNAMED`/`ALL` scope, and legacy barriers. In `State::synced` (`draw.rs:5189-5193`) drop the batch only when that bit is set (or the current rule for unnamed). Keep `copied()` and `first_use` as they are. Behind `VICTORY_BATCH_FINAL=1`, off by default.
- Why: the title names when records become final: 108.5 such buffer barriers a frame, fewer barrier points, against 172 passes. A batch opened after the last such point clamps records that cannot change before their executions, if the title follows the D3D12 rule VKtory relies on.
- Expected gain: passes drop from 172 to at most about 100, probably much fewer (several transitions per group). Gain is the saved passes times the per-pass cost from solution 1: about 0.5 to 2 ms a frame (1 to 6 %) if a pass costs 7 to 30 µs. Unknown until solution 1 runs.
- Effort: M (the bit, the rule, a verify mode).
- Risk: data corruption, not hangs. If the title ever writes records without that transition, an execution reads a stale but clamped record: a wrong or missing draw for a frame. No hang risk added: every record still goes through the clamp.
- Test: add a verify mode (`VICTORY_BATCH_VERIFY=1`, diagnostics): for 1 in N executions also clamp the record alone after a full wait (`indirect::bound`, which exists) into a second slot and compare in a tiny shader, counting mismatches in the budget buffer's spare words. Run once with verify, then compare frame time with and without `VICTORY_BATCH_FINAL`.
- Proves it wrong: any verify mismatch, or the pass count barely drops (then reason 1 is not the main end reason).

#### 3. RADV: no L2 writeback for shader writes read only as indirect arguments

- Change: in `radv_cmd_buffer.c`, for a global memory barrier whose dst access is only `INDIRECT_COMMAND_READ` plus L2-coherent shader reads (no attachment, host or transfer access), on GFX10 and GFX11 with `tcc_rb_non_coherent`, skip `AC_BARRIER_INV_L2` from `radv_src_access_flush` (`7993-8010`) and set a pending flag instead. A later barrier whose dst includes attachment, host, transfer or end of command buffer access pays the writeback and invalidate (as `l2_wb_pending` does at `8106-8118`, `8993-8994`, but with attachment access treated as not through L2 on this card). Add `INDIRECT_COMMAND_READ` to `through_l2` for GFX10 and later. Gate with an env var in our `patches/mesa.patch`, off by default. Do it together with the RADV barrier change in section 2; this is the clamp-barrier case of the same rule.
- Why: each of the 172 passes ends in a full L2 writeback and invalidate (`ac_barrier.c:111-112`) right after the title's own. The clamp writes go through L2 and the CP reads through L2 [INFERENCE from RADV not invalidating L2 for indirect reads on GFX9+, `8129-8140`].
- Expected gain: 172 full L2 flushes a frame avoided, plus warmer L2 for the following draws. Unknown until measured; measure with solution 1's stamps on and off.
- Effort: M.
- Risk: data corruption if a consumer that bypasses L2 (render backends on this card, host reads, SDMA) reads clamp output or other shader writes without the deferred writeback; low for the clamp scratch, which only the CP reads. GPU hang risk: low. If the coherence assumption is wrong, the CP reads an old slot of the scratch buffer, and every slot it can hold was written by an earlier clamp, so no unbounded record can result (the first use of a list's batch buffer is the exception: it holds whatever the buffer held, so test with the scratch zeroed at creation).
- Test: env switch, A/B frame time; visual check of mesh-heavy scenes.
- Proves it wrong: no change in frame time, or flicker or missing geometry with it on.

#### 4. Join runs of single-record executions

- Change: port fxceless's `indirect/merge.rs` (`VICTORY_INDIRECT_MERGE=1`, off by default): hold back an execution while the next one has the same kind, pipeline and bindings, no title call that records in between, and its clamped record in the next slot of the same batch or window; then record one `ExecuteIndirect(max = n)`. RADV then emits one `DISPATCH_MESH_INDIRECT_MULTI` or `DRAW_INDIRECT_MULTI` with `count = n` (`radv_cmd_buffer.c:11856-11868`, `11894-11914`). For batches, allocate slots for a run contiguously (today `Table::place` already gives consecutive slots for new jobs, `batch.rs:261-268`).
- Why: per-execution CP and state cost is the stronger suspect (section 7). n executions become one packet, one `SET_BASE`, one state flush.
- Expected gain: unknown until measured. The fxceless counter line tells first how many executions could join; if most differ only by root constants (likely, per-draw data), the gain is small, and the large version is a signature with root constants, which vkd3d runs through DGC (`requires_state_template`, `command.c:18862`): XL, see 9.
- Effort: M for the port with counters; the counters alone are S.
- Risk: wrong draws if state did differ (fxceless notes a shortcut for bindings read at record time, `merge.rs:33-37`). No hang risk added.
- Test: counters first (switch off), then the switch.
- Proves it wrong: the "could join" count is under about 10 % of executions.

#### 5. Clamp per barrier epoch in a prologue list (VKtory's layout)

- Change: when a title barrier closes an interval, cut the host list there (the cut machinery exists, `list.rs` `cut`) and record the next interval's clamp pass into a small host list submitted between the two, so the pass sits right after the barrier and no render pass is split.
- Why: VKtory's 62 to 34 ms came from ending per-op render-pass splits and attachment drains. Our batches already avoid most of that; what remains is splits when a pass opens after plain draws in an interval.
- Expected gain: small, unknown; count first how many passes open after a draw in the same interval (S counter).
- Effort: M (more host lists per frame, against a 256-in-flight cap that already costs 8.5 ms of CPU wait).
- Risk: ordering bugs across lists; no hang risk added.
- Proves it wrong: under 20 of the 172 passes open after a draw.

#### 6. Fewer forced ends: more sources and fewer lists

- Change: raise `SOURCES` from 4 (`batch.rs:23`) if solution 1 shows reason 4 matters; keep the batch across a host-list cut where the scratch buffer is the same (`first_use(BATCH_USE)`, `draw.rs:5206-5209`).
- Why and gain: only if the counters show these reasons; else none.
- Effort: S. Risk: low; no hang risk added.

#### 7. Name the indirect stage in translated title barriers

- Change: in `waits.rs`, when a title group has a `-> EXECUTE_INDIRECT/INDIRECT_ARGUMENT` entry, record `after(stages)` with `SyncAfter |= EXECUTE_INDIRECT` and `AccessAfter |= INDIRECT_ARGUMENT`.
- Why: required before any execution reads title memory directly (any future unclamped or partly clamped path), and it is what D3D12 says the title's barrier means. With the clamp on it changes nothing.
- Expected gain: none alone (adds a `PFP_SYNC_ME` to about 108 barriers a frame, cheap).
- Effort: S. Risk: none for hangs with the clamp on.

#### 8. Validate on the CPU

- Not applicable to the measured frame: all about 9,500 executions are in place, written by the title's GPU compute in the same frame, so the CPU cannot see final values when it records. Rejected.

#### 9. Bound indirect counts in the driver (RADV or vkd3d extension)

- Options looked at: (a) a CP-only bound before each packet: `COPY_DATA` the record to scratch, `ATOMIC_MEM` unsigned minimum on x, `WRITE_DATA` y = z = 1, then `PFP_SYNC_ME`. That puts two or three dependent CP memory operations and a PFP sync in front of every one of 9,500 executions, which is likely slower than one pass per epoch, and the y/z rule cannot be expressed with a minimum alone (a filled `[1593, 0, 0]` must become `[1593, 1, 1]`). (b) RADV DGC preprocess with a clamp in its shader (`radv_dgc.c`): still a compute pass and a barrier per batch, the same shape as ours. (c) A private vkd3d entry point that clamps in its own `emit_multi_dispatch_indirect_count`-style pass: same shape.
- Gain: none over solution 2 unless (a) proves the CP fast, which nothing suggests. Effort: XL. Risk: a driver bug here is a hang. Ranked last of the real options.

#### 10. Clamp at the producer or in the consumer

- Producer (translator rewrites the title's stores to argument buffers): the translator does not know which stores land in argument records; the buffer is known only at run time from the title's later transition. Clamping all stores of a producer corrupts other data. XL, high data-corruption risk. Rejected.
- Consumer (mesh shader ignores groups past a bound): the CP still launches every group, so a record of 2^32-1 groups still runs for seconds. No hang protection. Rejected.
- Kernel: raising `lockup_timeout` (`amdgpu_drv.c:361-373`) only lengthens a hang. Not a fix.

### First experiment to run

Solution 1 in a diagnostics build: the batch-end reason counters, the `port: indirect clamp` stamps, and one A/B with `VICTORY_CLAMP_TWICE=1` at the usual spot. It needs no unclamped record and adds no hang risk. If doubling the passes costs under 0.5 ms a frame, stop work on the clamp and move to per-execution cost (solution 4's counters). If it costs 2 ms or more, do solution 2 with its verify mode, then solution 3 together with the RADV barrier change in section 2. In the same build, count mesh records with y or z of 0 in the batch shader, to settle whether `min(v, 1)` drops filled records.

### Open questions

- How the 172 passes split by end reason (solution 1).
- Per-pass GPU cost on this card with the L2 writeback and invalidate.
- Whether the title transitions every argument buffer to `INDIRECT_ARGUMENT` before use (solution 2's verify mode).
- Whether executed records ever hold garbage, or only look-ahead slots do (needs a count before the zeroing in both shaders).
- The gfx11 CP's per-packet cost for `DISPATCH_MESH_INDIRECT_MULTI` with one draw. The `bare_cost` harness (`indirect.rs:3794-4440`) can get it with a mesh-indirect variant, run as a test, not in the game.
- Whether mesh records with y or z of 0 are being dropped by `min(v, 1)`.

## 4. Memory mapping and submissions

This section covers the GPU page-table edits that our RADV patch makes for title memory, what the kernel does with them, and how the host's 240 lists a frame become kernel jobs. The short answer: the edits do stall the graphics ring, by a mechanism that is stronger than the prior notes describe, but the trace bounds the stall to a few percent of the 37 ms frame. They are not the main reason for 27 fps.

Sources. Local paths are cited as `path:line`. The kernel is not on disk. I read torvalds/linux `master` at commit `19cc08c1a6a650f8e54c0461ff198be6448f425d` (2026-11-30): `drivers/gpu/drm/amd/amdgpu/{amdgpu_gem.c, amdgpu_vm.c, amdgpu_vm_sdma.c, amdgpu_vm_cpu.c, amdgpu_ids.c, amdgpu_ib.c, amdgpu_cs.c, amdgpu_ctx.c, amdgpu_ring.c, amdgpu_drv.c, amdgpu_device.c, gfx_v11_0.c, gmc_v11_0.c}` and `drivers/gpu/drm/scheduler/sched_entity.c`, from `https://raw.githubusercontent.com/torvalds/linux/19cc08c1a6a650f8e54c0461ff198be6448f425d/<path>`. `amdgpu_sync.c`, `include/uapi/drm/amdgpu_drm.h` and `drivers/gpu/drm/scheduler/gpu_scheduler_trace.h` came from `https://git.kernel.org/pub/scm/linux/kernel/git/torvalds/linux.git/plain/<path>` (master, same day). Kernel citations below are `file:line` in those files. The machine runs 7.3.5; the code paths cited have looked the same for several releases, but I did not diff 7.3.5 against master.

### What causes a GPU page-table edit

The host asks for edits through `vkMapMemory2`/`vkUnmapMemory2` with a `VkMemoryAliasInfoRADV` in the chain (`crates/victory-gpu/src/um.rs:939-964`, `um.rs:1006-1021`). In the patched winsys (`patches/mesa.patch`):

- "Keep" mode is always on and audit mode is off by default (`mesa.patch:341-344`). In keep mode an unmap never touches the page tables; it only drops the CPU alias and counts "unmaps left as they were" (`mesa.patch:1453-1454`). A map with `HIDDEN` is recorded but not shown to the card (`mesa.patch:1389-1396`).
- A map the card may see, and a reveal, only marks a dirty range (`mesa.patch:743-767`, `1398-1400`, `916-927`). Nothing goes to the kernel yet.
- `radv_amdgpu_um_flush` applies the dirty ranges. It is called at the top of `radv_amdgpu_winsys_cs_submit` for every submission of any device that shares the `um` state, right before the CS ioctl (`mesa.patch:1818`; `deps/mesa/src/amd/vulkan/winsys/amdgpu/radv_amdgpu_cs.c` as patched). It returns at once when nothing is dirty (`mesa.patch:996-997`). The vkd3d-proton device and our own unified-memory device share one `um` because libdrm hands both the same `amdgpu_device` and fd (`mesa.patch:1839`, cookie lookup at `mesa.patch:321-355`), so they also share one kernel VM: the trace shows one page-directory address, `04fdfd7001`, for the game's graphics and compute jobs.
- Applying a range walks the "shown" tree and, for each piece that differs, calls `radv_amdgpu_um_mirrors_update` (`mesa.patch:810-848`). Every write is `AMDGPU_VA_OP_REPLACE` (`mesa.patch:580-609`). Paged pools are made of one GEM BO per 64 KiB page, each `VM_ALWAYS_VALID` (`mesa.patch:1099-1127`; the host asks for a 64 KiB grain at `um.rs:726`), so a shown range costs one REPLACE ioctl per 64 KiB page (`mesa.patch:589-597`). Empty arena space is pre-mapped to a 32 MiB zero BO with `AMDGPU_VA_OP_MAP` (`mesa.patch:663-686`, `559-577`), and that zero BO is itself `VM_ALWAYS_VALID` (`mesa.patch:540-543` with `radv_amdgpu_bo.c:2007-2011`). So every show is a REPLACE over a live mapping: the zero BO or an older page.
- None of these ioctls set `AMDGPU_VM_DELAY_UPDATE` (`deps/mesa/src/amd/vulkan/winsys/amdgpu/radv_amdgpu_bo.c:37-84`), so the kernel updates the page tables inside each ioctl.
- Page moves are separate: `AMDGPU_GEM_OP_SET_PLACEMENT` per page (`mesa.patch:1212-1238`), plus an empty "kick" submission on a context of its own so the kernel validates the moved BOs soon (`mesa.patch:1140-1210`).

On the host, title binds and unbinds of 64 KiB pages go through `um/lazy.rs`. A bind maps with `HIDDEN` unless the page was already wanted by the card (the `WANT` bits), in which case it is shown at once (`crates/victory-gpu/src/um/lazy.rs:487-500`). `want` reveals pages the host hands to the card by address (`lazy.rs:170-188`, called from `um.rs:360-386`). An unbind is an `unalias`, which in keep mode costs no page-table edit (`lazy.rs:559-595`, `um.rs:1332-1343`). The "seen" work from upstream PR #40 (`4442ec5`, `9582439`) changes which pages get moved to VRAM; it does not add shows.

### How many edits a frame

From the diagnostics run, between the counter lines at 21:10:14 and 21:12:37 (143 s of gameplay; `local/run/play-20261130-220833.log` lines 18928 to 26915). Per frame at 26 fps (the run's 25 to 27 fps).

| Counter (source line) | 143 s delta | Per second | Per frame |
|---|---|---|---|
| RADV "ranges written" (shows that issued REPLACEs) | 183,355 | 1,282 | 47 to 51 |
| RADV "unmaps left as they were" (no ioctl) | 88,963 | 622 | 23 to 25 |
| RADV "maps not shown" (hidden, no ioctl) | 135,369 | 947 | 35 to 38 |
| RADV "shown when read" (reveals) | 140 | 1 | about 0 |
| Lazy pages bound (64 KiB pages) | 533,293 | 3,729 | 138 to 149 |
| Lazy pages unbound | 537,930 | 3,762 | 139 to 150 |
| Lazy pages shown at once at bind | 344,735 | 2,411 | 89 to 96 |
| Host alias maps / unmaps | 286,792 / 89,739 | 2,005 / 628 | 74 / 23 |
| Pages moved RAM to VRAM and back (`page residency:`) | 11,743 | 82 | 3 |

So the title remaps about 9 MiB of 64 KiB pages a frame, and about 50 to 90 REPLACE ioctls a frame reach the kernel (47 shown ranges, each one or more 64 KiB pages; the 89 pages "shown at once" are an upper count of pages). Reveals on first read are negligible in gameplay, so making the lazy reveal coarser cannot help. These are counts of my own extraction; the RADV line has no timestamp, so its window is the nearest host lines (±10 s at each end, within 7 %).

### What one REPLACE costs in the kernel

1. `amdgpu_gem_va_ioctl` runs `amdgpu_vm_bo_replace_map` (`amdgpu_gem.c:1029-1033`). That calls `amdgpu_vm_bo_clear_mappings` over the target range (`amdgpu_vm.c:1959`), which moves every overlapped mapping to `vm->freed` and re-inserts the parts left over on either side as new invalid mappings of the old BO (`amdgpu_vm.c:2083-2149`). For the zero BO the leftovers can be up to 32 MiB each, and because the zero BO is always-valid they are queued for a rewrite (`amdgpu_vm.c:2129-2131`, `2144-2146`).
2. Without `DELAY_UPDATE` the ioctl calls `amdgpu_gem_va_update_vm` (`amdgpu_gem.c:1043-1048`). That runs `amdgpu_vm_clear_freed` (`amdgpu_gem.c:826`), then `amdgpu_vm_bo_update` for the new mapping (`amdgpu_gem.c:831-836`), then `amdgpu_vm_update_pdes` (`amdgpu_gem.c:839`).
3. `amdgpu_vm_clear_freed` builds its sync from the root page directory's reservation with `AMDGPU_SYNC_EQ_OWNER` (`amdgpu_vm.c:1605-1607`). `amdgpu_sync_test_fence` keeps exactly the fences whose owner is this VM (`amdgpu_sync.c:216-220`). Every command submission of the process adds its fence to every locked BO, including the root page directory (`amdgpu_cs.c:1352-1367`), and user jobs are created with the VM as owner (`amdgpu_cs.c:309`). So the page-table job that clears a freed mapping waits for all graphics and compute work the process has submitted so far. It is then submitted with `flush_tlb = true` (`amdgpu_vm.c:1616`).
4. The update for the new mapping syncs only to moves of its BO (`AMDGPU_SYNC_EXPLICIT`, `amdgpu_vm.c:1351-1353`). It asks for a TLB flush only if the BO moved since its last mapping (`amdgpu_vm.c:1380-1382`), which is the case after a page move.
5. Each `amdgpu_vm_update_range` is one SDMA job, or more if the PTEs do not fit (`amdgpu_vm_sdma.c:248-249`). Jobs go to `vm->delayed`, an entity over all SDMA schedulers (`amdgpu_vm.c:537-545`, `amdgpu_vm_sdma.c:46-49`, `amdgpu_vm.c:3294-3307`). The scheduler picks the least loaded SDMA when the entity is idle (`sched_entity.c:585-597`); sdma0 carries the kernel's buffer moves and clears, so sdma1 wins. In the trace all 13,805 game page-table jobs have one fence context, `697181`, allocated before the game's graphics context `697420`, which fits a VM entity made at file open. This answers the open question in `docs/PERF-PLAN.md:77`.
6. A flushing update bumps `vm->tlb_seq` at commit (`amdgpu_vm_sdma.c:120-121`) and again when its fence signals (`amdgpu_vm.c:1069-1101`). Its fence becomes `vm->last_update` for always-valid BOs and freed mappings (`amdgpu_vm.c:1375-1378`, `amdgpu_gem.c:826`), and it is marked `DRM_SCHED_FENCE_DONT_PIPELINE`, which forces a CPU round trip before a dependent job runs (`amdgpu_vm_sdma.c:136-143`).

### What makes the next job wait, and what a VM flush costs on gfx11

- Every CS syncs to `vm->last_update` (`amdgpu_cs.c:1203`), whatever its lists read. There is one `last_update` per VM. So after a burst of REPLACEs, the next submission on any ring waits for the SDMA jobs, and those wait for all earlier work of the process. That is a full drain of the graphics and compute rings at that point, before the TLB flush even comes in.
- At job start, `amdgpu_vmid_grab` marks `vm_needs_flush` when the VMID's `flushed_updates` is behind `tlb_seq` (`amdgpu_ids.c:398-434`, `494-497`), or when its last flush was on another ring and has not signalled (`amdgpu_ids.c:414-417`). `concurrent_flush` is true on gfx11 (`amdgpu_vm.c:2918`).
- A job with `vm_needs_flush` gets a pipeline sync (`amdgpu_vm.c:757-777`, `amdgpu_ib.c:183-194`). On gfx11 that is a `WAIT_REG_MEM` on the ring's last fence value, so it waits for every earlier job on the same ring (`gfx_v11_0.c:6161-6169`). Then come the page-table base writes and an invalidate request with a wait for its ack (`gmc_v11_0.c:355-400`), and `PFP_SYNC_ME` (`gfx_v11_0.c:6183-6200`). The register work is microseconds [inference]; the cost is the drain plus the TLB refills of the draws that follow, which the trace cannot see.
- So both happen: the job waits for the SDMA fence through the scheduler, and on the ring it waits for all earlier jobs. When the edit freed a mapping (every show does), the SDMA job had already waited for everything, so the ring-level sync is mostly redundant.
- The kernel keeps at most 2 jobs on a hardware ring (`amdgpu_drv.c:181`, `amdgpu_ring.c:226-249`, `amdgpu_device.c:2345`). That makes `amdgpu_sched_run_job` timestamps useful: two graphics pushes a few microseconds apart mean both slots were free, so the ring was empty.

### Numbers from the kernel trace

Method: parsed all 24,385 events of `local/perf/amdgpu-trace.txt` (5.0007 s; only `amdgpu_sched_run_job` and `amdgpu_vm_flush` were enabled). A flush belongs to the latest `run_job` on the same ring by the same worker. Frames: the compositor context `327` pushes 26.8 jobs/s, matching about 27 fps, so 5 s is about 135 frames. "Gated" means a game graphics push within 60 µs after a page-table push on sdma1. "Ring empty" means the next graphics push followed within 20 µs.

| Measure | Per frame | Notes |
|---|---|---|
| Game graphics jobs (`697420`, 2 IBs each) | 51.5 | 26 % carry a VM flush (13.5); VMIDs 5 and 7 in long runs, not alternating |
| Page-table jobs on sdma1 (`697181`) | 102 | in 9.1 bursts; inside a burst jobs start 8 µs apart (median) |
| Gated graphics pushes | 12.1 | median 25 µs after the sdma1 push (p90 42 µs); 6.8 of them flush |
| Ring-empty pushes, all | 9.1 | |
| Ring-empty pushes that are gated | 5.0 | 4.1 others: cross-queue or host waits, not resolved by this trace |
| Flushes with no page-table job since the previous flush | 5.8 | 43 % of flushes; cause not visible (other-ring flush still pending, PDE updates) [inference] |
| sdma0 jobs | 3.1 | VMID 0 flushes on hub 0; fits the 3 page moves a frame [inference] |
| Compute jobs (3 rings) | 5.0 | 2.5 with a VM flush |

Gap between consecutive graphics pushes: before a flushing job median 0.36 ms (p90 3.25 ms), before a non-flushing job median 0.12 ms (p90 1.35 ms). The extra wait sits before flushing jobs because they are the ones gated on page-table work.

What this bounds. The direct page-table latency on the critical path is about 25 to 35 µs per gated push (sdma1 push to graphics push; burst start to push median 34 µs). At 5 to 12 gated pushes a frame that is 0.2 to 0.4 ms. The full idle time before the 5 gated ring-empty pushes is at most 5.4 ms a frame (sum of the gaps to the previous push), and at most 12.5 ms a frame for all ring-empty pushes. The trace has no completion events, so the true idle lies between those. My estimate is 0.5 to 2 ms a frame for this slice, 1 to 5 % of the frame [inference]. That is below the prior estimate of 2 to 15 ms (`reports/PERF-FINAL-VERDICT.md:97`).

### How 240 lists become about 55 jobs

- The host prepares about 239 lists a frame in 17.3 flights (`play-20261130-220833.log`, `list::thin` and `relay` lines near 21:10:25). Each flight is cut into parts at the title's waits for memory values, and each part goes to its own `ExecuteCommandLists`, followed by one `Signal` (`crates/victory-gpu/src/host.rs:4134-4147`, `host.rs:2796-2810`). The sender reports 54.7 submissions a frame.
- vkd3d-proton queues each call to its submission thread (`deps/vkd3d/libs/vkd3d/command.c:26599-26621`). With one D3D12 queue on the Vulkan queue there is no staggering (`command.c:25594-25611`), so one call is one `vkQueueSubmit2` with all its command buffers (`command.c:25817-25823`, `25909`). A `Signal` on a non-shared fence submits nothing; the fence worker waits on the timeline semaphore (`command.c:25085-25123`).
- RADV chains the command buffers into one kernel CS: every game graphics job has 2 IBs, the preamble and the chained IB. So about 51 graphics jobs plus about 5 compute jobs a frame, which matches the trace.
- Per job, RADV runs its initial preamble, which invalidates the instruction, scalar, vector and L2 caches; when the submit waits on any semaphore it uses the full-flush preamble, which also waits for the ring to go idle (`deps/mesa/src/amd/vulkan/radv_queue.c:1076-1090`, `1687-1697`). gfx11 has no postamble (`radv_queue.c:1984-1986`).
- The kernel holds at most 32 unfinished jobs per context entity; the CS ioctl blocks the submitting thread on the 32nd older fence (`amdgpu_ctx.c:846-869`, `amdgpu_drv.c:180`). At 51 jobs a frame that is about 0.6 frame of queued GPU work. The host's cap of 256 lists (`host.rs:2269`) is about 1.07 frames. Both keep the card fed while the CPU waits 8.6 to 14 ms a frame, so the cap does not starve the GPU [inference], and raising it would only add latency.
- Submit cost on the CPU: 2.4 ms a frame "sending the lists" on the host thread; the vkd3d thread's per-submit cost (ioctls, BO list incl. our unified-memory BOs from `mesa.patch:1763-1792`) is not measured but the CPU is not the limit.

### Where this reading differs from the prior notes

- `reports/PERF-SPLIT-MEMORY.md:137-139` puts the drain in the VM flush and its pipeline sync at the next CS. The larger effect comes earlier: the freed-mapping clear waits for all of the process's submitted work on every ring (`amdgpu_vm.c:1605-1607`, `amdgpu_sync.c:216-220`), and every later CS waits for that page-table job with a forced CPU round trip (`amdgpu_cs.c:1203`, `amdgpu_vm_sdma.c:136-143`).
- `reports/PERF-FINAL-VERDICT.md:91` and `docs/PERF-PLAN.md:132` (step 7) propose applying edits only before submissions that need them, or once per flight. The kernel cannot tell which submission needs which range: every CS waits for `vm->last_update`. And edits already arrive in about 9 bursts a frame, fewer than the 17 flights, so per-flight batching would save almost nothing. Only batching across flights (per frame) cuts the count.
- `reports/PERF-FINAL-VERDICT.md:97` expected about 1 VM flush per job; the trace shows 0.26 on graphics.
- "The patched Mesa applies pending edits before every submission" (`docs/PERF-PLAN.md:132`) is true of the call, not of the work: `um_flush` is a no-op without dirty ranges (`mesa.patch:996-997`).

### Solutions, ranked

Expected gains are against the 37 ms frame. All need a run at the fixed spot with the trace in experiment 1 to confirm.

1. **Measure the stall exactly (first experiment).** A copy of `local/perf/trace-vmflush.sh` that also enables `gpu_scheduler:drm_sched_job_run`, `drm_sched_job_done`, `drm_sched_job_add_dep`, `drm_sched_job_unschedulable` (`gpu_scheduler_trace.h:86-149`) and `amdgpu:amdgpu_vm_grab_id`, `amdgpu_ib_pipe_sync`, `amdgpu_cs_ioctl`, `amdgpu_vm_bo_update`, checking each event exists as the current script does. `drm_sched_job_done` gives completion times, so graphics-ring idle becomes exact, and `add_dep`/`unschedulable` name the fence each job waited for (sdma1 context `697181` means page tables; a compute context means cross-queue). Changes: none (tracing only, the same mechanism step 3 used safely). Effort S. Risk: none to the GPU. Proves this section wrong if page-table-gated idle exceeds about 2 ms a frame, or right if it is below.
2. **Batch freeing edits per frame, with a demand override (Mesa plus host).** Add an alias bit (for example `DEFER`) so `um_flush` holds edits in a second list, applied by an explicit host call at the frame's first submission, and early only when the host hands the card an address inside a held range (the `want`/`gpu_at` path, `um.rs:360-386`, `lazy.rs:170-188`). Why: cuts 5 to 12 gated pushes a frame to 1 or 2. Gain 0.3 to 2 ms a frame (basis: the bounds above) [inference]. Effort M; needs a Mesa rebuild. Risk: a title page rebound mid-frame stays mapped to its old physical page on the card until applied; reads see stale data and shader writes land in the old page, which is silent data corruption, not a fault. Test behind `RADV_VUM_DEFER=1` (off by default) with `RADV_VUM_AUDIT` style counters of held ranges the card touched. Wrong if gated pushes per frame do not fall, or fps does not move with them.
3. **One `ExecuteCommandLists` per flight (host).** Replace the per-part calls (`host.rs:4134-4147`) with one call per flight and an explicit global barrier at each cut. Why: 55 kernel jobs become about 17, so 38 fewer preamble cache invalidations (`radv_queue.c:1079-1080`) and fewer points where an edit burst gates a job. Gain 0.3 to 1.5 ms a frame [inference; the 1 to 8 ms in `PERF-FINAL-VERDICT.md:109` assumed a VM flush on most jobs, which the trace refutes]. Effort M; host code only. Risk: a cut that guards indirect arguments or a memory-value wait needs real ordering; a missing barrier can hang the ring (the clamp-off hang in `docs/PERF-PLAN.md:110` shows argument ordering matters). Switch `VICTORY_ONE_EXECUTE=1`. Wrong if jobs per frame fall and fps does not.
4. **Kernel: REPLACE without the whole-VM sync (kernel patch).** In `amdgpu_gem_va_update_vm`, for `AMDGPU_VA_OP_REPLACE` drop freed mappings that the new mapping fully covers instead of clearing them, so no `EQ_OWNER` sync; keep the TLB flush. Alternatively a new GEM_VA flag that makes `clear_freed` sync only to the existing `input_fence_syncobj_handles` (`amdgpu_drm.h:919-946`). Why: removes the cross-ring drain; the ring-level pipeline sync of the VM flush stays. Gain 0.2 to 1.5 ms a frame [inference]. Effort L, plus a custom kernel on Bazzite (image-based, so a local kernel build and override). Risk: high. Wrong ordering here means the card reads a page the CPU side already reassigned or freed: data corruption, or a page fault and ring reset of the kind this project already had. Upstream acceptance is unlikely without a general use.
5. **Smaller zero-BO leftovers (Mesa).** Fill arena space with the zero BO in 2 MiB mappings instead of 32 MiB (`mesa.patch:559-577`), so each REPLACE leaves at most 2 MiB of leftover PTEs to rewrite instead of up to 32 MiB (`amdgpu_vm.c:2086-2104`). Why: shorter SDMA work before a gated job. Gain small, under 0.3 ms a frame [inference]. Effort S. Risk low (same mapping kinds; about 65k zero mappings for 34 chunks of kernel interval-tree memory). Measure the sdma1 burst length before and after.
6. **Batched VA ioctl (kernel uapi).** One ioctl with an array of ops and one `update_vm` at the end, with `clear_freed` writing all freed ranges in one SDMA job. The uapi has no such call today (`amdgpu_drm.h:919-946`). Gain: SDMA jobs 102 to about 10 a frame and 50 to 90 fewer ioctls on the vkd3d thread (CPU time, not GPU time); on the GPU it saves about 8 µs per job inside a burst. Effort L, kernel and Mesa. Risk: medium (new kernel code in the page-table path).
7. **User-mode queues (very large).** With amdgpu user queues on gfx11, submissions do not go through kernel jobs or per-job VM flushes; TLB invalidation goes through a TLB fence (`amdgpu_vm.c:1104-1115`). Effort XL; needs RADV user-queue support and a kernel with it enabled, which I did not verify. Risk high. Only worth it if experiment 1 shows submission-level idle well above 2 ms a frame.

Rejected, with reasons:

- **CPU page-table updates (`amdgpu.vm_update_mode=1` or `3`).** The CPU backend waits synchronously for the same sync fences inside the ioctl (`amdgpu_vm_cpu.c:51-59`), so the vkd3d thread would block until the GPU drains, and a VM using CPU updates flushes on every job (`amdgpu_ids.c:401`, `405`). Worse on both counts. Do not try it.
- **Coarser lazy reveal (2 MiB).** Reveals are about 0 a frame; the edits come from title rebinds of 64 KiB pages, and one GEM_VA call maps one BO, so 32 pages under 2 MiB still need 32 calls.
- **Pre-mapping with PRT.** A PRT mapping replaced by a page goes through the same freed-mapping path (`amdgpu_vm.c:2053-2152`, `amdgpu_cs.c:1150-1158`).
- **A separate VM for title memory.** A job runs in one VM; title memory must be in the VM of the jobs that read it.
- **Reserving one VMID.** The trace shows VMIDs 5 and 7 in long runs, not alternating, so it would not cut flushes.
- **Raising or removing the 256-list cap.** The kernel's 32-job window per context caps queue depth first, and the GPU is already the limit.
- **`AMDGPU_VM_DELAY_UPDATE` alone.** It moves the same page-table work into the next CS (`amdgpu_cs.c:1150-1205`) with the same sync, so it saves ioctl time on the CPU, not GPU time.

### First experiment

Run solution 1 during gameplay at the fixed spot: it is read-only and the same mechanism as step 3. Read off, per frame: graphics-ring idle from `drm_sched_job_done` to the next `drm_sched_job_run`, split by the dependency that held the job (sdma1 page tables, compute, or none), plus pipeline syncs and VM flushes per job. If page-table-gated idle is under 1 ms a frame, drop step 7 of the plan and spend the effort on in-list barriers. If it is above 2 ms, do solution 2 next.

### Open questions

- What holds the 4.1 ring-empty pushes a frame that follow no page-table job (cross-queue waits, vkd3d waits, or the host)? Experiment 1 answers it.
- Why 43 % of VM flushes come with no page-table job since the previous flush. `amdgpu_vm_grab_id` in experiment 1 shows the reason per flush.
- The REPLACE ioctls per frame are known only within 50 to 90; `amdgpu_vm_bo_update` events give the exact count.

## 5. Diagnosis and measurement

Scope: what the card's busy and power numbers mean, what the logs already split, what one title draw costs in commands, why the RGP capture ended in a crash, and how to measure the frame safely. Kernel sources are Linux tag `v7.3` (commit `091b06388b11`), read from git.kernel.org (`https://git.kernel.org/pub/scm/linux/kernel/git/torvalds/linux.git/tree/<path>?h=v7.3`); paths below are relative to that tree. The running kernel is 7.3.5, so stable fixes after the tag are not covered. Card figures as in section 1.1: RX 7900 XT, 20 GB, 84 CUs, about 315 W board power, so 180 W is about 57 %.

### Findings in short

1. The "2.4 ms for all compute dispatches, clamp passes included" figure (PERF-PLAN step 4, and the task brief) only covers our own port work. The title's dispatches and the clamp passes were never timed. The title's compute is the largest unmeasured block in the frame.
2. The RGP capture worked. RADV wrote `/tmp/victory.exe_2026.11.30_23.20.22_frame7058.rgp` (`local/run/play-20261130-230757.log:78503`). The game then rendered about 91 more frames and hung about 5 s later. The file was lost because `/tmp` did not survive the crash, not because the capture failed.
3. `gpu_busy_percent` says the graphics engine had work, not that shaders were busy. Our own queue clock agrees with it (90.6 % against 93 %). Power at 57 % and VRAM activity at 7 % mean most of the shader array is idle most of the time.
4. Frame time against draws fits about 1 µs per extra draw on top of about 29 ms that does not scale with draws or resolution. Per-draw command cost is not the main cost. Long, low-occupancy work chained by drains is the best fit.
5. A frame timeline tool already exists in the diagnostics build (`VICTORY_CARD_TILES`), and the existing timestamp switches insert a full drain per measured pair, which skews them.

### What the sysfs numbers mean on this card

| File | Kernel path | Source of the value | What it means |
|---|---|---|---|
| `gpu_busy_percent` | `drivers/gpu/drm/amd/pm/amdgpu_pm.c:1466-1488` reads sensor `AMDGPU_PP_SENSOR_GPU_LOAD` | SMU 13.0.0 (NAVI31) maps it to `metrics->AverageGfxActivity` (`drivers/gpu/drm/amd/pm/swsmu/smu13/smu_v13_0_0_ppt.c:800-802, 930-934`) | An average computed by the power firmware. The kernel's own doc says "The SMU firmware computes a percentage of load based on the aggregate activity level in the IP cores" (`amdgpu_pm.c:1467-1473`). The firmware's definition is not in the kernel. |
| `mem_busy_percent` | `amdgpu_pm.c:1490-1512`, sensor `AMDGPU_PP_SENSOR_MEM_LOAD` | `AverageUclkActivity` (`smu_v13_0_0_ppt.c:803-805, 924-928`) | Average activity of the VRAM memory clock domain (UCLK). |
| `hwmon/power1_average` | `amdgpu_pm.c:3352-3376` | `AverageSocketPower`, in watts, times 1000 (`smu_v13_0_0_ppt.c:810-811, 942-946`), times 1000 again to microwatts in `amdgpu_hwmon_get_power` | The firmware's average socket power, the quantity its PPT limit (`SocketPowerLimitAc`, `smu_v13_0_0_ppt.c:2439`) caps. `power1_input` is not supported on this SMU (`smu_v13_0_0_ppt.c:986-989`). |
| `freq1_input` (sclk) | `AMDGPU_PP_SENSOR_GFX_SCLK` | `AverageGfxclkFrequencyPreDs` when gfx activity is above 15 %, else the post-deep-sleep value (`smu_v13_0_0_ppt.c:726, 770-775`) | At 93 % activity the sampler reads the pre-deep-sleep target clock, so "2,720 MHz" is the clock the firmware asks for while it sees activity. |

All four come from one firmware metrics table, re-read at most once per millisecond (`drivers/gpu/drm/amd/pm/swsmu/smu_cmn.c:1206-1218`). The same table is in `/sys/class/drm/card1/device/gpu_metrics` (`smu_v13_0_0_ppt.c:2088-2106`).

What "busy" counts, as far as sources allow: the firmware's averaging is closed. The host has its own measure that we can compare. `stats: clock busy_percent` is the share of the frame in which the card had not yet reached the newest fence we sent (`crates/victory-gpu/src/host.rs:558-609`). In the diagnostics run it was 90.6 % (`local/run/play-20261130-220833.log`, 21:11:30), against sysfs 93 to 94 % (median 94, `local/perf/samples-20261130-220834.csv` from 21:10:16 to 21:12:33). So the sysfs figure behaves like "the command processor had work queued", which includes time spent in barriers, cache flushes and waits on fences or memory [inference: consistent with the hardware's `GUI_ACTIVE` bit, which the firmware does not document]. It is not "shaders busy".

What fits busy 93 %, memory 7 %, 180 W of 315 W, full clock, resolution-insensitive, 3.7 µs per draw at 10k draws: the card has work queued almost all the time, but only a few waves run at once. Power on RDNA3 rises with active CUs and memory traffic, so 57 % at peak clock with 7 % memory activity points to low occupancy, not to a stalled memory system [inference]. Power rose briefly to 346 W during the run (sampler max), so the card can draw more when the work allows.

### What the existing logs already split

Per-frame host counters in the diagnostics log, at 21:11:30 (median frame of the run, about 25 fps, 10,300 draws). Each line says what one counter shows and what it bounds.

- `stats: frame`: 40 ms frame, 9.5 ms `gpu_wait_ms`, 10,424 draws, 352 dropped. The submit thread waits on the card, so the CPU is not the limit.
- `stats: clock`: card idle with nothing queued 3.9 ms a frame (busy 90.6 %); idle while we were behind 1.07 ms. Bounds queue starvation to about 4 ms a frame (10 %).
- `host: submissions sent ahead`: 17.1 flights; 1.9 waits a frame for "256 lists in the air", 9.4 ms. This is backpressure from the card, not a cause.
- `host: the relay`: the landing thread waits 33.2 ms a frame for the card. Same conclusion.
- `host: preparing per frame`: submit thread 4.6 ms in list steps, 0.6 ms on the lock. Not the limit.
- `list::thin`: 58,565 title list calls in 79 ms of CPU across threads, 217 lists, 402 pieces. About 5.6 title calls per draw.
- `waits: waits per frame`: 918 title barrier-group calls (106 no-op, 61 compute, 723 for draws, 28 all shaders); 170 clamp passes recorded.
- `waits: the title's barriers`: most are UAV or SRV dependencies across all shading (sync 0x1000 is ALL_SHADING; access 0x10 is UNORDERED_ACCESS, 0x80 SHADER_RESOURCE). Every one of these needs the earlier shaders to finish.
- `indirect::batch`: 169.6 passes, 5,649 mesh draws per frame through the batches.
- `host: indirect mesh dispatches`: 28,204 mesh groups asked per frame, the largest 1,167. That is about 5 groups per mesh draw. Each mesh draw is tiny.
- `draw: indirect executions in place`: 7,620 a frame, all clamped.
- `records per frame`: 25,117 descriptor tables looked at by draws, 9,962 views brought up to date. CPU work.
- `memory: title memory by address`: 17 dispatches a frame read title memory by raw address, through one copy held in PC memory (4 MB) (21:11:09 lines). With RT off these still run. Their GPU cost is unmeasured.
- `rtstamps`: 2.4 ms in 177 pairs a frame. These are only port scopes: external upscale 1.29 ms, texture uploads 0.79, alias copies 0.14 (84 a frame), prelude barriers 0.07 (79.5 a frame), depth twins 0.1. See the correction below.
- `host::traffic`: 0 MB a frame over the bus. Uploads are not a cost.

Correction to PERF-PLAN step 4: the title's own dispatches are stamped only when `VICTORY_RT_STAMPS=1` (`crates/victory-gpu/src/host/rtstamps.rs:87-90`, `draw.rs:4104, 5484`). That switch was not set in this run: every per-pipeline line in the log is a `port:` label, and none is a title pipeline. The `VICTORY_PORT_TIMES=1` switch only times port scopes (`rtstamps.rs:169-184`). The line text "(VICTORY_RT_STAMPS=1)" is printed unconditionally (`rtstamps.rs:315`), which is how the scope was misread. Clamp passes are not stamped by either switch (no `rtstamps` call in `indirect/batch.rs`). So "the clamp work itself is cheap" and "all compute 2.4 ms" are not supported by data.

Kernel trace (`local/perf/amdgpu-trace.txt`, 5.0 s, about 26 fps; only `amdgpu_sched_run_job` and `amdgpu_vm_flush` were enabled, so there are no completion times):

| Ring | Scheduler entity (fence context) | Jobs in 5 s | Reading |
|---|---|---|---|
| `gfx_0.0.0` | 697420 | 6,946 | The game's graphics context. |
| `gfx_0.0.0` | 327 | 134 | About one a frame from a long-lived context: the compositor [inference]. Causes about 2.7 context switches a frame on the ring (367 in 5 s), each a pipeline sync in `amdgpu_ib.c:208-216`. |
| `sdma1` | 697181 | 13,805 | One entity, all single-IB jobs, in 701 bursts (median 2 jobs, p90 35, max 498). Consistent with the game VM's page-table updates [inference; needs `amdgpu_vm_update_ptes` to confirm]. |
| `sdma0` | 161, 163, 165 | 334 | Low fence contexts made at boot, VMID 0 and the GART page directory `0000f00001` on their 101 flushes: the kernel's own buffer-move and clear entities [inference from the numbering]. These are page moves and VRAM clears. |
| `comp_1.x` | 697441, 697427 | 674 | Compute queues of the game process. |

Two facts from the kernel make the graphics gaps readable. The graphics ring holds at most 2 jobs (`amdgpu_sched_hw_submission = 2`, `drivers/gpu/drm/amd/amdgpu/amdgpu_drv.c:178, 488-492`; only KIQ, MES and the SDMA page ring are raised, `amdgpu_ring.c:243-248`). While the scheduler queue is backed up, a job is pushed when the job two places earlier finishes, so the gap between two `run_job` events approximates one job's run time. The gfx gaps: 1,809 under 50 µs, 3,431 from 50 to 500 µs (0.70 s), 1,215 from 0.5 to 2 ms (1.2 s), 642 from 2 to 8 ms (2.78 s), 33 over 8 ms (0.28 s). Per frame that is about 4.6 jobs of 2 to 8 ms carrying about 21 ms, and 50 small jobs carrying the rest.

VM flush jobs: 1,859 of 7,131 gfx jobs (26 %). The gap before a flush job has median 392 µs and mean 1.20 ms; before a non-flush job median 122 µs and mean 0.55 ms. 51 % of flush jobs follow an `sdma1` job within 200 µs, against 20 % of the others. Upper bound from this: about 0.65 ms extra per flush job, 14 a frame, so up to about 9 ms a frame tied to page-table work. This is an upper bound, not a measurement, because without completion events a gap mixes run time and waiting. Section 4 has the fixes.

The frame against draw count: frame times of 34.5 ms (29 fps at 4 to 6k draws), 36.4 ms (27.5 fps at 6 to 10k) and 40.8 ms (24.5 fps at 10 to 12k) fit about 1.05 µs per extra draw and about 29 ms that does not grow with draws. FSR presets barely change fps, so that 29 ms also does not grow with pixels. [Inference: scenes with more draws also have more of everything else, so the real per-draw cost is at most this slope.]

### What one title draw costs in commands

Host (`crates/victory-gpu/src/draw.rs:1732-2073`, `Draw::bind`), per draw:

- `SetDescriptorHeaps` only when the heaps change (`draw.rs:1756-1781`). Root signature and pipeline are set only when they change (`draw.rs:1790-1810`).
- Per stage (mesh or vertex, then pixel): one `SetGraphicsRoot32BitConstants` with the whole user-data block, up to 64 dwords (`draw.rs:1879-1950`). Not compared with the last values.
- Per root view slot of each stage: one `Set*RootShaderResourceView` or `Set*RootConstantBufferView`, or a one-view descriptor table for title root SRVs and UAVs (`draw.rs:1951-2064`, `root_uav` and `root_srv_table` at `draw.rs:2627-2787`). These are re-set on every draw. The table slot is cached per address for the list, so the CPU work is a lookup, a refresh call on the shadow copy and the set call.

vkd3d-proton (`deps/vkd3d/libs/vkd3d/command.c`) in `VK_EXT_descriptor_heap` mode turns each dirty group into one `vkCmdPushDataEXT` at the next draw: one per dirty root-constant parameter (`command.c:8005-8019`), one for all root descriptor addresses (`command.c:8172-8182`, all addresses are re-pushed if any is dirty, `command.c:8043-8045`), one for all table offsets (`command.c:7786-7796`). The heap bind itself happens only when the heap changes (`command.c:7847-7883`).

RADV (`deps/mesa/src/amd/vulkan`): `vkCmdPushDataEXT` is a `memcpy` into the command buffer's push block (`radv_cmd_buffer.c:17887-17894`). At the draw, if the shader reads push data beyond its inline SGPRs, RADV copies the whole block into the upload buffer and writes its address to an SH register for each stage (`radv_cmd_buffer.c:7031-7090`). The upload buffer is in VRAM on this machine because resizable BAR is on (`winsys/amdgpu/radv_amdgpu_cs.c:205-222`). An indirect mesh draw emits `SET_BASE` and `DISPATCH_MESH_INDIRECT_MULTI` plus at most one SH register (`radv_cmd_buffer.c:12414-12439`).

Corrected by the review of `docs/ARCHITECTURE-PERF.md` (section 6): the upload buffer is in VRAM only without `nosam`. `run.sh` adds `nosam` to `RADV_PERFTEST` for every game run, and with it `radv_amdgpu_cs_domain` returns GTT, so in the game the command buffers and this upload buffer are in system memory.

Estimate per draw without a pipeline change: about 4 to 8 host calls, 3 `vkCmdPushDataEXT`, and on the GPU a few tens of SH register dwords plus the draw packet [inference: the exact count depends on how many root slots each shader declares; count them with `ctxroll` below]. SH register writes do not roll the context. This is small for the CP. The breadcrumb figure of "40 root-constant updates per draw" cannot come from the current host code, which sets one root-constant block per stage. It most likely counted dwords [inference].

Render pass splits: every D3D12 `Barrier` call that is not a no-op ends the Vulkan render pass (`command.c:23048`). So do `OMSetRenderTargets` with new targets (`command.c:15454`), a pipeline whose depth layout or view mask differs (`command.c:7660-7664`), copies, clears and query resolves. With about 810 non-no-op barrier calls and 170 clamp passes a frame, render passes restart roughly 1,000 times a frame. The restart itself re-emits framebuffer context registers. The barrier is the costly part: RADV waits for the earlier shader stages and, on this card, writes back and invalidates L2 (section 2, `radv_cmd_buffer.c:7933-8010, 8136`). VKtory found the same on RDNA4 with RGP: "Barrier drain time is not the cost; the serialisation it causes is", with "a long chain of small `vkCmdDrawMeshTasksIndirectEXT` (about 20 us, 48 waves each) running one at a time" (`local/research/VKtory/docs/learnings/perf-spikes.md:480-483`). It also reports that merged render passes and bind caching gained nothing measurable (`local/research/VKtory/docs/learnings/vkback-pitfalls.md:131-134`).

### Bottleneck hypotheses, ranked

| Rank | Hypothesis | For | Against | One measurement that settles it |
|---|---|---|---|---|
| 1 | Long, low-occupancy title work (compute with tiny grids, tiny mesh draws) run one after another between full-drain barriers | Busy 93 % with 57 % power and 7 % VRAM; resolution-insensitive; about 5 mesh groups per mesh draw; about 29 ms of frame that does not scale with draws. On the same title, VKtory measured title compute of "tiny grids (1-192 groups), 120-144 VGPRs, occupancy 10-14", 1.3 to 3.6 ms per dispatch under SQTT, and 22.7 ms of dispatch in a 44 ms serialised frame (`perf-spikes.md:487-495`) | Never measured on our card (the 2.4 ms figure is ports only). VKtory's GPU and translator differ | One diagnostics run with `VICTORY_RT_STAMPS=1`: per-pipeline time of the title's dispatches, and the "programs that walk the structures" sum |
| 2 | The barriers themselves: about 810 drains plus L2 writeback and invalidate per frame, plus 170 clamp-batch barriers | Barrier mix is almost all real UAV dependencies across all shading; L2 flush on every shader-write barrier on this card (section 2) | Overlaps with rank 1: drains cost most when the work between them is small | `VICTORY_CARD_TILES` timeline: time from the last stamp before each barrier position to the first stamp after |
| 3 | Kernel page-table updates and VM flushes | 14 flush jobs a frame preceded by about 0.65 ms longer gaps; 105 `sdma1` jobs a frame | Upper bound only; the run gaps mix run time and waiting | Kernel trace with `drm_sched_job_done` and `drm_sched_job_add_dep` (commands below) |
| 4 | Command processor and front end: per-draw packets, context rolls from pipeline changes and render pass restarts | 10k draws and about 1,000 render pass restarts a frame; root views re-set every draw | Marginal cost about 1 µs per draw at most; SH writes do not roll context; VKtory saw no gain from bind caching | `MESA_VK_TRACE=ctxroll` for one frame, and the GRBM sampler (`CP_BUSY` with `GE_BUSY` and `SPI_BUSY` low) |
| 5 | Queue starvation and kernel scheduling gaps | Host clock shows 3.9 ms a frame with nothing queued; ring depth of 2 jobs | At most about 4 ms plus small scheduler gaps | Same kernel trace: time with no job on the ring (`hw job count` 0) |
| 6 | Reads of system memory by shaders | 17 by-address dispatches a frame read a copy in PC memory; VKtory measured dependent reads from PC memory about 45 times slower | Records copy and page moves (steps 2 and 6) gained only 2 to 7 % | `VICTORY_RT_STAMPS=1` (`Kind::Walks` sum, `rtstamps.rs:26-45`, `draw.rs:3983-3996`) |
| 7 | Pixel, ROP or VRAM bandwidth | None | FSR preset barely matters; VRAM activity 7 % | Already settled |

### Why the RGP capture ended in a crash

What the logs show (`local/run/play-20261130-230138.log`, first attempt; `play-20261130-230757.log`, second):

- First attempt, default pstate: `radv/amdgpu: failed to set new pstate. (-16)` repeated, and the host ended with "unified memory is not there". With `MESA_VK_TRACE=rgp`, every device takes the stable pstate when thread trace starts up (`radv_sqtt.c:419`, through `radv_device_acquire_performance_counters`, `radv_device.c:1992-2017`). The kernel lets only one context hold it and returns `-EBUSY` to every other (`drivers/gpu/drm/amd/amdgpu/amdgpu_ctx.c:372-374`). Device creation then fails (`radv_device.c:547-563`), which explains the lost unified-memory device. PERF-PLAN's reason for `RADV_PROFILE_PSTATE=none` is right.
- Second attempt, `RADV_PROFILE_PSTATE=none`: 1,113 thread-trace devices were set up and vkd3d logged 742 device inits, against 4 in a normal run. They came from short-lived worker processes between 22:08 and 22:16 that logged "Shader cache is explicitly disabled, relying solely on application cache" [inference: pipeline preparation workers re-ran because the thread-trace setting forces debug utils in vkd3d and changed what they cache]. Each device allocates 6 × 32 MiB of VRAM for the trace, the same again in GTT, and a 32 MiB SPM buffer (`radv_sqtt.c:282-320`, `radv_spm.c:20-46, 108-112`).
- 22:19:13: RADV refused the capture because the card was not in a profiling level (`ac_sqtt.c:204-224`, `radv_sqtt.c:688-694`).
- About 22:20:15: capture 1. The SPM buffer was too small; RADV doubled it to 64 MiB and captured again at the next present (`radv_spm.c:55-71, 127-144`, `radv_sqtt_layer.c:614-632`). The 5 s window around it averaged 438 ms a frame, so the traced frames took seconds each.
- 22:20:22: capture 2 saved to `/tmp`. RADV writes only to `/tmp` (`src/amd/common/ac_rgp.c:1440`).
- 22:20:23 to 22:20:26: normal frames (busy 84 to 98 %, card idle 6.6 to 7.4 ms a frame in the last two seconds against near 0 before).
- About 22:20:27: last frame (7149); hang watch at 10 s; `Failed to submit queue(s), vr -4` (device lost) follows.

So the GPU did not hang during the trace. It hung about 5 s after the trace ended, under normal rendering. The kernel log of that crash was not kept with the run. Most likely causes, in order:

1. Forcing `profile_peak` while the game ran. Entering any profile level ungates GFX power and clock gating from the CPU while the engine is busy (`drivers/gpu/drm/amd/pm/amdgpu_dpm.c:1070-1077, 1123-1124`) and then runs the card at fixed peak clocks. This is the only setting that stayed changed after the capture. Its stability on this card under this load is unknown [inference].
2. Leftovers of the capture in the kernel's VMID handling. During a capture RADV reserves a VMID for the process (`radv_sqtt.c:699`). With a reserved VMID every job sets `spm_update_needed` (`drivers/gpu/drm/amd/amdgpu/amdgpu_ids.c:374-375`), so for every job the scheduler thread does a CPU read-modify-write of `RLC_SPM_MC_CNTL` with GFXOFF toggled (`gfx_v11_0.c:5717-5747`, called from `amdgpu_ib.c:242-243` and `amdgpu_vm.c:867-868`). At stop the VMID goes back to the shared pool (`amdgpu_ids.c:573-586`, `radv_sqtt.c:731`). Our process does 14 VM flushes and over 100 page-table jobs a frame, more VMID churn than a usual game. Nothing in the sources shows a bug here; it is the second-most-changed state [inference].
3. VRAM pressure. The game already used 12.1 GB of a 14.5 GB budget and logged that "the card has no room for new ones"; each traced device adds about 256 MiB of VRAM and the SPM resize adds more. Evictions under our aliased memory are a risk the patched winsys has not been tested for [inference].
4. Stall-on-full thread trace. On gfx11 RADV enables `SPI_STALL_EN` and `SQ_STALL_EN` (`ac_sqtt.c:327-332`), so a full trace buffer slows waves rather than dropping data, and the stop packet waits without a time limit for each shader engine to finish (`ac_sqtt.c:644-664`). The traced frames took seconds. A single job beyond the 2 s lockup timeout (`amdgpu_drv.c:355-367`) would have reset the GPU during the capture. That did not happen here, but it is the main risk for any retry.
5. Several devices and the Gamescope WSI layer. Only the device that presents captures (`src/vulkan/wsi/wsi_common.c:2328-2363`); the capture went through Gamescope's WSI layer and was saved. Not causal on this evidence.

Not causes: thread trace does not touch our unified-memory pages; its buffers are ordinary RADV allocations (`radv_sqtt.c:299-312`). The clock-gating packets at trace start and stop are no-ops on gfx11 (`src/amd/common/ac_cmdbuf_cp.c:607-611`).

Is a capture safe to retry? Not as the next step. The safer measurements below answer the main questions. If a retry is needed later, all of these at once: read the crash boot's kernel log first (`journalctl --list-boots`, then `journalctl -k -b <id> | grep -i amdgpu`); set `profile_standard` (not `profile_peak`) before the game starts, never mid-run; `RADV_THREAD_TRACE_CACHE_COUNTERS=0` (no SPM, `radv_physical_device.c:78-85`), `RADV_THREAD_TRACE_QUEUE_EVENTS=0` (`radv_sqtt.c:36-39`), `RADV_THREAD_TRACE_INSTRUCTION_TIMING=0`; set `MESA_VK_TRACE` only for the game process, not for preparation workers; a shell loop that copies `/tmp/*.rgp` to disk the moment it appears; capture in the loading screen first. Risk stays medium: the post-capture hang is unexplained.

### Safe measurements, ranked by information per risk

1. **`VICTORY_RT_STAMPS=1` in the diagnostics build.** Times every title dispatch by pipeline and sums "programs that walk the structures" (`draw.rs:4098-4125, 5478-5530`). Zero code. Add `VICTORY_PASS_SAMPLE=1` to sample 1 in 32 draws, mesh draws and dispatches by class (`rtstamps.rs:186-203`). Caveat: each pair is resolved at once with `ResolveQueryData`, which ends the render pass and copies with `VK_QUERY_RESULT_WAIT_BIT` (`command.c:17904-17913`); RADV turns that into a bottom-of-pipe wait for all earlier work (`radv_query.c:39-56, 1700-1716`). Sums are upper bounds and good for ranking. Risk: low; the build already ran with port stamps.
2. **GRBM and CP status sampler, no root.** The kernel allows unprivileged reads of `GRBM_STATUS`, `GRBM_STATUS2`, `GRBM_STATUS_SE0-3`, `CP_STAT`, `CP_STALLED_STAT1-3` and `CP_CPF_*` through `AMDGPU_INFO_READ_MMR_REG` (`drivers/gpu/drm/amd/amdgpu/soc21.c:288-345`, `amdgpu_kms.c:877-917`); radeonsi's GPU-load HUD and radeontop use the same path (`deps/mesa/src/gallium/drivers/radeonsi/si_gpu_load.c:25-104`). Byte offsets on gfx11: `GRBM_STATUS` 0x8010, `GRBM_STATUS2` 0x8008, `GRBM_STATUS_SE0` 0x8014, `CP_STAT` 0x8680, `CP_STALLED_STAT1` 0x8674 (`deps/mesa/src/amd/registers/gfx11.json`; `asic_reg/gc/gc_11_0_0_offset.h` plus GC base 0x1260). Bits: `GRBM_STATUS` 31 GUI_ACTIVE, 30 CB, 29 CP, 26 DB, 25 PA, 24 SC, 23 BCI, 22 SPI, 21 GE, 20 SX, 14 TA (`gfx11.json`); `CP_STAT` 31 CP_BUSY, 21 SURFACE_SYNC_BUSY, 19 SEMAPHORE_BUSY, 17 ME_BUSY, 15 PFP_BUSY; `CP_STALLED_STAT1` 14 ME_WAITING_ON_TC_READ_DATA, 12 ME_STALLED_ON_TC_WR_CONFIRM (`gc_11_0_0_sh_mask.h`). Script (run as the user during the walk):
   ```python
   import os, fcntl, struct, ctypes, time, collections
   fd = os.open('/dev/dri/renderD128', os.O_RDWR)
   IOC = 0xC0206445                     # DRM_IOWR(0x45, struct drm_amdgpu_info), 32 bytes
   out = (ctypes.c_uint32 * 1)()
   def rd(byte_off):
       req = bytearray(struct.pack('<QIIIIII', ctypes.addressof(out), 4, 0x15,
                                   byte_off >> 2, 1, 0xffffffff, 0))
       fcntl.ioctl(fd, IOC, req); return out[0]
   regs = {'GRBM': 0x8010, 'GRBM2': 0x8008, 'CPSTAT': 0x8680, 'CPSTALL1': 0x8674}
   hist = {k: collections.Counter() for k in regs}; n = 0; end = time.time() + 30
   while time.time() < end:
       for k, a in regs.items():
           v = rd(a)
           for b in range(32):
               if v >> b & 1: hist[k][b] += 1
       n += 1; time.sleep(0.0002)
   for k in regs: print(k, {b: round(100 * c / n, 1) for b, c in sorted(hist[k].items())})
   ```
   Read: GUI_ACTIVE near 93 % with SPI and GE busy far lower means the engine is mostly waiting or draining (ranks 1 and 2); CP busy with SURFACE_SYNC or SEMAPHORE busy points at barriers and fence waits; high SPI, TA and CB means shader work. Risk: very low. Each read toggles GFXOFF off and on in the kernel (`amdgpu_kms.c:911`), which is harmless while the game runs. Keep the rate at or below 5 kHz.
3. **Kernel trace with completion and dependency events (root, tracing only).** Same method as `local/perf/trace-vmflush.sh`, with these events and a bigger buffer:
   ```sh
   cd /sys/kernel/tracing; echo 0 > tracing_on; echo > trace; echo 131072 > buffer_size_kb
   for e in gpu_scheduler/drm_sched_job_queue gpu_scheduler/drm_sched_job_run \
            gpu_scheduler/drm_sched_job_done gpu_scheduler/drm_sched_job_add_dep \
            amdgpu/amdgpu_sched_run_job amdgpu/amdgpu_vm_flush amdgpu/amdgpu_ib_pipe_sync \
            amdgpu/amdgpu_cs_ioctl amdgpu/amdgpu_vm_update_ptes; do echo 1 > events/$e/enable; done
   echo 1 > tracing_on; sleep 5; echo 0 > tracing_on; cat trace > ~/amdgpu-trace2.txt
   for e in events/gpu_scheduler/*/enable events/amdgpu/*/enable; do echo 0 > $e; done
   ```
   Event names and fields are in `drivers/gpu/drm/scheduler/gpu_scheduler_trace.h:57-133` and `drivers/gpu/drm/amd/amdgpu/amdgpu_trace.h:144-216, 324-435, 547-565`. Gives per-job GPU time (run to done), ring-empty time (`hw job count` 0), which jobs waited on which `sdma1` fences, and pipeline syncs from explicit fences. Settles ranks 3 and 5. Risk: tracing overhead only. Drop `amdgpu_vm_update_ptes` if the buffer overflows.
4. **`VICTORY_CARD_TILES=<file>` in the diagnostics build.** Already hooks the host lists and stamps every draw, dispatch, copy, clear, target change and pipeline change in 2 coarse and 2 fine frames every `VICTORY_CARD_TILES_EVERY` frames (default 60), with submit times and a CPU to GPU clock calibration (`crates/victory-gpu/src/host/tiles.rs:85-100, 214-224, 236-256, 1034-1142`). Stamps are bottom-of-pipe timestamps, which RADV does not turn into a drain (`radv_query.c:2657-2671, 2708-2723`), and they are resolved once per list at `Close` (`tiles.rs:741-770`). This is the frame timeline RGP was meant to give. Caveats: the resolve at each list's end still costs one bottom-of-pipe wait per list (about 240 a frame in sampled frames); title `Barrier` calls are not hooked, so barrier cost shows as the gap between the stamps around them; there is no analysis script in the tree. Risk: low.
5. **`MESA_VK_TRACE=ctxroll` with `MESA_VK_TRACE_TRIGGER=/tmp/ctx`.** On `touch /tmp/ctx`, RADV writes every context-register roll of every command buffer submitted until the next present to `/tmp/<process>_<date>.ctxroll` (`radv_device.c:872-889`, `layers/radv_ctx_roll_layer.c:28-53`, `winsys/amdgpu/radv_amdgpu_cs.c:1440-1470`). CPU-only, no GPU change, no pstate. Counts pipeline changes, render pass restarts and rolls per draw (rank 4). Copy the file off `/tmp` at once. Risk: very low.
6. **`VKD3D_QUEUE_PROFILE=/path/queue.json`** (with `VKD3D_QUEUE_PROFILE_ABSOLUTE=1`). Always built in (`libs/vkd3d/meson.build:92`); writes a Chrome-trace timeline of submissions, fence waits and presents on the CPU side (`libs/vkd3d/queue_timeline.c:33-60`, hooks in `command.c:24180, 24766, 25044, 25071, 25099`). Shows where submissions bunch up. Risk: none on the GPU.
7. **`RADV_DEBUG=shaderstats`** (`radv_instance.c:46`). Prints VGPRs, SGPRs and waves per SIMD for each compiled shader. CPU-only. Use after measurement 1 to check the occupancy of the slowest title pipelines. Only shaders compiled during the run are printed, so a pipeline already in the cache needs a cache miss.
8. **Pipeline statistics per list.** A host change (diagnostics build, behind a switch): `BeginQuery` and `EndQuery` of `D3D12_QUERY_TYPE_PIPELINE_STATISTICS1` at list start and end only, so it adds one render pass split per list. Gives mesh, compute and pixel invocations per frame. Risk: low. Effort S to M.
9. **A/B by switch.** Resolution is done (insensitive). Next: a null scissor for all title draws, which keeps all geometry and compute work but removes rasterisation and pixel work. Culling compute that reads depth gets wrong input; indirect arguments stay clamped, so no hang is expected [inference]. Risk: visual only, low to medium.
10. **Mesa u_trace.** Needs a Mesa rebuild with `-Dradv-u_trace=true` (`meson.options:764-767`, `src/amd/vulkan/meson.build:274-277`); events are per-command-buffer, rendering, barriers and every draw, dispatch and copy entry point (`radv_tracepoints.py:84-118, 139-260`). Enabled with `MESA_VK_TRACE=ranges` and `MESA_GPU_TRACES=print_csv` and `MESA_GPU_TRACEFILE` (`radv_utrace_layer.c:155-181`, `src/util/perf/u_trace.c:404-415, 473-476`), but it only records while the X11 capture key is held or with `MESA_VK_TRACE_PER_SUBMIT=1` (`radv_utrace_layer.c:244`). Every tracepoint forces a wait for all shader stages before its timestamp (`radv_utrace_layer.c:96-99`), which serialises the frame. Information is lower than measurement 4 at a higher cost. Perfetto needs `-Dperfetto=true` as well.
11. **`VKD3D_TIMESTAMP_PROFILE`.** Needs vkd3d built with `-Denable_profiling=true` (`libs/vkd3d/meson.build:117-118`). It only profiles compute (`timestamp_profiler.c:600-602`) and inserts a full barrier before each dispatch (`timestamp_profiler.c:617-637`). Measurement 1 gives the same answer without a rebuild.
12. **debugfs and umr (root).** `amdgpu_fence_info` and `amdgpu_pm_info` are read-only and safe. Avoid wave dumps and anything that halts waves while the game runs.
13. **RGP retry.** Last; see the conditions above.

### Solutions

Measurement plans and small structural fixes first, then large options. "Gain" is frame time on the card unless stated.

1. **Measure the title's compute (one diagnostics run with `VICTORY_RT_STAMPS=1`).**
   Change: none; run the diagnostics build with `VICTORY_RT_STAMPS=1 VICTORY_PORT_TIMES=1`, and once more with `VICTORY_PASS_SAMPLE=1`. Correct PERF-PLAN step 4.
   Why: the biggest block of frame time has no measurement; VKtory found title compute as the largest share on the same title.
   Gain: none by itself; it decides which of solutions 6 to 10 is worth doing.
   Effort: S. Risk: low; no new GPU behaviour beyond what the diagnostics build already does with ports. GPU hang risk: none known. Data corruption: none.
   Switch: the existing env vars, off by default.
   Proven wrong if title dispatches sum to only a few ms a frame; then ranks 2 and 3 move up.

2. **Resolve timestamps once per list in `rtstamps` (diagnostics only).**
   Change: `crates/victory-gpu/src/host/rtstamps.rs` `after_weighted`: record pairs per list and resolve them in one `ResolveQueryData` per chunk at list close, as `host/tiles.rs` `finish` does.
   Why: each pair now ends the render pass and adds a bottom-of-pipe wait (`command.c:17904-17913`, `radv_query.c:1700-1716`), about 177 extra drains a frame with port times on and one per title dispatch with `VICTORY_RT_STAMPS=1`. That inflates what is measured and slows the diagnostics build (25 fps against 27).
   Gain: correct measurements; no release-build gain.
   Effort: S. Risk: low. GPU hang: none known. Data corruption: none (query data only).
   Switch: the same env vars.
   Proven wrong if fps with stamps on equals fps with stamps off before the change.

3. **GRBM and CP status sampler.**
   Change: a script in `local/perf/` (above). No game change.
   Why: shows how much of the 93 % "busy" is shader work and how much is waiting, without root and without touching the GPU's command stream.
   Gain: decides between ranks 1, 2 and 4.
   Effort: S. Risk: very low. GPU hang: none known (same reads as radeontop). Data corruption: none.
   Switch: a separate process, started by hand.
   Proven wrong if register reads fail with `EINVAL` (offset mismatch); then use the `regGRBM_STATUS` value plus the IP base the kernel reports.

4. **Kernel trace with completion events.**
   Change: a second trace script with the events listed above; an analysis script for per-job time, ring-empty time and waits on `sdma1`.
   Why: the current trace has no completion events, so the VM flush cost is only an upper bound (up to about 9 ms a frame).
   Gain: sizes ranks 3 and 5; feeds the fixes in section 4.
   Effort: S. Risk: low; root and tracing only. GPU hang: none. Data corruption: none.
   Switch: run by hand.
   Proven wrong if completion events are missing on this kernel (`drm_sched_job_done` is in v7.3, `gpu_scheduler_trace.h:96-110`).

5. **A frame timeline from `VICTORY_CARD_TILES`.**
   Change: an analysis script for the tiles file (per list, per pass, gaps around barrier positions and clamp passes); optionally move the per-list resolve to one small list at the end of each flight in `host/tiles.rs`.
   Why: replaces what RGP was to show: where the card waits.
   Gain: measurement only.
   Effort: S for the script, M with the resolve change. Risk: low. GPU hang: none known. Data corruption: none.
   Switch: `VICTORY_CARD_TILES`, off by default.
   Proven wrong if the stamps themselves change fps by more than a few percent; then sample fewer frames.

6. **Skip identical root re-sets in `Draw::bind`.**
   Change: `crates/victory-gpu/src/draw.rs` `bind`: keep the last root-constant block and the last root view or table per parameter for the open list, and skip the D3D12 call when equal, as is done for heaps, root signature and pipeline (`draw.rs:1756-1810`). Invalidate on root signature change, list reset and heap change.
   Why: removes about 3 `vkCmdPushDataEXT` and a push-block upload per unchanged draw. Mostly CPU work in vkd3d and RADV.
   Gain: GPU unknown and expected small (VKtory: bind caching "measured no gain"); CPU a few ms a frame across recording threads [inference]. Measure with `ctxroll` and fps.
   Effort: M. Risk: a missed invalidation binds stale data: wrong rendering, possible GPU page fault if a stale view points at freed memory. GPU hang risk: low. Data corruption: possible in title buffers through a stale UAV; test with the audit build.
   Switch: `VICTORY_ROOT_CACHE=1`, off by default.
   Proven wrong if fps and the GRBM picture do not move.

7. **Merge back-to-back barrier calls.**
   Change: in `crates/victory-gpu/src/waits.rs`, buffer title barrier groups until the next draw, dispatch, copy or list end, and send them as one `Barrier` call.
   Why: each non-no-op call ends the render pass and costs one drain plus L2 flush on this card; vkd3d already skips no-op groups (`command.c:23040-23045`) but does not merge calls.
   Gain: unknown until counted. First add a counter "barrier calls with no command since the previous one"; the gain is roughly that count times the drain cost from solution 5.
   Effort: S to M. Risk: low if the merged groups keep their order. GPU hang: none expected. Data corruption: none if order is kept.
   Switch: `VICTORY_BARRIER_MERGE=1`, off by default.
   Proven wrong if the counter is near 0.

8. **More jobs in the graphics ring (kernel parameter).**
   Change: boot parameter `amdgpu.sched_hw_submission=4` (default 2, `amdgpu_drv.c:178, 488-492`).
   Why: with 2 jobs in the ring and about 50 short jobs a frame, the ring can run dry while the scheduler thread wakes up.
   Gain: bounded by the ring-empty time from solution 4; at most the 3.9 ms of host idle plus scheduler gaps.
   Effort: S. Risk: low; it changes the whole system's GPU scheduling. GPU hang: none expected. Data corruption: none.
   Switch: boot parameter, removed by default.
   Proven wrong if solution 4 shows the ring is rarely empty.

9. **Raise occupancy of the slow title shaders.**
   Change: in `crates/victory-shader` (translator), for the pipelines that solution 1 ranks highest: cut register pressure (VKtory saw 120 to 144 VGPRs), choose wave32 or wave64 per shader, and avoid the per-load directory lookup in by-address readers (VKtory's "memflat": one lookup per run, 376 to about 105 loop iterations offline, `local/research/VKtory/docs/learnings/gpu-time.md:22-27`).
   Why: fits rank 1: a few waves run long serial loops while the rest of the card idles.
   Gain: unknown until solution 1; if title compute is about 20 ms a frame as in VKtory's serialised frame, doubling occupancy on the top five pipelines could save several ms [inference].
   Effort: L. Risk: translator bugs give wrong results. GPU hang risk: low to medium (a wrong loop bound can spin). Data corruption: possible through wrong stores.
   Switch: a translator option keyed by shader hash, off by default; the shader cache key must include it.
   Proven wrong if `RADV_DEBUG=shaderstats` shows high occupancy for the top pipelines.

10. **Run title compute on its own queue (async compute, PERF-PLAN "Later").**
    Change: `crates/victory-gpu/src/queue/` and `host.rs`: send compute-only spans between barrier points to a D3D12 compute queue with fences at the dependencies.
    Why: if the frame is a chain of small, low-occupancy pieces, overlapping independent compute with draws fills idle CUs.
    Gain: unknown; at most the overlap of compute and graphics time. Measure from solutions 1 and 5.
    Effort: XL. Risk: high; wrong dependencies give corrupt frames, and cross-queue waits add kernel jobs. GPU hang risk: medium (a missing signal hangs a queue). Data corruption: possible.
    Switch: `VICTORY_ASYNC_COMPUTE=1`, off by default.
    Proven wrong if solution 5 shows compute spans depend on the draws just before them.

11. **Merge draws (multi-draw indirect).**
    Change: `crates/victory-gpu/src/draw.rs` and `indirect.rs`: for runs of mesh draws with the same pipeline and no barrier in between, one `ExecuteIndirect` with a count buffer, with per-draw root data taken from a buffer indexed by draw ID.
    Why: only helps if rank 4 (command processor) is confirmed.
    Gain: at most the per-draw slope, about 1 µs a draw, so up to about 10 ms at 10k draws, and only if the CP is the limit [inference].
    Effort: XL; the translator must read per-draw data by draw ID. Risk: high. GPU hang risk: medium (wrong counts are clamped, but new paths need the same clamp). Data corruption: low.
    Switch: `VICTORY_MULTI_DRAW=1`, off by default.
    Proven wrong if the GRBM sampler shows CP idle while waiting on the shader array.

12. **Native Vulkan backend as in VKtory.**
    Why not now: VKtory's large GPU win (62 to 34 ms) came from batching clamps into one prologue per barrier interval, which our tree already does (`indirect/batch.rs`), and its own notes rank barrier serialisation and title compute as the remaining costs, the same as here. It also moves 11 to 25 ms a frame onto the renderer CPU (`reports/PERF-FINAL-VERDICT.md:42`). No evidence that it helps the card.
    Effort: XL. Risk: high.

13. **RGP retry.** Only after solutions 1 to 5, and only under the conditions in the RGP section. Effort S; GPU hang risk medium; no data corruption risk beyond losing the session.

### Open questions

- What did the kernel log say at the two crashes today? `journalctl -k -b <id>` on the crash boots would say whether the post-capture hang was a ring timeout, a page fault or an SMU error.
- How large is the title's compute on this card (solution 1), and how much of it is the 17 by-address dispatches?
- Is the `sdma1` entity 697181 the game VM's page-table entity? `amdgpu_vm_update_ptes` in solution 4 settles it.
- Why does setting `MESA_VK_TRACE` make the host or its workers create about 740 devices? Worth knowing before any trace mode is used again.


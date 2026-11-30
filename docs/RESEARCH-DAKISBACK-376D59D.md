# dakisback2 376d59d: VRAM/RAM eviction, pool packing, buffer churn

Commit: [dakisback2/VIctory-Nvidia-Linux@376d59d](https://github.com/dakisback2/VIctory-Nvidia-Linux/commit/376d59d10be7d2c60e873c276dd93699e93ad148), "GPU: fix VRAM/RAM eviction, pool fragmentation, and buffer churn", 2026-11-26, 5 files, +239/-49. Scratch clone: `local/research/VIctory-Nvidia-Linux`.

## Summary and recommendation

**Partly. Take one piece, possibly adapt a second, skip the rest.**

The commit is a bundle of six memory-management tweaks tuned on an RTX 5080 against a tree without unified memory. None of it is NVIDIA-specific in code, but most of it targets problems our tree either solved differently or does not have:

| Piece | Our tree | Decision |
|---|---|---|
| 1. Reusable "between" buffer for same-buffer placed copies | Same code as their parent: a new committed VRAM buffer per copy | **Integrate.** Small, self-contained, and likely more relevant to us than to them (see below) |
| 2. Sweep of idle placed textures whose title memory is unmapped | Diagnostics count these but nothing frees them below pressure | **Maybe, adapted.** Rewrite against our `take_idle` and `gpu_mapped`; do not port their code |
| 3. `vram_keep` thresholds 88/95 % to 82/90 %, target 78 % | Already rewritten: four tiers from 80 %, capped bytes, block fates | Skip: ours is already lower and more elaborate |
| 4. Drop `texture_room()` from "used" in the texture sweep | Already handled by `vram_plan` and draining blocks | Skip |
| 5. Pool block 64 to 16 MiB, `SPARE_KEPT` 64 to 16, fullest-first packing | 64 MiB blocks, 6 spares, draining-block design | Skip |
| 6. Shorter idle times for host windows (`ram_idle` 300 s to 60 s, VRAM-pressure window timeout), `CARDED` pruning | Windows are the title's own memory under xmem; `CARDED` already pruned | Skip |

It does nothing for issue #33 (the hardware ray-tracing node test on RDNA3): it touches no BVH, ray-query, node-test or shader code. It does not touch any file of our FSR output change.

## What the commit does and why

The commit message lists five bullets; the diff has these parts.

**1. Reused intermediate buffer for same-buffer copies** (`host/place.rs`, `host.rs`). When a placed title-buffer copy has source and destination in the same D3D12 buffer, `place_copy` bounces it through an intermediate buffer. The parent made a fresh one per copy through `between()` (`host.uav_buffer`, a `CreateCommittedResource`) and handed it to the list to keep. The commit adds a per-`HostList` slot `place_between: Mutex<Option<(ID3D12Resource, u64)>>` ([host.rs#L1219](https://github.com/dakisback2/VIctory-Nvidia-Linux/blob/376d59d10be7d2c60e873c276dd93699e93ad148/crates/victory-gpu/src/host.rs#L1219)) and `between_reused()`, which returns the cached buffer if large enough and otherwise allocates at least double the old size, minimum 64 KiB, and parks the old one in the list's keep list ([place.rs#L291](https://github.com/dakisback2/VIctory-Nvidia-Linux/blob/376d59d10be7d2c60e873c276dd93699e93ad148/crates/victory-gpu/src/host/place.rs#L291)). After the second copy it transitions the buffer `COPY_SOURCE -> COMMON` so the next use promotes to `COPY_DEST` implicitly ([place.rs#L238](https://github.com/dakisback2/VIctory-Nvidia-Linux/blob/376d59d10be7d2c60e873c276dd93699e93ad148/crates/victory-gpu/src/host/place.rs#L238)). `place_source` (copies into textures) still uses the one-shot `between()`. Stated reason: "avoiding per-copy committed VRAM churn".

**2. Unmapped placed-texture sweep** (`resource.rs`). Appended to `resource::let_go_idle`, it runs every sweep regardless of VRAM pressure. It walks up to 512 candidate textures per call from a rotating cursor, and frees the host copy of a placed, title-filled texture when it has been idle 2 s, nothing else holds it, and `texture::committed(r.data(), 1)` says its first page is no longer committed ([resource.rs#L2166-L2231](https://github.com/dakisback2/VIctory-Nvidia-Linux/blob/376d59d10be7d2c60e873c276dd93699e93ad148/crates/victory-gpu/src/resource.rs#L2166-L2231)). Reason (code comment): these are "dead weight" the title has given up.

**3. Texture eviction thresholds** (`host.rs`). `vram_keep` keeps everything for 10 min below 82 % of the budget (was 88 %), evicts 5 s-idle textures down to 78 % below 90 % (was 85 % below 95 %), and 1.5 s-idle above ([host.rs#L148](https://github.com/dakisback2/VIctory-Nvidia-Linux/blob/376d59d10be7d2c60e873c276dd93699e93ad148/crates/victory-gpu/src/host.rs#L148)).

**4. Fragmentation counted as used** (`resource.rs`). The sweep no longer subtracts `pool::texture_room()` (free bytes inside pool blocks) from the driver's "used" figure, because holes in non-empty blocks are still committed VRAM ([resource.rs#L2073](https://github.com/dakisback2/VIctory-Nvidia-Linux/blob/376d59d10be7d2c60e873c276dd93699e93ad148/crates/victory-gpu/src/resource.rs#L2073)).

**5. Pool** (`pool.rs`). `BLOCK` 64 to 16 MiB ([pool.rs#L33](https://github.com/dakisback2/VIctory-Nvidia-Linux/blob/376d59d10be7d2c60e873c276dd93699e93ad148/crates/victory-gpu/src/pool.rs#L33)); spare empty blocks 64 (4 GiB) to 16 (256 MiB) below 80 %, 2 below 90 %, 0 at or above 90 % ([pool.rs#L68](https://github.com/dakisback2/VIctory-Nvidia-Linux/blob/376d59d10be7d2c60e873c276dd93699e93ad148/crates/victory-gpu/src/pool.rs#L68)); `Ranges` tracks free bytes, and `take` picks the ripe block with the fewest free bytes instead of the first that fits, so sparse blocks drain and can be released ([pool.rs#L249](https://github.com/dakisback2/VIctory-Nvidia-Linux/blob/376d59d10be7d2c60e873c276dd93699e93ad148/crates/victory-gpu/src/pool.rs#L249)). A unit test covers the packing.

**6. Host windows** (`host.rs`, `shadow.rs`). New `vram_window_idle_ms` (5 s at 80 % VRAM, 2.5 s at 90 %) used for BAR-mapped (`s.mapped`) and card (`s.card`) windows in `shadow::let_go_idle` ([host.rs#L168](https://github.com/dakisback2/VIctory-Nvidia-Linux/blob/376d59d10be7d2c60e873c276dd93699e93ad148/crates/victory-gpu/src/host.rs#L168), [shadow.rs#L2830-L2834](https://github.com/dakisback2/VIctory-Nvidia-Linux/blob/376d59d10be7d2c60e873c276dd93699e93ad148/crates/victory-gpu/src/shadow.rs#L2830-L2834)); `ram_idle_for`'s long keep 300 s to 60 s, with the comment "without accumulating 15–20 GiB of stale streaming windows in RSS" ([host.rs#L398](https://github.com/dakisback2/VIctory-Nvidia-Linux/blob/376d59d10be7d2c60e873c276dd93699e93ad148/crates/victory-gpu/src/host.rs#L398)); dead `Weak` entries pruned from `CARDED` at each sweep ([shadow.rs#L2817](https://github.com/dakisback2/VIctory-Nvidia-Linux/blob/376d59d10be7d2c60e873c276dd93699e93ad148/crates/victory-gpu/src/shadow.rs#L2817)).

**References.** The message cites no issue, PR or other fork, and gives no measurements. Two of their later commits revise this area: [899f5f5](https://github.com/dakisback2/VIctory-Nvidia-Linux/commit/899f5f56bc7103c1800a093d28ecf7c4cb378f0e) (place.rs hazard tracking) and [85b0b11](https://github.com/dakisback2/VIctory-Nvidia-Linux/commit/85b0b11b83cb69c72addd0253cdc3ddb4cb0b462), whose message says it adds "VRAM pool-hole reuse and unmapped-kept slot release (fixes bathtub/world black pixels under VRAM pressure)" and adds `take_existing` on top of this commit's `Ranges::bytes`/`fits`. [INFERENCE] The black pixels may be a consequence of this commit's more aggressive eviction; the message does not say.

**NVIDIA-specific?** No code path checks the vendor. The tuning (thresholds, the BAR window timeout) was done for their setup: RTX 5080 16 GB, `VICTORY_WINDOWS_BAR_MB=512` host windows in BAR memory, and no unified memory (their README, `local/research/VIctory-Nvidia-Linux/README.md`).

## Lineage

- dakisback2/VIctory-Nvidia-Linux shares real git history with Marvisak/VIctory (root `f4504f6`, "Marvis Initial commit"; newest shared upstream commit is `4f53d6f`, 2026-11-24).
- Its line is: triippywhale/VIctory-7900XTX [`0a43566`](https://github.com/triippywhale/VIctory-7900XTX/commit/0a43566532c57b34a5397d6fdc91e419de32e8e9) (2026-11-25 16:14, "README: where it is cloned from") → codec_d's single-parent commit [`e05d4633`](https://github.com/dakisback2/VIctory-Nvidia-Linux/commit/e05d4633a07340ccc89e82b1e3c64d2723ab0143) "Merge VIctory-7900XTX (0a43566) with RTX 5090 fidelity & 32 GB RAM optimizations" (the cool_fox build) → 26 "developer" launcher/NVIDIA commits ("victory-coolfox-linux") → dakisback2 (README line 3). `git merge-base 376d59d 014d52de` in the VKtory clone (which has triippywhale fetched) returns `0a43566`; 58 commits on their side, 186 on triippywhale's up to `014d52de`.
- Our root `3d99785` is a squashed import closest to triippywhale `014d52de` (2026-11-26 16:33) (`reports/MERGE-ANALYSIS-VKTORY.md:74`). So the two trees are cousins with a common ancestor around triippywhale `0a43566`; neither descends from the other, and git cannot merge across them. Any port is a hand port.
- Evidence of the shared base in our tree: the `vram_keep` doc comment still carries the same "session play-1125-0203" note that the commit deletes on their side (`crates/victory-gpu/src/host.rs:164-166`).

## How it maps onto our tree

All five files exist in our tree, but the code around each piece has diverged.

**1. Between buffer.** Our `place_copy` has the same same-buffer branch (`crates/victory-gpu/src/host/place.rs:264-279`) and the same one-shot `between()` (`place.rs:346-351`), which calls `uav_buffer` → `CreateCommittedResource` in `COMMON` (`crates/victory-gpu/src/host.rs:8013-8045`). Under xmem this branch matters more than on their tree: title memory is served by 3,840 MB mirror chunks, each one placed buffer over a D3D12 heap opened on title memory (`reports/PERF-SPLIT-MEMORY.md:72`, `crates/victory-gpu/src/inplace.rs:1-35`), and `place_copy` prefers in-place shadows for both ends (`place.rs:217-240`). [INFERENCE] Two title addresses in the same chunk give the same `buffer`, so most of our 30-64 placed copies per frame (`PERF-SPLIT-MEMORY.md:100`) probably take this branch and each makes a committed buffer. Safety of the reuse in our tree:
- The list issues a global `wait_for_all` before every placed copy (`place.rs:257`), so a later copy writing the buffer cannot overtake an earlier copy reading it in the same list.
- Lists are reset only after their submissions ran (`host.rs:2010-2011`), so a buffer carried into the next recording is idle on the GPU. [INFERENCE] This is the condition the reuse relies on; I did not trace every `HostList` reset path.
- No conflict with xmem: the buffer is our own VRAM scratch, never title memory.
- [INFERENCE] The gain is CPU and driver time per copy (vkd3d resource creation, residency), not GPU time. The full-barrier cost of placed copies (`PERF-SPLIT-MEMORY.md:172-184`, ranked #4) is untouched; this commit adds one more barrier per same-buffer copy.

**2. Unmapped placed-texture sweep.** Our tree has the same notion: `placed` textures (`crates/victory-gpu/src/resource.rs:1228-1229`, `PLACED_TEXTURES` at `resource.rs:3277-3282`), and the diagnostics census already counts "unmapped and idle" ones (`resource.rs:2552-2566`), but `let_go_idle` frees them only through the normal pressure path. Below pressure that path uses a 10-minute idle time over 8,192 textures per sweep (`resource.rs:2360-2375`). Their code cannot be dropped in:
- It checks `texture::committed`. In our tree `committed` answers from `um::lazy::there` first (`crates/victory-gpu/src/texture.rs:1659-1668`), and the census uses `gpu_mapped` because "a physical VRAM alias can be absent from the CPU working set while resident" (`texture.rs:1651-1656`). Porting with `committed` would free textures whose memory is still GPU-mapped under xmem; the port must use `gpu_mapped`.
- It removes the host copy by hand. Our `take_idle` also records `evicted_at`/`protect_to` refault stats, removes the entry from `sweep_members()`, and tells the pool the piece is leaving (`pool::leaving`, `LEAVING_ALONE`) (`resource.rs:2214-2275`). Skipping these breaks our block-fate accounting. The port should be a filter (`placed && !gpu_mapped(...)`) feeding `take_idle(at, 2_000, age, &mut 0)`.

**3 and 4. Thresholds and `texture_room`.** Our `vram_keep` already starts evicting at 80 % with tiers at 86 % and 92 %, targets 76-80 %, and caps each sweep at 192/384/512 MiB (`host.rs:167-188`). `vram_plan` subtracts blocks that are already coming back and counts free pool room only while admissions are open (`host.rs:196-232`, called at `resource.rs:2328`). Block fates and draining blocks free whole pool blocks on purpose (`resource.rs:2159-2200`, `crates/victory-gpu/src/pool.rs:520`). Porting their numbers would replace a more detailed design with a cruder one. The one `texture_room()` subtraction left is in the texture admission check (`resource.rs:1774`), which this commit did not touch.

**5. Pool.** Ours keeps 64 MiB blocks (`pool.rs:29`), already cut spares from 64 to 6 with room and 2 without (`pool.rs:32-33`, `67-75`), and has its own anti-fragmentation design: non-draining blocks first, then draining blocks ordered by fewest pieces still staying (`pool.rs:282-300`). Against 16 MiB blocks:
- Pieces larger than one block (half a block when no blocks are made ahead) are not pooled (`pool.rs:278`), so 16 MiB blocks would push every texture over 16 MiB out to its own committed allocation instead of over 64 MiB today. [INFERENCE] Large title textures (4K-class with mips) cross that line.
- More, smaller blocks mean more new heaps. Our pool makes blocks ahead (`AHEAD`) because faults on fresh blocks lost the device (`pool.rs:89-97`); more block creation means more exposure to that.
- `BLOCK` is also used by `resource.rs` block-fate math (`resource.rs:2183-2188`, `2321-2326`).
Fullest-first packing could replace our first-fit among non-draining blocks, but it overlaps with draining and would need its own measurements. Not worth it now.

**6. Host windows.** Under xmem a loose window is the title's own memory with nothing copied: `loose` makes a `Shadow::placed` over title memory when `um::place_for` succeeds (`crates/victory-gpu/src/shadow.rs:1854-1860`). Releasing such windows sooner frees no RSS and no VRAM and only makes more placed buffers to recreate [INFERENCE]. Our `Shadow` has no BAR-mapped `mapped` windows (fields at `shadow.rs:30-105`), and our card copies are the by-address BVH arenas (`shadow.rs:1743-1751`, callers in `crates/victory-gpu/src/memory.rs:334, 610, 648`). `CARDED` is already pruned of dead entries each submission in `card_dirty` (`shadow.rs:134-151`, called from `host.rs:3598`); their parent had the same `retain`, so their extra prune is redundant there too. The user has 32 GB RAM (`PERF-SPLIT-MEMORY.md:3`); the 300 s keep only applies with 12 GiB or more available (`host.rs:262-266`).

**FSR output change.** The FSR commit `3183686` touches `apps/victory/src/fsr.rs`, `run.rs`, `crates/victory-gpu/src/host/panel.rs`, `crates/victory-loader/src/resolution.rs` and config files. No overlap with this commit's files or behaviour.

## Effect for this RDNA3 user

- **Performance.** Piece 1 removes a committed-buffer creation per same-buffer placed copy. [INFERENCE] That is CPU/driver time on the recording thread, a few dozen calls per frame; frame time is GPU-bound here (`PERF-SPLIT-MEMORY.md:19-31`), so expect no visible fps change. Piece 2 lowers VRAM held by dead textures, which only helps when VRAM is near the budget (16.8-17.5 of 20 GB in use, `PERF-SPLIT-MEMORY.md:59`).
- **Correctness.** Neither piece fixes a known bug of ours. Piece 2 carries a regression risk (a texture freed while still GPU-mapped would be rebuilt and re-uploaded, or show stale data until then).
- **#33.** No effect.

## Integration steps

| Step | Files | Effort | Risk |
|---|---|---|---|
| A. Add `place_between` to `HostList`, initialise it where `HostList` is built, add `between_reused`, use it in the same-buffer branch of `place_copy`, add the `COPY_SOURCE -> COMMON` transition after the second copy. Keep `place_source` on `between()` | `host.rs`, `host/place.rs` | S | Low. The buffer must not be shared with `place_source` or other users within a list |
| B. In `resource::let_go_idle`, add a bounded rotating pass (cursor as `FROM` at `resource.rs:2365`) over placed, title-filled textures; select `placed && !gpu_mapped(r.data(), 1)` and free through `take_idle(at, 2_000, age, &mut 0)`. Count them under their own `LET_GO_FOR` reason so the trail shows them | `resource.rs` | S-M | Medium: depends on `gpu_mapped` being right for every xmem mapping kind |
| Skip 3-6 | | | |

Hand port only; `git cherry-pick` will not apply (diverged files, no shared history).

## What to test on the RDNA3 machine

- Step A: a diagnostics run, comparing the memory line's made-buffer counters (`MADE[4..6]`, `host.rs:620-625`, incremented in `uav_buffer` at `host.rs:8014-8015`) per minute before and after; expect the count to drop sharply. Check for any visual glitch in what placed copies feed (indirect arguments, constant buffers); a stale-data bug here would show as flicker.
- Step B: the census line's "unmapped and idle" counters (`resource.rs:2552-2566`) should fall to near zero over a long session. Watch for re-upload spikes in the texture sweep trail and for black or stale textures after fast travel or streaming-heavy driving. Check sweep time (`SWEPT_US`) stays sub-millisecond.
- Both: frame-time logs on the standard route, to confirm no regression; no gain is expected.

## Open questions

- How many of our placed copies actually take the same-buffer branch under xmem? A counter there in a diagnostics run would settle whether step A matters (`STATS[2]` at `place.rs:286` counts all shader-owned sources, not only same-buffer ones).
- Does `gpu_mapped` stay true for every page a placed texture's GPU view reads (lazily revealed pages, physical VRAM aliases)? Step B depends on it.
- Did 376d59d cause the black pixels that 85b0b11 fixes? Their history does not say, and it bears on whether their eviction settings are safe at all.

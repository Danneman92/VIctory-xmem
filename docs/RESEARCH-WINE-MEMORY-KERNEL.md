# Kernel side of Wine memory calls: mmap_lock, write watches, amdgpu, tracing

Scope: what the Linux 7.3 kernel does when GE-Proton11-16 ntdll and our patched RADV touch memory.
The goal is to explain how one call can stall unrelated threads of the game for 20-47 ms, and how to measure it in one run.
The Wine-side lock (`virtual_mutex`) is covered in `docs/RESEARCH-WINE-MEMORY.md`.

## Sources and notation

- Kernel: linux-stable tag `v7.3.5` (the running kernel is `7.3.5-ogc3.1.fc45`).
  Paths and line numbers refer to that tag: `https://git.kernel.org/pub/scm/linux/kernel/git/stable/linux.git/tree/<path>?h=v7.3.5`, mirrored at `https://github.com/gregkh/linux/blob/v7.3.5/<path>`.
  `mm/vma.c:2625` means line 2625 of that file at that tag.
- Wine: `ValveSoftware/wine` commit `0be231deb686bc9c9dd15dae836baa5b3b02150e`.
  This is the `wine` submodule of `GloriousEggroll/proton-ge-custom` tag `GE-Proton11-16`.
  `virtual.c:NNN` means `dlls/ntdll/unix/virtual.c` line NNN at that commit.
- Binary: `objdump -d` of the local `.../GE-Proton11-16-x86_64/files/lib/wine/x86_64-unix/ntdll.so`.
  Addresses are given as `ntdll.so+0xNNNN`.
- Mesa: `patches/mesa.patch` in this repo, by patch line.
- Local config: `/usr/lib/modules/7.3.5-ogc3.1.fc45.x86_64/config` has `CONFIG_PER_VMA_LOCK=y`, `CONFIG_LOCK_MM_AND_FIND_VMA=y`, `CONFIG_USERFAULTFD=y`, `CONFIG_PTE_MARKER_UFFD_WP=y`, `CONFIG_TRACING=y`, `CONFIG_FTRACE_SYSCALLS=y`, `CONFIG_KPROBES=y`, `CONFIG_FPROBE=y`, `CONFIG_BPF_EVENTS=y`, `CONFIG_DEBUG_INFO_BTF=y`, `CONFIG_DEBUG_INFO_BTF_MODULES=y`. `CONFIG_PER_VMA_LOCK_STATS` is not set, so `/proc/vmstat` has no `vma_lock_*` counters.
- Local machine: Ryzen 7 7800X3D, 16 logical CPUs. `/proc/cpuinfo` shows no `invlpgb` flag. THP mode is `madvise`. Full VRAM is CPU-visible (`mem_info_vis_vram_total` = `mem_info_vram_total` = 21458059264).
- `[inference]` marks anything not read directly in source or observed.

## Summary

1. The process has one `mmap_lock` (an rwsem). `mmap`, `munmap`, `mprotect`, most `madvise` advice, and `UFFDIO_REGISTER` take it for write. `PAGEMAP_SCAN` and `UFFDIO_WRITEPROTECT` take it for read.
2. Page faults first try a per-VMA read lock and skip `mmap_lock`. They fall back to `mmap_read_lock` in several cases that our workload hits often:
   - the VMA is being changed by a writer at that moment;
   - first touch of a fresh anonymous VMA when `mmap_read_trylock` fails;
   - **every CPU fault on an amdgpu GEM mapping**, because amdgpu's `vm_ops` has no `map_pages`.
3. Once a writer is waiting, new readers also wait. So one long read holder (a large `PAGEMAP_SCAN`) plus one queued writer (any `mmap`/`mprotect`) blocks every fault that needs the fallback. This is a classic convoy.
4. Proton's write watches use userfaultfd async write-protect plus `PAGEMAP_SCAN` with `PM_SCAN_WP_MATCHING`. They do not use soft-dirty. Costs:
   - Re-arming a range walks every page in it under `mmap_read_lock`. It also installs markers in never-touched holes, so the cost grows with range size, not with the number of dirty pages.
   - Each 2 MiB chunk that gets re-protected sends a TLB-shootdown IPI.
5. In our RADV patch, all unified-memory pages are `VM_ALWAYS_VALID` BOs, and all of them share the VM root page directory's `dma_resv`.
   - After any page moves, a CPU fault on *any* of these pages waits for the move's copy job.
   - That copy job first waits for all GPU work already in flight in the process.
   - This gives same-length stalls of about one or two frames, on unrelated pages and threads. It matches symptoms 1, 2 and 4 well [inference: chain read in source, not yet measured].
6. Everything needed to attribute a stall is available without kernel changes: `mmap_lock:*` tracepoints, `lock:contention_*`, `syscalls:*`, `exceptions:page_fault_user`, `dma_fence:*`, `amdgpu:*`, `tlb:tlb_flush`, plus fentry/fexit on the functions listed below. All of them need root.

## 1. mmap_lock and per-VMA locks in 7.3

### Who takes what

| Operation | Lock | Source |
|---|---|---|
| `mmap` (incl. `MAP_FIXED` replacement) | `mmap_write_lock_killable` for the whole call | `mm/util.c:579-583` |
| `munmap` syscall | write, downgraded to read before PTE clearing | `mm/mmap.c:1091-1094`, `mm/vma.c:1443-1449,1469-1470` |
| `mprotect` | write for the whole call | `mm/mprotect.c:902,1016` |
| `madvise` `DONTNEED`/`DONTNEED_LOCKED`/`FREE`/`GUARD_*` | per-VMA read lock, else `mmap_read_lock` | `mm/madvise.c:1776-1781,1649-1667` |
| `madvise` `WILLNEED`/`COLD`/`PAGEOUT`/`POPULATE_*`/`COLLAPSE`/`REMOVE` | read | `mm/madvise.c:1768-1775` |
| `madvise` everything else, incl. `MADV_NOHUGEPAGE`, `MADV_HUGEPAGE`, `MADV_DONTFORK` | write | `mm/madvise.c:1782-1783,1795-1797` |
| `UFFDIO_REGISTER` | write | `mm/userfaultfd.c:3766,3874` |
| `UFFDIO_WRITEPROTECT` | read | `mm/userfaultfd.c:1123,1162` |
| `PAGEMAP_SCAN` | read, per walk chunk | `fs/proc/task_mmu.c:3259,3276` |
| user page fault | per-VMA read lock, fallback `mmap_read_lock_killable` | `arch/x86/mm/fault.c:1334-1366`, `mm/mmap_lock.c:439-451` |

### MAP_FIXED replacement keeps the write lock the whole time

`do_mmap` → `__mmap_region` → `__mmap_setup`.
`__mmap_setup` finds the overlapping VMAs and initialises the unmap with `unlock = false` (`mm/vma.c:2573-2590`).
`vms_gather_munmap_vmas` write-locks each overlapped VMA (`vma_start_write`, `mm/vma.c:1556`).
The old PTEs are then cleared while the mmap write lock is still held (`vms_clean_up_area` → `vms_clear_ptes(..., true)`, `mm/vma.c:1411-1423,2625`).
`unmap_region` runs `unmap_vmas`, `free_pgtables`, `tlb_finish_mmu` (`mm/vma.c:532-535`).
For a driver file, `mmap_file` → the driver `mmap` hook also runs under the write lock (`mm/vma.c:2645`).
So a `MAP_FIXED` mmap over populated memory holds the write lock across a zap and a TLB flush.
Only plain `munmap` downgrades to read before zapping (`mm/vma.c:1443-1449`).

### When a fault waits behind a writer

Fault path on x86: `lock_vma_under_rcu` → `handle_mm_fault(..., FAULT_FLAG_VMA_LOCK)`. On failure it goes to `lock_mmap:` → `lock_mm_and_find_vma` (`arch/x86/mm/fault.c:1334-1366`).
`lock_mm_and_find_vma` uses `mmap_read_trylock`, then `mmap_read_lock_killable` (`mm/mmap_lock.c:439-451`). That sleep shows as state `D`.

The fault falls back to `mmap_lock` when one of these holds:

1. **No VMA at the address**: `lock_vma_under_rcu` returns NULL (`mm/mmap_lock.c:304-308`).
2. **The VMA is write-locked**: a writer has called `vma_start_write` on it during the current `mmap_lock` write section (`mm/mmap_lock.c:226-229,262-266`). A fault on VMA X waits only if X is being changed. A fault on another VMA Y does not wait for that writer, unless rule 3 or 4 applies.
3. **Anonymous VMA without `anon_vma`**: the first write fault into a fresh private anonymous VMA needs `anon_vma`.
   - Under the VMA lock, it only tries `mmap_read_trylock`. If that fails it returns `VM_FAULT_RETRY` (`mm/memory.c:3960-3976`).
   - The trylock fails whenever a writer holds the lock **or any waiter is queued**: `RWSEM_READ_FAILED_MASK` includes `RWSEM_FLAG_WAITERS` (`kernel/locking/rwsem.c:128-129,1317-1336`).
   - A Wine `MAP_FIXED` remap of a placeholder makes a new VMA. That VMA has no `anon_vma` unless it merged with a neighbour [inference].
4. **The driver fault handler cannot run under a VMA lock**: `vmf_can_call_fault` returns `VM_FAULT_RETRY` unless `vm_ops->map_pages` is set (`mm/memory.c:3935-3943,6039`). amdgpu's GEM `vm_ops` only has `fault`, `open`, `close`, `access` (`drivers/gpu/drm/amd/amdgpu/amdgpu_gem.c:152-157`). **So every CPU fault on a RADV-mapped BO page ends up under `mmap_read_lock`.**
5. Any handler that drops the lock and asks for a retry (TTM does this, see section 3).

Readers queue behind a waiting writer: the reader fast path fails when `RWSEM_FLAG_WAITERS` is set (`kernel/locking/rwsem.c:128-129`). The slow path only allows reader lock stealing in narrow cases (`kernel/locking/rwsem.c:1025-1035`).
This gives the convoy: long reader holds the lock → writer queues → every fallback fault queues behind the writer.

A writer also waits for in-flight per-VMA readers of each VMA it modifies.
`__vma_start_write` sets the exclude flag and sleeps in `rcuwait_wait_event` until the readers leave (`mm/mmap_lock.c:105-137,139-169`). The sleep is uninterruptible (`include/linux/mmap_lock.h:298-303`).
So a slow fault on VMA X (for example a GPU fence wait) delays an `mprotect` of X. That `mprotect` already holds `mmap_lock` for write and blocks all fallback faults meanwhile.
`mmap_write_unlock` and `mmap_write_downgrade` release all VMA write locks at once (`include/linux/mmap_lock.h:577-595`).

### Large mprotect / munmap

- `mprotect` holds the write lock across the walk of all VMAs in the range and one `mmu_gather` (`mm/mprotect.c:902-1016`). It write-locks every VMA it modifies (`mm/mprotect.c:836`).
- Partial ranges split VMAs. Each split is a maple-tree update plus `vma_start_write` on the pieces (`mm/vma.c:567,598,995-1009`).
- Cost grows with the number of VMAs and with the populated PTEs in the range.
- PMD-mapped THP is split if the range covers only part of it (`mm/mprotect.c:530-533`).
- TLB: `flush_tlb_mm_range` (`arch/x86/mm/tlb.c:1407`). Above 33 pages it flushes the whole TLB instead of single pages (`arch/x86/mm/tlb.c:1380,1392`).
- Remote CPUs that run the mm's threads are flushed with IPIs (`native_flush_tlb_multi`, `arch/x86/mm/tlb.c:1332-1360`). The INVLPGB path (`arch/x86/mm/tlb.c:520-534`) is not used here because the CPU flag is absent (observed).
- IPI cost is microseconds per flush unless a target CPU has interrupts disabled [inference]. A 20-40 ms stall is far more likely from waiting on a lock or a fence than from the flush itself [inference].

## 2. Proton kernel write watches

### Mechanism: userfaultfd async WP + PAGEMAP_SCAN (not soft-dirty)

Source and binary agree.

| Step | Wine source | Binary (`ntdll.so`) |
|---|---|---|
| `userfaultfd(O_CLOEXEC\|O_NONBLOCK\|UFFD_USER_MODE_ONLY)` | `virtual.c:418` | `+0x7ada6`: flags `0x80801`, syscall `0x143` |
| `UFFDIO_API` with `UFFD_FEATURE_WP_ASYNC\|UFFD_FEATURE_WP_UNPOPULATED` | `virtual.c:421-423` | ioctl `0xc018aa3f`; rodata `+0x8fcd0` = api `0xaa`, features `0xa000` = bit 15 + bit 13 |
| `open("/proc/self/pagemap")` | `virtual.c:428` | `+0x7b168`, string at `+0x8f2a8` |
| per view: `madvise(MADV_NOHUGEPAGE)` | `virtual.c:466-467` | `+0x73511`, advice `0xf` |
| per view: `UFFDIO_REGISTER` mode WP | `virtual.c:469-472` | ioctl `0xc020aa00`, mode `2` |
| per view: `UFFDIO_WRITEPROTECT` mode WP over the whole view | `virtual.c:483-487` | ioctl `0xc018aa06`, mode `1` |
| reset: `PAGEMAP_SCAN`, `flags=PM_SCAN_WP_MATCHING`, `category_mask=return_mask=PAGE_IS_WRITTEN`, no output vector | `virtual.c:439-453` | `reset_write_watches+0x4d`: ioctl `0xc0606610`; template at `+0x8fcc0` = size `0x60`, flags `1`; vec/vec_len 0 |
| get: same, with `vec` of 256 `page_region`, `max_pages` = caller buffer, `WP_MATCHING` only if reset | `virtual.c:491-548` | `kernel_get_write_watches+0x47..0xfb`: `vec_len 0x100`, flags `1` if reset |

Constants: `UFFD_FEATURE_WP_UNPOPULATED (1<<13)`, `UFFD_FEATURE_WP_ASYNC (1<<15)`, `UFFDIO_REGISTER_MODE_WP (1<<1)`, `UFFDIO_WRITEPROTECT_MODE_WP (1<<0)`, `UFFD_USER_MODE_ONLY 1` (`include/uapi/linux/userfaultfd.h:272,274,291,351,430`).
`PAGEMAP_SCAN`, `PAGE_IS_WRITTEN (1<<1)`, `PM_SCAN_WP_MATCHING (1<<0)` are in `include/uapi/linux/fs.h:462,466,489`.

`vm.unprivileged_userfaultfd` is `0` here. `UFFD_USER_MODE_ONLY` is still allowed without privilege, so the kernel path is active as long as init succeeded [inference: Wine prints `Using kernel write watches.` under `+virtual` when it is].

Where Wine calls it:

- View creation with `MEM_WRITE_WATCH`: `virtual.c:1949-1953`.
- Replacing a placeholder with a write-watch allocation: register, then a full reset scan (`virtual.c:2507-2511`).
- Decommit: `anon_mmap_fixed(PROT_NONE)`, then register again (`virtual.c:2700-2702`).
- `NtGetWriteWatch` holds `virtual_mutex` across all `PAGEMAP_SCAN` calls (`virtual.c:7127-7159`). In the binary: enter at `+0x81240`, call at `+0x81457`, leave at `+0x81288`.
- `NtResetWriteWatch` also holds it (`+0x814df` → `reset_write_watches` `+0x815a6` → leave `+0x81513`).
- So a slow `PAGEMAP_SCAN` blocks every Wine virtual-memory call in the process **and** holds `mmap_lock` for read.

Our code uses `MEM_WRITE_WATCH` (`crates/victory-gpu/src/watch.rs`, `upload.rs`, `host.rs`, `crates/victory-hle/src/modules/xmem.rs`). It also calls `GetWriteWatch`/`ResetWriteWatch` (`watch.rs:617`, `xmem.rs:259`).

### Kernel cost of each operation

**`madvise(MADV_NOHUGEPAGE)`**
- Takes the mmap write lock (`mm/madvise.c:1782-1783`).
- May split VMAs.
- System THP mode is `madvise`, so anonymous THP is normally absent and this call changes nothing but the flags.

**`UFFDIO_REGISTER`**
- Write lock for the whole call (`mm/userfaultfd.c:3766-3874`).
- Changes VMA flags with `vma_modify_flags_uffd`, which may split (`mm/userfaultfd.c:2337`).
- No PTE work.

**`UFFDIO_WRITEPROTECT`**
- Read lock (`mm/userfaultfd.c:1123-1162`).
- For each VMA: `uffd_wp_range` → `change_protection` inside its own `mmu_gather` (`mm/userfaultfd.c:1074-1101`).
- With `WP_UNPOPULATED`, `change_protection` allocates missing page tables (`pgtable_populate_needed`, `mm/mprotect.c:461-470,520`). It also writes a `PTE_MARKER_UFFD_WP` into **every** `pte_none` slot (`mm/mprotect.c:412-430`).
- So the cost is O(pages in range), including pages never touched.
- Page tables cost 4 KiB per 2 MiB of range.

**Write fault on a write-protected page**
- Resolved inside the kernel because of `WP_ASYNC` (`mm/memory.c:4403-4408`). No user-space round trip.
- Runs under the per-VMA lock when possible.
- One extra minor fault per page per reset cycle.

**`PAGEMAP_SCAN` loop** (`fs/proc/task_mmu.c:3229-3300`)
- Each iteration takes `mmap_read_lock_killable` and walks from `walk_start` to `end` (`fs/proc/task_mmu.c:3249-3276`).
- With `WP_MATCHING`, it first calls `mmu_notifier_invalidate_range_start` over the whole remaining range (`fs/proc/task_mmu.c:3264-3268`).
- It drops the lock only when the output buffer fills (`-ENOSPC`, `fs/proc/task_mmu.c:2795-2811,3284-3288`).
  - Wine's reset passes no vector, so there is no bounce buffer (`fs/proc/task_mmu.c:3187-3188,2789-2790`). **The whole range is walked in one read-lock hold.**
  - Wine's get passes 256 regions, so the lock is dropped after each 256 dirty runs.

**Per PMD inside the walk**
- Takes the PTE lock.
- Fast path for exclusive WP: write-protects every PTE not already WP (`fs/proc/task_mmu.c:2890-2903`). Otherwise it reports and re-protects written PTEs (`fs/proc/task_mmu.c:2906-2953`).
- Then one `flush_tlb_range` for the modified span of that PMD (`fs/proc/task_mmu.c:2955-2957`), and `cond_resched` (`fs/proc/task_mmu.c:2962`).
- So it sends up to one IPI round per 2 MiB that had writes [inference: per `flush_tlb_range` call when remote CPUs run the mm].

**Holes (no page table at all)**
- In a uffd-wp VMA a hole counts as `PAGE_IS_WRITTEN` (`fs/proc/task_mmu.c:3093-3103`).
- With `WP_MATCHING` it calls `uffd_wp_range` on the hole, which allocates page tables and installs markers (`fs/proc/task_mmu.c:3112-3118`).
- Holes appear after decommit/`MADV_DONTNEED` or after a `MAP_FIXED` remap. Re-arming them is O(hole size) and they are reported as dirty once.

**THP**
- A partially covered PMD-mapped THP is split (`fs/proc/task_mmu.c:2845-2855`). A fully covered one is protected as a PMD with one flush (`fs/proc/task_mmu.c:2857-2858`).
- Wine avoids THP with `MADV_NOHUGEPAGE`.

**Lock effect**
- All of the above runs with `mmap_lock` held for read. It does not block other readers or per-VMA faults directly.
- It does block every writer: any `VirtualAlloc`/`VirtualProtect`/`VirtualFree` that reaches `mmap`/`mprotect`/`munmap`, and RADV's `MAP_FIXED` maps.
- Those writers then block every fallback fault (section 1).

**MMU notifiers**
- `invalidate_range_start` calls every registered interval notifier that overlaps.
- amdgpu registers one per userptr BO (`amdgpu_hmm.c:130-139`). Its callback waits for all GPU work using that BO with no timeout, `DMA_RESV_USAGE_BOOKKEEP`, `MAX_SCHEDULE_TIMEOUT` (`drivers/gpu/drm/amd/amdgpu/amdgpu_hmm.c:64-87`).
- So a scan, `mprotect`, or `munmap` over memory that is also a userptr BO waits for the GPU while holding `mmap_lock`.
- Our code does not create userptr BOs (no `GEM_USERPTR`/host-pointer import found in the repo). winevulkan or vkd3d might [inference]. The probe `amdgpu_hmm_invalidate_gfx` below checks this.

## 3. amdgpu / DRM side for the patched RADV

### What the patch does

- **Pool create**: reserves a window with `mmap(PROT_NONE, MAP_PRIVATE|MAP_ANONYMOUS|MAP_NORESERVE)` (`mesa.patch:1157`). Then, per 64 KiB page, it does `GEM_CREATE` with `VM_ALWAYS_VALID|EXPLICIT_SYNC|CPU_ACCESS_REQUIRED`, `GEM_MMAP`, and `mmap(MAP_SHARED|MAP_FIXED, drm fd)` (`mesa.patch:1164-1192`).
- **CPU alias map**: one `mmap(MAP_SHARED|MAP_FIXED)` per 64 KiB page (`mesa.patch:1306-1321`, called at `1440`).
- **Drop**: `mmap(PROT_NONE, MAP_PRIVATE|MAP_ANONYMOUS|MAP_FIXED|MAP_NORESERVE)` (`mesa.patch:1092-1094`).
- **Placement change**: `DRM_IOCTL_AMDGPU_GEM_OP` with `AMDGPU_GEM_OP_SET_PLACEMENT` per page, under `um->lock` (`mesa.patch:1278-1303,1381-1388`).
- **Kick**: then, without `um->lock` but under `um->kick_lock`, it submits a 64-dword dummy GFX IB and waits for its fence for up to 1 s (`radv_amdgpu_um_kick(ws, um, true)`, `mesa.patch:1254-1273,1389-1390`).

### mmap of a GEM BO

- Each `mmap` takes the mmap write lock (`mm/util.c:579`).
- `MAP_FIXED` over an existing mapping zaps it and flushes the TLB under that lock (section 1).
- The driver hook: `drm_gem_mmap` looks up the offset under the offset manager lock (`drivers/gpu/drm/drm_gem.c:1284-1299,1376-1386`). Then `amdgpu_gem_object_mmap` → `drm_gem_ttm_mmap` → `ttm_bo_mmap_obj`, which sets `vm_ops`, `vm_private_data` and `VM_PFNMAP|VM_IO|VM_DONTEXPAND|VM_DONTDUMP` (`amdgpu_gem.c:371-390`, `drivers/gpu/drm/ttm/ttm_bo_vm.c:489-512`).
- It maps no pages. Cost is a few microseconds plus the write lock [inference].
- Each page is a separate VMA, because the mmap offsets are not contiguous [inference].

### First CPU access to a GEM page (fault)

- The fault cannot run under the VMA lock (rule 4 in section 1), so it retries under `mmap_read_lock`.
- `amdgpu_gem_fault` → `ttm_bo_vm_reserve` → `amdgpu_bo_fault_reserve_notify` → `ttm_bo_vm_fault_reserved` (`amdgpu_gem.c:119-150`).
- `ttm_bo_vm_reserve` trylocks the BO's `dma_resv`. If that fails, it drops `mmap_lock`, sleeps on the resv lock, and returns `VM_FAULT_RETRY` (`ttm_bo_vm.c:119-149`).
- `ttm_bo_vm_fault_reserved` calls `ttm_bo_vm_fault_idle` (`ttm_bo_vm.c:204`). That waits for `DMA_RESV_USAGE_KERNEL` fences (moves, clears): it drops `mmap_lock`, waits with no timeout, and retries (`ttm_bo_vm.c:44-85`).
- Then it inserts up to `TTM_BO_VM_NUM_PREFAULT` = 16 PFNs (`include/drm/ttm/ttm_bo.h:42`, `ttm_bo_vm.c:267`).
- `amdgpu_bo_fault_reserve_notify` moves the BO synchronously only if it sits in CPU-invisible VRAM (`amdgpu_object.c:1395-1433`). Here all VRAM is visible, so it returns at once.

**Shared reservation.**
- A `VM_ALWAYS_VALID` BO uses the VM root PD's reservation object (`amdgpu_gem.c:470-476`).
- Every CS locks the root PD (`amdgpu_vm_lock_pd`, `amdgpu_vm.c:460-466`, `amdgpu_cs.c:942`).
- Every CS adds its fence to the resv of every locked object, the root included (`amdgpu_cs.c:1353-1369`).
- So all unified-memory pages share one lock and one fence list with the whole process's GPU work.

### Placement change (`GEM_OP SET_PLACEMENT`)

- It locks the BO resv, which here is the shared root resv. The wait is interruptible (`amdgpu_gem.c:1054-1068`).
- It only rewrites `preferred_domains`/`allowed_domains` and calls `amdgpu_vm_bo_invalidate(robj, true)` for always-valid BOs (`amdgpu_gem.c:1084-1112`). That marks the BO evicted (`amdgpu_vm.c:2313-2321`).
- **No data moves in this ioctl, and it does not wait for the GPU.**
- The move happens at the next CS of this VM, the kick or the game's:
  - `amdgpu_cs_parser_bos` → `amdgpu_vm_validate` → `amdgpu_cs_bo_validate` → `ttm_bo_validate`, still holding the root resv (`amdgpu_cs.c:828-881,994`).
  - The move is limited by the bytes-moved threshold (`amdgpu_cs.c:846-863,989`).
- `ttm_bo_handle_move_mem` zaps all CPU PTEs of the BO (`ttm_bo_unmap_virtual`, `drivers/gpu/drm/ttm/ttm_bo.c:133`, `include/drm/drm_vma_manager.h:222-226` → `unmap_mapping_range`). This uses `i_mmap_rwsem`, not `mmap_lock` [inference: standard `unmap_mapping_range` behaviour]. The next CPU access to that page faults again.
- `amdgpu_move_blit` queues the copy with `bo->base.resv` as dependency (`amdgpu_ttm.c:396-425`).
- The copy job depends on **all `DMA_RESV_USAGE_BOOKKEEP` fences** of that resv (`amdgpu_ttm.c:2503-2507`), i.e. on all in-flight GPU work of the process.
- The move fence is added with `DMA_RESV_USAGE_KERNEL` (`drivers/gpu/drm/ttm/ttm_bo_util.c:718`).

**Resulting stall chain** [inference: each link read in source, chain not measured]:

1. RADV changes placement, then kicks. The kick CS validates and queues a copy that waits for the GPU queue (1-2 frames).
2. Until that copy is done, the shared root resv has an unsignalled KERNEL fence.
3. Any CPU fault on *any* unified-memory page waits in `ttm_bo_vm_fault_idle` for that copy. This includes a freshly `MAP_FIXED` page (symptom 1), a page whose PTEs were zapped by its own move (symptom 2), or a page touched while holding one of our mutexes (symptom 4).
4. `radv_amdgpu_um_kick(..., true)` itself waits for the GPU through `WAIT_CS`, up to 1 s (`mesa.patch:1267-1271`). This is symptom 3.
5. The wait lengths match because they all end when the same GPU queue drains.

A CS that holds the root resv for a long time (validation under VRAM pressure that evicts and waits) blocks `ttm_bo_vm_reserve` of every unified-memory fault. It also blocks every `GEM_OP` [inference: TTM eviction waits not traced here].

## 4. Measuring it: tracepoints, probes, filters

### Availability and access

- All probes below need root (`CAP_BPF` + `CAP_PERFMON`). `/sys/kernel/tracing` is not readable as user (observed).
- `tracepoint:` probes need tracefs mounted at `/sys/kernel/tracing` (it is, observed) because bpftrace reads event ids and formats from it.
- `fentry:`/`fexit:` need BTF: `/sys/kernel/btf/{vmlinux,amdgpu,ttm}` exist (observed). They do not need tracefs.
- `kprobe:` needs neither. Prefer fentry/fexit: they are trampoline-based and cheaper than kprobes [inference: general BPF knowledge].
- `do_user_addr_fault` is `NOKPROBE_SYMBOL` (`arch/x86/mm/fault.c:1458`), and `exc_page_fault` is an IDT entry. Use the tracepoint plus `handle_mm_fault` instead.
- All function names below exist in `/proc/kallsyms` on this kernel (observed): `lock_mm_and_find_vma`, `lock_vma_under_rcu`, `__vma_start_write`, `handle_mm_fault`, `do_pagemap_scan`, `mwriteprotect_range`, `userfaultfd_register`, `uffd_wp_range`, `change_protection`, `do_mprotect_pkey`, `__vm_munmap`, `vm_mmap_pgoff`, `__mmap_region`, `vms_complete_munmap_vmas`, `flush_tlb_mm_range`, `rwsem_down_read_slowpath`, `rwsem_down_write_slowpath`, `dma_resv_wait_timeout`, `unmap_mapping_range`, `amdgpu_gem_fault`, `amdgpu_gem_op_ioctl`, `amdgpu_cs_ioctl`, `amdgpu_vm_validate`, `amdgpu_bo_move`, `amdgpu_move_blit`, `amdgpu_hmm_invalidate_gfx`, `amdgpu_ttm_tt_get_user_pages`, `ttm_bo_vm_reserve`, `ttm_bo_vm_fault_idle`, `ttm_bo_vm_fault_reserved`, `ttm_bo_validate`, `ttm_bo_unmap_virtual`, `ttm_bo_handle_move_mem`.
- `ustack` of PE frames will not symbolize. Unix-side `ntdll.so` is not stripped, so its frames symbolize if the frame-pointer chain is intact [inference].

### Tracepoints and fields

| Tracepoint | Fields | Source | Use |
|---|---|---|---|
| `mmap_lock:mmap_lock_start_locking` | `mm`, `memcg_id`, `write` | `include/trace/events/mmap_lock.h:14-45` | start of a lock attempt (also before trylock, `include/linux/mmap_lock.h:618`) |
| `mmap_lock:mmap_lock_acquire_returned` | `mm`, `memcg_id`, `write`, `success` | `include/trace/events/mmap_lock.h:47-74` | end of wait / start of hold. `mmap_write_downgrade` fires it with `write=false` and no `start_locking` (`include/linux/mmap_lock.h:590-595`) |
| `mmap_lock:mmap_lock_released` | `mm`, `memcg_id`, `write` | `include/trace/events/mmap_lock.h:45` | end of hold |
| `lock:contention_begin` / `lock:contention_end` | `lock_addr`, `flags` (`READ`/`WRITE` bits) / `lock_addr`, `ret` | `include/trace/events/lock.h:94-138`; rwsem call sites `kernel/locking/rwsem.c:1094,1124,1183,1228` | only slow-path sleeps; `lock_addr == &mm->mmap_lock` |
| `syscalls:sys_enter_mmap` | `addr, len, prot, flags, fd, off` | `arch/x86/kernel/sys_x86_64.c:89-91` | label holder |
| `syscalls:sys_enter_mprotect` | `start, len, prot` | `mm/mprotect.c:1020` | |
| `syscalls:sys_enter_munmap` | `addr, len` | `mm/mmap.c:1091` | |
| `syscalls:sys_enter_madvise` | `start, len_in, behavior` | `mm/madvise.c:2032` | |
| `syscalls:sys_enter_ioctl` | `fd, cmd, arg` | `fs/ioctl.c:583` | `PAGEMAP_SCAN 0xc0606610`, `UFFDIO_REGISTER 0xc020aa00`, `UFFDIO_WRITEPROTECT 0xc018aa06`, DRM type `'d'` (`(cmd>>8)&0xff == 0x64`), nr `0x40+{0x00 GEM_CREATE, 0x01 GEM_MMAP, 0x04 CS, 0x08 GEM_VA, 0x09 WAIT_CS, 0x10 GEM_OP}` (`include/uapi/drm/amdgpu_drm.h:41-52`) |
| `syscalls:sys_enter_userfaultfd` | `flags` | `mm/userfaultfd.c:4818` | |
| matching `syscalls:sys_exit_*` | `ret` | | duration |
| `exceptions:page_fault_user` | `address`, `ip`, `error_code` | `include/trace/events/exceptions.h:18-33`; fired at fault entry, `arch/x86/mm/fault.c:1461-1474` | fault start |
| `tlb:tlb_flush` | `reason`, `pages` | `include/trace/events/tlb.h:11-56`; `TLB_REMOTE_SEND_IPI` at `arch/x86/mm/tlb.c:1342-1344` | shootdowns sent by game threads |
| `dma_fence:dma_fence_wait_start` / `_end` | `driver`, `timeline`, `context`, `seqno` | `include/trace/events/dma_fence.h:19-22,105-112` | GPU waits in kernel |
| `amdgpu:amdgpu_bo_move` | `bo`, `bo_size`, `new_placement`, `old_placement` | `drivers/gpu/drm/amd/amdgpu/amdgpu_trace.h:526-545` | page moves |
| `amdgpu:amdgpu_cs_ioctl` | `timeline`, `context`, `seqno`, `fence`, `ring`, `num_ibs` | `amdgpu_trace.h:168-190` | which CS carried the move |
| `sched:sched_switch` | `prev_comm, prev_pid, prev_prio, prev_state, next_comm, next_pid, next_prio` | `include/trace/events/sched.h:220-248` | off-CPU stacks |

Filtering:
- Filter **holders** by `args.mm == <game mm>`, not by pid. Other processes take the game's `mmap_lock` too (readers of `/proc/<pid>/smaps`, `process_vm_readv` from wineserver, khugepaged) [inference for which ones appear].
- Filter waiters, faults and syscalls by `pid == <game tgid>`. In bpftrace `pid` is the tgid and `tid` is the thread.
- Get the tgid with `pgrep -f <Game>.exe` and take the `wine64-preloader`/`.exe` process, not wineserver.
- The mmap_lock tracepoints are behind a static key and cost nothing until attached (`include/linux/mmap_lock.h:24-67`). Once attached they fire for every process on the system, so the predicate runs a lot.
- `TP_fast_assign` computes `cgroup_id_from_mm` per event (`include/trace/events/mmap_lock.h:28,62`).

### Script A: mmap_lock waiters and holders, with syscall labels

The scripts below were written for bpftrace v0.26.0 (installed here). They were not run: that needs root, and `bpftrace --dry-run` also refuses to run without root. Expect small syntax fixes on first use.

```bpftrace
#!/usr/bin/env bpftrace
// sudo bpftrace mmlock.bt <game tgid>
// Reports every wait for, or hold of, the game's mmap_lock longer than 2 ms.
// Holders are matched by mm, so other processes holding the game's lock show up too.

BEGIN { @thr = (uint64)2000000; }

tracepoint:mmap_lock:mmap_lock_start_locking /pid == $1 && @mm == 0/ { @mm = (uint64)args.mm; }

tracepoint:mmap_lock:mmap_lock_start_locking /@mm != 0 && (uint64)args.mm == @mm/ {
  @ws[tid] = nsecs;
}

tracepoint:mmap_lock:mmap_lock_acquire_returned /@mm != 0 && (uint64)args.mm == @mm/ {
  $now = nsecs;
  $s = @ws[tid];
  if ($s != 0) {
    delete(@ws[tid]);
    $w = $now - $s;
    @wait_us[(uint64)args.write] = hist($w / 1000);
    if ($w > @thr) {
      printf("%llu WAIT w=%d ok=%d pid=%d tid=%d %s wait=%lluus sc=%d a0=%lx a1=%lx\n",
             $now, args.write, args.success, pid, tid, comm, $w / 1000, @sc[tid], @a0[tid], @a1[tid]);
      print(kstack(10)); print(ustack(8));
    }
  }
  if (args.success) {
    if (args.write) { @hw[tid] = $now; }
    else {
      if (@hw[tid] != 0) {   // mmap_write_downgrade: end of the write phase
        $h = $now - @hw[tid];
        @hold_us[(uint64)1] = hist($h / 1000);
        if ($h > @thr) { printf("%llu HOLD-W(downgrade) pid=%d tid=%d %s hold=%lluus sc=%d\n", $now, pid, tid, comm, $h / 1000, @sc[tid]); print(kstack(10)); }
        delete(@hw[tid]);
      }
      @hr[tid] = $now;
    }
  }
}

tracepoint:mmap_lock:mmap_lock_released /@mm != 0 && (uint64)args.mm == @mm/ {
  $t = args.write ? @hw[tid] : @hr[tid];
  if ($t != 0) {
    $h = nsecs - $t;
    @hold_us[(uint64)args.write] = hist($h / 1000);
    if ($h > @thr) {
      printf("%llu HOLD w=%d pid=%d tid=%d %s hold=%lluus sc=%d a0=%lx a1=%lx a2=%lx\n",
             nsecs, args.write, pid, tid, comm, $h / 1000, @sc[tid], @a0[tid], @a1[tid], @a2[tid]);
      print(kstack(10)); print(ustack(8));
    }
  }
  if (args.write) { delete(@hw[tid]); } else { delete(@hr[tid]); }
}

// Syscall labels: 1 mmap, 2 mprotect, 3 munmap, 4 madvise, 5 ioctl (uffd/pagemap/drm)
tracepoint:syscalls:sys_enter_mmap     /pid == $1/ { @sc[tid] = 1; @a0[tid] = args.addr;  @a1[tid] = args.len;    @a2[tid] = args.flags;    @st[tid] = nsecs; }
tracepoint:syscalls:sys_enter_mprotect /pid == $1/ { @sc[tid] = 2; @a0[tid] = args.start; @a1[tid] = args.len;    @a2[tid] = args.prot;     @st[tid] = nsecs; }
tracepoint:syscalls:sys_enter_munmap   /pid == $1/ { @sc[tid] = 3; @a0[tid] = args.addr;  @a1[tid] = args.len;    @a2[tid] = 0;             @st[tid] = nsecs; }
tracepoint:syscalls:sys_enter_madvise  /pid == $1/ { @sc[tid] = 4; @a0[tid] = args.start; @a1[tid] = args.len_in; @a2[tid] = args.behavior; @st[tid] = nsecs; }
tracepoint:syscalls:sys_enter_ioctl
/pid == $1 && (args.cmd == 0xc0606610 || ((args.cmd >> 8) & 0xff) == 0xaa || ((args.cmd >> 8) & 0xff) == 0x64)/
{ @sc[tid] = 5; @a0[tid] = args.cmd; @a1[tid] = args.arg; @a2[tid] = args.fd; @st[tid] = nsecs; }

tracepoint:syscalls:sys_exit_mmap, tracepoint:syscalls:sys_exit_mprotect,
tracepoint:syscalls:sys_exit_munmap, tracepoint:syscalls:sys_exit_madvise,
tracepoint:syscalls:sys_exit_ioctl
/@st[tid] != 0/
{
  $d = nsecs - @st[tid];
  @sys_us[@sc[tid], @sc[tid] == 5 ? @a0[tid] : 0] = hist($d / 1000);
  if ($d > @thr) {
    printf("%llu SLOWSYS sc=%d pid=%d tid=%d %s dur=%lluus a0=%lx a1=%lx a2=%lx ret=%ld\n",
           nsecs, @sc[tid], pid, tid, comm, $d / 1000, @a0[tid], @a1[tid], @a2[tid], args.ret);
    print(ustack(8));
  }
  delete(@st[tid]); delete(@sc[tid]); delete(@a0[tid]); delete(@a1[tid]); delete(@a2[tid]);
}
```

### Script B: fault path and VMA locks

```bpftrace
// sudo bpftrace faults.bt <game tgid>
BEGIN { @thr = (uint64)2000000; }

tracepoint:exceptions:page_fault_user /pid == $1/ { @pf[tid] = nsecs; @pfa[tid] = args.address; @pfip[tid] = args.ip; }

fexit:vmlinux:handle_mm_fault /pid == $1/ {
  if (retval & 0x400) {                                   // VM_FAULT_RETRY (include/linux/mm_types.h:1700)
    @retry[(args.flags & 0x1000) ? "under-vma-lock" : "under-mmap-lock"] = count();   // FAULT_FLAG_VMA_LOCK = 1<<12 (mm_types.h:1821)
  } else if (@pf[tid] != 0) {
    $d = nsecs - @pf[tid];
    @fault_us = hist($d / 1000);
    if ($d > @thr) {
      printf("%llu SLOWFAULT tid=%d %s addr=%lx ip=%lx dur=%lluus ret=%x\n", nsecs, tid, comm, @pfa[tid], @pfip[tid], $d / 1000, retval);
      print(kstack(12));
    }
    delete(@pf[tid]);
  }
}

fentry:vmlinux:lock_mm_and_find_vma /pid == $1/ { @fb[tid] = nsecs; @fallbacks = count(); }
fexit:vmlinux:lock_mm_and_find_vma /@fb[tid] != 0/ {
  $d = nsecs - @fb[tid]; @fallback_lock_us = hist($d / 1000);
  if ($d > @thr) { printf("%llu FALLBACK-WAIT tid=%d %s addr=%lx wait=%lluus\n", nsecs, tid, comm, args.addr, $d / 1000); }
  delete(@fb[tid]);
}

fentry:vmlinux:__vma_start_write /pid == $1/ { @vw[tid] = nsecs; }
fexit:vmlinux:__vma_start_write /@vw[tid] != 0/ {
  $d = nsecs - @vw[tid]; @vma_write_wait_us = hist($d / 1000);
  if ($d > @thr) { printf("%llu VMA-WRITE-WAIT tid=%d %s wait=%lluus\n", nsecs, tid, comm, $d / 1000); print(kstack(10)); }
  delete(@vw[tid]);
}

// Write-watch kernel work
fentry:vmlinux:do_pagemap_scan      /pid == $1/ { @pm[tid] = nsecs; }
fexit:vmlinux:do_pagemap_scan       /@pm[tid] != 0/ { $d = nsecs - @pm[tid]; @pagemap_scan_us = hist($d / 1000);
  if ($d > @thr) { printf("%llu PAGEMAP_SCAN tid=%d dur=%lluus ret=%ld\n", nsecs, tid, $d / 1000, retval); print(ustack(8)); } delete(@pm[tid]); }
fentry:vmlinux:mwriteprotect_range  /pid == $1/ { @wp[tid] = nsecs; }
fexit:vmlinux:mwriteprotect_range   /@wp[tid] != 0/ { @uffd_wp_us = hist((nsecs - @wp[tid]) / 1000); delete(@wp[tid]); }
fentry:vmlinux:userfaultfd_register /pid == $1/ { @ur[tid] = nsecs; }
fexit:vmlinux:userfaultfd_register  /@ur[tid] != 0/ { @uffd_reg_us = hist((nsecs - @ur[tid]) / 1000); delete(@ur[tid]); }

tracepoint:tlb:tlb_flush /pid == $1 && args.reason == 4/ { @ipi_flushes[comm] = count(); }   // TLB_REMOTE_SEND_IPI
```

### Script C: GPU/TTM side

```bpftrace
// sudo bpftrace gpu.bt <game tgid>
BEGIN { @thr = (uint64)2000000; }

fentry:amdgpu:amdgpu_gem_fault /pid == $1/ { @gf[tid] = nsecs; }
fexit:amdgpu:amdgpu_gem_fault /@gf[tid] != 0/ {
  $d = nsecs - @gf[tid]; @gem_fault_us[retval] = hist($d / 1000);         // 0x400 RETRY, 0x100 NOPAGE
  if ($d > @thr) { printf("%llu GEM-FAULT tid=%d %s addr=%lx dur=%lluus ret=%x\n", nsecs, tid, comm, args.vmf->address, $d / 1000, retval); print(kstack(10)); }
  delete(@gf[tid]);
}
fentry:ttm:ttm_bo_vm_reserve   /pid == $1/ { @rv[tid] = nsecs; }
fexit:ttm:ttm_bo_vm_reserve    /@rv[tid] != 0/ { @resv_lock_us[retval] = hist((nsecs - @rv[tid]) / 1000); delete(@rv[tid]); }
fentry:ttm:ttm_bo_vm_fault_idle /pid == $1/ { @fi[tid] = nsecs; }
fexit:ttm:ttm_bo_vm_fault_idle  /@fi[tid] != 0/ { $d = nsecs - @fi[tid]; @fault_idle_us = hist($d / 1000);
  if ($d > @thr) { printf("%llu FAULT-IDLE-WAIT tid=%d %s wait=%lluus\n", nsecs, tid, comm, $d / 1000); } delete(@fi[tid]); }

tracepoint:dma_fence:dma_fence_wait_start /pid == $1/ { @fw[tid] = nsecs; }
tracepoint:dma_fence:dma_fence_wait_end   /@fw[tid] != 0/ { $d = nsecs - @fw[tid]; @fence_wait_us = hist($d / 1000);
  if ($d > @thr) { printf("%llu FENCE-WAIT tid=%d %s %s/%s ctx=%u seq=%u wait=%lluus\n", nsecs, tid, comm, str(args.driver), str(args.timeline), args.context, args.seqno, $d / 1000); print(kstack(12)); }
  delete(@fw[tid]); }

fentry:amdgpu:amdgpu_cs_ioctl     /pid == $1/ { @cs[tid] = nsecs; }
fexit:amdgpu:amdgpu_cs_ioctl      /@cs[tid] != 0/ { $d = nsecs - @cs[tid]; @cs_us = hist($d / 1000);
  if ($d > @thr) { printf("%llu SLOW-CS tid=%d %s dur=%lluus ret=%d\n", nsecs, tid, comm, $d / 1000, retval); } delete(@cs[tid]); }
fentry:amdgpu:amdgpu_gem_op_ioctl /pid == $1/ { @op[tid] = nsecs; }
fexit:amdgpu:amdgpu_gem_op_ioctl  /@op[tid] != 0/ { @gem_op_us = hist((nsecs - @op[tid]) / 1000); delete(@op[tid]); }

tracepoint:amdgpu:amdgpu_bo_move /pid == $1/ { @moves[args.old_placement, args.new_placement] = count(); @move_bytes = sum(args.bo_size); }
fentry:ttm:ttm_bo_unmap_virtual  /pid == $1/ { @pte_zaps = count(); }
fentry:amdgpu:amdgpu_hmm_invalidate_gfx { @userptr_invalidate[comm, pid] = count(); }   // any hit = userptr BOs exist
fentry:amdgpu:amdgpu_ttm_tt_get_user_pages /pid == $1/ { @userptr_cs = count(); }
```

### Optional: off-CPU stacks for a stalled thread

`sched:sched_switch /pid == $1 && args.prev_state & 3/` stores `nsecs` and `kstack` per tid. The matching switch-in (`args.next_pid`) prints the stack when off-CPU time exceeds 2 ms.

The stack names the wait directly:
- `rwsem_down_read_slowpath` ← `lock_mm_and_find_vma` for an mmap_lock fallback;
- `rwsem_down_write_slowpath` ← `vm_mmap_pgoff`/`do_mprotect_pkey`;
- `__vma_start_write`;
- `dma_fence_default_wait` ← `ttm_bo_vm_fault_idle`;
- `futex_wait` for Wine's `virtual_mutex` or our own mutexes.

Futex sleeps of idle threads will dominate, so attach this only while reproducing.

### How to attribute one 20-40 ms stall

1. Find the stalled thread's line: `WAIT`, `FALLBACK-WAIT`, `GEM-FAULT`, `FAULT-IDLE-WAIT`, `FENCE-WAIT`, or `VMA-WRITE-WAIT`, with its timestamp.
2. **mmap_lock wait**: find the `HOLD` line whose hold interval covers the wait. Its `comm/tid`, `sc/a0..a2` and stacks name the holder: `PAGEMAP_SCAN` range, `mprotect` range, a `MAP_FIXED` mmap of the DRM fd, or another process.
   - If the holder is a reader and the waiter is a fault, look for a queued writer in between. A `WAIT w=1` whose wait overlaps both is the convoy.
3. **GEM fault**: check `FAULT-IDLE-WAIT` / `FENCE-WAIT`. An overlapping `amdgpu_bo_move` count and `SLOW-CS` from the kick or the game's submit confirm the move-fence chain in section 3.
4. **Our mutex waits** (symptom 4): no kernel event. Match the holder thread's `SLOWSYS` or `GEM-FAULT` lines in the same interval.

### Expected overhead per event [inference: not measured on this machine]

These are typical figures for x86-64 with JIT-compiled BPF and a short predicate. Measure with `bpftool prog show` (`run_time_ns`/`run_cnt`) after `sysctl kernel.bpf_stats_enabled=1`.

| Probe kind | Cost per hit |
|---|---|
| `tracepoint:` with a failing predicate | ~0.1-0.3 µs |
| `tracepoint:` with a map update | ~0.3-0.6 µs |
| `fentry`/`fexit` | ~0.05-0.2 µs each |
| `kprobe` | ~0.1-0.3 µs if optimized, ~1 µs as int3 |
| `kretprobe` | ~1-2 µs (prefer fexit) |
| `kstack(N)` | ~1-3 µs |
| `ustack(N)` frame-pointer walk | ~2-10 µs |
| `printf` (perf ring buffer) | ~1-2 µs |

Stacks and printf run only on events above the threshold.

Rates to expect:
- `mmap_lock:*` fires for every mmap_lock operation on the system, including all fallback faults. Expect thousands per second.
- `exceptions:page_fault_user` fires for every user fault of every process. The predicate drops other pids early.
- `syscalls:sys_enter_ioctl` fires for every ioctl on the system. DRM ioctls from the game run at hundreds to thousands per second.
- Total added CPU should stay well under 1% of one core outside stall bursts. It should not disturb a 20-40 ms signal.

## Open points

- Whether winevulkan or vkd3d create userptr BOs in this game. If `amdgpu_hmm_invalidate_gfx` fires, every `mprotect`/`munmap`/write-watch reset overlapping them waits for the GPU under `mmap_lock`.
- Whether the root-resv KERNEL fence from a page move is what our VEH first-touch waits on. Script C shows this directly as `FAULT-IDLE-WAIT` during the VEH handler.
- Real per-event overhead on this machine: needs one root run with `kernel.bpf_stats_enabled=1`.

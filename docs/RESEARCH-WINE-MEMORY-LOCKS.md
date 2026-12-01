# Wine memory locks under GE-Proton11-16

Question: which Wine code holds `virtual_mutex`, for how long, and does it
also hold the kernel `mmap_lock`? Goal: explain 20-47 ms stalls seen by
unrelated memory operations in the game process.

## Sources

The file `GE-Proton11-16-x86_64/files/lib/wine/x86_64-unix/ntdll.so` is
built from Valve's wine at the commit GE pins as its `wine` submodule.

- GE tag `GE-Proton11-16`, `.gitmodules`: `wine` = `https://github.com/ValveSoftware/wine`,
  pinned at `0be231deb686bc9c9dd15dae836baa5b3b02150e` (2026-11-28).
- `V/` below means
  `https://github.com/ValveSoftware/wine/blob/0be231deb686bc9c9dd15dae836baa5b3b02150e/dlls/ntdll/unix/`.
  All line numbers are in that tree unless marked `U/`.
- `U/` means `https://gitlab.winehq.org/wine/wine/-/blob/wine-11.0/dlls/ntdll/unix/`.
- `K/` means `https://github.com/torvalds/linux/blob/v7.3/`.
- The write-watch code (`V/virtual.c:413-548`) is byte-identical to
  `U/virtual.c:281-416`. Proton did not change it.
- GE patches that touch `virtual.c` (`patches/wine-hotfixes/pending/ntdll-retry-native-view-allocation-with-effective-range.patch`,
  `ntdll-keep-nvidia-dlss-address-range-free.patch`,
  `ntdll-reserve-top-down-space-for-large-address-aware-wow64.patch`,
  `0002-ntdll-allow-disabling-executable-ASLR.patch`) only change address
  selection in `map_view`/`alloc_free_area`. None changes what runs under the lock.
- Staging patchsets that touch `virtual.c` are `ntdll-ForceBottomUpAlloc`
  (excluded by `protonprep-valve-staging.sh` line 185, "already applied" in
  Valve's tree) and `ntdll-NtQueryVirtualMemory` (section names only).
- Local binary checked with `nm` and `objdump -d` (read-only).

## The lock

- `virtual_mutex` is a `pthread_mutex_t`, made recursive in `virtual_init`
  (`V/virtual.c:296`, `:3890-3893`). nm: `virtual_mutex` is `b` at `0xedba0`.
- Almost all users take it with `server_enter_uninterrupted_section`
  (`V/server.c:338-352`). That blocks `server_block_set` (SIGALRM, SIGIO, SIGINT,
  SIGHUP, SIGQUIT, SIGUSR1, SIGUSR2, SIGCHLD; `V/server.c:1638-1646`), then
  calls `pthread_mutex_lock`. SIGSEGV is not blocked.
- `mutex_lock` is plain `pthread_mutex_lock` unless the process is exiting
  (`V/unix_private.h:481-489`). No spinning, no priority inheritance.
- The fault path (`virtual_handle_fault`, `virtual_setup_exception`) calls
  `mutex_lock` directly, without signal masking (`V/virtual.c:4890`, `:4976`).
- A thread waiting for or holding the lock has SIGUSR1 blocked. Wine uses
  SIGUSR1 to suspend threads and fetch their context [inference: from the
  signal set; suspend itself not traced]. So `NtSuspendThread`/
  `NtGetContextThread` on such a thread also waits.

## Write watches in this build: userfaultfd + PAGEMAP_SCAN

- Upstream commit `c52eab909d` "ntdll: Use UFFD for write watches support if
  available" (Paul Gofman; merged 2025-04-25 as MR !7871, Wine 10.7). It is
  not a Proton patch.
- Follow-ups: `306e24508d` (no `VPROT_WRITEWATCH` bit on pages with kernel
  write watches) and `04507f219d` (reset only the reported range in
  `NtGetWriteWatch`).
- `kernel_writewatch_init` (`V/virtual.c:414-437`): `userfaultfd(O_CLOEXEC |
  O_NONBLOCK | UFFD_USER_MODE_ONLY)`, `UFFDIO_API` with
  `UFFD_FEATURE_WP_ASYNC | UFFD_FEATURE_WP_UNPOPULATED`, then opens
  `/proc/self/pagemap`. On success `use_kernel_writewatch = 1`.
  It runs unconditionally from `virtual_init` (`V/virtual.c:3908`).
- It is not soft-dirty. It is uffd async write-protect plus the
  `PAGEMAP_SCAN` ioctl.
- Registration, `kernel_writewatch_register_range` (`V/virtual.c:456-489`):
  `madvise(MADV_NOHUGEPAGE)`, `UFFDIO_REGISTER` (mode WP), `UFFDIO_WRITEPROTECT`
  over the whole range. The binary matches: `kernel_writewatch_register_range.isra.0`
  calls `madvise`, then `ioctl 0xc020aa00` (UFFDIO_REGISTER), then
  `ioctl 0xc018aa06` (UFFDIO_WRITEPROTECT).
- Query, `kernel_get_write_watches` (`V/virtual.c:491-548`): loops
  `ioctl(pagemap_fd, PAGEMAP_SCAN)` with `category_mask = return_mask =
  PAGE_IS_WRITTEN`, a 256-entry `page_region` vector, and `PM_SCAN_WP_MATCHING`
  when resetting. Binary: `mov $0xc0606610,%esi; call ioctl` at `0x7293b`.
  `0xc0606610` is `_IOWR('f', 16, struct pm_scan_arg)` = PAGEMAP_SCAN.
- Reset, `kernel_writewatch_reset` (`V/virtual.c:439-454`): one PAGEMAP_SCAN
  with `PM_SCAN_WP_MATCHING` and no output vector. It is inlined into
  `reset_write_watches` (binary: `ioctl 0xc0606610` at `0x7562d`).
- With kernel write watches, a write to a watched page never reaches Wine.
  The kernel clears the uffd-wp bit itself (`K/mm/memory.c:4389-4398`,
  `do_wp_page`, `userfaultfd_wp_async`).
- To confirm it is active in the game: `ls -l /proc/$PID/fd | grep -E 'userfaultfd|pagemap'`.

## Who holds virtual_mutex, and what they do

Cost notation: P = 4 KiB pages in the range, R = runs of equal protection,
V = views in the process. "syscalls under lock" lists the kernel lock each
syscall takes (see the kernel section).

### NtQueryVirtualMemory

- Dispatch: `V/virtual.c:6563-6639`.
- `MemoryBasicInformation` -> `get_basic_memory_info` -> `fill_basic_memory_info`
  (`V/virtual.c:6020-6076`; `U/virtual.c:5617`). Lock at `:6033`-`:6073`.
  - `get_memory_region_size`: rb-tree walk, O(log V).
  - `get_committed_size(view, base, ~0, ..., ~VPROT_WRITEWATCH)` (`V/virtual.c:2646-2680`).
    It scans the per-page vprot bytes from `base` to the first change of
    protection or the end of the view (`get_vprot_range_size`,
    `V/virtual.c:1296-1340`). It compares 8 bytes (8 pages) per step.
    Cost O(P to the end of the uniform run), 1 byte read per 4 KiB.
  - For a `SEC_RESERVE` section view it first does a wineserver round trip
    (`get_mapping_committed_range`) inside the lock (`V/virtual.c:2659-2673`).
  - Query near the start of a big uniform region reads `size / 4096` bytes:
    1 GiB -> 256 KiB, 64 GiB -> 16 MiB, 1 TiB -> 256 MiB.
    [inference] At memory bandwidth that is ~0.02 ms, ~1-3 ms, ~20-60 ms.
- `MemoryRegionInformation` (`V/virtual.c:6122-6186`): same, but loops
  `get_committed_size` over the whole view to sum `CommitSize`. O(P of the
  view) plus one server call per run for `SEC_RESERVE` views.
- `MemoryWorkingSetExInformation` (`V/virtual.c:6341-6410`): qsort of the
  input, then vprot scans and `pread` of `/proc/self/pagemap` per range,
  all under the lock.
- `MemoryWineLoadUnixLib*` -> `load_builtin_unixlib` (`V/virtual.c:1011-1031`):
  `dlopen` under the lock (inlined into `NtQueryVirtualMemory`; binary calls
  `dlsym` between enter at `0x7f206` and leave at `0x7f28c`). One-time per
  unix library.

### NtProtectVirtualMemory

- `V/virtual.c:5843-5942` (`U/virtual.c:5467`). Lock at `:5889`-`:5932`.
- `find_view`: O(log V).
- `get_committed_size(..., VPROT_COMMITTED)`: vprot scan of the range, O(P);
  a server round trip for `SEC_RESERVE` views.
- `set_protection` -> `set_vprot` (`V/virtual.c:2079-2093`): `memset` of the
  vprot bytes, then `mprotect_range` (`V/virtual.c:2049-2071`).
- `mprotect_range` walks every 4 KiB page and issues one `mprotect` per run of
  equal Unix protection. Cost O(P) CPU + R `mprotect` calls.
  A uniform range is one `mprotect`. An alternating range is P/2 calls.
- Syscalls under lock: `mprotect` (mmap_lock write).
- Our 64 KiB `VirtualProtect`: 16 iterations and one `mprotect`. Hold is
  microseconds [inference from the code shape].

### NtAllocateVirtualMemory / NtAllocateVirtualMemoryEx

- Both end in `allocate_virtual_memory` (`V/virtual.c:5421-5544`;
  `U/virtual.c:5051`). Lock at `:5475`-`:5533`. Parameter checks and
  `get_extended_params` run before the lock.
- Reserve (`MEM_RESERVE`, incl. `MEM_RESERVE_PLACEHOLDER`) -> `map_view`
  (`V/virtual.c:2481-2557`):
  - No address: `alloc_free_area` (`V/virtual.c:2288-2406`). Walks the
    free-range array and tries `mmap(MAP_FIXED_NOREPLACE)` (`anon_mmap_tryfixed`)
    with a doubling step on `EEXIST` (`try_map_free_area`, `V/virtual.c:1730-1763`).
    Each try is an `mmap` (mmap_lock write). Linux-side mappings that Wine
    does not know (driver BOs, glibc arenas) cause `EEXIST` retries.
    On failure `clear_native_views` walks all views, O(V) (`V/virtual.c:2464-2473`).
  - Fixed address: `map_fixed_area` -> `mmap` (`V/virtual.c:2414-2462`).
  - `create_view` (`V/virtual.c:1917-1957`): `alloc_pages_vprot` (one 1 MiB
    `mmap` per untouched 4 GiB of address space), `memset` of P vprot bytes,
    rb-tree insert, `free_ranges_insert_view` (`memmove` over the free-range
    array, O(number of free ranges)).
  - Then `kernel_writewatch_register_range` (`V/virtual.c:1953`), which returns
    at once unless the view has `MEM_WRITE_WATCH`.
  - `MEM_WRITE_WATCH`: `madvise(MADV_NOHUGEPAGE)` + `UFFDIO_REGISTER` (both
    mmap_lock write) + `UFFDIO_WRITEPROTECT` over the whole range.
    With `UFFD_FEATURE_WP_UNPOPULATED` the kernel installs uffd-wp markers in
    empty PTEs, so it builds page tables for the whole range [inference from
    the feature name and `K/fs/proc/task_mmu.c:3092-3100`]. Cost O(P).
- `MEM_REPLACE_PLACEHOLDER` (`V/virtual.c:2495-2514`): `find_view`, then
  `set_vprot` (memset P bytes + `mprotect_range`). With `MEM_WRITE_WATCH`
  also register + `reset_write_watches` (PAGEMAP_SCAN). For one 64 KiB page:
  16 bytes, one `mprotect`. Microseconds [inference].
- Commit of reserved pages: `set_protection` as above. For `SEC_RESERVE`
  views also an `add_mapping_committed_range` server round trip under the
  lock (`V/virtual.c:5508-5518`).
- `MEM_RESET`: `madvise(MADV_DONTNEED)` under the lock (`V/virtual.c:5498-5502`).
- If `vprot & VPROT_EXEC` or force-exec: extra `mprotect_range` (`:5494`).
- `dump_memory_statistics` (`V/virtual.c:1602-1647`) walks all views and
  scans every view's vprot bytes, O(total P), but only with `WINEDEBUG=+virtstat`.

### NtFreeVirtualMemory

- `V/virtual.c:5749-5836` (`U/virtual.c:5375`). Lock at `:5787`-`:5834`.
- `MEM_DECOMMIT` -> `decommit_pages` (`V/virtual.c:2689-2704`): `mmap(PROT_NONE)`
  over the range (mmap_lock write, frees populated pages), clear vprot bits
  (per-page loop, O(P)), and re-register write watch for the range.
- `MEM_RELEASE` -> `free_pages` (`V/virtual.c:2798-2838`) or `delete_view`
  (`V/virtual.c:1890-1897`): `munmap` or `mmap(PROT_NONE, MAP_NORESERVE)` inside
  reserved areas (`unmap_area`, `V/virtual.c:1801-1834`), `memset` of P vprot
  bytes, rb-tree and free-range update.
- `MEM_RELEASE | MEM_PRESERVE_PLACEHOLDER` -> `free_pages_preserve_placeholder`
  (`V/virtual.c:2761-2789`; `U/virtual.c:2534`):
  - Partial: `remove_pages_from_view` (re-insert one or two views) +
    `create_view` for the freed part.
  - Then `memset` of the freed part's vprot bytes and `mmap(PROT_NONE)` over
    it. Kernel cost O(populated pages) for the unmapped part.
  - For a 64 KiB split: microseconds [inference].
- `MEM_RELEASE | MEM_COALESCE_PLACEHOLDERS` -> `coalesce_placeholders`
  (`V/virtual.c:2847-2885`): walks adjacent views, O(views merged). No syscall.

### NtMapViewOfSection / NtMapViewOfSectionEx / NtUnmapViewOfSection(Ex)

- Both map calls -> `virtual_map_section` (`V/virtual.c:3704-3837`; nm:
  `virtual_map_section.isra.0`). `get_mapping_info` and `server_get_unix_fd`
  (server round trips) run before the lock.
- Under the lock (`:3799`-`:3833`): `map_view` (placeholder replace as above,
  or a new view), `map_file_into_view` (`mmap(MAP_FIXED)` of the section fd;
  falls back to `pread` of the whole size if mmap fails), `mprotect_range`,
  and a `map_view` server round trip (`:3811`-`:3820`).
- So every section map holds the lock across one wineserver round trip.
- Image sections -> `virtual_map_image` (`V/virtual.c:3618-3696`): under the
  lock it maps the PE file, applies relocations (`map_image_into_view`,
  inlined) and does a `map_image_view` server round trip. Cost grows with
  image size. This is every DLL load.
- `unmap_view_of_section` (`V/virtual.c:6877-6939`; nm:
  `unmap_view_of_section.part.0`): under the lock, an `unmap_view` server
  round trip, then `delete_view` or `free_pages_preserve_placeholder`.

### NtGetWriteWatch / NtResetWriteWatch

- `NtGetWriteWatch` (`V/virtual.c:7109-7161`; `U/virtual.c:6594`). Lock at
  `:7127`-`:7159`. `is_write_watch_range` needs the whole range in one
  watched view.
- Kernel path (this build): `kernel_get_write_watches` runs inside the lock.
  Binary: enter at `0x81240`, `call kernel_get_write_watches` at `0x81457`,
  leave at `0x81288`. So the PAGEMAP_SCAN ioctl runs while holding
  `virtual_mutex`.
- With `WRITE_WATCH_FLAG_RESET` the ioctl also write-protects the written
  pages (`PM_SCAN_WP_MATCHING`). No `mprotect` follows unless
  `enable_write_exceptions` (`:7147`).
- Kernel cost of one PAGEMAP_SCAN (`K/fs/proc/task_mmu.c:3227-3290`):
  - `mmap_read_lock_killable` for the walk (`:3254`), released after each
    chunk (`:3271`). With WP it also brackets the walk with mmu-notifier
    invalidate start/end (`:3260-3270`).
  - `walk_page_range` visits every PTE of the range (`pagemap_scan_pmd_entry`,
    `:2865-2962`). O(P).
  - Written pages are re-protected and `flush_tlb_range` runs once per 2 MiB
    PMD that had written pages (`:2955-2956`). [inference] Each flush can
    IPI every CPU running a thread of the game.
  - `cond_resched()` per PMD, so a long scan can also be preempted.
- `NtResetWriteWatch` (`V/virtual.c:7168-7189`) -> `reset_write_watches`
  (`V/virtual.c:2158-2169`) -> one PAGEMAP_SCAN with WP over the range,
  inside the lock (binary: `reset_write_watches` at `0x755e0`, ioctl at `0x7567b`).
  The kernel uses the "exclusive WP" fast path: every PTE in range is visited
  (`K/fs/proc/task_mmu.c:2889-2901`). O(P).
- Classic path (only if uffd is unavailable): a per-page vprot loop
  (`V/virtual.c:7139-7145`), then per-page bit set and `mprotect_range`. O(P)
  plus R `mprotect` calls, plus a SIGSEGV per first write to every page.
- Kernel note: in a uffd-wp VMA an unpopulated page counts as written
  (`K/fs/proc/task_mmu.c:3092-3100`). Decommitted or zapped watched pages
  are reported as written.

### NtReadVirtualMemory (ReadProcessMemory on the current process)

- `V/virtual.c:7196-7233`. No `virtual_mutex`.
- `virtual_check_buffer_for_write` (`V/virtual.c:5180-5205`) does `*p |= 0`
  on each 4 KiB page of the destination under `__TRY`, then `memmove` under
  `__TRY`.
- If the source or destination faults, SIGSEGV -> `segv_handler` ->
  `virtual_handle_fault` takes the lock briefly, then the fault is turned into
  `STATUS_PARTIAL_COPY` (`handle_syscall_fault`, `V/signal_x86_64.c:2653`).
  Our VEH is not called.
- If no page faults to user space, Wine takes no lock. A stall there is
  kernel side (page fault, mmap_lock, a driver fault handler) or scheduling.
- Wine bug 60876 (UNCONFIRMED, 2026-11-25): the destination probe makes
  ReadProcessMemory ~4x slower than memcpy into BAR/write-combined memory.
  That is bandwidth, not a lock.
- `NtWriteVirtualMemory` (`V/virtual.c:7240-7264`) always goes through the
  wineserver, even for the current process.

### Other holders that can run during play

- `virtual_locked_server_call` (`V/virtual.c:5020-5040`): holds the lock
  across a full wineserver round trip whenever the reply has data. Callers:
  `server_ioctl_file` (`V/file.c:6038-6061`, server-handled `DeviceIoControl`,
  e.g. HID/pipe devices), `server_read_file` (`V/file.c:5968-5988`), and
  `irp_completion` (`V/file.c:5841-5851`, async IRP results). If the wineserver
  is slow, the hold is as long as the round trip.
- `virtual_locked_read` / `_pread` / `_recvmsg` (`V/virtual.c:5046-5121`):
  take the lock only after an `EFAULT` and only without kernel write watches.
- `virtual_uninterrupted_read_memory` (`V/virtual.c:5215-5241`): small
  `memcpy` under the lock; used by signal code to read instructions
  (`V/signal_x86_64.c:1981`, `:2258`, `:2313`, `:2493`).
- Thread create/exit: `virtual_alloc_teb` (`V/virtual.c:4317-4358`, calls
  `signal_alloc_thread` under the lock), `virtual_alloc_thread_stack`
  (`V/virtual.c:4678-4726`, `map_view` + `mprotect_range`), `virtual_free_teb`.
- TLS slots and LDT (`V/virtual.c:4513-4670`).
- `NtFlushVirtualMemory` (`V/virtual.c:7060-7102`): `msync(MS_ASYNC)` under the lock.
- `NtAreMappedFilesTheSame` (`V/virtual.c:7271-7305`): server round trip under the lock.
- `NtSetInformationVirtualMemory(VmPageDirtyStateInformation)`
  (`V/virtual.c:7339-7363`): PAGEMAP_SCAN reset per range under the lock.
- `virtual_set_force_exec` / `virtual_enable_write_exceptions`
  (`V/virtual.c:5275-5319`): walk every view and `mprotect` it, O(total P).
  Rare (process setup).

## The access-violation path

`segv_handler` (`V/signal_x86_64.c:2558-2655`; `U/signal_x86_64.c:2394`):

1. CPUID-fault check, `init_handler`, `save_context`.
2. Page fault: `steamclient_handle_fault` (`V/loader.c:1153-1166`): returns
   at once unless it is an execute fault.
3. `virtual_handle_fault` (`V/virtual.c:4882-4939`). It takes
   `virtual_mutex` for every user-visible page fault (`:4890`), with no
   fast path. Binary: `pthread_mutex_lock` at `virtual_handle_fault+0x2a7`,
   unlock at `+0x28c`.
   Under the lock it reads one vprot byte and:
   - Guard page (not on the signal stack): clear `VPROT_GUARD`, one
     `mprotect` (mmap_lock write) -> `STATUS_GUARD_PAGE_VIOLATION`. On the
     thread stack it grows the stack instead (`grow_thread_stack`, 1-2 `mprotect`).
   - Write fault with `VPROT_WRITEWATCH`: classic write watch or
     exec-write exception. With kernel write watches the bit is not set on
     watched pages, so nothing happens here.
   - Otherwise returns `STATUS_ACCESS_VIOLATION` after a few loads.
   There is no uffd handling in Wine. Async uffd-wp faults never reach it.
4. `check_invalid_gsbase` (`V/signal_x86_64.c:2464-2550`): one `rdgsbase`;
   returns when GS is already the TEB.
5. `handle_syscall_fault`: only for faults inside Unix-side syscalls.
6. `setup_raise_exception` (`V/signal_x86_64.c:1604-1675`):
   - `send_debug_event` returns at once when no debugger is attached
     (`V/thread.c:1616`). No server call.
   - `virtual_setup_exception` (`V/virtual.c:4945-4990`) takes the lock again
     only if the exception frame falls below `StackLimit` (stack growth).
   - Copies context and XSAVE state to the user stack, returns from the
     signal into `KiUserExceptionDispatcher`.
7. User side: `dispatch_exception` (`dlls/ntdll/exception.c:197-276` in the
   same Valve tree) -> `call_vectored_handlers` (`:150-191`).
   - `vectored_handlers_section` is a process-wide critical section, but it
     is released while each handler runs (`:170`, `:179`). Two threads in
     VEH do not serialize on it.
   - Optional backtrace via `WINE_BACKTRACE_LOG_ON()` (`dlls/ntdll/ntdll_misc.h:131`);
     off unless Proton logging enables it [inference].
   - Handler returns `EXCEPTION_CONTINUE_EXECUTION` -> `NtContinue(context, FALSE)`
     -> `NtContinueEx` (`V/server.c:859-876`): not alertable, so no
     `server_select`. Straight to `signal_set_full_context`.
- Summary: one fault costs one `virtual_mutex` acquisition (wait + very short
  hold), one signal delivery, a context copy and one `NtContinue` syscall.
  No wineserver round trip when no debugger is attached.
- Our first-touch handler then calls `VirtualAlloc2(MEM_REPLACE_PLACEHOLDER)`
  and `VirtualProtect`. That is at least three `virtual_mutex` acquisitions
  and two `mprotect`-class syscalls per fault, plus the driver's own `mmap`.
  Wine's driver mapping hook (`dlls/win32u/vulkan.c:1855-1890`, placed maps)
  is only used for WoW64 (`zero_bits`), so a native driver `mmap` over a Wine
  view happens outside `virtual_mutex` [inference: our RADV path does not go
  through win32u's placed-map code].

## Kernel mmap_lock taken by syscalls made under virtual_mutex

Linux v7.3 sources:

| syscall | lock | source |
|---|---|---|
| `mprotect` | mmap_lock write, plus `vma_start_write` | `K/mm/mprotect.c:902`, `:836` |
| `mmap` (incl. `MAP_FIXED` PROT_NONE) | mmap_lock write | `K/mm/util.c:579` (`vm_mmap_pgoff`) |
| `munmap` | mmap_lock write | `K/mm/vma.c:3412` (`__vm_munmap`) |
| `madvise(MADV_NOHUGEPAGE)` | mmap_lock write (default case) | `K/mm/madvise.c:1751-1774` |
| `madvise(MADV_DONTNEED)` | per-VMA read lock | `K/mm/madvise.c:1767-1770` |
| `UFFDIO_REGISTER` | mmap_lock write | `K/mm/userfaultfd.c:3790` |
| `UFFDIO_WRITEPROTECT` | mmap_lock read | `K/mm/userfaultfd.c:1124` |
| `PAGEMAP_SCAN` | mmap_lock read per chunk | `K/fs/proc/task_mmu.c:3254` |

- Anonymous page faults normally run under a per-VMA read lock
  (`lock_vma_under_rcu`, `K/mm/mmap_lock.c:296`). A long write holder of
  `mmap_lock` does not stall them unless it write-locked that VMA
  (`vma_start_write`) [inference on fallback behaviour; the kernel side is
  covered separately].
- A long PAGEMAP_SCAN holds mmap_lock for read. Any `mmap`/`munmap`/`mprotect`
  from another thread (Wine or the GPU driver) then waits for the whole walk.
  Readers that arrive after a queued writer wait too (rwsem writer preference)
  [inference: rwsem fairness not re-read here].
- So one long `NtGetWriteWatch` can stall: Wine callers (on `virtual_mutex`)
  and non-Wine callers such as the driver's remap (on `mmap_lock`).

## Which of our calls could hold it 20-40 ms

Our own 64 KiB operations hold the lock for microseconds (16-page loops and
one or two syscalls). A 24-47 ms first-touch fault is therefore almost
certainly waiting on someone else's hold, not its own work [inference].

Ranked by plausibility [inference unless noted]:

1. `GetWriteWatch(WRITE_WATCH_FLAG_RESET)` / `ResetWriteWatch` over large
   title ranges (`crates/victory-gpu/src/watch.rs:600-640`, `kernel_written`).
   Proven: the PAGEMAP_SCAN ioctl runs inside `virtual_mutex` and
   `mmap_read_lock`. Cost O(PTEs in range) plus one TLB flush per written
   2 MiB. Multi-GiB ranges or many written PMDs can reach milliseconds to
   tens of milliseconds. Periodic calls match "several times per 5 s".
2. `VirtualQuery` on an address low in a big uniform region (large
   placeholder, large reservation, large write-watched block). Proven O(P)
   vprot scan under the lock. ~20 ms needs ~100 GiB-1 TiB of uniform pages,
   or a `SEC_RESERVE` section view (server round trip).
3. Large `VirtualAlloc(MEM_WRITE_WATCH)` and `MEM_DECOMMIT` of watched
   memory: `UFFDIO_REGISTER`/`UFFDIO_WRITEPROTECT` over the whole range, plus
   `madvise` and `memset` of vprot, all under the lock.
4. Large `VirtualFree` (release, preserve-placeholder of a big piece) or
   large placeholder reservation: `memset` of size/4096 bytes plus
   `munmap`/`mmap(PROT_NONE)` of populated memory under the lock.
5. `VirtualProtect` over large or fragmented ranges (one `mprotect` per run).
6. Not our code but same lock: DLL loads (`virtual_map_image`), section maps
   (server round trip), server-handled `DeviceIoControl`/`ReadFile`
   (`virtual_locked_server_call`), thread creation.

Symptom (2), a 48 KiB read with no fault, cannot wait on `virtual_mutex`
if it is a plain copy or `ReadProcessMemory` without faults (source above).
It points at the kernel side or the driver.

## Probe points (verified with nm on the local ntdll.so)

Binary: `NTDLL=/home/tim/.local/share/Steam/compatibilitytools.d/GE-Proton11-16-x86_64/files/lib/wine/x86_64-unix/ntdll.so`.
ELF `DYN`, first `PT_LOAD` at vaddr 0, so runtime address = mapping start
(file offset 0) + symbol value. Frame pointers are kept (`push %rbp; mov %rsp,%rbp`).

Lock functions:

| symbol | value | use |
|---|---|---|
| `virtual_mutex` (b) | `0xedba0` | filter `arg0` |
| `server_enter_uninterrupted_section` (t) | `0x469f0` | uprobe = wait start, uretprobe = acquired |
| `server_leave_uninterrupted_section` (t) | `0x46a30` | uprobe = hold end |
| `virtual_handle_fault` (t) | `0x7c020` | fault path; lock via libc directly |
| `virtual_handle_fault+0x2ac` | `0x7c2cc` | just after `pthread_mutex_lock` returns |
| `virtual_handle_fault+0x28c` | `0x7c2ac` | `call pthread_mutex_unlock` (hold end) |
| `virtual_setup_exception` (t) | `0x7c400` | lock at `+0x157`, unlock at `+0x118` |

Attribution (entry/return of the outer call):

- Exported: `NtAllocateVirtualMemory` `0x7d530`, `NtAllocateVirtualMemoryEx`
  `0x7dd30`, `NtFreeVirtualMemory` `0x7df80`, `NtProtectVirtualMemory`
  `0x7e880`, `NtQueryVirtualMemory` `0x7f160`, `NtMapViewOfSection` `0x801a0`,
  `NtMapViewOfSectionEx` `0x80530`, `NtUnmapViewOfSection` `0x80860`,
  `NtUnmapViewOfSectionEx` `0x808c0`, `NtGetWriteWatch` `0x811a0`,
  `NtResetWriteWatch` `0x81480`, `NtReadVirtualMemory` `0x815c0`,
  `NtWriteVirtualMemory` `0x81950`, `NtFlushVirtualMemory` `0x81010`,
  `NtSetInformationVirtualMemory` `0x81c20`.
- Internal, present: `allocate_virtual_memory` `0x784f0`, `map_view` `0x77de0`,
  `create_view` `0x77170`, `delete_view` `0x77100`, `free_pages` `0x78f60`,
  `free_pages_preserve_placeholder` `0x773f0`, `remove_pages_from_view`
  `0x74c30`, `unmap_area` `0x76f90`, `alloc_free_area` `0x77560`,
  `set_vprot` `0x75780`, `set_page_vprot` `0x72760`, `set_protection` `0x758b0`,
  `mprotect_range` `0x74e10`, `get_committed_size` `0x75960`,
  `get_vprot_range_size` `0x72320`, `get_basic_memory_info` `0x75b00`,
  `get_working_set_ex` `0x75e40`, `kernel_get_write_watches` `0x72840`,
  `reset_write_watches` `0x755e0`, `kernel_writewatch_register_range.isra.0`
  `0x734b0`, `virtual_map_section.isra.0` `0x7a4e0`, `virtual_map_image`
  `0x79090`, `unmap_view_of_section.part.0` `0x77aa0`,
  `virtual_locked_server_call` `0x7c630`, `server_ioctl_file` `0x26420`,
  `irp_completion` `0x1c840`, `virtual_alloc_teb` `0x7da50`,
  `virtual_alloc_thread_stack` `0x7bb20`, `segv_handler` `0x4ede0`,
  `setup_raise_exception` `0x4ea30`, `grow_thread_stack` `0x76640`.
- Inlined, no symbol: `fill_basic_memory_info` (in `get_basic_memory_info`),
  `get_memory_region_info`, `load_builtin_unixlib` (in `NtQueryVirtualMemory`),
  `kernel_writewatch_reset` (in `reset_write_watches`), `decommit_pages`,
  `coalesce_placeholders`, `set_page_vprot_bits`, `server_read_file`,
  `map_image_into_view`, `check_invalid_gsbase`, `handle_syscall_fault`.
  Probe the caller instead.

Caveats:

- Never probe `*.cold` symbols (`create_view.cold`, `map_view.cold`, ...).
  They are split-out cold blocks, not entry points.
- `.isra`/`.part` clones have changed calling conventions; argument registers
  may not match the C prototype. Use them for timing only.
- `server_enter/leave_uninterrupted_section` also serve `fd_cache_mutex` and
  others. Filter on `arg0 == virtual_mutex address`.
- The mutex is recursive. Count depth per thread; only the outermost
  enter/leave pair is a hold.
- The fault path bypasses `server_enter_uninterrupted_section`. Use the
  `virtual_handle_fault` offsets above, or a libc `pthread_mutex_lock`
  uprobe filtered on the same address. libc is the Steam Runtime's copy
  inside pressure-vessel, so take its path from `/proc/$PID/maps`.
- Do not put uretprobes on functions with `__TRY` blocks
  (`NtReadVirtualMemory`, `virtual_check_buffer_for_read/write`). A fault
  there resumes at a `longjmp` target and skips the return.
- bpftrace offset probes (`func+0x2ac`) need an instruction boundary; the
  two offsets above are boundaries in this build (checked with objdump).
  A different GE build changes every value here.

Example (bpftrace v0.26 is installed; run as root):

```sh
PID=<game pid>
NTDLL=/home/tim/.local/share/Steam/compatibilitytools.d/GE-Proton11-16-x86_64/files/lib/wine/x86_64-unix/ntdll.so
BASE=$(awk '/x86_64-unix\/ntdll\.so/ && $3=="00000000" {split($1,a,"-"); print a[1]; exit}' /proc/$PID/maps)
VM=$(printf '%d' $((0x$BASE + 0xedba0)))
sudo bpftrace -p $PID -e "
BEGIN { @vm = (uint64)$VM; }
uprobe:$NTDLL:NtGetWriteWatch, uprobe:$NTDLL:NtResetWriteWatch,
uprobe:$NTDLL:NtQueryVirtualMemory, uprobe:$NTDLL:NtProtectVirtualMemory,
uprobe:$NTDLL:NtAllocateVirtualMemory, uprobe:$NTDLL:NtAllocateVirtualMemoryEx,
uprobe:$NTDLL:NtFreeVirtualMemory, uprobe:$NTDLL:NtMapViewOfSectionEx,
uprobe:$NTDLL:NtUnmapViewOfSectionEx, uprobe:$NTDLL:virtual_map_image,
uprobe:$NTDLL:virtual_locked_server_call { @api[tid] = func; }
uprobe:$NTDLL:server_enter_uninterrupted_section /arg0 == @vm/ {
  @depth[tid]++; if (@depth[tid] == 1) { @w0[tid] = nsecs; } }
uretprobe:$NTDLL:server_enter_uninterrupted_section /@w0[tid]/ {
  @wait_us[@api[tid]] = hist((nsecs - @w0[tid]) / 1000);
  delete(@w0[tid]); @h0[tid] = nsecs; }
uprobe:$NTDLL:server_leave_uninterrupted_section /arg0 == @vm && @depth[tid]/ {
  @depth[tid]--;
  if (@depth[tid] == 0 && @h0[tid]) {
    \$h = nsecs - @h0[tid];
    @hold_us[@api[tid]] = hist(\$h / 1000);
    if (\$h > 5000000) { printf(\"%s held %d us\n%s\n\", @api[tid], \$h / 1000, ustack(8)); }
    delete(@h0[tid]); delete(@api[tid]);
  } }
uprobe:$NTDLL:virtual_handle_fault { @f0[tid] = nsecs; }
uprobe:$NTDLL:virtual_handle_fault+0x2ac /@f0[tid]/ {
  @fault_wait_us = hist((nsecs - @f0[tid]) / 1000); delete(@f0[tid]); }
"
```

`@api` stays set until the outermost leave; calls that never take the lock
leave a stale entry that the next call overwrites. For the kernel side, the
`mmap_lock:mmap_lock_start_locking` / `mmap_lock_acquire_returned` /
`mmap_lock_released` tracepoints give mmap_lock waits per task.

## Known issues and commits

- No WineHQ bug found for `virtual_mutex` contention or `GetWriteWatch` cost
  (Bugzilla REST quicksearch for "virtual_mutex", "GetWriteWatch",
  "VirtualQuery slow", "write watch performance", 2026-12-01).
- Bug 60876 (UNCONFIRMED): ReadProcessMemory destination probe slows copies to
  BAR memory. Bandwidth, no lock.
- Bug 54979 (UNCONFIRMED): contention in `RtlWaitOnAddress`'s spinlock under
  heavy allocation. A different lock (`dlls/ntdll/sync.c`), not `virtual_mutex`.
- Upstream commits on this code (wine-mirror history of `dlls/ntdll/unix/virtual.c`
  up to `wine-11.0`):
  - `c52eab909d` "Use UFFD for write watches support if available" (MR !7871).
  - `306e24508d`, `04507f219d`: kernel write-watch follow-ups (above).
  - `bcdb28a563` "Optimize get_vprot_range_size() for big ranges" (2021):
    the 8-pages-per-step scan used by VirtualQuery.
  - `27b74d8e37` "Limit vprot scan range to the needed interval in
    get_working_set_ex()", `17f052c36a` "Buffer pagemap reads in
    fill_working_set_info()" (2024).
  - `72fc2ceaa6` "Use pthread mutexes for uninterrupted sections in the Unix
    library", `d8f7d54573` "Add inline wrappers for pthread mutex locking" (2020).
  - `d3b0516ade` "Use the virtual mutex to protect the LDT data" (2025).
- Draft MR !6307 "wine: Use atomic locks insted pthread_mutex v2" proposed
  replacing the pthread mutexes; it is a draft, not in 11.0.

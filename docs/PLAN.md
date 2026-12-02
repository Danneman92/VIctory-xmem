# Where the work stands

A short overview of what the research of 2026-12-02 found, what has been done since, and what is left, in order.
The figures and the reasoning are in `docs/ARCHITECTURE-PERF.md` (section 10), `docs/RESEARCH-VICTORY-PERF.md` and
`docs/RESEARCH-UNIFIED-MEMORY-STACK.md`. Keep this file to one screen: change a row when its state changes.

## What the research found

- The card is the limit, not the CPU: busy about 98 %, the host waits about 14 ms of a 33 ms frame for it.
- A frame is about 12,000 small draws and dispatches that run one after another, so the card's extra units sit idle
  (board power 57 %). Each piece is longer than the console's: translated shaders wait for memory 3.4 to 3.8 times as
  often.
- No single change gives a large gain for the mean frame. The bounded candidates add up to roughly 5 to 10 ms of
  33 ms, several of them by inference.
- Where title memory lives barely moves the mean frame (0.7 to 2.6 ms). What it costs is hitches: a title thread that
  touches a moving page waits 20 to 42 ms.

## Done

| What | State | Where |
|---|---|---|
| The two research reports | written, citations not checked line by line | `docs/RESEARCH-*.md` |
| RADV's pipeline cache key pinned | built, checked: a Mesa rebuild kept the key | `setup.sh` `RADV_BUILD_ID` |
| Counters: first touches by read or write, the audit of card writes, scopes of our own passes | built, one run (`play-20261202-170019`) | `docs/ARCHITECTURE-PERF.md` section 10 |
| Who writes pages on the card through the window | read in source: DirectStorage, and one fill of zeros | the same section |
| The audit's gap (writes it was not told of) | closed and run (`play-20261202-192011`): of 1,473 pages on the card the CPU reached, the card changed none | `um::window_written` |
| The passes over textures picked by index on a thread of their own (in place of the texture cache on the card, which the record does not carry) | built, one run (`play-20261202-191006`): textures 74 ms late where they were 1.6 s; the walk's frame time the same, the drive's 2.5 ms more | `docs/DESIGN-TEXTURE-PASS.md`, `crates/victory-gpu/src/texture/pass.rs` |
| A look leaves a broken write guard open for a while (`inplace::follow_texture`) | built, two runs (`play-20261202-194149`, diagnostics `play-20261202-195019`): guards set 27 times less often on the walk and 3 times less on the drive; the walk's preparing back to 4.7 ms a frame from 5.9; the drive's unchanged | `docs/ARCHITECTURE-PERF.md` section 10 |

What the run showed:

- Of 1,986 audited pages on the card that the CPU reached, 8 were changed there: writes of ours the audit was not
  told of. With those told, the second run found none in 1,473.
- 3,396 pages of pool 15 were left out: DirectStorage wrote them while they were on the card.
- Pool 15's bouncing pages are read first (2,252 of 3,095); pool 7's are written first (806 of 811).
- The CPU reads the card at 27 MB/s with plain loads, 437 MB/s with streaming loads.
- Our own placed copies and joints take 0.13 ms of card time a frame; clamp passes 0.57 ms.

## To do, in order

| # | What | Targets | Fidelity | State |
|---|---|---|---|---|
| 1 | A copy on the card beside a page's own memory for pages the card does not write: the CPU's views never change, coming down copies nothing, and whoever writes the page takes the copy away first (`docs/DESIGN-UM-COPIES.md`) | touch waits of 20 to 42 ms; 3,600 of 5,500 moved pages bouncing back | none if every write of the card to title memory is declared, stale buffers if not | stage 1 run (`play-20261202-203523`): 4,357 of 4,910 pages up got a copy, moving 7.7 s where 11 to 24 were, frame time at 9,000 draws 30.4 / 34.8 ms (31.5 / 35.4); touch waits only fell from 30.7 to 19.7 ms, as pages the card writes still move whole. Stage 2 run (`play-20261202-204700`): such a page stays in RAM once the CPU came back to it; no touch wait in 22 of 25 windows (mean 3.4 ms), but the drive's frame is 36.8 ms at 9,000 draws, 2.0 above stage 1. Open: whether that is the rule or the route; one run of the item is left |
| 2 | Resolved records in the card's copy of the descriptor heap | 3.5 ms of light waiting dispatches | gives the records copy, a flicker suspect, a defined update point | size it first in the harness |
| 3 | Indirect mesh draws as state-template executions | at most about 1.5 ms | none | a floor test decides, no game run |
| 4 | The title's compute queues on a host compute queue | at most 2.7 ms | none if fences are kept exactly | highest risk; last |
| later | The drive's preparing (7.2 ms a frame against 4.3 before the texture thread): it follows the uploads, 138 a frame where 57 were, each with blocks opened by ourselves and a wait for the guards. Read which step of an upload opens the blocks and waits | the drive's 1.3 ms a frame | none | accepted for now by the user: the price of textures on time |

## Dropped

| What | Why |
|---|---|
| Fewer full waits of our own | the run: 0.13 ms a frame |
| Pages kept on the card by touch kind | fits pool 7 only; pool 15's pages are read first, at 27 MB/s |
| All title memory in VRAM, or all in RAM | about 5 GB too much for the card; or the card pays PCIe latency after every barrier |
| userptr, the kernel's own buffer moves, sparse binding | each waits for all GPU work, was measured at 20 to 47 ms stalls, or is the call the mover already makes |
| Sampling title textures in place | not shown possible on this card's tiling |

## Not measured yet

- What a title mesh draw's 1.56 microseconds is made of (decides 5 and how far 4 reaches the draws).
- How much of the 12 ms of compute is the translation's and how much the title's (sizes 4).
- Context rolls a frame.
- DirectStorage's CPU time and its share of late textures.

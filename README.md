# VIctory xmem for RDNA 3

[VIctory](https://github.com/Marvisak/VIctory) on Linux with an AMD card.
A patched RADV maps the title's memory straight into the GPU, the way the
console shares it, so nothing is copied back and forth every frame.

This is a fork of [VIctory-xmem](https://github.com/lobomfz/VIctory-xmem),
developed and measured on an RDNA 3 card (RX 7900 XT). Upstream is developed on
RDNA 4 (RX 9070 XT), so the two `main` branches differ. Changes from upstream
and from other forks are cherry-picked here, each batch after a measured run on
this card.

No game files in here. Bring your own dump.

## How it runs here (2026-12-02)

About 30 fps at 2560x1440 on the one machine tested:

| | |
|---|---|
| CPU, GPU, RAM | Ryzen 7 7800X3D, RX 7900 XT 20 GB, 32 GB |
| System | Bazzite 45, kernel 7.3.5, GNOME on Wayland |
| Runtime | GE-Proton11-16, Mesa 26.3.1 with the RADV patch of this repository |
| Settings | Series X profile, 2560x1440 full screen, FSR 4 `quality`, ray tracing off, no frame cap |

The figure comes from one run of two minutes in the open world, a minute on
foot and a minute driving: 30.4 fps on average, 33.2 ms a frame at about 9,350
draws a frame. Averages over five seconds ranged from 24 to 34 fps. The card
was busy 98 % of the time, and about 2.5 GB of its 20 GB stayed free. Frame
time follows the scene, at about 1.2 ms more for every 1,000 draws.

The `run.conf` behind that figure, besides `GAME` (`run.conf.example` is the
same file with comments: copy it to `run.conf` and set `GAME`):

```sh
CONSOLE=series-x
VICTORY_OUTPUT=2560x1440
VICTORY_FULLSCREEN=1
VICTORY_FULLSCREEN_RES=2560x1440
VICTORY_FSR=quality
VICTORY_BVH_BUILDER=0
VICTORY_FRAME_INTERVAL_MS=10
```

## What has been measured on this card

Every change and every run is written up in `docs/ARCHITECTURE-PERF.md`. The
results so far:

- Title memory moves between RAM and the card by the driver's own copies
  between fixed frames (`docs/DESIGN-UM-PAGE-MOVES.md`), a batch of pages in one
  copy. The kernel's moves used to stall every thread for 20 to 47 ms. Now only
  a thread that touches a page while it moves waits, 20 to 42 ms at the longest.
- Memory the card was shown and the processor never touched stays in RAM
  unless `VICTORY_PAGES_SEEN=1`. With those moves on, about half as many pages
  came back down as went up.
- Twelve commits from
  [RDNA-proton-line](https://github.com/kroeeee-eeee/RDNA-proton-line), aimed at
  the threads that record and submit a frame, took about 1 ms off a frame in
  the one run that compared them.
- The same fork's settings profile for a 20 GB card cost 3.5 ms a frame here
  (36.7 ms against 33.2 ms at the same draws). It kept 5.6 GB of the card free
  where our settings leave 2.5 GB. It is not used.

`.claude/session-summary.md` says where the work stands and what is open.
`AGENTS.md` describes how changes are built, tested and measured.

## Run

```sh
./setup.sh
echo 'GAME=/path/to/your/dump' > run.conf
./run.sh shaders
./run.sh play
```

`setup.sh` fetches and builds Mesa, vkd3d-proton, a wineserver for your Wine,
the Windows SDK and VIctory itself. It names any tool it misses.
Saves, caches and logs stay in `local/`.

Resizable BAR has to be on. If the processor reaches less than 4 GiB of the
card's memory, title memory stays in RAM.

The first `play` prepares every pipeline from your dump before the game opens:
about 100,000 pipelines, ten minutes and 8 GiB of cache here. If you interrupt
it, run `play` again and it resumes. `./run.sh warm` prepares them without
opening the game. With `VICTORY_WARM=0` the game opens at once and each
pipeline is made the first time it is drawn: missing geometry and stutter at
first, less each run as the cache fills.

Settings go after the mode, or in `run.conf`:

| Setting | Effect |
|---------|--------|
| `CONSOLE=series-s` | Series S profile |
| `VICTORY_OUTPUT=2560x1440` | Render size |
| `VICTORY_FULLSCREEN=1` | Borderless full screen |
| `VICTORY_FULLSCREEN_RES=2560x1440` | Its size, if not the screen's |
| `VICTORY_FSR=quality` | FSR 4 (`quality`, `balanced`, `performance`) to the `VICTORY_OUTPUT` size, after `./setup.sh fsr4` |
| `VICTORY_FRAME_INTERVAL_MS=33` | Frame pacing: `33` caps at about 30 fps for steadier frame times, `10` leaves the frame rate uncapped here |
| `VICTORY_BVH_BUILDER=0` | No ray tracing |
| `VICTORY_BVH_HARDWARE=0` | Ray tracing without the card's own node test |
| `VICTORY_AMBIENT_ALPHA=1` | Dust and particles indoors: their light volume is held to this multiple of the light around, so the walls' sky light does not turn them into white specks and haze (0: the title's own) |
| `VICTORY_PAGES=0` | Title memory stays where it starts, RAM or card |
| `VICTORY_PAGES_SEEN=1` | Title memory the card was shown and the processor never touched moves to the card too. Off by default |
| `VICTORY_PAGE_AUDIT=1` | Measurement: a page that goes to the card is summed, and summed again from the card when the processor first reaches it or it comes down; the `page touches:` line counts the pages the card changed. Touch waits are longer with it, and pages move whole (as with `VICTORY_PAGE_COPIES=0`). Off by default |
| `VICTORY_PAGE_COPIES=0` | A page that goes to the card moves there whole, and back at the processor's next touch, which waits for the move. By default it gets a copy on the card and keeps its own memory, and no touch waits |
| `VICTORY_TITLE_VRAM_MB=<MB>` | The card's room for title memory. By default what the processor reaches of the card minus 12 GiB (8 GiB on a 20 GB card), at least 1 GiB |
| `VICTORY_TEXTURE_ROOM_PERCENT`, `VICTORY_TEXTURE_ROOM_CAP_PERCENT` | Where new host textures stop (86) and the cap (92), in percent of the card's budget |
| `VICTORY_TEXTURE_KEEP=line` | Idle texture copies are let go by the room line instead of at a fixed 80/86/92 %. Needed with a room line under 80. Off by default |
| `VICTORY_LATE_MOST=<n>` | Host lists in flight before a submission waits for them (256; 64 to 1024) |
| `VICTORY_SKIP_BINK=1` | Skip the title's movies that play once (logos, intro); `all` skips the looping menu backgrounds too (they stay dark). Off by default |
| `VICTORY_SKIP_INTRO=1` | Skip only the intro movie, straight to the menu (the other movies play) |
| `VICTORY_WARM=0` | Open the game without preparing pipelines first; they are made at first use |
| `VICTORY_MESH_ONE_DIM=0` | Indirect mesh records with a zero second or third count run no group, as before (beaches shaded black). By default they run as their first count alone |
| `VICTORY_THIN_URGENT=0` | Lists the title submitted wait behind lists still being recorded, as before. By default they are translated first |
| `VICTORY_DSTORAGE_ORDER=fair`, `VICTORY_DSTORAGE_WAKE=all` | DirectStorage shares its workers between queues and wakes them all for a read, as before. By default the oldest batch goes first and one worker wakes for each read |
| `VICTORY_CARD_DIRTY_SCAN=1` | Every copy in the card's memory is walked at each submission, as before. By default only the copies touched since the last one |
| `VICTORY_QUAD_GUARD=1` | Pixel quad reads give 0 from lanes that did not run the block, for glass that flashes colored blocks. Changes the shader cache key. Off by default |
| `VICTORY_POOL_MOVE=1` | Drain occupied texture blocks under VRAM pressure |
| `VICTORY_PLACED_COPIED=1` | A GPU copy into a texture also goes into the views the title placed over it before (baked prints, tattoos, make-up). Off by default |
| `NOSAM=1` | RADV keeps its command buffers and uploads in system memory (`RADV_PERFTEST=nosam`). Off by default: the picture flickers less without it |
| `KEEP_FREE=<MiB>` | RAM left to the system when the game's memory cap is set (8192) |
| `MUTE=1` | No sound |

To compare raw SRV load reuse across branches, use `VICTORY_SHADER_OPT=63`
for the default passes and `VICTORY_SHADER_OPT=191` to add the experimental
pass. The shader cache keys include this setting. Compare the same capture
with warm pipelines and check both the resulting image and GPU frame time.

## Patches

`patches/` holds what changes in Mesa, vkd3d-proton and Wine
(`<name>.<submodule>.patch`: in a submodule of it). Edit under
`deps/<name>`, rebuild with `./setup.sh <name>`, save with
`tools/patch.sh <name>`. RADV's pipeline cache key is pinned (`RADV_BUILD_ID`
in `setup.sh`), so a Mesa rebuild keeps the pipelines unless the Mesa version
or the patch's compiler part changed: `./setup.sh mesa` then stops and asks
for a new id, and the pipelines are prepared again at the next `play`.

## Credits

[VIctory](https://github.com/Marvisak/VIctory) by Marvisak and contributors,
through [avatarmanz](https://github.com/avatarmanz/VIctory-7900XTX),
[fxceless](https://github.com/fxceless/victory-fork),
[DexNom](https://github.com/DexNom/VIctory),
[Belobug](https://github.com/Belobug/VIctory-Belobug-AMD),
[FQY55kai](https://github.com/FQY55kai/ZJOU-VICTORY),
[myokex](https://github.com/myokex/victory-amd),
[triippywhale](https://github.com/triippywhale/VIctory-7900XTX),
[trustno1-coder](https://github.com/trustno1-coder/VIctory-NVIDIA),
[PastiiJay](https://github.com/PastiiJay/klbf-lab), Geckomacabre,
cxy0072019-sketch and [gassy](https://codeberg.org/erry/coasting/src/branch/sex) for being a larper

[VIctory-xmem](https://github.com/lobomfz/VIctory-xmem) by lobomfz and its
contributors, which this fork is built on. Changes cherry-picked from its pull
requests keep their authors in the commit log.

[RDNA-proton-line](https://github.com/kroeeee-eeee/RDNA-proton-line) by
kroeeee-eeee and
[RDNA2-proton-cherrypick](https://codeberg.org/PRBC/RDNA2-proton-cherrypick)
by PedroRBC, for the twelve commits taken from there. Those carry work from
[Vertex](https://github.com/proneonn/Vertex) by proneonn,
[legendary](https://github.com/maakiopus/Legendary) by maakiopus,
[dfm](https://github.com/dfmbrollins/victory-linux-nvidia),
[VIctory-NVIDIA](https://github.com/asdaasdsaddf/VIctory-NVIDIA),
[ReVIctory](https://github.com/ReTerryDavis/ReVIctory) by zeex64 and
[victory-linux-perf](https://github.com/zocram4cc/victory-linux-perf) by
zocram4cc and AscilCH.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).

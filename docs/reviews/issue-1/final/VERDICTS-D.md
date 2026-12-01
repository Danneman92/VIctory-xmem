# Final verdicts of reviewer D

| # | Verdict | Confidence | In one line |
|---|---|---|---|
| 19a | TRUE | high | The floor test never keeps the card's clocks up and the draft neither says so nor plans to control them. |
| 34 | TRUE | high | The variant sets root constants in front of a shader that reads none, so RADV's upload path is never taken and the binding cost the title pays stays unmeasured. |
| 58b | TRUE | high | The history of `run.sh` records no reason for disabling frame generation, so the draft's history check and open question cannot be answered from it. |

## 19a

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: looking for any call to the keep-awake mechanism inside `batch_costs` or its harness, and for any mention of clocks or warm-up in the draft's section 6 and in option B's first steps. A refutation would have been either `awake::start` invoked on the test path, or the draft already stating/planning the control.
- Evidence:
  - `crates/victory-gpu/src/indirect.rs:3800` — `batch_costs` is the floor test; it records 2,355 dispatches, times with `crate::clock::Instant::now()` and `gpu.submit_and_wait()`, and takes the best of six. It never calls the awake thread.
  - `crates/victory-gpu/src/host/awake.rs:1-14` — the repo's own words: "The card stands idle half of every frame ... The driver takes that for a light load and lowers the clocks, and what comes next starts slow: a captured frame whose lists take 30 ms sent in one go takes 38-40 ms ...".
  - `crates/victory-gpu/src/replay/play.rs:3136` — the only caller of `awake::start`, gated behind `victory replay --awake`; the cargo test never reaches it.
  - Draft lines 143-145: the three floor rows are 0.48 ms, 6.77 ms, 28.2 ms — bursts of 0.5 to 28 ms, as claimed. Lines 151-152 list the caveats (CPU timing, one pipeline, trivial shader, nothing set between dispatches) with no mention of clocks. Option B's first steps (lines 74-76) name the variants but no awake/warm-up.
- Wrong or unsupported parts: the cited `docs/card-time.md` (ReVIctory, "49-51 ms idle against 33.9 ms awake") is not in this repository and there is no ReVIctory checkout under `local/research/`, so that specific pair of numbers is unverified here. It is supporting evidence only; the claim stands on `awake.rs` and the test code above.
- If addressed, the draft should: say the present floor figures were taken without keeping the card awake or warming it, and add a keep-awake/warm-up to every floor variant so the floor is measured at a controlled clock.

## 34

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: checking whether the floor test's worker shader reads any root constants or push data (which would let the variant exercise the upload path), and whether RADV's upload copy is gated on the shader reading push data (rather than on the data merely being set).
- Evidence:
  - `crates/victory-gpu/src/indirect.rs:770-779` — `WORKER_CS` is `[numthreads(1,1,1)]` doing only `hits.InterlockedAdd(0, 1, prev)` with root signature `RS "UAV(u0)"`; it declares and reads no root constants, so there is nothing for `Set*Root32BitConstants` to push and no push-data read.
  - `crates/victory-gpu/src/draw.rs:1917-1945` — `State::bind` stages up to 64 dwords of root constants (`room = [0u32; 64]`, comment "A root signature holds 64 dwords.") and calls `SetComputeRoot32BitConstants`/`SetGraphicsRoot32BitConstants`, plus root CBV/SRV/UAV and tables — the size the variant is supposed to reproduce.
  - `deps/mesa/src/amd/vulkan/radv_cmd_buffer.c:7031-7040` — `radv_upload_push_constants` copies the push block into the upload buffer; `:7066` runs it only under `push_constants->need_upload`.
  - `deps/mesa/src/amd/vulkan/radv_shader.h:855-860` — `radv_shader_need_push_constants_upload` is true only when the shader's `AC_UD_PUSH_CONSTANTS` user-data SGPR exists, i.e. only when the shader actually reads push data via the upload pointer.
  - `docs/RESEARCH-PERF-DEEP-DIVE.md:721` — "At the draw, if the shader reads push data beyond its inline SGPRs, RADV copies the whole block into the upload buffer and writes its address to an SH register for each stage."
  - Draft line 69 already names this cost ("a copy of the push data into an upload buffer whose address the shader then has to load"); line 75 proposes only "root constants and tables set before every dispatch as `State::bind` does", with no variant whose shader reads the constants. The other variants (lines 75) are loads from memory and dependent loads — not root-constant reads.
- Wrong or unsupported parts: none that bear on the claim.
- If addressed, the draft should: state that the root-constants variant's shader must read the constants it is given, at the size `State::bind` really sets (up to 64 dwords), so RADV's upload-buffer path is actually taken; without that the variant measures only the API recording, not the upload the title pays.

## 58b

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: reading the full history of `run.sh` for any commit message, comment, or accompanying note giving a reason for `DISABLE_LSFGVK=1` or the cleared FSR-FG variables.
- Evidence:
  - `run.sh:33-34` — `export DISABLE_LSFGVK=1` and `unset MLFG_UPGRADE FSR_FG_WATERMARK || true`, with no comment.
  - `git log -S DISABLE_LSFGVK --oneline -- run.sh` → `2773fdf some offline mining`; that is the only commit that introduces the line.
  - `git log --oneline -- run.sh` → five commits: `109cdb5 detailed commit message`, `2773fdf some offline mining`, `9f573f8 fps: resident sweep, ...`, `ca97da2 fps: gpu texture copies, ..., keep-awake off`, `3d99785 initial commit`. None mentions frame generation or the FSR layer.
  - Draft line 92 ("To check first: why it was turned off (the history of `run.sh`)") and line 161 (open question "Why is frame generation off in `run.sh`?") both point at that history, which holds no answer.
- Wrong or unsupported parts: GLM-5.3's "DISABLE_LSFGVK=1 and the cleared FSR-FG variables are in the initial commit" and Gemini-4-argon's "present since the squashed initial import (`3d99785`)" are wrong — the initial commit's `run.sh` has `VICTORY_CARD_AWAKE=1` and no FG variables; the lines were added in `2773fdf some offline mining`. GLM-5.3's "four commits touching `run.sh`" is also off (there are five). These do not change the verdict: the introducing commit's message gives no reason either.
- If addressed, the draft should: replace the history check and the open question with what the history actually shows — the lines arrived in `2773fdf` ("some offline mining") with no recorded reason — and spend the one test run on whether the layer works with this presentation path.

# Final verdicts of reviewer G

| # | Verdict | Confidence | In one line |
|---|---|---|---|
| 19a | TRUE | medium | `batch_costs` times short bursts after CPU-recording gaps with nothing holding the clocks up, no clock is recorded, and the draft says nothing about clocks. |
| 34 | TRUE | high | With vkd3d's heap path, RADV uploads push data only when the bound shader reads it beyond its inline SGPRs, so binding variants in front of the trivial worker shader never reach the upload line 68 suspects. |
| 58b | TRUE | high | All five commits touching `run.sh` record no reason; the lines came in with `2773fdf` "some offline mining", not with the initial commit. |

## 19a

- Verdict: TRUE
- Confidence: medium
- Tried to disprove by: looking for anything that keeps the clocks up or records them during the test: a warm-up, a call to `host::awake`, or a forced DPM level. I checked the test body, the harness `WarpHarness::on`/`submit_and_wait`, every caller of `awake::start` in the crate, the session's clock and power samples under `local/perf/`, and every mention of `profile_peak`/`profile_standard` in `docs/PERF-PLAN.md` and `docs/RESEARCH-PERF-DEEP-DIVE.md`. I also searched the draft for any clock caveat. None of these turned up.
- Evidence:
  - `crates/victory-gpu/src/indirect.rs:3818-3869`: each of the 6 timed rounds per variant first records 2,355 `ExecuteIndirect`s (plus clamps or batch passes) on the CPU. The card has nothing to run during that recording. Then `let t = crate::clock::Instant::now(); gpu.submit_and_wait(); best = best.min(...)`. There is no warm-up submission and no keep-awake.
  - `indirect.rs:812-858` (`WarpHarness::on(false)`): it creates a device, one direct queue, a list and a fence, and nothing else runs on the card.
  - `awake::start` is called only from `crates/victory-gpu/src/replay/play.rs:3136` (grep over `crates/victory-gpu/src`). The test never calls it.
  - `crates/victory-gpu/src/host/awake.rs:1-7` describes the effect on this stack: "The driver takes that for a light load and lowers the clocks, and what comes next starts slow: a captured frame whose lists take 30 ms sent in one go takes 38-40 ms with waits of 1.2-2.4 ms between its submissions".
  - `local/perf/`: the last clock samples are `samples-20261201-000027.csv` (`sample.sh` logs only while `victory.exe run` is running) and `gpu-status-20261201-022210.txt` (busy bits, no clocks). Nothing covers the floor test after the 02:35 run, so its clock is unrecorded. The current `power_dpm_force_performance_level` reads `auto`, but the machine has rebooted since, so that value says nothing about the night. The docs mention forcing `profile_peak` only during step 10 (`PERF-PLAN.md:162-164`), before the crash and reboot.
  - Draft at `08b1ab1`: `grep -i 'clock\|awake\|warm\|idle\|sclk'` finds nothing. Line 151 calls the figures upper bounds only because they are CPU-timed. Option B's step 2 (line 75) lists no clock control.
  - The outside figure checks out: ReVIctory `docs/card-time.md` says "Without it the card's clocks fall between the replay's runs and submissions: the same frame took 49-51 ms ... instead of 33.9 ms".
- Wrong or unsupported parts:
  - "so the real gap is larger than measured, not smaller" (Opus) holds for this one error only. `docs/PERF-PLAN.md:339` says the gap is "not calibrated in either direction": the title's side was timed with a wait after every dispatch and with `nosam`, the floor's side with neither. Do not state a direction for the overall gap.
  - The ReVIctory 49-51 against 33.9 ms is a whole replayed frame on an RX 9070 XT (RDNA4) under the Windows driver. It shows the effect exists. It gives no size for this test on this RX 7900 XT, and no correction factor may be derived from it.
  - "host/awake.rs for exactly this" overstates the fit. It was written for the replay, and its loop occupies one or two wave slots on a compute queue during the measurement. It is usable (`pub(crate) fn start(device, wanted)` is reachable from the crate's tests), but its own small load becomes part of what is measured.
  - The size of the error is not shown. Best of six may already catch a round at higher clocks, so "look higher than they are" is certain in direction and unknown in size.
- If addressed, the draft should: say that the floor figures were taken without warm-up or keep-awake and with the clock unrecorded. Every floor variant should run with the card kept busy (`host::awake`) or after warm-up rounds, and its clock should be recorded. Do not force `profile_peak` (deep dive, section 5).

## 34

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: checking whether RADV uploads push data whenever it is set, whatever the shader reads, and whether vkd3d itself uploads it (push UBO) for large root signatures. Either would mean even a trivial shader exercises an upload. I also checked whether the draft already requires the shader to read the constants.
- Evidence:
  - vkd3d's heap path is the one in use: `local/run/play-20261201-023547.log:109` reads "VK_EXT_descriptor_heap enabled". On that path, root constants, table offsets and root-descriptor VAs all go through `vkCmdPushDataEXT` (`deps/vkd3d/libs/vkd3d/command.c:8005-8019, 7787-7795, 8174-8181`). The push-UBO fallback is skipped on heap ("This is a nonissue on heap", `state.c:1915-1919`).
  - `deps/mesa/src/amd/vulkan/radv_cmd_buffer.c:17937-17944`: `radv_CmdPushDataEXT` is a `memcpy` into `cmd_buffer->push_constants` plus a dirty mark, with no upload.
  - `radv_cmd_buffer.c:17786-17787`: on bind, `pc_state->need_upload = radv_shader_need_push_constants_upload(shader)` and `pc_state->size = align(shader->info.push_constant_size, 4)`. `radv_shader.h:857-861` returns true only if the shader has an `AC_UD_PUSH_CONSTANTS` SGPR. `radv_shader_args.c:163-165` adds that SGPR only if `info->loads_push_constants && !inlined_all_push_consts`. `radv_shader_info.c:207-220` sets both values from the shader's own push-constant loads. `radv_shader_args.c:36-46` inlines all of them only up to `MIN2(remaining_sgprs + 1, AC_MAX_INLINE_PUSH_CONSTS)` (32) with constant offsets; otherwise at most 8 stay inline and the rest go through the pointer.
  - `radv_cmd_buffer.c:7046-7068`: the upload (`radv_upload_push_constants`, 7031-7043: allocation, `memcpy`, address) happens only if `need_upload`. With size 0, `radv_must_flush_constants` (6984-6989) returns 0 and nothing is flushed.
  - The floor shader `WORKER_CS` (`indirect.rs:770-778`, `"UAV(u0)"`, one `InterlockedAdd`) reads only its root UAV's VA. That is 2 dwords, inlined. Constants or tables added to its root signature and set before each dispatch would be `memcpy`'d on the CPU and never uploaded or emitted.
  - The title's side: `pipeline/host.rs:630-643` sizes the root-constant parameter from `t.user_data_dwords()`, the user-data words the translated shader reads (`victory-shader/src/emit/mod.rs:325-333`). `draw.rs:1914-1984` sets all of them on every bind without comparing to the last values, then the root views and one-view tables (1986-2099). So in the game, the shader does read what is set.
  - Draft line 75 says only "root constants and tables set before every dispatch as `State::bind` does", among variants "of the same test, one change at a time". It does not require the shader to read them. Line 68 names exactly this upload as a suspect.
  - It changes what can be concluded. As worded, the variant would show close to zero card time for bindings, which would wrongly clear line 68's suspect and steer step 5 ("skip state that did not change") off course. With a reading shader, the push data really goes through the inline SH writes and, past the inline limit, the upload and pointer load.
- Wrong or unsupported parts:
  - "Test setting 64 root constants + 6 root views per dispatch" (Gemini) cannot be built. A D3D12 root signature holds 64 dwords and a root view costs 2. `State::bind` sets `user_data_dwords()` words per stage (the highest index read plus one, rounded up to 4), not a fixed 64. "Up to 64 dwords" is only the code comment's statement of that limit (`draw.rs:1915`).
  - "per-slot `Set*RootShaderResourceView` … on every dispatch" (Gemini) is only partly right. The title's SRV and UAV slots are one-view descriptor tables (`pipeline/host.rs:679-709`, set through `root_srv_table`/`root_uav`). Only our own slots (`SLOT_MEMORY`, `SLOT_STRIDES`, `SLOT_FAULTS`) stay root descriptors.
  - "when push data exceeds inline user SGPRs, RADV copies…" (Gemini, Opus) misplaces the trigger. What decides is what the bound shader reads: more dwords than can be inlined, or a non-constant offset. The size of the data set does not decide it.
  - "§5 'what one draw costs'" (Qwen) is not a section of the draft. The mechanism is described in `docs/RESEARCH-PERF-DEEP-DIVE.md:721` and draft line 68.
  - The split by binding kind (Kimi) is not established as needed by this evidence and is not part of the claim judged here.
- If addressed, the draft should: in step 2's binding variant, require the shader to read every root constant, table offset and root view it is given, at the root-signature layout and size that translated pipelines really get (`user_data_dwords()` plus tables and root views, within 64 dwords). One case should be past RADV's inline limit, and it should run with `RADV_PERFTEST=nosam` as the game does (deep dive line 723: with it, the upload buffer is in GTT).

## 58b

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: searching the whole history on every ref (`git log --all -S DISABLE_LSFGVK`, `-S FSR_FG_WATERMARK`, `-S MLFG_UPGRADE`, and `--grep` for lsfg or frame generation in messages), reading every `run.sh` commit's full message and diff (`git log -p --follow -- run.sh`), and grepping the tree for comments on these variables. Note: one tree-wide `rg` incidentally printed lines of `docs/ARCHITECTURE-PERF.md`. I did not open it, and those lines (option E) are identical to the draft's and play no part in this verdict.
- Evidence:
  - `git log --follow -- run.sh` lists five commits: `3d99785` "initial commit", `ca97da2`, `9f573f8`, `2773fdf` "some offline mining", `109cdb5` "detailed commit message".
  - `git log --all -S DISABLE_LSFGVK`, `-S FSR_FG_WATERMARK` and `-S MLFG_UPGRADE` each return only `2773fdf` (and `94b5985`, the draft). The lines were added in `2773fdf` (lobomfz, 2026-11-29 15:03 -0300) as `+export DISABLE_LSFGVK=1` and `+unset MLFG_UPGRADE FSR_FG_WATERMARK || true`. The same hunk also adds `RADV_PERFTEST ... nosam` and the `run.conf` re-apply, and removes the old `VICTORY_*`/`MANGOHUD` block. The commit message body is just "some offline mining", and no comment sits beside the lines (`run.sh:33-34`).
  - No commit message on any ref mentions LSFG or frame generation, apart from the draft's own commit `94b5985`.
  - Not history, but nearby: `crates/victory-hle/src/modules/fidelityfx.rs:14-15` says "Only the upscaler: other effects (frame generation) are refused."
- Wrong or unsupported parts:
  - "in the initial commit" (GLM) and "present since the squashed initial import (`3d99785`)" (Gemini) are false. They arrived in `2773fdf`, the fourth of the five commits.
  - "the four commits touching `run.sh`" (GLM) is wrong: there are five.
  - "skip the archaeology and spend the one run" (GLM) goes beyond the claim. The history settles nothing about whether the layer works.
- If addressed, the draft should: replace the history check and the open question with the finding that `DISABLE_LSFGVK=1` and the cleared `MLFG_UPGRADE`/`FSR_FG_WATERMARK` came in with upstream commit `2773fdf` ("some offline mining", 2026-11-29), together with `nosam`, and with no reason recorded. Only a test run or the commit's author can say why.

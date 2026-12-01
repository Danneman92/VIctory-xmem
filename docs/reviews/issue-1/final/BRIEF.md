# Brief: a final verdict on three findings

Five reviewers work from this brief, each alone. You are one of them. Your task message names your letter and your output file.

## Goal

Six model reviews made findings against a draft, `docs/DRAFT-ARCHITECTURE-PERF.md` at commit `08b1ab1`. Three of those findings get a final verdict here. For each, decide whether its **Claim to judge** is true.

A finding is a claim by a reviewer, not a fact. You MUST try to prove each one wrong. NEVER take a finding as right because a review states it or because it sounds plausible. Every citation in a review is unchecked: check it at the source. A citation you could not open is no evidence.

A finding that at least three of the five reviewers find TRUE is worked into the final document. A wrong TRUE puts a false statement or a useless step into it. A wrong FALSE leaves a real defect in it. Both are failures.

## Rules

- Work alone. NEVER message another agent about the findings.
- NEVER read these: any `VERDICTS-*.md` anywhere, `docs/reviews/issue-1/TALLY.md`, and `docs/ARCHITECTURE-PERF.md`. The last one is the revised document, not the one under review, and the others are earlier verdicts.
- The document under review is the draft as it was: `git show 08b1ab1:docs/DRAFT-ARCHITECTURE-PERF.md`. Line numbers below are of that file.
- Change nothing except your own output file. No edits to code or other docs. No commits.
- Read only. NEVER build, run tests, start the game, or run anything on the GPU. NEVER touch containers.
- You may read anything else under the repository, including `local/` and `deps/`, the git history, and the web.

## Sources

| What | Where |
|---|---|
| The draft under review | `git show 08b1ab1:docs/DRAFT-ARCHITECTURE-PERF.md` |
| The findings in full, with what each review said | `docs/reviews/issue-1/FINDINGS.md`, findings 19, 34 and 58 |
| The session log and the desk research | `docs/PERF-PLAN.md`, `docs/RESEARCH-PERF-DEEP-DIVE.md` |
| The floor test `indirect::tests::batch_costs` | `crates/victory-gpu/src/indirect.rs`, `crates/victory-gpu/src/indirect/batch.rs` |
| Draw and dispatch binding, the keep-awake thread | `crates/victory-gpu/src/draw.rs`, `crates/victory-gpu/src/host/awake.rs` |
| How the game is started | `run.sh`, `env.sh`, `git log -p -- run.sh` |
| vkd3d-proton at the pinned commit `71cae09` | `deps/vkd3d/` |
| Mesa 26.3.1 (RADV) | `deps/mesa/` |
| Run logs, clock and power samples | `local/run/`, `local/perf/` |
| Checkouts of other projects | `local/research/` |
| The reviews in full | `gh issue view 1 --repo Tim-van-Oudheusden/VIctory-xmem --comments` |
| Other forks the reviews cite | GitHub |

## The three findings

### 19a. The floor test's clocks are not controlled

- **Draft**: section 6, "The floor of the stack" (lines 137 to 153).
- **Claim to judge**: the floor test runs bursts of 0.5 to 28 ms on an otherwise idle card, whose clocks are low; nothing in the test keeps them up; so the floor figures are taken at an unknown clock and look higher than they are, and the draft neither says so nor plans to control it.
- **What the review said** (Claude Opus 5.5): "The floor test runs 0.5 to 28 ms bursts on an idle card. ReVIctory measured the same replayed frame at 49-51 ms with idle clocks against 33.9 ms with the card kept awake (`docs/card-time.md`). This repo has `host/awake.rs` for exactly this. Use it, or a warm-up, for every floor variant. This error makes the floor look higher, so the real gap is larger than measured, not smaller."
- **Asked change**: keep the card awake, or warm it up, for every floor variant, and say that the present figures were taken without that.

### 34. The binding variant does not reach the driver's upload path

- **Draft**: lines 68 and 75. Line 75 proposes, among option B's variants of the floor test, "root constants and tables set before every dispatch as `State::bind` does".
- **Claim to judge**: as proposed, that variant sets bindings in front of the floor test's trivial shader, which does not exercise the driver's upload of push data; a variant in which that upload really happens (a shader that reads its constants, at the size `State::bind` sets) is missing, and without it the variant cannot show what bindings cost the title.
- **What the reviews said**:
  - Qwen4 Max: "Push-data / upload-buffer path (root constants vs push descriptors vs tables) — §5 'what one draw costs' describes RADV copying the push block into an upload buffer when the shader reads beyond inline SGPRs."
  - Claude Opus 5.5: "Push data larger than the inline SGPRs, so that RADV's upload path is taken."
  - Gemini-4-argon: "`State::bind` calls `Set*Root32BitConstants` (up to 64 dwords, never diffed against previous values) plus per-slot `Set*RootConstantBufferView` / `Set*RootShaderResourceView` / `root_srv_table` on every dispatch and draw. In vkd3d's `VK_EXT_descriptor_heap` path, dirty root parameters emit `vkCmdPushDataEXT`, and when push data exceeds inline user SGPRs, RADV copies the push block into the upload buffer and loads it via an SH register pointer. Test setting 64 root constants + 6 root views per dispatch." (`draw.rs:1914-2085`, `radv_cmd_buffer.c:7031-7090`)
  - Kimi K3.1 Pro: separate "Root constants, root views, descriptor tables, and descriptor-heap changes".
- **Asked change**: say in the variant that its shader must read the constants it is given, at the size the host really sets.

### 58b. The history of `run.sh` does not say why frame generation is off

- **Draft**: line 92 ("To check first: why it was turned off (the history of `run.sh`), and whether the layer works with this presentation path") and line 161 (open question: "Why is frame generation off in `run.sh`?").
- **Claim to judge**: the git history of `run.sh` records no reason for `DISABLE_LSFGVK=1` and for clearing the FSR frame generation variables, so the draft's first check cannot be done from the history and its open question cannot be answered from it.
- **What the reviews said**:
  - GLM-5.3: "checked — `DISABLE_LSFGVK=1` and the cleared FSR-FG variables are in the initial commit, with no recorded reason anywhere in the four commits touching `run.sh`. The history holds no answer; skip the archaeology and spend the one run."
  - Gemini-4-argon: "Checking `git log` confirms `DISABLE_LSFGVK=1` and `unset MLFG_UPGRADE FSR_FG_WATERMARK` (`run.sh:33-34`) have been present since the squashed initial import (`3d99785`) with no recorded rationale."
  - Qwen4 Max: "`run.sh` sets `DISABLE_LSFGVK=1` and unsets `MLFG_UPGRADE`/`FSR_FG_WATERMARK` with no comment why."
- **Asked change**: replace the history check and the open question by what the history does show.

## What a verdict means

Judge the **Claim to judge** line. What the reviews said is evidence offered for it, and may be wrong in detail while the claim holds, or right in detail while the claim fails.

- `TRUE`: you tried to refute the claim and could not, and you confirmed its factual core at the source yourself. The draft really has the defect or the gap the claim describes.
- `FALSE`: evidence refutes the claim, or the draft already says or does what the finding asks for, or the claim's facts hold but do not bear on the draft the way the finding says.
- `UNPROVEN`: the sources you can reach neither confirm nor refute it. This counts as not true. Use it instead of guessing.

For a finding that asks for an addition (34): TRUE needs both that its factual premise holds and that the addition would change what can be concluded or decided. A nice-to-have with a true premise is FALSE; say why.

A claim can be TRUE while single statements of the reviews are wrong. List those under "Wrong or unsupported parts": they MUST NOT be carried into the final document.

## Output

Write one file, the one your task message names. Exactly this shape, so the five files can be tallied by a script:

```markdown
# Final verdicts of reviewer <letter>

| # | Verdict | Confidence | In one line |
|---|---|---|---|
| 19a | TRUE | high | … |
| 34 | FALSE | medium | … |
| 58b | UNPROVEN | low | … |

## 19a

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: what you looked for that would have refuted it, and where.
- Evidence: `path:line` citations, quoted lines or numbers you read yourself.
- Wrong or unsupported parts: statements under this finding that do not hold, or "none".
- If addressed, the draft should: one or two sentences. Omit for FALSE and UNPROVEN.

## 34
…

## 58b
…
```

- Verdict is exactly one of `TRUE`, `FALSE`, `UNPROVEN`. Confidence is exactly one of `high`, `medium`, `low`.
- Evidence means something you opened and read in this session. Write "not checked" where you did not check, and do not give TRUE on it.

## Done when

The file exists with three table rows and three sections, and every TRUE rests on evidence you cite. End your turn with one line: your three verdicts.

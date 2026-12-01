# Brief: an independent verdict on every review finding

Three reviewers work from this brief, each alone. You are one of them. Your task message names your letter and your output file.

## Goal

`docs/reviews/issue-1/FINDINGS.md` holds 63 numbered findings that six model reviews made against `docs/DRAFT-ARCHITECTURE-PERF.md` (commit `08b1ab1`, branch `perf`). For each finding, decide whether its **Claim to judge** is true.

A finding is a claim by a reviewer, not a fact. You MUST try to prove each one wrong. NEVER take a finding as right because a review states it, because several reviews state it, or because it sounds plausible. Reviews cite files, lines, commits, other projects and numbers; every citation is unchecked. Check it at the source. A citation you could not open is no evidence.

Findings that a majority of the three reviewers find TRUE will be worked into the final document. A wrong TRUE puts a false statement into it. A wrong FALSE leaves a real defect in it. Both are failures.

## Rules

- Work alone. NEVER read any other `docs/reviews/issue-1/VERDICTS-*.md` or a `TALLY.md`. NEVER message another agent about the findings.
- Change nothing except your own output file. No edits to the draft, the findings, code or other docs. No commits.
- Read only. NEVER build, run tests, start the game, or run anything on the GPU. NEVER touch containers.
- You may read anything under the repository, including `local/` and `deps/`, and you may read the web.

## Sources

| What | Where |
|---|---|
| The draft under review | `docs/DRAFT-ARCHITECTURE-PERF.md` |
| The session log, steps 1 to 16 | `docs/PERF-PLAN.md` |
| The desk research | `docs/RESEARCH-PERF-DEEP-DIVE.md` |
| Earlier reports | `reports/` |
| The stamp instrument | `crates/victory-gpu/src/host/rtstamps.rs` |
| The floor test `indirect::tests::batch_costs`, and `bare_cost` | `crates/victory-gpu/src/indirect.rs`, `crates/victory-gpu/src/indirect/batch.rs` |
| Barriers, draws, queues, shader lowering | `crates/victory-gpu/src/waits.rs`, `draw.rs`, `queue.rs`, `queue/behind.rs`, `host.rs`, `host/tiles.rs`, `host/awake.rs`, `crates/victory-shader/src/emit/lower.rs` (find the real paths; the reviews' paths are unchecked) |
| How the game is started | `run.sh`, `setup.sh`, `git log -- run.sh` |
| vkd3d-proton at the pinned commit `71cae09` | `deps/vkd3d/` |
| Mesa 26.3.1 (RADV) | `deps/mesa/` |
| Run logs the draft's numbers come from | `local/run/` (section 6: `play-20261201-023547.log`) |
| Register samples, traces | `local/perf/` |
| Checkouts of other projects | `local/research/` (`VKtory`, `VIctory-upstream`, `fxceless`, `VIctory-Nvidia-Linux`, `SlaktarnVI-Fran`) |
| The reviews in full | `gh issue view 1 --repo Tim-van-Oudheusden/VIctory-xmem --comments` |
| Other forks and the scoreboard the reviews cite | GitHub, `buildwatch.online` |

## What a verdict means

Judge the **Claim to judge** line. The "Who said what" entries are evidence offered for it, and may be wrong in detail while the claim holds, or right in detail while the claim fails.

- `TRUE`: you tried to refute the claim and could not, and you confirmed its factual core at the source yourself. The draft really has the defect or the gap the claim describes.
- `FALSE`: evidence refutes the claim, or the draft already says or does what the finding asks for, or the claim's facts hold but do not bear on the draft the way the finding says.
- `UNPROVEN`: the sources you can reach neither confirm nor refute it. This counts as not true. Use it instead of guessing.

For a finding that asks for an addition (a missing variant, a missing option): TRUE needs both that its factual premise holds (the thing is absent from the draft, the cited code or measurement is as stated) and that the addition would change what can be concluded or decided. A nice-to-have with a true premise is FALSE; say why.

Where a claim has parts marked (a) and (b) (findings 12, 19 and 58), give one verdict per part.

A claim can be TRUE while single statements under "Who said what" are wrong. List those under "Wrong or unsupported parts": they MUST NOT be carried into the final document. Where reviews disagree, say which side the evidence supports.

## Output

Write one file, the one your task message names. Exactly this shape, so the three files can be tallied by a script:

```markdown
# Verdicts of reviewer <letter>

| # | Verdict | Confidence | In one line |
|---|---|---|---|
| 1 | TRUE | high | … |
| 12a | FALSE | medium | … |
| 12b | UNPROVEN | low | … |
…

## 1

- Verdict: TRUE
- Confidence: high
- Tried to disprove by: what you looked for that would have refuted it, and where.
- Evidence: `path:line` citations, quoted log lines or numbers you read yourself.
- Wrong or unsupported parts: statements under this finding that do not hold, or "none".
- If addressed, the draft should: one or two sentences. Omit for FALSE and UNPROVEN.

## 2
…
```

- The table has one row per verdict: 66 rows (63 findings; 12, 19 and 58 as `12a`, `12b`, `19a`, `19b`, `58a`, `58b`).
- Verdict is exactly one of `TRUE`, `FALSE`, `UNPROVEN`. Confidence is exactly one of `high`, `medium`, `low`.
- Every finding gets a section. For a finding with parts, one section with a `Verdict (a):` and a `Verdict (b):` line.
- Evidence means something you opened and read in this session. Write "not checked" where you did not check, and do not give TRUE on it.

## Done when

The file exists, has 66 table rows and 63 sections, and every TRUE rests on evidence you cite. End your turn with one line: the counts of TRUE, FALSE and UNPROVEN.

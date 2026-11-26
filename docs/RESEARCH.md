# Research findings

What published research says about reducing tokens and supporting developers in the IDE, and what this project does as a result. Researched on 2026-11-06. The resulting requirements are in [SPEC.md](SPEC.md), [TASKS.md](TASKS.md) and [USER_STORIES.md](USER_STORIES.md).

> [!IMPORTANT]
> **The main finding:** most token-reduction results don't transfer directly to this project. They measure cloud pricing, while a local model pays in reprocessing time and context space, on one GPU with no room for a helper model. So this project prefers rule-based methods, rewrites history rarely, and treats every saving as unproven until its own evals confirm it.

**Contents:** [Limits of this evidence](#limits-of-this-evidence) · [Token reduction](#token-reduction) · [Developers in the IDE](#developers-in-the-ide) · [Security](#security) · [Sources](#sources)

---

## Limits of this evidence

- **No study matches this setup.** None of these papers tests a local coding agent on about 16 GB of VRAM. The closest are open-weight models served on far larger hardware.
- **Much of it is recent preprint work.** The [sources table](#sources) gives each one's status. Benchmarks are mostly SWE-bench variants, which differ from daily IDE work.
- **How the papers were read.** Masking and CORVUS details came from extracted PDF text. The other figures came from automated summaries of arXiv pages, so check the paper before relying on an exact number.
- **Not used as evidence:** "When Help Hurts" (ACM blocked access) and the older Copilot studies by Barke, Mozannar and Vaithilingam, where only second-hand summaries were found. Repo-map research gave no usable token figures either, so T2.8 stays gated on evals.
- **Two assumptions are untested.** Whether LM Studio reuses a shared prompt prefix, and whether grammar constraints work alongside tool calling. T0.3 tests both.

---

## Token reduction

### The conflict

| Finding | Source |
|---|---|
| Replacing old tool output with a placeholder halves cost, with a solve rate matching LLM summaries | Complexity Trap |
| Any rewrite of an old turn invalidates the cache from that point on. With cache-aware pricing, none of the delayed-deletion setups was cheaper, and 26 of 42 cost significantly more | Hidden Costs of Forgetting |
| Deleted tool output is fetched again up to 7.5× more often with a delay and 10.6× without, reaching back a median of 6-12 turns | Hidden Costs of Forgetting |
| Deleting immediately hurts: 19 of 42 setups solved significantly fewer tasks, against 5 of 42 with a two-turn delay | Hidden Costs of Forgetting |

So the two pieces of advice conflict: mask old output to save tokens, but avoid rewriting history to keep the cache. On local hardware, a cache miss means waiting while the prompt is reprocessed (our inference: those papers measured cloud billing).

**Decision: mask in rare, batched passes rather than a rolling window.** Masking only starts when the context nears its limit, then frees a large block in one rewrite. Hidden Costs recommends rewriting less often but didn't test this exact design, so the evals must prove it (SPEC §7).

### What we do with each technique

| Technique | Evidence | Decision |
|---|---|---|
| **Observation masking** | About 50% lower cost at a matching solve rate. Window size needs tuning per agent (M=10 for SWE-agent, M=58 for OpenHands). A small model lost a little: Qwen3-32B without thinking went from 17.0% to 15.0%, with overlapping intervals | ✅ **Adopt, batched.** First stage of compaction. Tune M with evals |
| **LLM summaries** | No better than masking, and the calls themselves were up to 7.2% of cost | ✅ **Keep as the second stage,** only if masking isn't enough |
| **Stable prefix** | Caching cut cost 41-80% and time to first token 13-31% on cloud providers. Dynamic content belongs at the end, and dynamic tool lists hurt | ✅ **Already planned.** Validated |
| **Frozen tool list with search** | RAG-MCP reports over 50% fewer prompt tokens, and 43.13% vs 13.62% tool selection accuracy. Its own numbers, and a community replication found a small accuracy loss instead | ✅ **Already planned,** with lexical search, since embeddings need a second model. Don't expect the accuracy gain |
| **Search-replace edits** | Best format for larger models. Small open models gain little from any format | ✅ **Already planned.** No change |
| **Removing waste from tool output** | AgentDiet removes useless, redundant and expired content: 39.9-59.7% fewer input tokens and 21.1-35.9% lower cost. It uses a second LLM, and its authors doubt regex rules would cover enough | 🔶 **Adapt with rules only,** applied once when output is first recorded. Expect smaller savings than the paper. Keep only if evals agree |
| **One current copy of each file** | CORVUS: 9-50% fewer input tokens and up to 37% fewer cycles. Its authors note the synced block limits cache reuse | 🔶 **Adapt.** Repeat reads of unchanged files return a short stub, and stale files are flagged. This is our lighter variant, not what CORVUS tested |
| **Constrained decoding** | Schema validity rose from 78.6-92.9% to 100% on 0.6-4B models. Multi-step function-calling errors remained. A short single-author preprint | 🔶 **Adapt** as a retry after a malformed call, if T0.3 shows LM Studio supports it |
| **Prompt compression (LLMLingua)** | About 10% reduction on docstrings before quality fell. In CoACT's comparison, LLMLingua-2 dropped to 50.0% from 57.0% and used more tokens | ❌ **Reject.** Harmful on code, and needs a second model |
| **Code minification** | 42% fewer tokens, but resolved tasks fell from 50.0% to 38.0% | ❌ **Reject.** Rewritten content would also break `Edit`'s exact matching |
| **Learned compressors** | CoACT: 33.0% fewer tokens with stable results, but it needs a trained model and a teacher | ❌ **Reject.** One GPU can't spare it |
| **Attention-guided compression** | AttnCompress: 21.6% fewer tokens and 33.6% lower cost. We couldn't confirm that LM Studio exposes the signals it needs | ⏳ **Watch** |
| **Helper model for tool calls** | IFFC claims better function calling, but the page gave no figures | ❌ **Reject for now.** Same GPU constraint |

**Measuring it:** Hidden Costs warns that token counts alone overstate savings. So the scoreboard reports turns, wall time, re-fetches and tokens processed versus cached, against an uncompressed baseline (SPEC §14).

---

## Developers in the IDE

### What the studies show

| Finding | Source | Consequence |
|---|---|---|
| Developers working incrementally and iterating on results did better than one-shot users. Only about half of the issues were resolved | Kumar et al. | Make plan-first and stopping to redirect easy |
| Multi-file review is mainly a trust problem, not a diff problem. Chunks were the most valued idea, and the workflow runs overview, then file, then chunk | Heander et al. | Add a change-set review |
| Developers couldn't tell secure suggestions from insecure ones, and only 22% of submissions were fully secure. Effort fell as tasks went on: test runs dropped from 5.8 to 3.8 | Khalid et al. | Don't rely on approvals alone, and keep prompts rare and meaningful |
| Assistant users wrote less secure code and rated it as more secure | Perry et al. | Never show "looks safe" signals |
| Developers were 19% slower with AI in early 2025 but believed they were 20% faster. METR now calls that result out of date, with later data suggesting small gains of about 4-20%, and weak evidence | METR | Measure time on task, not perception |
| Proactive suggestions passed 12-18% more test cases, but a persistent variant was preferred by only 47% against 90%. Short tasks, mostly students | Chen et al. | Summary first, details on demand. Avoid constant suggestions |
| Presence indicators and interaction context reduced the disruption caused by proactive agents | Pu et al. | Always show what the agent is doing |
| The interaction loop has four parts: task alignment, verifiability, steerability, adaptability | Wang et al. (position paper) | Used as a checklist below |

### What we build

| Need | Feature | Priority | Tasks |
|---|---|---|---|
| **Task alignment** | Plan-first flow: propose a plan in read-only mode, then switch modes to carry it out | Should | T5.9 |
| **Verifiability** | Turn summary built from the tool log, not the model's claims: files changed, commands run, exit codes, and what wasn't run | Should | T5.7 |
| **Verifiability** | Change-set review: overview, then file, then chunk, with free navigation and revert per file | Should | T5.8 |
| **Steerability** | Stop at any moment and continue with a new instruction, keeping history consistent | Must | T1.7 |
| **Awareness** | Status line with phase, elapsed time and context used, which matters because local models are slow | Must | T5.3 |
| **Attention** | Collapsed tool output with a one-line summary | Must | T5.3 |
| **Honest behaviour** | System prompt asks the model to state assumptions, disagree when warranted, and report only what it verified | Should | T2.13 |
| **Evidence** | Timed trial of real tasks with and without the praxis | Could | T7.5 |

Risk labels are rule-based (paths such as CI, dependencies and auth). They only direct attention, and are never shown as a safety verdict.

**Deliberately not built:**
- **Proactive suggestions.** The benefit is real, but they keep inference running on the only GPU, and the evidence comes from short student tasks.
- **Automatic LLM review verdicts.** Survey support is only directional, and a confident verdict risks the overconfidence Perry et al. found. A user can still run a review as a plugin skill.

---

## Security

| Finding | Source |
|---|---|
| Tool poisoning succeeded in 22.9% of cases across 12 frameworks and 18 models, and no framework had a deliberate defence | Shaikh & Montaruli |
| Susceptibility varies widely among open-weight models: Llama 4 Maverick 44.1%, DeepSeek-V3.2 44.0%, Gemma 3 27B 4.1%, DeepSeek-R1 3.6%. These ran through a cloud service, not locally | Shaikh & Montaruli |
| A regex description scanner stopped 20 of 45 scenarios and falsely flagged 7.2% of benign descriptions, so it is only a partial control | Shaikh & Montaruli |
| In most clients, protection came from model refusals rather than the client. Common gaps were limited parameter visibility and missing sandboxing | Huang et al. |

**Decisions:**
- **Pin MCP tool definitions (new, Must).** Hash each tool's name, description and schema on approval, and require fresh approval if they change.
- **Scan descriptions, but only to warn.** The false-positive rate rules out blocking on it.
- **Always show full parameters in permission prompts.**
- **Report injection results per model on the scoreboard,** because you can't assume a local model will refuse.

---

## Claude Code's markdown files

Checked 2026-11-12 against the [memory](https://code.claude.com/docs/en/memory.md), [skills](https://code.claude.com/docs/en/skills.md) and [subagents](https://code.claude.com/docs/en/sub-agents.md) docs. These formats belong to Claude Code and change often; re-check before implementing.

| Area | Claude Code | Praxis ([ADR 0007](adr/0007-markdown-sources-like-claude-code.md)) |
|---|---|---|
| Memory locations | Managed, `~/.claude/CLAUDE.md`, every ancestor of cwd up to `/`, `CLAUDE.local.md`; subdirectories lazily | Same, except no managed file and nothing above the workspace root |
| `AGENTS.md` | Read only when no `CLAUDE.md` exists | Same |
| Imports | `@path`, four hops, skipped in code; outside-cwd imports need approval | Same syntax and depth; outside imports are skipped |
| Rules | `.claude/rules/**/*.md`, `paths` globs | Same, plus `~/.config/praxis/rules/` and `.praxis/rules/` |
| Skills and commands | Merged namespace; enterprise > personal > project; many frontmatter fields, `` !`cmd` `` injection, `context: fork` | Same namespace and order; subset of fields; no injection or fork |
| Agents | Managed > CLI > project > user > plugin; `permissionMode`, `hooks`, `mcpServers`, `memory`, `isolation` and more | Project > user > plugin; §12 fields only |
| Settings | `permissions`, `hooks` and many more in `settings.json` | `permissions` and `hooks` only; project ones through the trust gate |

Not confirmed: whether local Claude Code expands `@file` inside skill bodies (docs only mention it for synced skills), so the praxis doesn't.

## Agentic behaviour on small models

Researched on 2026-11-16 (web research only, no eval run yet). Task: T14.8 in [TASKS.md](TASKS.md). Hypotheses stay untested until the targeted evals in T15.8 to T15.13 run.

**Finding:** for small models the harness matters as much as the weights. The papers name mechanical failures: action loops, lost artifacts after compaction, malformed calls. This matches our M13 finding that most failures came from the harness.

| Source | Finding | Relevance |
|---|---|---|
| [SWE-Protégé, 2602.22124](https://arxiv.org/html/2602.22124v1) | Names "pervasive action looping" | Loop breaking |
| [FrogNano, 2609.07925](https://www.emergentmind.com/papers/2609.07925) | Calls the harness "particularly consequential" for a 4B agent | Harness over weights |
| [2604.00362](https://arxiv.org/pdf/2604.00362) | Models fall well short of published scores inside an unoptimised harness | Same as M13 |
| [Three Roles, One Model, 2604.11465](https://arxiv.org/abs/2604.11465) | One frozen Qwen3-8B as summariser, main agent and isolated corrector. AppWorld 5.4% to 8.9% (FP16), 3.0% to 5.9% (AWQ). No per-role ablation | Isolated self-check (T15.13) |
| [2608.08654](https://arxiv.org/pdf/2608.08654) | MCP vs CLI across 7 scaffolds and 5 models: scaffold matters more than tool interface | Scaffold design |
| [2604.03515](https://arxiv.org/pdf/2604.03515), [2607.03691](https://huggingface.co/papers/2607.03691.md) | How scaffolds are built and how they change over time | Background |

**Cost note:** the isolated corrector is a call with no shared prefix, so on one GPU it costs a full prompt reprocess. The paper gives no per-role ablation.

**Ranked ideas** (by expected gain against prefix and cache cost, SPEC §7; my judgement, unverified):

1. **Loop breaking in code (T15.8).** On a repeat, inject a short fixed nudge at the end of the history instead of stopping, e.g. "this Edit failed twice; Read the file again". Cost: tail only, cache kept. A repeat nudge already exists (`REPEAT_NUDGE`, `crates/praxis-core/src/agent/mod.rs:191`, injected at `:1108`), so T15.8 now only measures it. Hypothesis: the seeded-bug-duration "loop stop, repeated Edit" failure becomes a pass; 4b loop stops fall by at least 50%.
2. **Artifact-preserving compaction (T15.9).** The summary or mask keeps exact paths, error lines and IDs verbatim. Cost: only when compaction runs. Hypothesis: fewer re-fetches after compaction on large-file-catalog.
3. **Isolated self-check pass (T15.13).** The same model gets only the diff and the task, and replies OK or with a fix. Cost: one uncached call per edited turn. Hypothesis: a success gain on seeded-bug-* at under 30% extra wall time. Gated behind evals.

Claude Code and OpenCode behaviour is in [Claude Code and OpenCode prompt comparison](#claude-code-and-opencode-prompt-comparison).

## Orchestrator and worker hand-off

Researched on 2026-11-16 (web research only). Task: T14.10 in [TASKS.md](TASKS.md). Today only a worker's final report reaches the orchestrator (ADR 0005, T8.5).

**Findings:**

- Anthropic's [multi-agent research system](https://www.anthropic.com/engineering/multi-agent-research-system): every brief needs an objective, output format, tool and source guidance, and task boundaries. Vague briefs led to duplicated and off-target work. Multi-agent runs used about 15x the tokens of chat (single agents about 4x), and token use explained 80% of performance variance. Observed failures: too many workers (50 for simple queries), working past "enough", and noisy cross-talk. For large outputs, workers write artifacts to files and return references.
- **MAST** (Cemri et al., [arXiv 2503.13657](https://arxiv.org/abs/2503.13657)): 1600+ annotated traces across 7 multi-agent frameworks, 14 failure modes in 3 categories. Checked against the arXiv abstract on 2026-11-26. The page does not name a venue (the earlier note said NeurIPS 2025; unverified). **Unverified:** the failure-rate range of 41-86.7% and the inter-agent misalignment share of 32-37%. The page gives neither; only the secondary [summary](https://tianpan.co/blog/2025-10-14-why-multi-agent-llm-systems-fail) states them, so check the full paper before quoting.
- Hand-off failures: AgentAsk sorts them into Data Gap, Referential Drift, Signal Corruption and Capability Gap ([survey](https://arxiv.org/pdf/2605.14892)). A [failure-localisation taxonomy](https://arxiv.org/pdf/2607.28802) and two write-ups ([1](https://www.alexgoryachev.com/alex-posts/agentic-ai-multi-agent-handoff-failures), [2](https://makmel.pages.dev/blog/2026-04-27-multi-agent-orchestration-failure)) flag **silent worker failure**: an empty result looks the same as a failed one.

**Formats for us** (one GPU, so each model swap costs a full load):

| Format | Assessment |
|---|---|
| Structured brief: goal, files, done check, out of scope | Cheap, and addresses the failures above. **Best** |
| Report `{status: done\|blocked\|failed, changed_files, checks_run, notes}`, filled from the tool log by the harness, not the model (as T5.7 does) | Fixes silent failure and keeps the orchestrator's context small |
| Worker asks the orchestrator a question | Avoid: each question can swap the model twice. Return `blocked` with the question instead |
| Shared scratch files | Good for big outputs; the report carries the path only. The worktree already provides this |

**Proposed task (T15.10):** brief template plus harness-built report envelope.
**Eval hypothesis:** on a delegated version of rename-type and seeded-bug-*, worker success is at least the free-text baseline, orchestrator tokens per delegation fall by at least 30%, and there are zero silent failures (every failed worker reports `failed` or `blocked`).

## Claude Code and OpenCode prompt comparison

Checked 2026-11-26. Mostly unverified: the sources are community captures and forum posts, not the vendors' own prompt files.

| Area | Claude Code | OpenCode | Status |
|---|---|---|---|
| Subagent use | Captures say to prefer the Task tool with specialised agents to save context, e.g. Explore for file search ([capture](https://gist.github.com/chigkim/1f37bb2be98d97c952fd79cbb3efb1c6), [docs](https://code.claude.com/docs/en/sub-agents)) | Not checked | Claude Code partly verified; captures are unofficial |
| Task reminders | `<system-reminder>` nudges to use task tools when unused for a while ([issue](https://github.com/anthropics/claude-code/issues/26038)) | Not checked | User report only |
| Model base prompt | Not checked | A custom agent prompt may replace the model-family base prompt in V2 ([issue 34774](https://github.com/anomalyco/opencode/issues/34774)) | Unverified: one issue, not confirmed upstream |
| Prompt assembly | Not checked | Base prompt, environment and AGENTS.md-style instruction files ([forum](https://forums.basehub.com/anomalyco/opencode/21)) | Secondary sources only |

Implication: both tools use a reminder at the point of drift, not only a static rule. That supports T15.8.

## Prompt cache on LM Studio (measured 2026-11-26)

Measured on this machine (one 16 GB GPU, LM Studio with `parallel: 4`, `context_checkpoints: 32`, flash attention), for T15.7 and T16.2.

**Raw probe:** a ~10.4k-token prompt (a source file as the system message), `/v1/chat/completions`, temperature 0. The script is not kept; the numbers are what matter.

| Model | Cold | Exact repeat | Turn appended | Last message changed |
|---|---|---|---|---|
| qwen3.5-4b (hybrid `qwen35`) | 7.42 s | 0.16 s | **0.70 s** | 0.25 s |
| gemma-4-12b-qat | 17.83 s | 0.49 s | **1.12 s** | 1.07 s |

**Real agent runs** (`cargo xtask eval --model qwen3.5-4b --runs 1` on large-file-catalog, large-log-triage and seeded-bug-duration, 48 requests in total): time to first token follows the new tokens, about 250–300 ms plus roughly 1,400 new tokens per second. For example, request 24 of large-file-catalog had a 10,963-token prompt and its first token came after 455 ms; a full reprocess would take about 7.4 s. One outlier took 1,125 ms for 10 new tokens, likely a restore from an older checkpoint.

**Conclusion:** the competitive research's first finding (llama.cpp [#24714](https://github.com/ggml-org/llama.cpp/issues/24714): no prompt cache on hybrid Qwen3.5) does not hold for Praxis on LM Studio. Its context checkpoints cover an appended turn. LM Studio reports no cached-token count on either API; only timing shows a hit. The slow later turns in `TODO.md` therefore have another cause; the candidates are in T16.2.

## Sources added for these sections

| Short name | Paper | Status |
|---|---|---|
| MAST | [Cemri et al., Why Do Multi-Agent LLM Systems Fail?](https://arxiv.org/abs/2503.13657) | arXiv preprint; venue not named on page |
| SWE-Protégé | [2602.22124](https://arxiv.org/html/2602.22124v1) | Preprint |
| Three Roles, One Model | [2604.11465](https://arxiv.org/abs/2604.11465) | Preprint |
| AgentAsk survey | [2605.14892](https://arxiv.org/pdf/2605.14892) | Preprint |

## Competitive upgrades (2026-11-26)

Researched on 2026-11-26 (web research; repo citations spot-checked). No eval run yet. Tasks: M16 in [TASKS.md](TASKS.md). Every upgrade stays a hypothesis until its eval runs.

**Executive findings**

- **The default model family may get no prefix cache.** qwen3.5-4b is a hybrid recurrent model (`"architecture": "qwen35"`, `context_checkpoints: 32`; `crates/praxis-core/tests/fixtures/lmstudio/qwen3.5-4b/models.response.json:7,23`). llama.cpp forces full prompt reprocessing on Qwen3.5 even when a request only appends text ([#24714](https://github.com/ggml-org/llama.cpp/issues/24714), closed as stale; a maintainer called it "expected behaviour"), and `cache_reuse` is unsupported for hybrids ([#21383](https://github.com/ggml-org/llama.cpp/issues/21383)). The append-only prefix design may buy nothing on 4b. T15.7 only diffs request bytes against a fake server, so it would not catch this.
- **Praxis never sets per-request or per-model load options** beyond `context_length` (`crates/praxis-core/src/provider/admin.rs:124-131`). Not set: reasoning on/off (the 4b fixture offers off|on, default on, line 41), `flash_attention`, `eval_batch_size`, KV offload, MTP or draft models.
- **The best decode speed-up depends on the model.** On a 16 GB RTX 4080, MTP raised decode 24-67% but cut prefill 22-26% and shrank usable context from 80K to 10-40K. It was a net loss for the 35B MoE on 16 GB ([dev.to](https://dev.to/rosgluk/qwen-36-27b-and-35b-mtp-vs-standard-on-16gb-gpu-42jd)). This argues for a self-tuning profile built from evals, which no competitor has.
- **Biggest fixable failure: the small model stops early with a wrong fix.** 4b seeded-bug-duration 0/3, several gemma tasks (`README.md:146`). The current check nudge only asks (`agent/mod.rs:1041`). A harness-run check command (Aider `--auto-test`) is cheap and adds only tail tokens.
- **Claude Code compatibility gap.** Only PreToolUse hooks run; other events are skipped with a warning (`hooks.rs:68-70`). Codex "Event Hooks" request has 525 👍 ([#2109](https://github.com/openai/codex/issues/2109)).
- **Undo can beat Claude Code.** Praxis undo skips Bash effects (`tools/checkpoint.rs:16`). Claude Code's docs say it does not track Bash-only changes or subagent edits either ([docs](https://code.claude.com/docs/en/checkpointing)). Codex "/undo back" request has 507 👍 ([#9203](https://github.com/openai/codex/issues/9203)).
- **Measurement is the bottleneck.** 13-14 tasks × 3 runs (39 runs per model) cannot detect gains much under about 15 points.
- **First-run setup loses local users.** LM Studio's 4k default context ([guide](https://dev.to/jovan_chan_9500711396d4e6/continuedev-lm-studio-2026-setup-guide-the-context-window-dial-you-must-set-before-loading-29lb)). OpenCode "auto-discover models" request has 250 👍 ([#6231](https://github.com/anomalyco/opencode/issues/6231)). Cline "use Claude" upsell for local models has 58 👍 ([#5915](https://github.com/cline/cline/issues/5915)).

**Ranked recommendations**

Tasks: M16 in [TASKS.md](TASKS.md). Effort: S, M, L as the research gave them.

| ID | Upgrade | Evidence | Expected gain / cost |
|---|---|---|---|
| R1 | **Hybrid-model cache rescue** (perf). Extend T15.7 to a real server: (a) measure turn-2 TTFT on qwen3.5-4b vs gemma (non-hybrid control); (b) try #24714's workaround: earlier turns as separate messages, assistant turn sent back byte-identical (`context/prefix.rs`, `strip_thinking` in `agent/profile.rs`); (c) LM Studio stateful `/api/v1/chat` with `previous_response_id` ([docs](https://lmstudio.ai/docs/developer/rest/chat)) as optional provider path; (d) parallel 1 vs 4 (fixture line 21), slot choice may land cold (unverified) | #24714, #21383, fixture, TODO.md | Full reprocess per turn → tail only; size unmeasured. Effort M (c is L). No new dep |
| R2 | **`praxis tune` self-tuning per-model profile** (perf, differentiator). Sweeps reasoning off/on, `flash_attention`, `eval_batch_size`, `offload_kv_cache_to_gpu` ([docs](https://lmstudio.ai/docs/developer/rest/load)), MTP/draft, context, temperature, `constrained_retry`; writes the winning `[profiles."X"]` with eval evidence | MTP sign flips by model and VRAM ([dev.to](https://dev.to/rosgluk/qwen-36-27b-and-35b-mtp-vs-standard-on-16gb-gpu-42jd)); harness settings move scores a lot ([2604.00362](https://arxiv.org/pdf/2604.00362)); ACE +10.6% from context adapted on execution feedback ([2510.04618](https://arxiv.org/abs/2510.04618), ICLR 2026) | Each sweep point is a reload (minutes). Effort L; needs R7 |
| R3 | **Executable done-gate** (perf). After edits and before `end_turn`, run a check command and append failing output (max 2 rounds). Command from `[agent] check`, the AGENTS.md Commands table, or detection; runs in the Landlock Bash sandbox. Replaces the ask-only nudge (`agent/mod.rs:1041`) | Aider [auto-test](https://aider.chat/docs/usage/lint-test.html); 4b failures (`README.md:146`). Hypothesis: seeded-bug-duration on 4b 0/3 → at least 2/3 | Tail only; wall time up by the test run. Effort S-M |
| R4 | **Full Claude Code hook events** (usability, compat). PostToolUse, Stop/SubagentStop (decision: block continues), UserPromptSubmit, SessionStart, Notification; remove the skip at `hooks.rs:68` | ADR 0007; Codex [#2109](https://github.com/openai/codex/issues/2109) (525 👍) | Zero cost when unconfigured. Effort M |
| R5 | **Reasoning control per step** (perf). Profile `reasoning = auto\|on\|off`; auto on for the first reply of a turn and after a failed tool result | Fixture off\|on (line 41); native API `reasoning` field ([docs](https://lmstudio.ai/docs/developer/rest/chat)); OpenAI-compatible endpoint support unverified; LM Studio 0.4.6 rejected it for 4B in one report ([#1990](https://github.com/lmstudio-ai/lmstudio-bug-tracker/issues/1990), unverified) | Hypothesis: 4b wall time -20%, no success loss; cache tail-only if the template changes only the generation suffix (unverified). Effort S |
| R6 | **Workspace undo covering Bash and subagents** (usability; beats Claude Code). Snapshot the tracked and untracked tree into a private ref with a throwaway index before mutating Bash calls and subagent runs; `/undo` and `/rewind` restore | `checkpoint.rs:16`; [Claude Code docs](https://code.claude.com/docs/en/checkpointing); Codex [#9203](https://github.com/openai/codex/issues/9203) (507 👍) | One hash pass per mutating Bash call; ignored files not covered. Effort M |
| R7 | **Eval statistics and a harder task set** (enabler). Paired A/B on the same seeds, Wilson 95% CIs, sign test; per-request prefill (TTFT, `first_token_ms` at `eval.rs:614`) vs decode tok/s and cache-miss count; 10-20 multi-file tasks in larger repos; optional Aider-polyglot subset (licence check) | 39 runs gives CIs of about ±15 points; M2 repo-map test inconclusive on tiny repos (`DONE.md:657`) | No dep. Effort M |
| R8 | **Guided setup and `praxis doctor`** (intuitiveness). Checks Landlock, LM Studio server, RAM/VRAM headroom; lists models with a fit estimate (`lms load --estimate-only` if on PATH, [changelog](https://lmstudio.ai/docs/developer/api-changelog) 0.3.27; else `size_bytes`); proposes model, context and reasoning; writes config; VS Code first-run walkthrough over ACP | OpenCode [#6231](https://github.com/anomalyco/opencode/issues/6231) (250 👍); Goose #4197 (no link in the research); LM Studio 4k trap | Effort S-M |
| R9 | **Latency and cache transparency** (usability, differentiator). Footer estimates the wait ("prefill ~18k tok ≈ 14 s") and shows cache hit or miss from TTFT ÷ measured prefill rate, with the likely cause. Extends T15.4; core sends `_meta.praxis.timing` | `TODO.md` complaints; presence indicators ([2502.18658](https://arxiv.org/abs/2502.18658)) | Effort S |
| R10 | **Prefix prewarm** (perf). On session open, after a model swap back from a subagent, and after `/compact`, send the stable prefix with `max_tokens` 1 while the user types | [2601.06007](https://arxiv.org/html/2601.06007v2): system-prompt caching gives the most consistent latency benefit. Hypothesis: first-turn TTFT -50% or more for 8k+ prefixes; on hybrids only if a checkpoint lands at the prefix end (unverified; R1 decides) | Effort S |
| R11 | **MTP and draft-model decode for large models** (perf). Profile `draft_model` and MTP at load | LM Studio [v0.3.10](https://lmstudio.ai/blog/lmstudio-v0.3.10) ("up to 1.5-3x"); REST load acceptance of `speculative_draft_*` unverified. 1.5-2.07× generation on Qwen3.6-27B MTP, RTX 3090 ([post](https://jeanfbrito.github.io/posts/mtp-qwen3.6-27b-llama-cpp/)); prefill -22-26% and context loss on 16 GB (dev.to) | Gain only where decode dominates. Effort S once R2 exists |
| R12 | **Verifier-gated sequential retry** (perf). When R3's gate still fails after 2 rounds, restore the turn checkpoint and re-run with a new seed and a short failure note, up to k=2 | SWE-ZERO/HERO Best@K up to +7.9% for small models ([2604.01496](https://arxiv.org/pdf/2604.01496)); SWE-World TTS@8 55.0→68.2 ([2602.03419](https://arxiv.org/pdf/2602.03419)). Both server-scale; one-GPU gain unverified | Hypothesis: +1-2 tasks of 13 on 4b at 2× wall time or less, on failing tasks only. Effort M; depends on R3, R6 |
| R13 | **`/btw` side question** (usability). Answers from current context, no tools, never added to history; separate slot (parallel 2 or more) so the main cache is untouched | OpenCode [#16992](https://github.com/anomalyco/opencode/issues/16992) (214 👍) citing Claude Code `/btw` | Cold slot means a full prefill. Effort S |
| R14 | **Semantic code search via an LM Studio embedding model** (perf; revisits a Won't-have). Background index over `/v1/embeddings`; Search tool returns ranked spans | [2610.33958](https://arxiv.org/abs/2610.33958): 9 open models, 170k episodes. Tools raised localisation Acc@10 +0.06-0.10 for 14B and below, mostly from the embedding index; placebo tools hurt; a 4B model acts on a shown answer only 24% of the time. Modest | VRAM cost unverified. Effort L; owner must lift the Won't-have |
| R15 | **Post-edit diagnostics outside VS Code** (usability). ACP and CLI: after Edit or Write, run the profile's lint command on the touched file and append errors | Codex LSP request [#8745](https://github.com/openai/codex/issues/8745) (516 👍); no controlled success evidence for LSP feedback ([2510.22907](https://arxiv.org/abs/2510.22907), theory only), so success gain unverified | Tail only. Effort S |

**Already strong** (keep; each is a Praxis feature, cited where the report did)

- Small-model repair in code: per-model parsers, JSON repair, schema validation, constrained `json_schema` retry (`agent/recovery.rs`, `provider/chat.rs:155-158`), loop detection. Fair rerun on qwen3.5-4b: 20/39 vs OpenCode 16/39, 37.7 s vs 59.2 s mean wall (`README.md:138-141`, `docs/baseline.md`). OpenCode looped about 170 tool calls into the 900 s limit on 4b.
- Context safety: reads the real loaded context and loads with the requested one, refusing a smaller load (`provider/admin.rs:124-149`); LM Studio HTTP-200 overflow detected (ADR 0002).
- Prompt-cache-aware design: append-only prefix, rare batched masking, capped tool output spooled to a file (`context/prefix.rs`, `context/compaction.rs`, `context/budget.rs:102`). Pending R1 for hybrids.
- Small tool surface: 6 built-ins plus Agent, with an indexed (deferred-schema) MCP mode. Matches [Less is More](https://arxiv.org/html/2411.15399v1) and [Tool-DC](https://arxiv.org/html/2603.11495v1). Edit search/replace with tolerant matching matches [Diff-XYZ](https://arxiv.org/abs/2510.12487).
- Safety in code: Landlock no-network sandbox, hard denials for secrets, MCP tool pinning, trust gate, two injection evals. Covers Codex "exclude sensitive files" request ([#2847](https://github.com/openai/codex/issues/2847), 474 👍).
- Claude Code drop-in: AGENTS.md and CLAUDE.md with lazy index lines, plugins, skills, agents, settings. Claude Code AGENTS.md request has 5,197 👍 ([#6235](https://github.com/anthropics/claude-code/issues/6235)).
- Plan mode, `/undo` and `/rewind`, resume, queued prompts, turn-end notification, RAM/VRAM and context meter, ACP server usable from Zed (Crush ACP request has 82 👍, [#990](https://github.com/charmbracelet/crush/issues/990)).
- Public eval board against a competitor with proven checks (`./scripts/prove-evals`); fully Rust and wasm VS Code extension with no telemetry.

**Rejected**

- Parallel best-of-n (n>1) on one GPU: slots split throughput and a cold slot pays full prefill; `n` support unverified. R12's sequential version keeps the cache.
- Small-plans, big-reviews on every turn: each swap is a full reload on 16 GB (ADR 0005); already opt-in as T15.14.
- Prompt compression (LLMLingua): lowers success on code and breaks Edit exact matching (Token reduction above).
- KV-cache quantisation by default: can degrade quality (dev.to). Leave to R2 per model; REST load reportedly rejects KV quant fields (unverified).
- Proactive or background suggestions: keep the only GPU busy (USER_STORIES Won't-have).
- Node/TypeScript LSP client or webview framework: violates ADR 0001. R15 uses CLI linters.
- Ollama or llama-server backends: contradict ADR 0004 and the Won't-have.
- `tool_choice` "required": small models cannot end a turn, which loops.
- Telemetry-based tuning: conflicts with the purpose. R2 learns from local evals only.

**Unverified points to check first**

- Whether the OpenAI-compatible endpoint accepts `reasoning` or `reasoning_effort` for qwen3.5 (R5).
- Whether REST load accepts `speculative_draft_*` and `parallel` (R11, R1d).
- Whether stateful `/api/v1/chat` keeps KV or recurrent state (R1c).
- Whether parallel 4 splits context per slot or picks cold slots (R1d).
- VRAM cost of an embedding model (R14).
- Whether the chat template's thinking toggle only changes the generation suffix (R5, R10).

## Sources

Status is as listed on each paper's page on 2026-11-06.

| Short name | Paper | Status |
|---|---|---|
| Complexity Trap | [Lindenbauer et al., The Complexity Trap](https://arxiv.org/abs/2508.21433) | NeurIPS 2025 workshop (DL4C) |
| Hidden Costs of Forgetting | [Vallecillos-Ruiz et al.](https://arxiv.org/html/2610.35496) | Preprint |
| AgentDiet | [Xiao et al., Reducing Cost of LLM Agents with Trajectory Reduction](https://arxiv.org/abs/2509.23586) | Accepted, FSE 2026 |
| CORVUS | [Zheng et al.](https://arxiv.org/abs/2607.22711) | Preprint |
| CoACT | [Chen et al.](https://arxiv.org/html/2607.02911v1) | Preprint |
| AttnCompress | [Zeng et al.](https://arxiv.org/abs/2609.08318) | Accepted, ISSTA 2026 |
| Don't Break the Cache | [Lumer et al.](https://arxiv.org/abs/2601.06007) | Preprint |
| RAG-MCP | [Gan & Sun](https://arxiv.org/abs/2505.03275) | Preprint |
| Diff-XYZ | [Glukhov et al.](https://arxiv.org/abs/2510.12487) | Preprint |
| Constrained decoding | [Chavan](https://arxiv.org/abs/2609.23742) | Preprint |
| DocString compression | [Yang et al., Less is More](https://arxiv.org/abs/2410.22793) | TOSEM, per the page's comments |
| Minification | [Hrubec & Cito](https://arxiv.org/html/2606.01326v1) | Preprint |
| IFFC | [Taheri et al.](https://arxiv.org/abs/2608.22472) | Preprint |
| Kumar et al. | [Why AI Agents Still Need You](https://arxiv.org/abs/2506.12347) | Accepted, ASE 2025 (19 developers, 33 issues) |
| Heander et al. | [Trust-Calibrated Code Review](https://arxiv.org/abs/2606.01969) | Submitted, ESEM SEIP 2026 (17 practitioners, 43 surveyed) |
| Khalid et al. | [(Don't) Trust, but (Don't) Verify](https://arxiv.org/abs/2609.21020) | To appear, IEEE S&P 2027 (100 participants) |
| Perry et al. | [Do Users Write More Insecure Code with AI Assistants?](https://arxiv.org/abs/2211.03622) | ACM CCS 2023, per search results (47 participants) |
| METR | [Early-2025 study](https://metr.org/blog/2025-07-10-early-2025-ai-experienced-os-dev-study/), [2026 update](https://metr.org/blog/2026-02-24-uplift-update/), [risk report](https://metr.org/blog/2026-05-19-frontier-risk-report/) | Research organisation (16 developers, 246 tasks in 2025) |
| Chen et al. | [Need Help?](https://arxiv.org/abs/2410.04596) | CHI 2025 (65 participants) |
| Pu et al. | [Assistance or Disruption?](https://arxiv.org/abs/2502.18658) | ACM, 2025; venue not confirmed (18 participants) |
| Wang et al. | [Humans are Missing from AI Coding Agent Research](https://arxiv.org/abs/2608.12355) | Position paper |
| Shaikh & Montaruli | [MCP Tool Poisoning in Agentic AI Frameworks](https://arxiv.org/html/2611.03555v1) | Prepared for AISec 2026 |
| Huang et al. | [Are AI-assisted Development Tools Immune to Prompt Injection?](https://arxiv.org/html/2603.21642v1) | Preprint |
| LM Studio | [Structured output](https://lmstudio.ai/docs/developer/openai-compat/structured-output), [tool use](https://lmstudio.ai/docs/developer/openai-compat/tools) | Vendor docs |

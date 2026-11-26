# Tasks

The ordered work list of **open** tasks and the source of truth for status; finished tasks and milestones are in [tasks/DONE.md](tasks/DONE.md). Workflow is in [AGENTS.md](../AGENTS.md); `§` refers to [SPEC.md](SPEC.md).

> [!IMPORTANT]
> Take the first unchecked task whose dependencies are done. Each task is one branch of about 400 lines, merged locally; split it if it grows. "Done when" names the check that proves it, so write that check first. `HUMAN` means stop and get a person's input or decision. Tasks marked *Should* or *Could* can be cut if the owner chooses ([priorities](USER_STORIES.md)); unmarked tasks are Must or enabling work.

| | Milestone | Tasks | Goal |
|---|---|---|---|
| **M0** | [Prove the premise, answer the unknowns](tasks/DONE.md#m0-prove-the-premise-answer-the-unknowns) | 7 | Prove the premise and answer the unknowns before any real code. |
| **M1** | [A working terminal agent](tasks/DONE.md#m1-a-working-terminal-agent) | 8 | A terminal agent that fixes a seeded bug end to end. |
| **M2** | [Reliability on local models](#m2-reliability-on-local-models) | 13 | The core of the project: measurably better results on local models. |
| **M3** | [Config, sessions, safety](tasks/DONE.md#m3-config-sessions-safety) | 8 | A hostile repository can't do anything without approval. |
| **M4** | [MCP client](#m4-mcp-client) | 6 | Real MCP servers work, even on small context windows. |
| **M5** | [VS Code](#m5-vs-code) | 12 | Fix, review and accept without leaving the editor. |
| **M6** | [Plugins](tasks/DONE.md#m6-plugins) | 7 | An unmodified Claude Code plugin works. |
| **M7** | [First release](#m7-first-release) | 6 | Packaged, documented and measured. |
| **M8** | [Anthropic backend and per-agent models](#m8-anthropic-backend-and-per-agent-models) | 8 | A Claude model runs the same loop, and each agent can use its own model. |
| **M9** | [Markdown sources](tasks/DONE.md#m9-markdown-sources) | 8 | A repository set up for Claude Code works unchanged: memory files, rules, skills, commands and agents. |
| **M10** | [Beta 1 feedback](tasks/DONE.md#m10-beta-1-feedback) | 13 | Fix what Beta 1 users hit first: chat history, fewer prompts, plugin commands, subagent activity. |
| **M11** | [Beta 1.3.0: community requests](#m11-beta-130-community-requests) | 8 | Ship the most-wanted features of other agents that fit a local, single-GPU harness. |
| **M13** | [Beta 1.4.0: harness fixes](tasks/DONE.md#m13-beta-140-harness-fixes-from-the-performance-notes) | 12 | Fix the harness faults behind the gap to OpenCode, proven by fake-server tests. |
| **M15** | [Beta 2.4: modern panel and harness upgrades](#m15-beta-24-modern-panel-and-harness-upgrades) | 15 | A panel that looks native and modern, proven by screenshots, and the open TODO research turned into eval-gated tasks. |
| **M16** | [Proposed: competitive upgrades](#m16-proposed-competitive-upgrades) | 15 | Beat other agents on local-model speed and success, first-run setup and trust, from the 2026-11-26 research. |

146 tasks in total. In the graphs, blue tasks are for agents, amber tasks with a heavy border need a person, and grey dashed links come from other milestones.

---
## M2: Reliability on local models

> The core of the project: measurably better results on local models.

```mermaid
flowchart LR
    T2_1["T2.1<br/>Eval runner"]
    T2_2["T2.2<br/>Tool-call recovery"]
    T2_3["T2.3<br/>Model profiles"]
    T2_4["T2.4<br/>Token budget and output truncation"]
    T2_5["T2.5<br/>Stable prefix"]
    T2_6["T2.6<br/>Compaction"]
    T2_7["T2.7<br/>Loop detection"]
    T2_8["T2.8<br/>Repo map"]
    T2_9["T2.9<br/>M2 checkpoint"]
    T0_4(["T0.4"])
    T1_7(["T1.7"])
    T1_9(["T1.9"])
    T1_9 -.-> T2_1
    T0_4 -.-> T2_1
    T1_7 -.-> T2_2
    T2_2 --> T2_3
    T1_7 -.-> T2_4
    T2_4 --> T2_5
    T2_5 --> T2_6
    T1_7 -.-> T2_7
    T2_4 --> T2_8
    T2_1 --> T2_9
    T2_2 --> T2_9
    T2_3 --> T2_9
    T2_4 --> T2_9
    T2_5 --> T2_9
    T2_6 --> T2_9
    T2_10["T2.10<br/>Repeat reads and stale files"]
    T2_11["T2.11<br/>Output filters"]
    T2_12["T2.12<br/>Constrained retry"]
    T0_3(["T0.3"])
    T2_13["T2.13<br/>System prompt contract"]
    T2_4 --> T2_10
    T2_4 --> T2_11
    T2_2 --> T2_12
    T0_3 -.-> T2_12
    T1_9 -.-> T2_13
    T2_14["T2.14<br/>Vendor presets"]
    T2_15["T2.15<br/>Profile show and set"]
    T2_16["T2.16<br/>Agent sampling layer"]
    T2_3 --> T2_14
    T2_14 --> T2_15
    T2_14 --> T2_16

    classDef task fill:#dbeafe,stroke:#2563eb,color:#1e3a8a
    classDef human fill:#fef3c7,stroke:#d97706,color:#78350f,stroke-width:3px
    classDef other fill:#f3f4f6,stroke:#6b7280,color:#111827
    class T2_1,T2_2,T2_3,T2_4,T2_5,T2_6,T2_7,T2_8 task
    class T2_9 human
    class T0_4,T1_7,T1_9 other
    class T2_10,T2_11,T2_12,T2_13,T2_14,T2_15,T2_16 task
    class T0_3 other
```

- [ ] **T2.16 Agent sampling layer** (§5.5) · *Should*
  - **Needs:** T2.14.
  - **Done when:** a built-in, model-independent sampling override over the vendor preset (for example a temperature cap) is kept only if a targeted 3-run eval (T14.5) on both chosen models, or the 1.0 board, shows higher success with no worse wall time than the vendor preset alone; otherwise the result is recorded and the task closed.

---

## M4: MCP client

> Real MCP servers work, even on small context windows.

```mermaid
flowchart LR
    T4_1["T4.1<br/>stdio client"]
    T4_2["T4.2<br/>Streamable HTTP and .mcp.json"]
    T4_3["T4.3<br/>Permissions, budgets, failures"]
    T4_4["T4.4<br/>Indexed tool mode"]
    T4_5["T4.5<br/>Real server check and resources"]
    T2_5(["T2.5"])
    T3_4(["T3.4"])
    T3_4 -.-> T4_1
    T4_1 --> T4_2
    T4_1 --> T4_3
    T4_3 --> T4_4
    T2_5 -.-> T4_4
    T4_4 --> T4_5
    T4_6["T4.6<br/>Pin MCP tool definitions"]
    T4_1 --> T4_6

    T4_6 --> T4_5
    T4_7["T4.7<br/>Session MCP toggles"]
    T4_8["T4.8<br/>MCP sidebar view"]
    T4_9["T4.9<br/>LM Studio mcp.json"]
    T4_3 --> T4_7
    T4_7 --> T4_8
    T4_6 --> T4_9

    classDef task fill:#dbeafe,stroke:#2563eb,color:#1e3a8a
    classDef human fill:#fef3c7,stroke:#d97706,color:#78350f,stroke-width:3px
    classDef other fill:#f3f4f6,stroke:#6b7280,color:#111827
    class T4_1,T4_2,T4_3,T4_4,T4_5 task
    class T2_5,T3_4 other
    class T4_6,T4_7,T4_8,T4_9 task
```

- [ ] **T4.5 Real server check and resources**
  - **Needs:** T4.4, T4.6.
  - **Done when:** real filesystem, git and browser MCP servers work on a small-window model, with eval scores no worse than without them. Resources and prompts are added.
  - **Progress (2026-11-13):** real `mcp-server-filesystem`, `mcp-server-git` and `playwright-mcp` (pinned, see docs/MCP_SERVERS.md) pass `tests/mcp_real.rs` (ignored by default). qwen3.5-4b ran a prompt through all three end to end at 32k context. Resources and prompts are exposed as tools. Open: the eval board with and without these servers, which needs MCP wiring in `xtask eval` inside bwrap.
  - **Status:** resources and prompts are done, with fixture tests (`resources_and_prompts_are_tools`). Still open for a human: the real filesystem, git and browser servers (they need npm and network) and the eval comparison on a small-window model. Left unticked until both are done.

- [ ] **T4.8 MCP sidebar view** (§12)
  - **Needs:** T4.7.
  - **Progress (2026-11-15):** the view is in `praxis-vscode` (`mcp.rs` parsing, `praxis.mcp` in package.json, checkbox toggles, refresh on session ready and after a toggle). Parsing and request shapes are unit-tested. Open: not yet run in VS Code, and the server side of T4.7 (`_praxis/mcp_servers` answering `tools` as names or `{name}` objects) is not verified. Left unticked until both are done.
  - **Done when:** VS Code has an "MCP Servers" tree view beside Sessions listing each server with status, source and tool count, with an on/off toggle per server (keyboard reachable) calling `_praxis/set_mcp_enabled`; expanding a server lists its tools. Refreshes when the session changes.

---

## M5: VS Code

> Fix, review and accept without leaving the editor.

```mermaid
flowchart TB
    T5_1["T5.1<br/>praxis acp"]
    T5_2["T5.2<br/>Extension core"]
    T5_3["T5.3<br/>Webview chat"]
    T5_4["T5.4<br/>Diff review"]
    T5_5["T5.5<br/>Editor context"]
    T5_6["T5.6<br/>Packaging and Zed check"]
    T0_5(["T0.5"])
    T0_6(["T0.6"])
    T3_2(["T3.2"])
    T3_7(["T3.7"])
    T3_2 -.-> T5_1
    T3_7 -.-> T5_1
    T0_5 -.-> T5_1
    T5_1 --> T5_2
    T0_6 -.-> T5_2
    T5_2 --> T5_3
    T5_3 --> T5_4
    T5_3 --> T5_5
    T5_4 --> T5_6
    T5_7["T5.7<br/>Turn summary"]
    T5_8["T5.8<br/>Change-set review and risk labels"]
    T3_8(["T3.8"])
    T5_9["T5.9<br/>Plan-first flow"]
    T5_3 --> T5_7
    T5_4 --> T5_8
    T3_8 -.-> T5_8
    T5_3 --> T5_9
    T3_2 -.-> T5_9
    T5_10["T5.10<br/>Session index"]
    T5_11["T5.11<br/>ACP session/list"]
    T5_12["T5.12<br/>Sessions sidebar"]
    T3_7 -.-> T5_10
    T5_10 --> T5_11
    T5_1 --> T5_11
    T5_11 --> T5_12
    T5_3 --> T5_12
    T5_13["T5.13<br/>Config split documented"]
    T5_14["T5.14<br/>Session controls"]
    T5_15["T5.15<br/>VS Code settings"]
    T5_16["T5.16<br/>plugin list --json"]
    T5_17["T5.17<br/>Plugins tree view"]
    T6_6(["T6.6"])
    T5_3 --> T5_14
    T5_2 --> T5_15
    T6_6 -.-> T5_16
    T5_16 --> T5_17

    classDef task fill:#dbeafe,stroke:#2563eb,color:#1e3a8a
    classDef human fill:#fef3c7,stroke:#d97706,color:#78350f,stroke-width:3px
    classDef other fill:#f3f4f6,stroke:#6b7280,color:#111827
    class T5_1,T5_2,T5_3,T5_4,T5_5,T5_6 task
    class T0_5,T0_6,T3_2,T3_7 other
    class T5_7,T5_8,T5_9,T5_10,T5_11,T5_12 task
    class T5_13,T5_14,T5_15,T5_16,T5_17 task
    class T6_6 other
    class T3_8 other
```

- [ ] **T5.3 Webview chat** (§11)
  - **Needs:** T5.2.
  - **Do:** streaming, stop button, status line, collapsed tool output, permissions, safe markdown, CSP, accessibility (§11).
  - **Done when:** native tests confirm `<script>` and `javascript:` links in model text render inert; the checklist's keyboard-only pass succeeds; and the busy indicator shows while a turn runs.

- [ ] **T5.6 Packaging and Zed check**
  - **Needs:** T5.4.
  - **Done when:** `cargo xtask vsix` output installs on a clean profile with no network; a full fix-review-accept cycle passes offline; and `praxis acp` works in Zed with no code changes, if Zed is available. Say so if it wasn't tested.

---

## M7: First release

> Packaged, documented and measured.

```mermaid
flowchart LR
    T7_1["T7.1<br/>Docs and threat model"]
    T7_2["T7.2<br/>Performance check"]
    T7_4["T7.4<br/>Release"]
    M0_M6(["M0-M6"])
    T5_6(["T5.6"])
    M0_M6 -.-> T7_1
    T5_6 -.-> T7_2
    T7_1 --> T7_4
    T7_2 --> T7_4
    T7_5["T7.5<br/>Timed real-use trial"]
    T5_6 -.-> T7_5
    T7_6["T7.6<br/>Co-author line"]
    T7_6 --> T7_4

    classDef task fill:#dbeafe,stroke:#2563eb,color:#1e3a8a
    classDef human fill:#fef3c7,stroke:#d97706,color:#78350f,stroke-width:3px
    classDef other fill:#f3f4f6,stroke:#6b7280,color:#111827
    class T7_1,T7_2 task
    class T7_4 human
    class M0_M6,T5_6 other
    class T7_5 human
    class T7_6 human
```

- [ ] **T7.1 Docs and threat model**
  - **Needs:** M0-M6 (Must tasks are enough).
  - **Do:** README, config reference, tested-models table from the scoreboard, threat model covering unsandboxed hooks and MCP servers, the UDP limit, and approved `Bash` commands being able to write to `.git/hooks`.
  - **Done when:** a fresh user following the README alone reaches a working session; a person or fresh agent confirms this.

- [ ] **T7.2 Performance check** (§2)
  - **Needs:** T5.6.
  - **Done when:** every target is measured and reported. Investigate misses and update the targets with evidence. Don't use `unsafe` to hit them.
  - **Also measure:** the sessions sidebar's refresh, which starts a fresh `praxis acp` child each time (T5.12). If startup is noticeable, keep one listing child alive and resend `session/list`.

- [ ] **T7.4 Release** `HUMAN` approves
  - **Name:** `praxis` (owner, 2026-11-12; Marx's unity of thought and action). Renamed from `harness` on 2026-11-13.
  - **Needs:** T7.1, T7.2, T7.6.
  - **Done when:** binaries and `.vsix` are built, and §10 and the eval scoreboard pass on the release build. Publishing happens only with explicit approval. The full 3-run eval board on both chosen models is the 1.0 gate (T14.6).

- [ ] **T7.5 Timed real-use trial** `HUMAN` · *Could*
  - **Needs:** T5.6.
  - **Done when:** real tasks done with and without the praxis are timed, and results are recorded along with their small sample size. Perception isn't used as evidence.

- [ ] **T7.6 Co-author line in commits** `HUMAN` picks the identity and mechanism
  - **Why:** commits Praxis makes for a user should say so with a `Co-Authored-By:` trailer (owner, 2026-11-14), held until the first full release.
  - **Needs:** none.
  - **Done when:** a commit the agent makes ends with the agreed trailer, a setting turns it off, and a test checks both.
  - **Decision:** deferred to 1.0; identity picked then (owner, 2026-11-16).

---

## M8: Anthropic backend and per-agent models

> A Claude model runs the same loop, and each agent can use its own model ([ADR 0004](adr/0004-anthropic-backend-and-per-agent-models.md)).
>
> **The Anthropic tasks (T8.1, T8.3, T8.4, T8.7) are on hold** by the owner's choice (2026-11-12). T8.6 and T8.8 don't need them.

```mermaid
flowchart LR
    T8_1["T8.1<br/>Record Anthropic fixtures"]
    T8_2["T8.2<br/>Backends and model references"]
    T8_3["T8.3<br/>Anthropic chat client"]
    T8_4["T8.4<br/>Anthropic in the agent loop"]
    T8_5["T8.5<br/>Cloud opt-in safety"]
    T8_6["T8.6<br/>Per-agent models"]
    T8_7["T8.7<br/>Anthropic scoreboard"]
    T8_8["T8.8<br/>Orchestrator workflow"]
    T8_9["T8.9<br/>Built-in general agent"]
    T2_1(["T2.1"])
    T2_5(["T2.5"])
    T3_1(["T3.1"])
    T3_5(["T3.5"])
    T6_5(["T6.5"])
    T8_9(["T8.9"])
    T6_5(["T6.5"])
    T3_1 -.-> T8_2
    T8_1 --> T8_3
    T8_2 --> T8_3
    T8_3 --> T8_4
    T2_5 -.-> T8_4
    T8_2 --> T8_5
    T3_5 -.-> T8_5
    T8_2 --> T8_6
    T6_5 -.-> T8_6
    T8_4 --> T8_7
    T2_1 -.-> T8_7
    T8_6 --> T8_8
    T6_5 -.-> T8_9

    classDef task fill:#dbeafe,stroke:#2563eb,color:#1e3a8a
    classDef human fill:#fef3c7,stroke:#d97706,color:#78350f,stroke-width:3px
    classDef other fill:#f3f4f6,stroke:#6b7280,color:#111827
    class T8_2,T8_3,T8_4,T8_5,T8_6,T8_8,T8_9 task
    class T8_1,T8_7 human
    class T2_1,T2_5,T3_1,T3_5,T6_5 other
```

- [ ] **T8.1 Record Anthropic fixtures** `HUMAN` provides a key (paid) (§5.6) · **On hold** (2026-11-12, owner's call)
  - **Done when:** `crates/praxis-core/tests/fixtures/anthropic/` holds recorded streams for a text reply, a reply with two `tool_use` blocks, adaptive thinking, a `max_tokens` stop, an SSE `error` event, a 401 and a 429 or 529, plus one `GET /v1/models/{id}` body. Each `UNVERIFIED` fact in §5.6 is confirmed or corrected.

- [ ] **T8.3 Anthropic chat client** (§5.6)
  - **Needs:** T8.1, T8.2.
  - **Done when:** against the T8.1 fixtures, text, thinking and `input_json_delta` pieces become the same `ChatChunk`s the loop already uses; usage fills `cached_tokens`; every recorded error maps to a distinct `ProviderError` with a fix; requests never send sampling fields or forced `tool_choice`; and the key never appears in logs or errors.

- [ ] **T8.4 Anthropic in the agent loop** (§4, §5.6, §7)
  - **Needs:** T8.3, T2.5.
  - **Done when:** a fake-server run fixes the seeded bug on an Anthropic model; text-call parsing and constrained retry stay off while validation stays on; thinking blocks are sent back unchanged; the stable-prefix test passes with `cache_control`; and the first-use notice is emitted once per session. Record whether masking (T2.6) breaks thinking, and choose append-only or dropping thinking in SPEC §7.

- [ ] **T8.7 Anthropic scoreboard** `HUMAN` approves the spend · *Could* · **On hold** with T8.1
  - **Needs:** T8.4, T2.1.
  - **Done when:** `cargo xtask eval --model anthropic/<id>` writes a scoreboard to `evals/results/` with the cost of the run, the task sandbox's only network path is to the Anthropic endpoint, and it is compared with the local models as a reference ceiling.

- [ ] **T8.8 Orchestrator workflow** ([ADR 0005](adr/0005-orchestrator-model-delegates-to-local-workers.md)) · *Should*
  - **Needs:** T8.6.
  - **Done when:** on the fake server, an orchestrator session delegates two steps to a worker on another model, and only the workers' reports enter its history; the same test passes with the orchestrator on `anthropic/` and on `lmstudio/`; a worker can't use a tool the session denies; and an eval run records success, wall time and model swaps for a local orchestrator with a local worker.
  - **Remains:** the `anthropic/` orchestrator run (blocked by T8.3); the built-in orchestrator profile (ADR 0005 consequences); eval runs in orchestrated mode (the runner records `model_swaps`, but no task sets a worker yet) and the live run the owner executes.

---

## M11: Beta 1.3.0: community requests

> The most-reacted open requests in other coding agents' issue trackers (Claude Code, Codex, OpenCode, Cline, Crush, Goose, Aider, Continue), surveyed 2026-11-14, filtered to what fits a local, single-GPU harness. Release `1.3.0-beta` also carries the open M5 task T5.8 (change-set review: Claude Code #33932, Codex #2998).
>
> **Left out:** a model that auto-approves actions (it runs inference on every action), parallel subagents (one GPU), long-running background processes (they conflict with the sandbox's process-group kill), and status lines, voice and PDF input (low value here). Already done elsewhere: AGENTS.md, hooks, the sandbox, chat management.

```mermaid
flowchart LR
    T11_1["T11.1<br/>Find in chat"]
    T11_2["T11.2<br/>Finish notification"]
    T11_3["T11.3<br/>Diagnostics after edits"]
    T11_4["T11.4<br/>Terminal diagnostics"]
    T11_5["T11.5<br/>Rewind chat and files"]
    T11_6["T11.6<br/>Neovim check"]
    T11_7["T11.7<br/>Publish eval results"]
    T11_8["T11.8<br/>Release 1.3.0-beta"]
    T5_5(["T5.5"])
    T5_6(["T5.6"])
    T5_8(["T5.8"])
    T3_8(["T3.8"])
    T10_1(["T10.1"])
    T2_10(["T2.10"])
    T2_11(["T2.11"])
    T5_5 -.-> T11_3
    T11_3 --> T11_4
    T3_8 -.-> T11_5
    T10_1 -.-> T11_5
    T5_6 -.-> T11_6
    T2_10 -.-> T11_7
    T2_11 -.-> T11_7
    T11_1 --> T11_8
    T11_2 --> T11_8
    T11_3 --> T11_8
    T11_5 --> T11_8
    T11_7 --> T11_8
    T5_8 -.-> T11_8

    classDef task fill:#dbeafe,stroke:#2563eb,color:#1e3a8a
    classDef human fill:#fef3c7,stroke:#d97706,color:#78350f,stroke-width:3px
    classDef other fill:#f3f4f6,stroke:#6b7280,color:#111827
    class T11_1,T11_2,T11_3,T11_5,T11_6 task
    class T11_4,T11_7,T11_8 human
    class T5_5,T5_6,T5_8,T3_8,T10_1,T2_10,T2_11 other
```

- [ ] ~~**T11.4 Diagnostics in the terminal**~~ `HUMAN` picks the approach (§3, §6) · *Could*
  - **Needs:** T11.3.
  - **Options:** a language-server client (a new dependency outside SPEC §3, so the owner must approve it); or a check command set in config (for example `cargo check --message-format short`), run through the `Bash` sandbox after edits, with no new dependency; or neither.
  - **Cut from 1.3.0-beta** by the owner (2026-11-14).
  - **Done when:** the chosen option gives CLI `Edit` results the same appended errors as T11.3, with a test on the fake server.

- [ ] **T11.6 Neovim over ACP** (§11) · *Could*
  - **Needs:** T5.6.
  - **Asked for:** Continue #917, Claude Code #1234.
  - **Done when:** `praxis acp` is tried from one Neovim ACP client (such as CodeCompanion) with no code changes, and the README lists the ACP clients actually tested. Say so if it wasn't tested.
  - **Status:** not tested; Neovim isn't installed on the dev machine. Cut from 1.3.0-beta as a *Could* task (2026-11-14).

## M14: Planned: owner TODO of 2026-11-15

> From the owner's `TODO.md`. Each task reuses something that already exists, so none needs a new dependency. Order: T14.1 and T14.2 are small and independent; T14.3 and T14.4 share the prompt round trip that T14.3 builds; T14.5 and T14.6 change only `xtask eval` and the release rule.

```mermaid
flowchart LR
    T14_1["T14.1<br/>Subagent colour names"]
    T14_2["T14.2<br/>Queued prompts"]
    T14_3["T14.3<br/>AskUser tool"]
    T14_4["T14.4<br/>Agent-written AGENTS file"]
    T14_5["T14.5<br/>Eval task filter"]
    T14_6["T14.6<br/>Full eval before 1.0"]
    T14_7["T14.7<br/>More waiting words"]
    T14_8["T14.8<br/>Agentic behaviour research"]
    T14_9["T14.9<br/>Git-first workflow"]
    T14_3 --> T14_4
    T14_5 --> T14_6
    T14_5 --> T14_8
    T14_10["T14.10<br/>Orchestrator-worker research"]
    T14_11["T14.11<br/>500 context overflow"]
    T14_12["T14.12<br/>VS Code keybindings"]
    T14_8 --> T14_9
    T14_8 --> T14_10
```

- [ ] **T14.2 Queued prompts** · *Should*
  - **Why:** `can_send` blocks input while a turn runs, so the user waits to type the next step.
  - **Needs:** none.
  - **Done when:** in the panel, sending while busy appends to a visible, removable queue; each queued prompt is sent as a normal `session/prompt` when the turn ends with `end_turn`, and the queue pauses (not drops) on cancel, error or a permission denial. The CLI reads queued lines from its existing terminal-reader channel the same way. UI unit tests for queue, remove and pause; no core change.
  - **Status:** panel side done on `feat/t14-2-queued-prompts` (queue in `praxis-vscode-ui/src/queue.rs`, tests pass). CLI part not done: it still needs the terminal-reader queue. Task left unticked until then.

- [ ] **T14.3 AskUser tool** · *Should*
  - **Why:** small models guess at unclear requests; a question with choices is cheaper than a wrong edit.
  - **Needs:** none. Built-in tool names are a compatibility surface, so use Claude Code's `AskUserQuestion` name and input shape (SPEC §6).
  - **Done when:** the tool takes 1–4 questions with 2–4 options, single or multi choice, plus free text; in ACP it reuses the permission-request round trip (spawned, never awaited in the handler, SPEC §11) and the panel shows a floating chooser with the recommended option first; the CLI shows a numbered list; piped runs return "no user available" so the model proceeds. The system prompt gets one line on when to ask. Fake-server tests for each frontend; a targeted eval (T14.5) or the 1.0 board must show no fall in success, since questions end the turn in evals.

- [ ] **T14.4 Agent-written AGENTS file** · *Could* · §10 question decided
  - **Decision:** diff approval on every agent-proposed edit to the user file; `/remember` appends one confirmed line; project files go through the trust store (owner, 2026-11-16).
  - **Why:** the agent should learn how the owner wants it to work and keep that across sessions, like `~/.claude/CLAUDE.md` does for Claude Code.
  - **Needs:** T14.3 (to confirm a rule before saving it).
  - **Done when:** the agent may propose an edit to the user file `~/.config/praxis/AGENTS.md` (already loaded as `Instructions from:`, SPEC §12) only through an approval prompt that shows the diff, never silently; a project file it writes stays unlabelled until approved by the existing trust store (T13.6). A `/remember` command appends one confirmed line. Tests that an unapproved write is refused and an approved one is labelled next session. Stop and ask before any path that lets model output become trusted instructions without a person.

- [x] **T14.8 Research: agentic behaviour for small models** · research
  - **Why:** M13 showed that most failures came from the harness, not from model ability. We need evidence on which behaviours (plan, then read, then edit, then test; asking when unsure; checking work) small models can be pushed into, and how.
  - **Needs:** T14.5, so each idea can be checked on a targeted task set.
  - **Done when:** `docs/RESEARCH.md` has a section that compares the published methods with what OpenCode and Claude Code do (prompt wording, nudges like T13.7, tool design, recovery), ranks them by expected gain against prefix and cache cost (SPEC §7) and no helper model, and turns the top 3 into tasks with eval hypotheses. No product code.
  - **Done (2026-11-26):** see RESEARCH.md §Agentic behaviour on small models (MAST figures and Claude Code / OpenCode details partly unverified).

- [x] **T14.10 Research: orchestrator and worker communication** · research
  - **Why:** only a worker's final report reaches the orchestrator (ADR 0005, T8.5). We have no evidence on what a brief or a report should hold so that small workers succeed and the orchestrator's context stays small.
  - **Needs:** T14.8 (same method and eval set).
  - **Done when:** a section in `docs/RESEARCH.md` compares the hand-off formats in use (a structured brief with goal, files and done check; a report schema; a worker asking the orchestrator a question; shared scratch files) by success, tokens and model swaps on one GPU, and turns the best one into a task with an eval hypothesis. No product code.
  - **Done (2026-11-26):** see RESEARCH.md §Orchestrator and worker hand-off (MAST figures and Claude Code / OpenCode details partly unverified).

- [ ] **T14.12 VS Code keybindings** · *Could* · later (owner, 2026-11-18)
  - **Why:** `editors/vscode/package.json` contributes no `keybindings`, so Open Chat and New Session need the command palette, and the only way to cancel a turn is the webview's Stop button.
  - **Needs:** none.
  - **Done when:** `package.json` binds `praxis.open` and `praxis.newSession`, and adds a `praxis.cancel` command (with a `when` clause for an active chat) that cancels the running turn like Stop. The chosen keys clash with no default VS Code binding. "Open Chat" keeps opening a new chat each time (owner, 2026-11-18). A manual check is added to `editors/vscode/CHECKLIST.md`.

## M15: Beta 2.4: modern panel and harness upgrades

> Planned 2026-11-26 from a full audit: `TODO.md`, the open tasks above, the T14.8/T14.10 research and screenshots of the panel. UI work is checked with `cargo xtask vscode-smoke --shots <dir>` (T15.1); harness work is gated by targeted evals (`cargo xtask eval --tasks`).
>
> **Already done, so not planned again** (the matching `TODO.md` lines can be ticked): lazy memory index files (2.1.0); the RAM/VRAM line no longer shrinks (2.1.0, now in the T15.1 footer); deferred tool schemas (M4 indexed tool mode); capped tool output with the full text spooled to a file (`context/budget.rs`); constrained tool calls through `json_schema` (T2.12, `provider/chat.rs`); tokens per task in eval results (`prompt_tokens_sent`, `xtask/src/eval.rs`); MCP server `instructions` in the prompt (`mcp.rs`); the sidebar's MCP approval leftovers (T15.1 branch).

```mermaid
flowchart LR
    T15_1["T15.1<br/>Modern panel + shots"]
    T15_2["T15.2<br/>Per-call diffs"]
    T15_3["T15.3<br/>Autoscroll fix"]
    T15_4["T15.4<br/>Turn summary row"]
    T15_5["T15.5<br/>Status bar + keys"]
    T15_6["T15.6<br/>Shots as release check"]
    T15_7["T15.7<br/>Prefix-cache audit"]
    T15_8["T15.8<br/>Nudge on repeat"]
    T15_9["T15.9<br/>Artifact-keeping compaction"]
    T15_10["T15.10<br/>Worker brief + report"]
    T15_11["T15.11<br/>MCP and plugin failures"]
    T15_12["T15.12<br/>Research into RESEARCH.md"]
    T15_13["T15.13<br/>Isolated self-check"]
    T15_14["T15.14<br/>Planner/executor routing"]
    T15_15["T15.15<br/>Background chats + dots"]
    T15_1 --> T15_3
    T15_1 --> T15_4
    T15_1 --> T15_6
    T15_12 --> T15_8
    T15_12 --> T15_9
    T15_12 --> T15_10
    T15_12 --> T15_13
    T15_10 --> T15_14

    classDef task fill:#dbeafe,stroke:#2563eb,color:#1e3a8a
    classDef human fill:#fef3c7,stroke:#d97706,color:#78350f,stroke-width:3px
    class T15_1,T15_15,T15_2,T15_3,T15_4,T15_5,T15_6,T15_7,T15_8,T15_9,T15_10,T15_12,T15_13 task
    class T15_11,T15_14 human
```

- [x] **T15.1 Modern chat panel and screenshot harness** (§11)
  - **Done (2026-11-26):** `vscode-smoke --shots <dir>` injects a showcase turn into the real webview and saves dark, light, diff-popup, command-menu, busy and 700px-wide screenshots. The panel got tool cards with status icons and an actions strip, a floating command menu, quiet picker pills, MCP status dots, an amber permission card, turn dividers, and a footer with a phase dot, a context meter and RAM/VRAM. Stop shows only during a turn; Rewind shows on hover or focus.

- [x] **T15.15 Background chats and sidebar status dots** (§11) · owner request 2026-11-26
  - **Why:** closing a chat while it generated killed the agent mid-turn. Like Claude Code, the turn should finish in the background, and the sidebar should show each session's state with a coloured dot.
  - **Needs:** none.
  - **Done when:** closing a chat during a turn keeps its `praxis acp` running and says so (with Stop), and the agent stops when the turn ends, with a notice whose Open chat button loads the session. A permission request while closed raises a notice. Reopening the running session from the sidebar reattaches a new tab to the same agent and replays what it showed; reopening an open session focuses it. Deleting a session always stops its agent. Sidebar rows show a green dot while running, blue while waiting for an answer, red after a failed turn. Native tests cover the turn tracking, transcript buffer, notices and dot rules; `vscode-smoke` closes a chat mid-turn and sees it finish and reopen.

- [ ] **T15.2 Per-call diffs and "Changes this turn"** (§11) · *Should*
  - **Why:** `TODO.md`: diffs show the whole conversation's change, not each call's. `open_before_diff` diffs against the state before the agent's first change, while `_meta.praxis.before` is already per call.
  - **Needs:** none.
  - **Done when:** Open diff on a file's second Edit shows only that Edit; at turn end the panel lists every changed file once (Bash changes from `git status`) with Open diff and Revert per file. Fake-server test in `praxis-vscode`; checked in a `--shots` image.

- [ ] **T15.3 Autoscroll stays pinned** (§11)
  - **Why:** `TODO.md`: the chat sometimes stops following the bottom. Reading `keep_bottom`, `next_follow` and the observers in `praxis-vscode-ui` found no root cause (2026-11-26), so this needs a trace.
  - **Needs:** T15.1.
  - **Done when:** a `vscode-smoke` step streams a long reply with tool cards opening and closing while the reader is at the bottom and asserts `scrollHeight - scrollTop - clientHeight <= 40` after each step. It fails first, then a pure rule in `view.rs` with a native test fixes it.

- [x] **T15.4 Turn summary row** (§11) · *Should*
  - **Why:** the "Turn ended: end_turn" divider shows a raw stop reason. Research (`TODO.md`) asks for time and speed per turn.
  - **Needs:** T15.1.
  - **Done when:** the divider reads, for example, "Done · 12.4 s · 3 tool calls · 41 tok/s", and "Stopped" or "Error: …" for other reasons. Wording comes from a `view.rs` function with native tests; tokens/s comes from the existing usage updates, or is left out when unknown.

- [ ] **T15.5 VS Code status-bar item and keybindings** (§11) · *Could* · absorbs T14.12
  - **Needs:** none.
  - **Done when:** a status-bar item shows the active chat's model, context % and state, and opens the chat on click. Keybindings and a `praxis.cancel` command follow T14.12's "Done when". A manual check is added to `CHECKLIST.md`.

- [ ] **T15.6 Screenshots as a release check** · *Could*
  - **Needs:** T15.1.
  - **Done when:** `--shots` also captures a high-contrast theme, and the live RAM/VRAM poll is paused so images are stable. `scripts/release` prints the shot directory to look at before `--publish`. No pixel diffing (fonts and timing make it flaky).

- [x] **T15.7 Prefix-cache audit** (§7) · perf
  - **Why:** `TODO.md`: large models seem to reprocess the whole chat after short exchanges. llama.cpp reuses only the longest common prefix, so any byte change early in the request costs a full reprocess.
  - **Done (2026-11-26):** `cargo xtask cache-audit` runs two user turns (reasoning, a Read call, a second prompt) through the real agent and a fake server, and checks that every request's messages extend the previous request's byte for byte. No divergence was found; reasoning is never sent back. The literal "first differing byte" rule always fires on a pure append (the JSON closes after `messages`), so the audit compares messages. Real-model timings are in [RESEARCH.md §Prompt cache on LM Studio](RESEARCH.md#prompt-cache-on-lm-studio-measured-2026-11-26).

- [ ] **T15.8 Measure the repeat nudge** (§7) · *Should* · eval-gated
  - **Why:** T14.8 idea 1, and the Wikipedia docs re-read loop (`TODO.md`). The nudge already exists (`REPEAT_NUDGE`, `agent/mod.rs:191`, injected at the tail), but no eval has shown its effect.
  - **Needs:** T15.12.
  - **Done when:** a targeted eval with the nudge on and off (paired runs, T16.1 statistics once available) reports 4b loop stops and success, and the Wikipedia loop is reproduced or ruled out with one real MCP run. Tune or cut the nudge from the numbers.

- [ ] **T15.9 Compaction that keeps artifacts** (§7) · *Should* · eval-gated
  - **Why:** T14.8 idea 2: after compaction, small models re-fetch paths and errors they had already seen.
  - **Needs:** T15.12.
  - **Done when:** the summary and the masked results keep file paths, error lines and IDs word for word (unit test on a fixture transcript), and large-file-catalog makes fewer re-reads after compaction in a targeted eval.

- [ ] **T15.10 Structured worker brief and harness-built report** (§7, ADR 0005) · *Should* · eval-gated
  - **Why:** T14.10 result: vague briefs and silent worker failures are the main hand-off faults.
  - **Needs:** T15.12.
  - **Done when:** `Agent` calls take goal, files, done-check and out-of-scope fields. The harness fills the report `{status, changed_files, checks_run, notes}` from the tool log, so a failed worker always reports `failed` or `blocked`. Fake-server tests; a delegated eval shows success at least as good as the free-text baseline and fewer orchestrator tokens.

- [ ] **T15.11 MCP and plugin failures** `HUMAN` (needs the owner's servers)
  - **Why:** `TODO.md`: `pdf-generator` and `plugin_rea_rea` show `failed` with 0 tools, and installing `https://github.com/morluto/rea.git` fails. Also, offline `praxis mcp list --json` reports `configured` where the sidebar shows connected, failed or disabled.
  - **Needs:** none.
  - **Done when:** each failure is reproduced with its stderr in the owner's setup, fixed or documented as the server's fault, and the offline list uses the sidebar's status words.

- [x] **T15.12 Move the T14.8 and T14.10 research into RESEARCH.md** · docs
  - **Why:** the results sit in `TODO.md`, which marks both done, while T14.8 and T14.10 above are still open.
  - **Needs:** none.
  - **Done when:** `docs/RESEARCH.md` has both sections, including the still-missing Claude Code and OpenCode prompt comparison and a check of the MAST numbers against the paper. T14.8 and T14.10 are ticked, and T15.8 to T15.10 cite it.
  - **Done (2026-11-26):** see RESEARCH.md §Agentic behaviour on small models, Orchestrator and worker hand-off, Claude Code and OpenCode prompt comparison (MAST figures and Claude Code / OpenCode details partly unverified).

- [ ] **T15.13 Isolated self-check pass** (§7) · *Could* · eval-gated
  - **Why:** T14.8 idea 3 ("Three Roles, One Model"): the same model reviews only the diff and the task, with no history.
  - **Needs:** T15.12.
  - **Done when:** an opt-in setting runs one check call before an edited turn ends. A targeted eval on seeded-bug-* shows a success gain with less than 30% extra wall time, or the task is cut with the numbers.

- [ ] **T15.14 Planner and executor routing** `HUMAN` picks the models · *Could*
  - **Why:** `TODO.md` item 6: a large model plans and reviews while a small one carries out the steps. Per-agent models exist (T8.6), but on one GPU each swap means a full reload.
  - **Needs:** T15.10.
  - **Done when:** the owner picks the model pair. A built-in agent definition routes planning to one and execution to the other, and an eval reports success, wall time and model swaps against one model alone.

## M16: Proposed: competitive upgrades

> From the competitive research of 2026-11-26 ([RESEARCH.md §Competitive upgrades](RESEARCH.md#competitive-upgrades-2026-11-26)): Claude Code, Codex, Cursor, Copilot, Cline, OpenCode, Aider, Goose, Continue, Zed, Crush and Amp, compared on performance, intuitiveness and usability within Praxis's limits (one GPU, Rust only, ACP, Claude Code compatibility). Owner's order (2026-11-26): T16.2 (slow later turns), then T16.4 (check gate), then T16.1 (statistics), because T16.1 gates every eval-gated task. Repo facts were spot-checked on 2026-11-26. No task needs a new crate except T16.14 (`HUMAN`).

```mermaid
flowchart LR
    T16_1["T16.1<br/>Eval statistics + harder tasks"]
    T16_2["T16.2<br/>What slows later turns"]
    T16_3["T16.3<br/>praxis tune"]
    T16_4["T16.4<br/>Executable done-gate"]
    T16_5["T16.5<br/>All Claude Code hook events"]
    T16_6["T16.6<br/>Reasoning per step"]
    T16_7["T16.7<br/>Undo covers Bash + subagents"]
    T16_8["T16.8<br/>Setup + doctor"]
    T16_9["T16.9<br/>Latency and cache badge"]
    T16_10["T16.10<br/>Prefix prewarm"]
    T16_11["T16.11<br/>MTP / draft decode"]
    T16_12["T16.12<br/>Verifier-gated retry"]
    T16_13["T16.13<br/>/btw side question"]
    T16_14["T16.14<br/>Semantic search"]
    T16_15["T16.15<br/>Post-edit lint"]
    T15_7(["T15.7"])
    T15_7 -.-> T16_2
    T16_1 --> T16_3
    T16_2 --> T16_10
    T16_2 --> T16_9
    T16_3 --> T16_11
    T16_4 --> T16_12
    T16_7 --> T16_12
    T16_4 --> T16_15
    T16_1 --> T16_14

    classDef task fill:#dbeafe,stroke:#2563eb,color:#1e3a8a
    classDef human fill:#fef3c7,stroke:#d97706,color:#78350f,stroke-width:3px
    classDef other fill:#f3f4f6,stroke:#6b7280,color:#111827
    class T16_1,T16_2,T16_3,T16_4,T16_5,T16_6,T16_7,T16_8,T16_9,T16_10,T16_11,T16_12,T16_13,T16_15 task
    class T16_14 human
    class T15_7 other
```

- [ ] **T16.1 Eval statistics and a harder task set** (§14) · enabler
  - **Why:** 13 tasks × 3 runs per model cannot detect gains under about 15 points, and the M2 repo-map test was inconclusive on tiny repos (`DONE.md:657`).
  - **Needs:** none.
  - **Done when:** `cargo xtask eval --compare a.json b.json` prints per-task deltas with Wilson 95% CIs and a sign test from paired runs. The board shows median prefill time (TTFT, `first_token_ms`) apart from decode tok/s, plus a cache-miss count. 10–20 new multi-file tasks on larger repos are added, each proven by `./scripts/prove-evals`.

- [ ] **T16.2 Find what makes later turns slow** (§7) · perf · measurements queued
  - **Why:** `TODO.md`: larger models seem to reload the whole conversation after short exchanges. The research's suspect, no prompt cache on the hybrid qwen3.5-4b, was **not** reproduced. In LM Studio an appended turn on a 10.4k-token prompt took 0.70 s against 7.42 s cold, and in real agent runs the time to first token followed the new tokens only ([RESEARCH.md §Prompt cache on LM Studio](RESEARCH.md#prompt-cache-on-lm-studio-measured-2026-11-26)). No code path unloads a model between turns of one chat (`AdminClient::unload` has no callers). The slowdown must come from one of the causes below.
  - **Needs:** T15.7.
  - **Measurements queued (owner, 2026-11-26):** run later, on small models only (qwen3.5-4b, 2b or 0.8b; never a 27B or any model larger than the 16 GB of VRAM). One measurement at a time on the one LM Studio server. Record time to first token per request (`first_token_ms`) and the `/api/v1/models` `loaded_instances` at each turn boundary.
  - **Causes to confirm or rule out:**
    1. **A reopened chat or new `praxis acp` process** (each panel spawns its own, `praxis-vscode/src/lib.rs:774`; `session/load` replays to the client only), so the first prompt prefills the whole history once. Measure the first and second prompt after reopening a chat. A second load also happens when the loaded instance's context is below the requested one (`provider/admin.rs:94`).
    2. **Compaction** rewrites early history when the prompt passes 80% of the context (`context/budget.rs:59`, masking in `context/compaction.rs`), so everything after the first masked result is reprocessed. Look for a time-to-first-token spike on the turn that crosses the threshold.
    3. **Subagents and other chat panels** send different prompts to the same server and may evict this chat's cache (LM Studio loads with `parallel: 4`). Alternate prompts between two panels on one model, against one panel alone.
    4. **A model larger than VRAM** is partly offloaded, so every prefill is slow even when the cache works. This is not a harness bug: T16.8 should warn at setup, and T16.9 should show it.
  - **Done when:** each cause is confirmed or ruled out with numbers in RESEARCH.md. Each confirmed cause gets a fix with a regression test (for example, prewarming the history after `session/load` as in T16.10, or masking that keeps the cached prefix longer) or a follow-up task.

- [ ] **T16.3 `praxis tune`: per-model profiles learned from evals** (§7) · perf · differentiator
  - **Why:** the best settings flip sign between models and VRAM sizes (MTP: decode +24–67% but prefill −22–26% on 16 GB). No competitor tunes itself.
  - **Needs:** T16.1.
  - **Done when:** `cargo xtask tune --model X --tasks tag:quick` sweeps reasoning, `flash_attention`, `eval_batch_size`, KV offload, context, temperature and `constrained_retry` through the LM Studio load and request fields (`provider/admin.rs`, `agent/profile.rs`). It writes the winning `[profiles."X"]` with the run cited, beating the default on wall time or success with a CI that excludes zero, or reports "no change".

- [ ] **T16.4 Executable done-gate** (§7) · perf
  - **Why:** the commonest small-model failure is stopping early with a wrong fix (4b seeded-bug-duration 0/3, README:146). The current nudge only asks the model to run checks (`agent/mod.rs:1041`).
  - **Needs:** none.
  - **Done when:** after an edit and before `end_turn`, the harness runs the check command (`[agent] check`, else AGENTS.md's Commands table, else detection such as `Cargo.toml` → `cargo test`) in the Bash sandbox and appends failures as a tool result, at most 2 rounds. Fake-server tests cover pass and fail. A targeted eval on `tag:edit` shows success up with wall time at most +30%.
  - **Status (2026-11-26):** the gate is merged with fake-server tests. It runs like a model `Bash` call but stays out of the history (only a failure reaches the model, as a harness note), and only a trusted AGENTS.md may name its command. Evals now run the gate by default (detection), so new boards differ from old ones. Left: an `xtask eval --check on|off` switch and the targeted eval, queued until the owner allows GPU use ([HANDOFF.md](HANDOFF.md)).

- [ ] **T16.5 All Claude Code hook events** (§12, ADR 0007) · compat
  - **Why:** only `PreToolUse` runs; every other event is skipped with a warning (`hooks.rs:68`). Codex's matching request has 525 👍.
  - **Needs:** none.
  - **Done when:** `PostToolUse`, `Stop`/`SubagentStop` (`decision: block` continues the turn), `UserPromptSubmit`, `SessionStart` and `Notification` fire with Claude Code's JSON stdin/stdout semantics. One fixture per event passes.

- [ ] **T16.6 Reasoning on or off per step** (§7) · perf
  - **Why:** the 4b model offers reasoning `off|on` (default `on`), and Praxis never sets it.
  - **Needs:** none. Check that toggling keeps the cached prefix by timing two requests, the T16.2 way.
  - **Done when:** a profile field `reasoning = auto|on|off` is sent per request (`auto` = on for a turn's first reply and after a failed tool result). First check whether LM Studio's OpenAI-compatible endpoint accepts it (unverified). A targeted eval reports 4b wall time and success for auto vs on.

- [ ] **T16.7 Undo that covers Bash and subagents** (§10) · usability · beats Claude Code
  - **Why:** `/undo` skips Bash effects (`checkpoint.rs:16`); Claude Code's checkpoints also skip Bash and subagent edits. Codex's matching request has 507 👍.
  - **Needs:** none.
  - **Done when:** before each mutating Bash call and each subagent run, the tracked and untracked tree is snapshotted into a private ref (throwaway index, `git write-tree`), and `/undo` and `/rewind` restore it. Tests cover a restored `rm` of an untracked file and a rewound subagent edit; ignored paths are reported as not restorable. Outside git, behaviour is unchanged.

- [ ] **T16.8 Guided setup and `praxis doctor`** · intuitiveness
  - **Why:** first-run setup is where local agents lose users: LM Studio's 4k default context, and auto-discovery requests (OpenCode, 250 👍).
  - **Needs:** none.
  - **Done when:** `praxis setup` checks Landlock, the LM Studio server and RAM/VRAM headroom. It lists models with a fit estimate (`lms load --estimate-only` when present, else `size_bytes`) and writes a config with the largest tool-capable model that fits. `praxis doctor` exits non-zero with one line per failed check. Fake-server tests; VS Code first-run walkthrough over ACP.

- [ ] **T16.9 Latency and cache badge** (§11) · usability · differentiator
  - **Needs:** T16.2.
  - **Done when:** the panel footer estimates the wait before a request ("prefill ~18k tok ≈ 14 s") and marks a cache miss afterwards (TTFT ÷ measured prefill rate) with its likely cause: compaction, a memory change or a model swap. The core sends `_meta.praxis.timing`. `view.rs` tests cover the wording; a `--shots` image shows a miss.

- [ ] **T16.10 Prefix prewarm** (§7) · perf
  - **Needs:** T16.2 (worth it only if cause 1, a cold prefill after reopening a chat, is confirmed).
  - **Done when:** behind a profile flag, the stable prefix is sent with `max_tokens: 1` when a session opens, after a model swap back from a subagent, and after `/compact`. A fake-server test shows that body is a byte prefix of turn 1's. A real-model note reports turn-1 TTFT with and without prewarm.

- [ ] **T16.11 MTP or draft-model decode for large models** (§7) · perf
  - **Needs:** T16.3.
  - **Done when:** profile fields for `draft_model` and MTP exist, whether REST load accepts them is checked, and a ≥27B model's board with the feature on vs off decides the default.

- [ ] **T16.12 Verifier-gated retry** (§7) · perf · *Could* · eval-gated
  - **Needs:** T16.4, T16.7.
  - **Done when:** when the done-gate still fails after 2 rounds, the turn is rewound and retried once or twice with a short failure note. The retry runs sequentially, so the cached prefix is kept. An opt-in targeted eval on seeded-bug-* shows a gain with a CI (T16.1), or the task is cut with the numbers.

- [ ] **T16.13 `/btw` side question** · usability · *Could*
  - **Done when:** `/btw <question>` answers from the current context with no tools, in a separate slot, and is never added to the history. A test shows the reply is absent from the session log and from the next request body; the UI says the answer may be slow.

- [ ] **T16.14 Semantic code search** `HUMAN` lifts the "Embeddings or RAG: Won't" decision · *Could*
  - **Needs:** T16.1 (the larger repos).
  - **Done when:** an optional embedding index (LM Studio `/v1/embeddings`) backs a `Search` tool, and localisation-heavy tasks gain at least one pass per model with no loss elsewhere, or the task is cut.

- [ ] **T16.15 Post-edit lint outside VS Code** (§6) · usability
  - **Needs:** T16.4 (shares the check runner).
  - **Done when:** in ACP and the CLI, after an Edit or Write, the profile's lint command runs on the changed file and its errors are appended, as T11.3 does in VS Code. A fake-server test; an eval shows no fall in success.


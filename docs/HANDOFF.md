# Handoff: 2026-11-26 session

For the next agent picking up this work. Read [AGENTS.md](../AGENTS.md) first; task status is in [TASKS.md](TASKS.md). Delete this file once its items are done or moved into TASKS.md.

## State

- `main` holds everything below, with `./scripts/verify` green (coverage floor 93.6%, workspace at 93.7–93.9%). It is local only: push only when the owner asks. The owner's uncommitted `TODO.md` in the main checkout is theirs; never edit or commit it.
- Done this session:
  - T15.1: panel redesign, plus `cargo xtask vscode-smoke --shots <dir>` (dark, light and narrow screenshots).
  - T15.4: turn summary line.
  - T15.7: `cargo xtask cache-audit`.
  - T15.12: research recorded.
  - T15.15: background chats and sidebar status dots.
  - The sidebar's leftover MCP approval wording removed.
  - T16.4: done-gate code, plus hardening so untrusted text can't pose as trusted.
- Plans: M15 (panel and harness) and M16 (competitive upgrades) in TASKS.md. Evidence is in RESEARCH.md §Competitive upgrades and §Prompt cache on LM Studio.

## Next, in the owner's order

1. **T16.4: only the eval is left.** The "Done when" needs a targeted eval with the gate on and off. `xtask eval` has no switch for the gate yet: add `--check on|off` (like `--agents-md`, `xtask/src/eval.rs` `parse_options`) to set `AgentConfig.check` to `Some("")` when off. Ask the owner before using the GPU, then run e.g. `cargo xtask eval --model qwen3.5-4b --tasks <edit tasks> --runs 3` both ways.
   - **Evals changed:** they now run the gate by default (`check: None` in `xtask/src/eval.rs`), so boards from now on aren't comparable with older ones until the switch exists.
   - **Caveat:** in this repo the gate picks `./scripts/verify` (AGENTS.md row "Everything (format, lint, tests)"), which takes minutes. Set `[agent] check` in the user config if that is unwanted.
2. **T16.2: measurements are queued.** The owner said later, small models only (qwen3.5-4b, 2b or 0.8b), never a 27B or anything above the 16 GB of VRAM, one LM Studio job at a time. The four causes to test are listed in the task.
3. **T16.1:** eval statistics, which gates every eval-gated M15/M16 task. Then the rest of M15 and M16.

## Owner preferences (also in Claude memory)

- **Subagents:** parallelise with subagents (haiku, low effort) in worktrees. Give exact specs: API names, the files they may touch, and the checks to run. The coordinator reviews each diff, integrates, and runs verify once per wave.
  - Haiku stops at the pre-commit hook (which runs verify), so tell it to commit with `--no-verify`.
  - Review its security choices. This session it shipped a trust bypass and back-to-back assistant messages, both fixed in `964e420`.
- **Opus:** only when the owner asks for it, as for the research agent.
- **GPU measurements:** never unasked; queue them as tasks.
- **Merging:** merge locally with `--ff-only`, delete merged branches and worktrees.

## Open issues

- **T15.3 autoscroll:** reading the code found no root cause. It needs a `vscode-smoke` trace first (see the task).
- **Background chats:**
  - The blue and red dots are unit-tested but were never seen in a live run.
  - Prompts queued in a tab are lost when it closes.
  - Background agents still die when the extension host restarts or the window closes (`deactivate`).
- **`vscode-smoke`:** takes 3–4 minutes and needs `xvfb-run`. New xtask code needs fake-DevTools unit tests (see `shots::tests::fake_cdp`, `smoke::tests::fake_tabs`), or the coverage floor fails verify.
- **Worktrees:** `.claude/worktrees/agent-ad58490008f9060bb` is locked by the agent runner; its commit is merged, so remove it once unlocked.
- **LM Studio:** its local service was started this session (`lms ls`). No model is loaded.

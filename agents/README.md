# agents

The factory's own agent material, bundled into the worker image and loaded by
whichever harness runs a stage, Claude Code or Codex. The worker image copies
this directory to `/factory-agents`.

## Layout

```text
.claude-plugin/plugin.json   Claude's manifest; --plugin-dir needs it next to skills/
skills/review/SKILL.md       judges a branch's diff before a merge
skills/comment-review/SKILL.md  checks the comments a diff adds
skills/unslop/SKILL.md       writing rules for commits, PR text, docs and comments
schemas/review.json          the review skill's approve/changes output schema
schemas/quick-review.json    the quick review's score and review output schema
```

## How each harness loads it

- **Claude Code.** Every run passes `--plugin-dir /factory-agents`, so the
  skills load under the `factory:` namespace from the plugin named in
  `.claude-plugin/plugin.json`. A reviewed repository's own skills load
  alongside them. The image bakes the directory at `/factory-agents`.
  `FACTORY_AGENTS_DIR` only mounts a directory read-only over that copy.
- **Codex.** The worker image links `/etc/codex/skills/factory` to
  `/factory-agents/skills`. Codex reads skills from `/etc/codex/skills`, so a
  run finds `review`, `comment-review` and `unslop` there without the
  `--plugin-dir` flag. Codex has no plugin manifest, so it reads only `skills/`.

The stage prompts that write commits or pull request text tell the agent to
load `unslop`, by the name each harness resolves.

The skills name no single harness's rules file. Each reads the repository's
agent instructions, `AGENTS.md` and `CLAUDE.md` where it carries them, and both
when it has both.

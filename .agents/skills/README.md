# Skills for working on OrbeCad

Skills for contributors and their coding assistants: claiming work, writing and watching a pull request, and the rules for each area of the code. Each folder is one skill in the [Agent Skills](https://agentskills.io) format. `AGENTS.md` routes to them.

Coding assistants that read project skills from `.agents/skills/` find them here. `.claude/skills` is a symlink to this folder. On Windows, enable symlinks (Developer Mode, then `git config core.symlinks true`) or point the tool at this folder.

These are not built into the app. The skills for agents that model through OrbeCad's MCP server are in [`skills/`](../../skills/README.md).

| Skill | Loads when the agent |
|---|---|
| [`orbe-contributing`](orbe-contributing/SKILL.md) | helps someone set up a fork, choose and claim an issue, and submit a contribution for review; the rules every PR follows |
| [`orbe-file-pr`](orbe-file-pr/SKILL.md) | opens or updates a pull request: the title, the body, the template lines the checks read, screenshots for UI changes |
| [`orbe-babysit-pr`](orbe-babysit-pr/SKILL.md) | has pushed a pull request: the local check, waiting for CI and the review bot, reading results, fixing real findings |
| [`orbe-full-stop`](orbe-full-stop/SKILL.md) | is asked to take a change all the way to a pull request ready for review, with nobody watching; never merges |
| [`orbe-takeover`](orbe-takeover/SKILL.md) | finishes someone else's pull request or stalled claim and keeps their credit |
| [`orbe-modernize`](orbe-modernize/SKILL.md) | brings an old pull request up to date and decides whether to keep, rework or close it |
| [`orbe-ground-rules`](orbe-ground-rules/SKILL.md) | adds a dependency, asset or wording: independence, licences, attribution, the product name |
| [`orbe-crash-safety`](orbe-crash-safety/SKILL.md) | writes non-test Rust, handles hostile input or investigates a crash report |
| [`orbe-commands`](orbe-commands/SKILL.md) | adds a command or decides which crate code belongs in |
| [`orbe-layers`](orbe-layers/SKILL.md) | decides whether code goes in OrbeCad or orbecore (kernel, ops), or works on kernel or geometry code |
| [`orbe-ui`](orbe-ui/SKILL.md) | adds a dialog, panel, camera input, icon or colour |
| [`orbe-shared-controls`](orbe-shared-controls/SKILL.md) | changes selection, picking, keys or a tool's start and finish, or wants a new option: shared controls, and options in the tool's panel |
| [`orbe-ui-text`](orbe-ui-text/SKILL.md) | adds a label, message or translation |
| [`orbe-file-formats`](orbe-file-formats/SKILL.md) | changes what a design saves, or touches import and export |
| [`orbe-preferences`](orbe-preferences/SKILL.md) | adds a setting or changes a default |
| [`orbe-kernel-rules`](orbe-kernel-rules/SKILL.md) | changes geometry, orbecore or a test expectation: one implementation, no fix flags, no new refusals of valid input, test changes with a derivation |
| [`orbe-repro-first`](orbe-repro-first/SKILL.md) | fixes a bug seen only on some machines (an OS, graphics driver, display scaling, the updater): evidence from a released build, a fix scoped to that condition |
| [`orbe-tests`](orbe-tests/SKILL.md) | places or runs tests |
| [`orbe-performance`](orbe-performance/SKILL.md) | works on slow code, the window thread or the wasm build |
| [`orbe-packaging`](orbe-packaging/SKILL.md) | prepares a release or changes packages |
| [`orbe-agent-tools`](orbe-agent-tools/SKILL.md) | runs the app, drives the control channel or changes MCP tools |

`orbe-file-pr`, `orbe-babysit-pr` (with its `pr-wait` watcher), `orbe-full-stop`, `orbe-takeover` and `orbe-modernize` are adapted from [tstack](https://github.com/t3dotgg/tstack) by Theo Browne, MIT licence ([LICENSE-tstack](LICENSE-tstack)).

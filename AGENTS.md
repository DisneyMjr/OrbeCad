# OrbeCad: instructions for agents

OrbeCad: clean-room Rust parametric CAD (sketch solver, timeline, B-rep, egui). Hard rules and skill router. Humans: CONTRIBUTING.md.

## Start here
Work: ROADMAP.md, CONTRIBUTING.md ("Where help is wanted most"), `help wanted`, `good first issue`, `needs-triage`. Architecture: `docs/architecture.md`.

## Hard rules (what enforces each)
- Platform integrations need maintainer approval: `.agents/skills/orbe-packaging/SKILL.md`.
- Never copy other products' code, icons, text or templates; never drive or take data from commercial CAD. `.agents/skills/orbe-ground-rules/SKILL.md`.
- No GPL/LGPL/AGPL code, not even reading it (OpenCASCADE, FreeCAD, SolveSpace, CadQuery, LibreCAD, QCAD): `cargo xtask licences --check`.
- Original/openly licensed assets only, with ATTRIBUTION.md rows; read `assets/AGENTS.md` before icon work: `cargo xtask assets`, `cargo xtask icons`.
- Never crash: no unwrap/expect/panic/unsafe outside tests; errors use `Result`; input is hostile: clippy `-D warnings`, `hostile_params_never_panic`.
- Model decisions (operations, bodies, face/edge picks and names, depths, nearness) use exact geometry; meshes only for display, export, previews, mesh bodies (`xtask/mesh-decisions/` only shrinks): `cargo xtask mesh-decisions`.
- Everything is a command; programmatic calls never open dialogs: `.agents/skills/orbe-commands/SKILL.md`.
- Kernel ops and math go in `orbecore/`; features call its API: `.agents/skills/orbe-layers/SKILL.md`.
- Only `crates/kernel` uses truck; orbecore only via `orbecore-ops`/`-tess`/`-record` (`xtask/orbecore-seam.txt`): `cargo xtask layers`/`app-geometry`, `docs/layers.md`.
- One outer UI container, one camera path (`navigation::handle`), colours from theme tokens: `cargo xtask ui-containers`.
- Rust-only app code; builds for wasm: `cargo xtask wasm`, `cargo xtask web-offline-test`.
- Name: OrbeCad; old name: `docs/compatibility.md`.
- Sort message catalogs, `mod` lines and languages: `cargo xtask lists`. No generated-file edits (`docs/features.md`, `THIRD-PARTY-LICENSES.txt`).
- One new file per design-format change in `crates/doc/src/format/pending/`: `scripts/test-format-pending.sh`.
- Commands need I/O schemas (soon required; `crates/engine/src/schema/unconverted.txt` only shrinks): `.agents/skills/orbe-commands/SKILL.md`.
- New UI strings go in `assets/locales/pending/<slug>.json`, ATTRIBUTION rows in `attribution/pending/<slug>.md`: `cargo xtask lists`.
- Changed UX defaults (not kernel results): preserve old designs via a format legacy value; runtime choices in tool options; fill `Changes a default:`.
- Regression tests in existing area files, never per-bug files (#3226).
- Check open PRs, claim by draft (lowest number wins), one topic, English, newcomer-readable title, own screenshots for visible UI/model changes: `.agents/skills/orbe-contributing/SKILL.md`.
- Before pushing: `cargo xtask ci`, which runs what your change needs. `cargo xtask skills` checks router and both skill folders.

## Skills: read the one for your task
Dev: `.agents/skills/` (`.claude/skills` symlink; Windows: Developer Mode, `git config core.symlinks true`). MCP: `skills/`.

| Skill | When |
|---|---|
| `.agents/skills/orbe-contributing/SKILL.md` | a feature, a fork, a claim, every PR's rules |
| `.agents/skills/orbe-file-pr/SKILL.md` | opening a PR |
| `.agents/skills/orbe-babysit-pr/SKILL.md` | after a push: CI, review |
| `.agents/skills/orbe-full-stop/SKILL.md` | a change end to end |
| `.agents/skills/orbe-takeover/SKILL.md` | finishing someone else's PR |
| `.agents/skills/orbe-modernize/SKILL.md` | an old PR |
| `.agents/skills/orbe-ground-rules/SKILL.md` | licences, assets, the name |
| `.agents/skills/orbe-crash-safety/SKILL.md` | non-test Rust, crashes |
| `.agents/skills/orbe-commands/SKILL.md` | a command, a crate boundary |
| `.agents/skills/orbe-layers/SKILL.md` | OrbeCad or orbecore |
| `.agents/skills/orbe-kernel-rules/SKILL.md` | geometry, test expectations |
| `.agents/skills/orbe-ui/SKILL.md` | a dialog, panel, camera, icon, colour |
| `.agents/skills/orbe-shared-controls/SKILL.md` | selection, keys, tool options |
| `.agents/skills/orbe-repro-first/SKILL.md` | OS, graphics, updater fixes |
| `skills/orbe-sheetmetal/SKILL.md` | sheet metal |
| `.agents/skills/orbe-ui-text/SKILL.md` | labels, messages, translations |
| `.agents/skills/orbe-file-formats/SKILL.md` | design saving, import, export |
| `.agents/skills/orbe-preferences/SKILL.md` | a changed default, a new option |
| `.agents/skills/orbe-tests/SKILL.md` | writing or running tests |
| `.agents/skills/orbe-performance/SKILL.md` | slow work, the window thread, wasm |
| `.agents/skills/orbe-packaging/SKILL.md` | releases, installers, packages |
| `.agents/skills/orbe-agent-tools/SKILL.md` | running the app, MCP |
| `skills/orbe-modeling/SKILL.md` | building a part over MCP |
| `skills/orbe-editing/SKILL.md` | changing an existing design |
| `skills/orbe-reporting/SKILL.md` | a bug report |
| `skills/orbe-checking/SKILL.md` | checking, porting, designs in git |
| `skills/orbe-mechanisms/SKILL.md` | assemblies, joints, motion |

---
name: orbe-layers
description: "Use when deciding whether code goes in OrbeCad or in orbecore (the vendored kernel in orbecore/), and in which orbecore crate: geometry, a modelling workflow, kernel work, or a review comment about the layer split."
---

# Where code goes: OrbeCad or orbecore

The authority is `orbecore/docs/layers.md`; this is its short form. Every job lives in exactly one layer, and two implementations of one job are a bug.

## Decide
1. **Does it compute geometry?** Anything computed from coordinates: a point, vector, length, angle, curvature, curve or surface, a solve, an intersection, a fit, a mesh, a STEP parse. Then it is a kernel primitive in `orbecore/crates/orbecore`, with its own tests. Dot and cross products, normalising, square roots or trigonometry on coordinates count, however small.
2. **Is it a workflow recipe of kernel calls?** It picks entities, parameters and defaults, sequences kernel calls, compares what they return with tolerances and reports. Then it is `orbecore/crates/orbecore-ops`. Ops computes no geometric quantity of its own: when it needs one the kernel lacks, add a kernel primitive and call it.
3. **Is it state, selection, commands, settings, history or UI?** Then it is OrbeCad (`crates/`, `apps/`), which computes no geometry.

## What OrbeCad may use
- `orbecore-ops` (modelling), `orbecore-tess` (display meshes, polylines) and `orbecore-record` (geometry as data). CI enforces this seam through `cargo xtask layers` (#13498): orbecore's public API is listed in xtask/orbecore-public.txt, and the remaining direct uses in xtask/orbecore-seam.txt, a list that only shrinks. Within those crates, xtask/orbecore-paths.txt holds each crate's count of paths into orbecore internals (#15031): a count may not go up, and a PR that removes paths lowers its line (`cargo xtask layers --paths <crate>` lists them). The same command keeps orbecore/ self-contained: no manifest under it may use a `path` that leaves orbecore/ or depend on a `orbe-*` crate, and CI's "OrbeCore builds on its own" job runs `cargo check --workspace --all-targets --locked` on an export of orbecore/ alone.
- Before writing STEP, meshing, surface intersection, tangent chains or frames, look for orbecore's: a second implementation is flagged.

## Lists that only shrink
- `xtask/mesh-decisions/`: model decisions made from a mesh, one file each (`cargo xtask mesh-decisions`).
- `xtask/app-geometry.txt`: functions in the app crates that compute geometry (`cargo xtask app-geometry`). A new one fails CI; when you move one into `orbecore/`, delete its line.
- `orbecore/plan/panic-sites.tsv`: panic-prone calls in orbecore (OrbeCore checks in CI).

## Working in orbecore/
- Follow `orbecore/AGENTS.md` and the reference doc for the area (`orbecore/docs/`). A change there needs a code owner's review (`.github/CODEOWNERS`) and runs OrbeCore checks (its tests, goldens, kernel rig, clippy, fmt, panic sites) in `.github/workflows/ci.yml`.
- New kernel cases go in `orbecore/crates/orbecore/tests/kernel_cases/`, never in OrbeCad (`cargo xtask lists`).
- Kernel work goes here: CONTRIBUTING.md, "Kernel work goes in orbecore/". Kernel PRs target `main`; big multi-step work goes as stacked PRs into `main`.
- Issues and claims for orbecore are in this repository, like any other change (`.agents/skills/orbe-contributing/SKILL.md`): the vendored tree is mirrored to tangency-labs/orbecore by `.github/workflows/orbecore-mirror.yml`, so pull requests are not opened there.

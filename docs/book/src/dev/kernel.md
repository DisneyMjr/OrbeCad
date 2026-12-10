# The kernel boundary

`crates/kernel` is OrbeCad's B-rep kernel boundary. The modelling kernel behind it is
`orbecore`, the vendored Rust port of NVIDIA's SMLib (`orbecore/`): `crates/smlib` wraps it in a
safe API, and `crates/kernel` turns that into the operations the app uses. Callers get OrbeCad types (`Body`, face and edge indices, meshes,
measures) and a `KernelError` instead of kernel types and panics.

## `guard`

The vendored kernel can panic on geometry it does not handle. Every call into it goes through `orbe_kernel::guard`, which catches the panic and turns it into
`KernelError::Internal`, leaving the model unchanged:

```rust
pub fn guard<T>(what: &str, f: impl FnOnce() -> Result<T>) -> Result<T>
```

A failing feature shows an error on the timeline; it never takes the app down.

## What is our own

The B-rep operations are `orbecore`'s. OrbeCad's own code in `crates/kernel` is the boundary
around it: the public API, display meshes, measures, persistent names and STEP exchange. A
failing kernel operation stays failing until the kernel is fixed; there is no workaround on
OrbeCad's side (`tests/kernel-cases/README.md`).

## The vendored kernel

`orbecore` is vendored in the `orbecore/` directory with `git subtree` and is built from
there as the path dependencies `orbecore` and `orbecore-record`. Develop it there, in a normal
commit; `.github/workflows/orbecore-mirror.yml` mirrors changes under it back to
[tangency-labs/orbecore](https://github.com/tangency-labs/orbecore). `orbecore/` and `vendor/`
are excluded from our fmt and clippy rules because they are not our code.

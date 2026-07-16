# `vendor/`

## `audiopus_sys`

This directory holds a local copy of the [`audiopus_sys`](https://crates.io/crates/audiopus_sys)
crate (the FFI bindings to [Opus](https://opus-codec.org/), a transitive dependency of
`songbird`, used by the Discord voice/music stack).

The root `Cargo.toml` wires it in with:

```toml
[patch.crates-io]
audiopus_sys = { path = "vendor/audiopus_sys" }
```

### Why the patch exists

The upstream release of `audiopus_sys` on crates.io does not build cleanly against the
toolchain / platform matrix this project targets, so we vendor a known-good copy and point
Cargo at it via `[patch.crates-io]`. Vendoring pins the exact C sources (`opus/`) and build
script we compile, keeping voice builds reproducible.

### When it can be dropped

Remove the `[patch.crates-io]` entry (and this directory) once an upstream `audiopus_sys`
release builds cleanly for our targets on its own. To check: temporarily comment out the
patch, run `cargo build --workspace`, and confirm the crate builds from crates.io. If it
does, the vendor copy is no longer needed.

### Notes

Upstream CI configs (`.travis.yml`, `.gitlab-ci.yml`, `.appveyor.yml`) have been removed from
the vendored `opus/` copy — they are upstream's own CI and do not apply here.

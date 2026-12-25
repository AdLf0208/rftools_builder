# Working on this native Horizon mod (SDK format)

> **Build/test is hosted only:** use `ports/tools/gh-slice.sh` (`test/github-actions-<mod>`);
> the workflow runs fmt/clippy/test, package x2 + check/fits + e2e and uploads `hmod-package-<runid>`;
> `mirror` deploys the `.hmod`. Do not run local cargo/build/test/e2e; see `../_shared/github-actions-pipeline.md`.

This port is **one flat `.hmod`** in the SDK layout (mod API 0.2, 2026-11-18):
`horizon-mod.toml` is the only manifest, `src/` is the code the launcher compiles
against the pinned game build, `assets/` and `data/` are the carried content.
`mixins/`, `horizon-mixin.toml`, `horizon-native.json`, per-hook helper files,
`compatibility.json`, `rust-toolchain.toml` and the old `.hnmod` were retired
with the container — do not recreate them.

- `src/runtime.rs` — the pure geometry and the walk; **no `mod_api` types**, and
  every rule has a test. The jar's shape formulas are transcribed cell for cell,
  in `f32` where the Java is `float`.

- `src/support.rs` — the game glue (the block-entity Part, the card slot, the
  card's item Part, the tick, the readout commands). No business rules here:
  they belong in `runtime.rs` with a test.

- `src/lib.rs` — the one `#[mod_api::horizon_mod] impl Hooks`.

- `notes.md` — class/tier, the jar → package map, the defect fixed, the gaps.

do not reformat `.horizon/sdk` (read-only pin)
and rewrites the SDK's own sources. The delivered `rftoolsbuilder.hmod` lives in
the port root, never in `target/`. `.horizon/sdk` is fetched per clone (gitignored)
and never packed; `horizon-core` is a second path dependency from the same tree
only because `horizon-mod-api` does not re-export `JavaString`.

The in-game e2e needs a **launcher-built** game carrying the package, and the
Builder's recipe takes `rftoolsbase:machine_frame`, so the game carries **both**
packages (upstream declares rftoolsbase a required dependency). The leg also runs
the quarry card type (0.2.3): `SELFTEST=quarry` flips its replacement assertion and
must exit 1.

The 0.2.2 leg ran on 2026-11-21 (`PASS` + `EXIT:0`, control and selftest
`EXIT:1`); the transcripts are in `ports/_shared/evidence/rftoolsbuilder-e2e/`.

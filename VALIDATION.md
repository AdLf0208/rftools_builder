# Validation record — `rftoolsbuilder` 0.2.18

What was run, on which file, and the exact line it printed. Every log named
here lives in `ports/_shared/evidence/rftoolsbuilder/` unless it says otherwise.
Rust steps went through `ports/tools/build-slot.sh` (one lease per step,
`CARGO_INCREMENTAL=0`, relative `--port ports/rftoolsbuilder`, job
`W1-rftoolsbuilder`, no `--target-dir`) and **forwarded to `AdLf-PC`** — the
runner printed `build-slot: forwarding <step> for ports/rftoolsbuilder to the
remote runner`. The `horizon-launcher` game build ran locally with
`BUILD_LOCAL=1` set **on `build-slot.sh` itself** (passing it after `--` does not
stop forwarding); `--step e2e` was run locally through the slot runner.

## The file every number applies to

```
ports/rftoolsbuilder/rftoolsbuilder.hmod
  version 0.2.18     174244 bytes
  sha256  d0f1df7ecbf812115560042b59ef4cbc19605c04aaed5bc28845c2cabb02c1f8
  [native] game 26.3 · horizon 11cd4438f756aa5ed1fb90802dfde0cf7a9e38be · mixins e59da9094f0c2fdda6c627fe9eff22dec6a906f0
  96 entries, no packed Cargo.lock
```

`verify-sdk-package.py rftoolsbuilder` → **1/1** (`package matches the tree`,
R9 clean, 96 entries, no packed `Cargo.lock`, `tests 120 passed`, clippy 0
warnings, skills gate PASS).

## 0.2.18 (current)

The scanner-module blocks (slice 18, gap 6): the gate passed per part with no
`blocked(<symbol>)` except the recorded not-carried surfaces (GUIs, redstone
operations, FILTER/MODIFIER/GHOST slot items, world scan store, projector
planes for formula shapes). In jar 7.0.8 the three blocks consume no FE (their
config values are unreferenced); the Builder replay FE is exact (13500 and
22500). Full record in `notes.md` slice 18.

| # | command | exact result | log |
|---|---|---|---|
| 0 | `cargo test --offline`, six scanner-module tests first, before the implementation | 31 compile errors (`cannot find function projector_step` etc.), `TEST_EXIT:101` | `red-composer-blocks-compile.log` |
| 1 | `cargo test --offline` | `running 120 tests` · `test result: ok. 120 passed; 0 failed` | `repin-11cd443/sdk-test.log` |
| 2 | `cargo clippy --all-targets --offline -- -D warnings` | 0 warnings, `CLIPPY_EXIT:0` | `repin-11cd443/clippy.log` |
| 3 | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | clean, `FMT_EXIT:0` | `repin-11cd443/fmt.log` |
| 4 | `python3 tools/check_recipes.py .` | `recipes PASS: 3 carried recipe files use 26.3 bare item/tag ingredients` | `recipe-guard-composer-green.log` |
| 5 | `cargo horizon-mod check` (SDK gate) | 783 API items, `Made for 11cd443.`, `CHECK_EXIT:0` | `repin-11cd443/check.log` |
| 6 | `rm -f Cargo.lock && cargo horizon-mod build` x2 | `CMP_IDENTICAL`, 174,244 B | `repin-11cd443/build.log`, `build2.log` |
| 7 | `cargo horizon-mod check rftoolsbuilder.hmod` | `rftoolsbuilder 0.2.18 (native-mod, format native-1/11cd4438f756aa5ed1fb90802dfde0cf7a9e38be/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for 26.3)`, `FILE_CHECK_EXIT:0` | `repin-11cd443/file-check-fits.log` |
| 8 | `cargo horizon-mod fits … --build 11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` | `11cd443  made for`, `FITS_PIN_EXIT:0` | same |
| 9 | `cargo horizon-mod fits … --build 0b14f8acfd97fa2c750e42795249dcc981178ca4` | exit 1 (expected across the pin move), `FITS_OTHER_EXIT:1` | same |
| 10 | `verify-sdk-package.py rftoolsbuilder` | **1/1 package(s) verified** (96 entries, runtime byte-identical `ba860aad3a46`) | — |
| 11 | `bundle-game.sh` at 11cd443 (`BUILD_LOCAL=1`) | `Compiling rftoolsbase (1 of 2)` / `Compiling rftoolsbuilder (2 of 2)`, `native-11cd443-689b3c9eae02` | `../rftoolsbuilder-e2e/bundle-game-build-0218.log` |
| 12 | package e2e + control + `SELFTEST=composer` + chunkload | `PASS` + `EXIT:0`; control and composer-selftest `EXIT:1`; chunkload `PASS` + `EXIT:0` | `../rftoolsbuilder-e2e/*.log` |

## 0.2.15 (historical)

The world-geometry gate passed with no `blocked(…)`: `hook:render_level_stage`,
`method:WorldDrawContext::lines`, `type:WorldLine` and `DrawContext::quad` are
all stamped at `0a875da`, and offscreen `ctl screenshot` pixel counting is
already proven by `moreoverlays`. The exact pixel strings and the failure are
quoted in `notes.md`.

| # | command | exact result | log |
|---|---|---|---|
| 0 | `cargo test --offline`, three hilight tests first, before the implementation | `error[E0425]: cannot find value HILIGHT_ARGB`, `error[E0425]: cannot find function hilight_box_count`, `due to 15 previous errors`, `TEST_EXIT:101` | `red-hilight-compile.log` |
| 1 | `cargo test --offline` | `running 106 tests` · `test result: ok. 106 passed; 0 failed` | `sdk-test.log` |
| 2 | `cargo clippy --all-targets --offline -- -D warnings` | 0 warnings, `CLIPPY_EXIT:0` | `clippy.log` |
| 3 | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | clean, `FMT_EXIT:0` | `fmt.log` |
| 4 | `cargo horizon-mod check` (SDK gate) | 638 API items, `Made for 0a875da.`, `CHECK_EXIT:0` | `check.log` |
| 5 | `rm -f Cargo.lock && cargo horizon-mod build` ×2 | `CMP_IDENTICAL`, 142,335 B | `build.log`, `build2.log` |
| 6 | `cargo horizon-mod check rftoolsbuilder.hmod` | `rftoolsbuilder 0.2.15 (native-mod, … for 26.3)`, `FILE_CHECK_EXIT:0` | `file-check-fits.log` |
| 7 | `cargo horizon-mod fits … --build 0a875da91dbb0fdcb7ba8c42c11341aa229af51a` | `0a875da  made for`, `FITS_PIN_EXIT:0` | `sdk-fits.log` |
| 8 | `cargo horizon-mod fits … --build 0b14f8acfd97fa2c750e42795249dcc981178ca4` | `0b14f8a  fits`, `FITS_OTHER_EXIT:0` | `sdk-fits-other.log` |
| 9 | `verify-sdk-package.py rftoolsbuilder` | **1/1 package(s) verified** | `verify-sdk-package.log` |
| 10 | `bundle-game.sh` (stale tags moved aside; SDK slice cache restored from `prebuilt-package`) | `Compiling rftoolsbuilder (2 of 2)`, `native-0a875da-25a1e2ad5d36` | `../rftoolsbuilder-e2e/bundle-game-build.log` |
| 11 | package e2e + control, `SELFTEST=1`, `SELFTEST=hilight` | `PASS` + `EXIT:0`; `HILIGHT pixels: 6206 / 9382 of the world overlay -> 18 of 27 cells (status says 18)`, away cyan 0; all three negatives `EXIT:1` | `../rftoolsbuilder-e2e/*.log` |
| 12 | `check-e2e-logs.py rftoolsbuilder-e2e --strict` | `logs=30 ok=30 missing-exit=0 bad-exit=0`, exit 0 | — |

The two `fits` runs used the **full 40-hex** build ids; the short `--build
0a875da` form is not accepted by this launcher build.

## 0.2.14 (historical)

The HUD gate (`native_hud`/`Text::tr` are examples; the pin's stamped
equivalents are `gui_layer_draw`, `register_gui_layers`, `native_text`,
`Text::translate` and `ClientViewClientHost::crosshair_target`) passed with no
`blocked(…)`. The exact pixel strings and the failure are quoted in `notes.md`.

| # | command | exact result | log |
|---|---|---|---|
| 0 | `cargo test --offline hud_segment_colours` with `hud_filled_segments` inverted to fill every segment | `assertion \`left == right\` failed / left: 27 / right: 24`, `test result: FAILED. 0 passed; 1 failed`, `TEST_EXIT:101` | `red-hud-rule.log` |
| 1 | `cargo test --offline` | `running 103 tests` · `test result: ok. 103 passed; 0 failed` | `sdk-test.log` |
| 2 | `cargo clippy --all-targets --offline -- -D warnings` | 0 warnings, `CLIPPY_EXIT:0` | `clippy.log` |
| 3 | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | clean, `FMT_EXIT:0` | `fmt.log` |
| 4 | `cargo horizon-mod check` (the file-level check) | `rftoolsbuilder 0.2.14 (native-mod, … for 26.3)`, 138,971 B, sha `68fbdf08…7047ac`, `CHECK_EXIT:0` | `file-check-fits.log` |
| 5 | `rm -f Cargo.lock && cargo horizon-mod build` ×2 | `CMP_IDENTICAL`, 138,971 B | `build.log`, `build2.log` |
| 6 | `cargo horizon-mod fits … --build 0a875da91dbb0fdcb7ba8c42c11341aa229af51a` | `0a875da  made for`, `FITS_PIN_EXIT:0` | `sdk-fits.log` |
| 7 | `cargo horizon-mod fits … --build 0b14f8acfd97fa2c750e42795249dcc981178ca4` | `0b14f8a  fits`, `FITS_OTHER_EXIT:0` | `sdk-fits-other.log` |
| 8 | `verify-sdk-package.py rftoolsbuilder` | `1/1 package(s) verified` | — |
| 9 | `bundle-game.sh` (23 stale tags moved aside) | `Compiling rftoolsbuilder (2 of 2)`, `native-0a875da-dcff0572b268` | `../rftoolsbuilder-e2e/bundle-game-build.log` |
| 10 | package e2e + control, `SELFTEST=1`, `SELFTEST=hud` | `PASS` + `EXIT:0`; `HUD pixels: 8244 / 23868 of the bar -> 9 of 27 cells (status says 9)`, look-away magenta 0; all three negatives `EXIT:1` | `../rftoolsbuilder-e2e/*.log` |
| 11 | `check-e2e-logs.py rftoolsbuilder-e2e --strict` | `logs=29 ok=29 missing-exit=0 bad-exit=0`, exit 0 | — |

The two `fits` runs used the **full 40-hex** build ids because the short
`--build 0a875da` form is not accepted by this launcher build.

## 0.2.13 (historical)

| # | command | exact result | log |
|---|---|---|---|
| 0 | the five planner tests written first, before the implementation | **33 compile errors**, `error[E0425]: cannot find type ShapeOperation in this scope`, `error[E0599]: no variant Composition found for enum runtime::Shape`, `TEST_EXIT:101` | `red-compose-compile.log` |
| 1 | `cargo test --offline` | `running 99 tests` · `test result: ok. 99 passed; 0 failed` | `sdk-test.log` |
| 2 | `cargo clippy --all-targets --offline -- -D warnings` | 0 warnings, `CLIPPY_EXIT:0` | `clippy.log` |
| 3 | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | clean, `FMT_EXIT:0` | `fmt.log` |
| 4 | `cargo horizon-mod check` | 557 API items, `Made for 0a875da.`, `CHECK_EXIT:0` | `check.log` |
| 5 | `rm -f Cargo.lock && cargo horizon-mod build` ×2 | `CMP_IDENTICAL`, 134,538 B | `build.log`, `build2.log` |
| 6 | `cargo horizon-mod check rftoolsbuilder.hmod` | `rftoolsbuilder 0.2.13 (native-mod, … for 26.3)`, 134,538 B, sha `1bd81b8f…d31`, `FILE_CHECK_EXIT:0` | `file-check-fits.log` |
| 7 | `cargo horizon-mod fits … --build 0a875da91dbb0fdcb7ba8c42c11341aa229af51a` | `0a875da  made for`, `FITS_PIN_EXIT:0` | `sdk-fits.log` |
| 8 | `cargo horizon-mod fits … --build 0b14f8acfd97fa2c750e42795249dcc981178ca4` | `0b14f8a  fits`, `FITS_OTHER_EXIT:0` | `sdk-fits-other.log` |
| 9 | `verify-sdk-package.py rftoolsbuilder` | `1/1 package(s) verified` | `verify-sdk-package.log` |
| 10 | package e2e + negatives | `PASS` + `EXIT:0`; control, `SELFTEST=1`, `SELFTEST=compose` `EXIT:1` | `../rftoolsbuilder-e2e/*.log` |
| 11 | `check-e2e-logs.py rftoolsbuilder-e2e --strict` | `logs=28 ok=28 missing-exit=0 bad-exit=0`, exit 0 | — |

The two `fits` runs used the **full 40-hex** build ids because the short
`--build 0a875da` form is not accepted by this launcher build.

## 0.2.12 (historical)

| # | command | exact result | log |
|---|---|---|---|
| 0 | the six planner tests written first, before the implementation | **52 compile errors**, `error[E0425]: cannot find value CHAMBER_RF_PER_CELL in this scope`, `error[E0433]: cannot find type ChamberMode in this scope`, `TEST_EXIT:101` | `red-chamber-compile.log` |
| 1 | `cargo test --offline` | `running 94 tests` · `test result: ok. 94 passed; 0 failed` | `sdk-test.log` |
| 2 | `cargo clippy --all-targets --offline -- -D warnings` | 0 warnings, `CLIPPY_EXIT:0` | `clippy.log` |
| 3 | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | clean, `FMT_EXIT:0` | `fmt.log` |
| 4 | `cargo horizon-mod check` | `RFTools Builder uses 545 items of the API (6 Part kinds, 1 associated item, 3 capabilitys, 129 fields or variants, 3 functions, 13 hooks, 27 hook arguments, 2 macros, 207 methods, 36 traits, 118 types). Made for 0a875da.` | `check.log` |
| 5 | `rm -f Cargo.lock && cargo horizon-mod build` ×2 | `CMP_IDENTICAL`, 127,791 B | `build.log`, `build2.log` |
| 6 | `cargo horizon-mod check rftoolsbuilder.hmod` | `rftoolsbuilder 0.2.12 (native-mod, … for 26.3)`, 127,791 B, sha `053c521d…37143e`, `FILE_CHECK_EXIT:0` | `file-check-fits.log` |
| 7 | `cargo horizon-mod fits … --build 0a875da91dbb0fdcb7ba8c42c11341aa229af51a` | `0a875da  made for`, `FITS_PIN_EXIT:0` | `sdk-fits.log` |
| 8 | `cargo horizon-mod fits … --build 0b14f8acfd97fa2c750e42795249dcc981178ca4` | `0b14f8a  fits`, `FITS_OTHER_EXIT:0` | `sdk-fits-other.log` |
| 9 | `verify-sdk-package.py rftoolsbuilder` | `1/1 package(s) verified` | — |
| 10 | package e2e + negatives | `PASS` + `EXIT:0`; control, `SELFTEST=1` and `SELFTEST=chamber` `EXIT:1` | `../rftoolsbuilder-e2e/*.log` |
| 11 | `check-e2e-logs.py rftoolsbuilder-e2e --strict` | `logs=27 ok=27 missing-exit=0 bad-exit=0`, exit 0 | — |

The two `fits` runs used the **full 40-hex** build ids because the short `--build
0a875da` form is not accepted by this launcher build.

## Red proof (0.2.12, verbatim)

```
error[E0425]: cannot find value `CHAMBER_RF_PER_CELL` in this scope
error[E0422]: cannot find struct, variant or union type `ChamberStatus` in this scope
error[E0433]: cannot find type `ChamberMode` in this scope
error[E0425]: cannot find function `chamber_plan` in this scope
error: could not compile `rftoolsbuilder` (lib test) due to 52 previous errors
TEST_EXIT:101
```

(`red-chamber-compile.log`.) The full `runtime.rs` was restored byte-for-byte
before the implementation was written.

## In-game legs

The game carries **both** `rftoolsbuilder` and `rftoolsbase` (the Builder's
recipe needs `rftoolsbase:machine_frame`, upstream's required parent):
`ports/_shared/evidence/rftoolsbuilder-e2e/bundle-game.sh` builds and exports it
(`Compiling rftoolsbase (1 of 2)` / `Compiling rftoolsbuilder (2 of 2)`,
new tag `native-0a875da-9323b713603a`). All stale `native-0a875da-*` tags were
removed first, so no previous build was reused.

| leg | command | result | log |
|---|---|---|---|
| package | `GAME=<bundle game> tools/e2e.sh` | **`PASS`** + `EXIT:0` | `../rftoolsbuilder-e2e/e2e-package.log` |
| unmodded control | `GAME=$CONTROL_GAME` | `FAIL: cannot give rftoolsbuilder:builder: this game does not carry the package` + `EXIT:1` | `e2e-control.log` |
| `SELFTEST=1` | the same game | `FAIL: built 24 cells, expected 25` + `EXIT:1` | `e2e-selftest.log` |
| `SELFTEST=chamber` | the same game | `FAIL: the chamber MOVE did not put the cow at the destination (expected x=-6)` + `EXIT:1` | `e2e-chamber-selftest.log` |
| `SELFTEST=shield` | the same game | `FAIL` + `EXIT:1` | `e2e-shield-selftest.log` |
| `SELFTEST=mover` (re-run) | the same game | `FAIL` + `EXIT:1` | `e2e-mover-selftest.log` |
| `SELFTEST=quarry` | the same game | `FAIL` + `EXIT:1` | `e2e-quarry-selftest.log` |
| `SELFTEST=void` | the same game | `FAIL` + `EXIT:1` | `e2e-void-selftest.log` |
| `SELFTEST=energy` | the same game | `FAIL` + `EXIT:1` | `e2e-energy-selftest.log` |
| `SELFTEST=filter` | the same game | `FAIL` + `EXIT:1` | `e2e-filter-selftest.log` |
| `SELFTEST=filterquarry` | the same game | `FAIL` + `EXIT:1` | `e2e-filterquarry-selftest.log` |
| `SELFTEST=pump` | the same game | `FAIL` + `EXIT:1` | `e2e-pump-selftest.log` |
| chunk load | `GAME=<bundle game> tools/e2e-chunkload.sh` | **`PASS`** + `EXIT:0` | `e2e-chunkload.log` |
| chunk-load control / `SELFTEST=chunkload` | the same script | `FAIL` + `EXIT:1` | `e2e-chunkload-control.log`, `e2e-chunkload-selftest.log` |
| log gate | `check-e2e-logs.py rftoolsbuilder-e2e --strict` | `logs=27 ok=27 missing-exit=0 bad-exit=0` | — |

The chamber phase's own numbers, from `e2e-package.log`:

```
chamber controller: rftoolsbuilder:space_chamber_controller; source builder: rftoolsbuilder:builder
source Builder charge: charged Builder at -10 101 -19: 0 -> 5000 FE (inserted 5000)
chamber charge: charged Space Chamber Controller at -13 101 -17: 0 -> 100000 FE (inserted 100000)
chamber move: Space Chamber Controller at -13 101 -17: Move mode, 27 cells, offset 6 0 0, 9 acted, 86500 FE
MOVE cow at destination -7 -20: 1; at source: 0
chamber status after MOVE: Space Chamber Controller at -13 101 -17: Move mode, 27 cells, offset 6 0 0, 9 acted, 86500 FE
chamber copy: Space Chamber Controller at -13 101 -17: Copy mode, 27 cells, offset 6 0 0, 9 acted, 73000 FE
COPY cow at source: 1; at destination -7: 0
destination Builder energy: Builder at -5 101 -19: energy 5000/1000000 FE, spent 0 FE, …
```

The last line is the in-game proof of the gate: the source Builder's saved
compound (its 5000 FE) was cloned onto the destination Builder by
`BlockEntityRef::data` → `LevelRef::set_block` → `BlockEntityRef::replace_data`.
Without that chain the destination would read 0 FE. Nine cells are acted on —
the 3×3 stone floor; the jar's `copyBlock` also skips an empty source cell.

## Do not read these as the current package

`retired-0.2.0/` holds the **0.2.0** measurements; `e2e-launcher*.log` are the
pre-SDK `.hnmod` leg's transcripts. Older artifacts' file-level numbers are in
the historical `notes.md` sections. They describe older artifacts, not this one.

## Reproduce

```sh
cd ports/rftoolsbuilder
cargo test --offline
cargo clippy --all-targets --offline -- -D warnings
rustfmt --edition 2024 --check src/lib.rs src/support.rs src/runtime.rs
cargo horizon-mod check
rm -f Cargo.lock && cargo horizon-mod build && cp target/horizon-mod/rftoolsbuilder.hmod .
cargo horizon-mod check rftoolsbuilder.hmod
cargo horizon-mod fits rftoolsbuilder.hmod --build 0a875da91dbb0fdcb7ba8c42c11341aa229af51a
cargo horizon-mod fits rftoolsbuilder.hmod --build 0b14f8acfd97fa2c750e42795249dcc981178ca4
python3 ../../ports/tools/verify-sdk-package.py rftoolsbuilder
eval "$(../../ports/_shared/evidence/rftoolsbuilder-e2e/bundle-game.sh env)"
GAME=$GAME CTL=$CTL E2E_TMP=$E2E_TMP SOCK=$SOCK bash tools/e2e.sh                       # PASS + EXIT:0
GAME=$CONTROL_GAME CTL=$CTL E2E_TMP=$E2E_TMP SOCK=$SOCK bash tools/e2e.sh               # EXIT:1 (control)
SELFTEST=chamber GAME=$GAME CTL=$CTL E2E_TMP=$E2E_TMP SOCK=$SOCK bash tools/e2e.sh      # EXIT:1
python3 ../../ports/tools/check-e2e-logs.py rftoolsbuilder-e2e --strict
```

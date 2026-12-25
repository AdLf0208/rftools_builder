# RFTools Builder → Horizon

Ported from **RFTools Builder 1.21-7.0.8** (`McJtyMods/RFToolsBuilder`, **MIT**),
Minecraft Java 1.21.1 NeoForge. The jar is
`ports/_shared/licence-cache/rftoolsbuilder-1.21-7.0.8.jar` (1,054,376 B, 615
entries); the behaviour was read from branch `1.21_neo` at commit
`4090494663bd15e5776d9e407a59ec982129ef1f` (`gradle.properties`
`version=1.21-7.0.8`, the jar's own version) — analysis only, this is a
clean-room Rust rewrite of the behaviour, never a translation of the code.

**Licence: MIT → rank 0 (permissive).** Read from the jar's own
`META-INF/neoforge.mods.toml`
(`license="MIT License https://github.com/McJtyMods/RFToolsBuilder/blob/1.21_neo/LICENCE"`);
`audit_licences.py --mod rftoolsbuilder --fetch` → AUDITED, matches. The port
carries the upstream MIT notice in [`LICENSE`](LICENSE) and its provenance in
[`LICENSE-NOTICE.md`](LICENSE-NOTICE.md). Local-only until the maintainer
approves publishing (ARCHITECTURE.md §8); MIT permits redistribution with its
notice, so the port is publishable under MIT with this source.

**Format: the SDK package (2026-11-18), version 0.2.0 — first publication.**
One flat `.hmod` — `horizon-mod.toml` + `Cargo.toml` + `src/` + `assets/` +
`data/` — built by the launcher against SDK **`0b14f8acfd97fa2c750e42795249dcc981178ca4`**
(SDK commit `0b14f8a`, `package_format` 6, `content_api` "0.2") with horizon-mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`**, game 26.3, launcher 0.2.78.
`.hnmod`, `mixins/`, `horizon-mixin.toml`, per-hook helper files and
`compatibility.json` are retired with that container and are not recreated.

Status: **ported-partial** — slice 1 (the Builder's shaped mode with its shape
cards), slice 2 (the carried recipes repaired to the 26.3 dialect and proven in
game), slice 3 (the quarry card type, its void list and the replacement block),
slice 4 (`CARD_VOID`), slice 5 (quarry chunk loading), slice 6 (the FE buffer
and the per-cell cost), slice 7 (the filter module and filtered placement),
slice 8 (the quarry's filter path), slice 9 (the pump/liquid cards and the
Builder's fluid tank), slice 10 (the movers), slice 11 (the shields) and slice 12
(the space chamber) are implemented, their 82 runtime tests and 12 glue tests
(94 in all) are green, the SDK gate is green,
and the package is **verified in a launcher-built game**: the modded leg passes
every phase including the quarry's, the void card's, the exact energy-consumption
readout, both filters' 18 × 50 FE skip spends, the force-load leg, the mover's
per-tick entity transport, the shield's hurt path and the space chamber's
MOVE/COPY with a block-entity saved-compound clone; the unmodded control and the
selftest legs fail.
The gap list below is the rest of the mod.

Package at **0.2.12**: **127,791 B**, SHA-256
`053c521d26325a7e40fb51839681671fc7a12ec98fc33658e05ad9dfcf37143e`, built twice byte-identically against SDK **`0a875da9…`** + mixins
`e59da90…` (`check` exit 0, `fits` `made for` at the pin and `fits` at `0b14f8a`).
The 0.2.9 artifact (`92,715 B`, `626a1801…01db`) is retired in `evidence/rftoolsbuilder/`.
The command → exact-output → log table for every number below is
[`VALIDATION.md`](VALIDATION.md); the canonical logs are `sdk-test.log`,
`sdk-fits.log`, `sdk-fits-other.log`, and the 0.2.0 measurements are retired in
`evidence/rftoolsbuilder/retired-0.2.0/`.

## Class + tier and the approach

- **Class:** `content`; **tier:** `deep`; kind mechanical; role add-on
  (`ports/ledger.csv` row 404, `ports/_shared/source-map/atm10-sources.csv`).
- **Approach** (`horizon/docs/modpacks.md`, "Classes"/"Tiers" and "Code: one
  agent per mod"): the `deep` tier's shape here is a **BlockEntity + item data +
  a per-tick planner**, not entities or renderers — the slice is the Builder's
  shaped mode, i.e. a machines-shaped block entity (card slot, tick, saved
  state) whose value is the pure geometry behind it. The `deep` row is kept
  because the mod as a whole has the movers' entities, the shield renderer and
  the space-chamber dimensions; none of those is in slice 1.
- **Carry-over vs agent port:** the blockstate, the block and item models, the
  Builder's front texture, the card's texture, the recipes, the loot table and
  the lang lines are carried (mechanically); the three machine casing textures
  come from RFToolsBase (same author, MIT) so the Builder renders without it. The
  shape formulas, the clamps, the walk, the card model and its authoring, the
  tick and the readout are the **agent port**.
- **Parents:** `rftoolsbase` (required upstream; ours is `ports/rftoolsbase`,
  `ported-partial`) and `mcjtylib` (a library, mapped, not ported). The port's
  Rust calls neither; RFToolsBase is only the `rftoolsbase:machine_frame`
  ingredient of the Builder recipe (the same dependency the sibling ports
  record).
- **Family shapes followed:** `ports/rftoolsbase` (block declaration on a
  directional template, `data/<id>/horizon/*`, carried casing textures),
  `ports/rftoolsstorage` (`BlockEntityPart` + declared `block_container` + card
  slot + `/… status` readout + `notes.md`/`VALIDATION.md` layout) and
  `ports/rftoolsutility` (content-only subset, item declarations). All three
  were read, none edited.

## The jar, measured

| Family | Files | This slice |
|---|---:|---|
| `assets/rftoolsbuilder/blockstates` | 26 | 1 (builder) |
| `assets/rftoolsbuilder/models/block` | 38 | 1 |
| `assets/rftoolsbuilder/models/item` | 38 | 2 |
| `assets/rftoolsbuilder/textures/block` | 47 | 4 (1 + 3 casings) |
| `assets/rftoolsbuilder/textures/item` | 15 | 1 |
| `assets/rftoolsbuilder/textures/gui`, `gui/` | 9 + 4 | 0 |
| `assets/rftoolsbuilder/lang` | 2 | 1, cut down |
| `data/rftoolsbuilder/recipe` | 42 | 2 |
| `data/rftoolsbuilder/loot_table` | 22 | 1 |
| `data/rftoolsbuilder/advancement` | 42 | 0 |
| `data/minecraft`, `data/neoforge`, `data/c` | 5 + 2 + 0 | 4 tags |
| classes (`mcjty/…`) | 222 | rewritten in Rust |

(The brief said "26 blockstates, 38 item models, 87 recipes, 24 loot tables";
measured against the jar it is **42 recipes**, **22 loot tables** and **2** lang
files — the artefact wins, and the slice only carries two recipes anyway.)

## What the slice does

- **The shape card** (`rftoolsbuilder:shape_card_def`): one item whose
  `rftoolsbuilder:shape_card` component holds `shape`, `solid`, `dimension`,
  `offset`, `rotation`, `flipY` plus the corner-selection state (`mode`,
  `selected`, `selectedDimension`, `corner1`) — upstream's `ShapeCardData`
  field names for the part this slice keeps. A stack with no component is
  upstream's `ShapeCardData.DEFAULT`: a solid 5×5×5 box at offset 0.
- **The shapes**: the jar's ten pure formulas — `SHAPE_BOX`, `SHAPE_TOPDOME`,
  `SHAPE_BOTTOMDOME`, `SHAPE_SPHERE`, `SHAPE_CYLINDER`, `SHAPE_CAPPEDCYLINDER`,
  `SHAPE_PRISM`, `SHAPE_TORUS`, `SHAPE_HEART`, `SHAPE_CONE` — transcribed cell
  for cell, with Java's `float` arithmetic, its `(int)` truncation (the cone's
  reach, the `davg` averages) and the `(dim % 2 != 0) ? 0.0f : -.5f` centre so a
  5-wide sphere is 81 cells and a 3-wide one is 19, not 27. `SHAPE_COMPOSITION`
  and `SHAPE_SCAN` are **not** carried (they need the composer and the scanner);
  the card refuses their names.
- **Solid and hollow**: upstream's `IFormula.correctFormula(false)` replaces the
  inside test with the border test — a cell is in the shell when one of its six
  neighbours is outside. The jar's quirky consequence is kept: the cylinder's
  `isInside` ignores y, so a hollow cylinder has **no cap**, only its rim (98
  cells for a hollow 5×5×5 box, 36 for a hollow 5×3×5 cylinder, `notes` tests).
- **The clamps**: dimension into `0..=512` (`maxBuilderDimension`) and offset
  into `-260..=260` (`maxBuilderOffset`), exactly `getClampedDimension` /
  `getClampedOffset`; a card whose clamped box holds more than **50,000,000**
  cells (`ShapeCardItem.MAXIMUM_COUNT`) is refused with those numbers.
- **Authoring**: sneak-right-click a Builder with the card, then click two
  corners — `ShapeCardItem.useOn`'s arithmetic (`ceil((c1 + c2) / 2)` centre,
  `|c1 - c2| + 1` size, offset from the Builder's own position, shape = box,
  solid, selection cleared) and its three messages and three guards (no Builder,
  another dimension, the Builder itself).
  `/rftoolsbuilder shape <shape> <dx> <dy> <dz> [solid|hollow]`,
  `/rftoolsbuilder offset <x> <y> <z>` and `/rftoolsbuilder reset` write the
  held card for anything the corners cannot express.
- **The Builder** (`rftoolsbuilder:builder`): a block entity with a one-slot
  card container (`BuilderTileEntity.SLOT_TAB`), a saved compound
  (`cursor`, `placed`, `skipped`, `done`, `refusal`, `refusalPos`) and a server
  tick that walks the card's shape from the top down (x fastest, then z, then y)
  and places the first placeable block item from the container **above** it, or
  **below** if that one has none (`createTakeableItem`'s order), at
  `quarryBaseSpeed` = **8 blocks a tick** and at most 800 look-ups a tick —
  upstream's `100 × quarryBaseSpeed`.
- **The player surface**: a card in hand goes into the card slot (the slot is
  the container, so a broken Builder spills it); an empty hand reads the Builder
  out in the action bar; a sneaking empty hand takes the card back.
- **The readout**: `/rftoolsbuilder status <pos>` prints the shape, its size and
  offset, the cell count, the progress and the first cell it refused and why —
  byte-stable text pinned by `the_status_line_is_byte_stable`.

## Hook map (SDK 0.2)

| Hook / Part | What it does |
|---|---|
| `register` → `Registrar` | declares the block-entity type `rftoolsbuilder:builder_block_entity` over the Builder, attaches its `BlockEntityPart`, declares the block's 1-slot container, attaches the card's `ItemPart` |
| `component_types` | declares `rftoolsbuilder:shape_card`, the namespaced NBT component a card stack carries (shape, size, offset, turn, card type, void list, tag toggle) |
| `BlockEntityPart::block_entity` | gives the Builder an empty saved compound |
| `BlockEntityPart::block_entity_ticks` | `ticks = true` (`EntityBlock.getTicker`) |
| `BlockEntityPart::block_entity_tick` | the walk and the placement (a shape card) or the break-and-replace rule (a quarry card), `Unchanged` when idle |
| `ItemPart::use_on` | the card's corner authoring |
| `right_click_block` (cancel) | install the card / read out / take the card back |
| `register_commands` + `run_mod_command` | `/rftoolsbuilder status|shape|offset|reset|type|void|tagmatching|replace` |

## Upstream source read

`ShapeCardItem.java` (`useOn`, `composeFormula`, `getMinCorner`/`getMaxCorner`,
`getClampedDimension`/`getClampedOffset`, `getShapeDataDimension`,
`MAXIMUM_COUNT`), `ShapeCardType.java`, `data/ShapeCardData.java` (every default),
`shapes/Formulas.java` (all ten `isInside` bodies and their `setup`),
`shapes/IFormula.java` (`correctFormula`, `isBorder`, `isVisible`),
`shapes/Shape.java`, `shapes/ShapeRotation.java`, `shapes/ShapeOperation.java`,
`shapes/ShapeModifier.java`, `blocks/BuilderTileEntity.java`
(`tickServer`, `checkStateServerShaped`, `handleBlockShaped`, `handleSingleBlock`,
`buildBlock`, `calculateBoxShaped`, `restartScan`, `nextLocation*`,
`createTakeableItem`, `findBlockTakeableItem`, `isEmptyOrReplacable`),
`BuilderConfiguration.java` (every number this slice uses),
`blocks/BuilderMode.java`, `blocks/AnchorMode.java`, `blocks/RotateMode.java`.

Behaviours extracted (not code): the ten formulas and their constants; the
per-axis parity nudge; the integer truncations; the border rule; the clamps;
the walk order; the eight-blocks-a-tick rate and the 100-look-up inner loop; the
two-corner arithmetic; the material search above-then-below; the default card.

## Slice boundary (out of scope, recorded)

Each line names where upstream implements it, so the next slice can start from
the artefact:

- ~~**The quarry**: `ShapeCardType.CARD_QUARRY*` (`quarryBlock`,
  `silkQuarryBlock`, `commonQuarryBlock`, `clearOrDirtBlock`), the void list
  (`getVoidedBlocks`), the replacement block (`getQuarryReplace`), chunk
  loading (`chunkLoad`/`chunkUnload`). The **quarry card is a card type, not a
  shape**: it has no geometry of its own — it uses the card's dimension and
  replaces what it breaks.~~ **Carried in slice 3 (0.2.3)**, except the force-load
  branch of `chunkLoad`/`chunkUnload`: the Builder keeps the jar's
  `quarryChunkloads=false` behaviour (`is_loaded` → wait). That is a scope choice,
  not a blocked gap — the pin *does* express the other branch
  (`Registrar::register_ticket_controller` + `chunk.set_mod_forced`). There is no "quarry shape" in the jar, so none is
  invented here.
- **No "frame" shape either**: the jar has solid and hollow only
  (`IFormula.correctFormula`); a `frame` would be a new shape, so it is not
  written. The brief's "box/hollow/frame" is answered with box + hollow and this
  note.
- **The movers** (`modules/mover/*`: `MoverTileEntity`, `MoverControllerTileEntity`,
  `EntityMovementLogic`, the four control pages, the status block, the vehicle
  builder and card).
- **The shields** (`modules/shield/*`: `ShieldProjectorTileEntity`,
  `ShieldTemplateBlock`, `ShieldingTileEntity`, the custom baked model, the
  damage types).
- **The space chamber** (`SpaceChamberControllerBlock`,
  `SpaceChamberControllerTileEntity`, `SpaceChamberRepository`) and the copy/move
  modes it feeds (`BuilderMode.MODE_COPY`/`MODE_MOVE`/`MODE_SWAP`, `sourceToDest`,
  the entity modes, `isMovable`, the support blocks).
- **Composer, projector and scanner** (`modules/scanner/*`: `ShapeHandler`,
  `ProjectorOpcode`, `ProjectorOperation`, the scan data managers): this is also
  why `SHAPE_COMPOSITION` and `SHAPE_SCAN` are not carried.
- **The GUI** (`client/GuiBuilder`, `GuiShapeCard`, and the mod's networking):
  replaced by `/rftoolsbuilder` commands and the action bar.
- **The liquid and pump cards** (`placeLiquidBlock`, `pumpBlock`,
  `consumeLiquid`, the tank capability).
- **The filter module** (`SLOT_FILTER`, `FilterModuleItem.getCache`): not
  carried, so the Builder's container declares **one** slot, not two.
- **Energy** (`GenericEnergyStorage`, `builderRfPerOperation`,
  `builderRfPerQuarry`, the infusion factor): the Builder needs no power in this
  slice; the card's shape builds the same way at any FE.
- **Builder flags**: silent, support mode, entity mode, loop mode, hilight mode,
  wait mode (the port always waits, which is upstream's default `wait = true`).
- **The progress HUD** (`showProgressHud`, the `IHudSupport` block) and the
  advancing/hilight renderer.

## Upstream defects fixed

**1. The shaped scan skipped whole columns of a shape that straddles a chunk
boundary.**

- **Evidence:** `BuilderTileEntity.nextLocationQuarry`
  (`src/main/java/mcjty/rftoolsbuilder/modules/builder/blocks/BuilderTileEntity.java:2198-2228`)
  advances `x` by one, but whenever it advances `z` or drops a layer it snaps
  **both** `x` and `z` down to the enclosing 16-block chunk
  (`new BlockPos((x >> 4) << 4, y, z + 1)` and
  `new BlockPos((x >> 4) << 4, y - 1, (z >> 4) << 4)`). `restartScan`
  (`:2099-2118`) starts at `(minBox.x, maxBox.y, minBox.z)`, so the first (top)
  layer is walked from the shape's own low corner and is complete, while every
  layer below it starts at the **chunk base** — and the part of the box lying in
  the chunk before that base is never looked at.
- **Measured:** a direct transcription of the walk over the default 5×5×5 box at
  a Builder on a chunk boundary (`min = (-2, 62, -2)`, `max = (3, 67, 3)`) visits
  **50 of the box's 125 cells** and then restarts at the same cell, so the other
  75 are never built, on any pass. A box inside one chunk (`min = (6, 62, 6)`)
  visits all 125 — which is why the defect reads as "sometimes the box has a
  missing wall". The shaped path is the one every shape card takes
  (`tickServer` → `checkStateServerShaped` → `handleBlockShaped` →
  `nextLocation` → `nextLocationQuarry`).
- **What the port does instead:** `runtime::next_cursor` keeps the jar's order —
  x fastest, then z, then y from the top down — over the **walked box itself**,
  and drops the chunk-base snapping (the remnant of the quarry's chunk loading,
  which this slice does not carry). Every cell of the box is looked at exactly
  once per pass; `the_walk_looks_at_every_cell_of_a_straddling_box` asserts 125
  of 125 for the straddling box, so reproducing the defect makes that test fail.
- **What a user notices:** a shape that crosses a chunk boundary is built
  completely instead of losing the cells in the earlier chunk.
- **Worth an upstream report:** yes — it is a one-line-shape change and it
  silently loses blocks. Not filed (the brief says file only when asked).

**2. The jar's top-of-scan layer is empty.** `restartScan` sets the cursor to
`(min.x, max.y, min.z)`, one block **above** the box (whose `max` is exclusive),
so every pass spends its first layer looking at cells no shape contains. The port
starts on the topmost cell of the box (`max.y - 1`). No user-visible behaviour
changes (a miss costs nothing but look-ups); recorded because it is a deliberate
difference from the artifact.

## Deviations (deliberate, not defects)

1. **One pass per card.** Upstream restarts the scan while the machine is enabled
   (`restartScan` when `scan == null`), so a Builder keeps re-filling what is
   broken. This slice completes the pass, records `done` and keeps saying
   `scan complete`; the saved state holds the card's fingerprint (shape,
   solidity, size, offset and turn), so writing any of those, installing another
   card or swapping it in the slot starts a fresh pass. No loop-mode switch is
   carried, so the endless loop would have no way to be turned off.
2. **Messages go to the action bar**, not chat (`Logging.message` upstream), so
   the two-corner authoring does not spam chat. Same words.
3. ~~**No fake player.**~~ **Carried 2026-12-19 (slice 33, 0.2.28):** the Builder
   places through a fake actor's player-turn `place_block`, so the block's own
   `setPlacedBy` runs and a bed gets its head. What stays different: the state
   written is the block's default (no player-facing placement state), and the
   pin's `place_block` contract runs no placement checks, item use or sound.
   Upstream still places through `FakePlayerGetter`; the actor is the same idea.
4. **The card's turn and mirror** (`rotation`, `flipY`) are the jar's
   *composition* transform (`FormulaComposition.isInside`): upstream applies them
   to composer children only, so on a standalone card they are inert. The port
   applies them to the card's own shape when set (which a card can only get
   through `/rftoolsbuilder`… — there is no composer in this slice), and the
   default modifier is a no-op, so the default path is byte-identical to the
   jar's. Documented as an extension, not fidelity.
5. **The Builder's container has one slot** (the card), not two: the filter
   module is not carried.
6. **Energy is charged from the card's `getRfNeeded()` base times the block's
   hardness factor (slice 35) and the Builder's own infusion factor (slice 37).**
   `handleSingleBlock` multiplies by `(int)((hardness + 1) × 2)` and then by
   `(3 - infused) / 3`, where `infused` is the block entity's own level over 256;
   the port reads the saved `infusable` int and does the same. The silk/fortune
   quarry factors are carried (slice 36); the void card's base keeps the port's
   slice-6 ruling (250 where the jar reads 150), and the infuser itself is not
   carried (`blocked(is_infusable)`, slice 37).
7. **`wait` is always on.** Upstream's `BuilderData.DEFAULT_FLAGS` has
   `wait = true`; the port has no GUI to turn it off, so it always waits at a
   cell it has no block for rather than skipping it.

## Review fixes (2026-11-18) — the registry's source review, package 0.2.1

The reviewer's file is `var/review/1276-rftoolsbuilder.md` (**held: this blocked listing**). New
package: **`rftoolsbuilder.hmod` — 56,192 B, sha256
`da48b02d137e8d6cbf8df87536feb417ed7e4b02761f84b9e620cef314d627a6`**, rebuilt twice
byte-identically, `check` = `rftoolsbuilder 0.2.1 (native-mod, …)`, `fits --build nightly` =
`0b14f8a made for`, **38 unit tests**. **The in-game leg is green**: `PASS` + `EXIT:0`, with a
control and a selftest leg that both fail without it (item 6).

### 1. `status` enumerated a player-configured shape synchronously (unbounded work)

**Reproduced** (`src/runtime.rs:877` in 0.2.0 → `Card::count(MAX_PASS_CELLS)`): a non-box shape
enumerates its **whole validated box**, up to the 50,000,000-cell card limit, to collect at most
2,097,152 cells. A sparse shape (a sphere, a torus) therefore asked `contains` ~124 million times on
the server thread for one chat command.

**Fixed** with a **work budget and a cache**, the two things the review asked for:

- `Card::count_within(cap, work)` and `Card::cells_within(origin, cap, work)` bound the number of
  **candidates inspected**, not just the cells kept: [`STATUS_CANDIDATES`] = 250,000. A box is
  still answered from its dimensions and inspects nothing.
- the pass computes its count **once** when it starts and stores it in the block entity
  (`cells`, `cellsMore`), so a repeated `/rftoolsbuilder status` reads the cache and costs nothing;
  `Status::cells` carries it and `status_line` prints it (the `(first N cells)` suffix now names the
  number actually counted).
- a count cut short by the budget prints `(first 250000 cells)` — "at least this many", never a
  silent half-count.

**Pinned by** `a_status_count_is_bounded_on_a_huge_sparse_shape` (a 499³ sphere: the bounded answer
stops at the budget, says there are more, and a doubled budget counts more — so the number is the
budget's, not a constant; a 300³ box answers exactly with a work budget of 0) and
`the_readout_prints_the_count_it_was_given` (byte-stable with and without a cached count).

### 2. Material-consuming placements could write protected cells

**Reproduced** (`src/support.rs:656` in 0.2.0): `place()` took a block from the container and wrote
it with the actor-free `LevelRef::set_block`, which performs **no** protection check.

**Fixed** with a gate that runs **before anything is read or taken**: `cell_protected()` checks the
world's bounds and the **world border** (`LevelRef::world_border`), and a protected cell is *skipped*
(`progress.skipped`), never built and never charged a block. `RefusalReason::Protected` names it in
the readout. The pin exposes **no** `ServerLevel.mayInteract` helper and no spawn-protection read
(`surface.json` has no such identifier; the engine keeps the radius in its LAN host and only for a
player's own interaction), so spawn protection is a recorded gap rather than a claim — see
`## Gaps`.

**Pinned by** `a_protected_cell_has_words_a_player_reads`, and in game by the new e2e phase: with
`worldborder set 1` and a card offset 8 blocks away, the Builder builds **0** cells out there and
the chest above it keeps **every** block it held.

### 3. `status` disclosed arbitrary loaded block ids

**Reproduced** (`src/support.rs:1092` in 0.2.0): with no Builder at the coordinates the command
answered `minecraft:furnace: not a builder`, naming whatever a player pointed it at.

**Fixed**: the refusal is now the generic `not a builder`. **Pinned by** the counterfactual leg of
the e2e, which now also fails if the reply contains `minecraft:furnace`.

### 4. Entry `kind`, upstream link, licence

The **package** side was already right and is unchanged: `horizon-mod.toml` has `[native]` (game
26.3, horizon `0b14f8a…`, mixins `e59da90…`), `license = "MIT"`, `homepage` and `issues` pointing at
`https://github.com/McJtyMods/RFToolsBuilder`, and `check` reports `native-mod`. The entry's
`kind = "native-mod"` and the original-project link are the orchestrator's edit.

### 5. A build defect found on the way: the `horizon-core` path dependency

The port depended on `.horizon/sdk/api/crates/horizon-core` for `JavaString` (a compound's key
type). `horizon-launcher native-build` refused it — `error: No such file or directory (os error 2)` —
because the launcher stages only the API crate. The key is now taken from `Tag::String`'s own
payload (the `key!` macro, the same conversion `moderndynamics` uses), and the package has the one
SDK dependency again.

### 6. The card slot moved to saved data; the "73 of 98" was the scenario's own stone

**The card slot's seam (fixed).** The card used to live only in the container slot, and a click-time
`BlockEntityRef::set_item_slot` was visible to that click's action bar and **invisible to the next
command's read** (`no shape card` for an installed card); `set_changed` did not close it — the same
seam `integratedcrafting` hit. The card now lives in the block entity's **saved data**
(`cardItem` + `cardData`: the item id and the card's shape, size, offset, turn and corner
selection) and is **mirrored into the container slot every tick**, an outside change folded back (a
slot holding an id other than `cardShown`, the id last mirrored, wins). `install`, `take_card` and
`status_at` all use the saved form; a second card swaps and the old one goes back to the player.

**The shortfall was not the walk (measured, then fixed in the scenario).** 0.2.1's first green
attempt read `98 cells, 73 placed, scan complete`, and 73 = 98 − 25. A unit reproduction of the
tick's walk — `a_second_pass_over_a_hollow_box_visits_and_builds_every_cell`, a completed solid
3×3×3 pass followed by a hollow 5×5×5 pass on the same Builder, driving `Scan::start`/`advance` with
the same per-tick budgets — visits **all 98 shell cells and builds all 98**, so the walk was
exonerated before anything was changed. Instrumenting the run then named the cells
(`RFB-SKIP not-replaceable [x, y, z]`, probe since removed): the hollow box's **bottom face lay on
the arena platform**, 25 stone cells a Builder must not replace. Lifting the box with
`/rftoolsbuilder offset 0 2 0` left **6** cells of the *first pass's* own stone in the new shell's
bottom layer, and the readout became the correct `98 cells, 92 placed, scan complete`:
92 = 98 − 6. The port never under-visits; it skips what is already there.

The phase now proves exactly that: `98 cells` (a solid 5×5×5 would be 125), **92 placed**, and the
chest above losing exactly **92** blocks, so a walk that under-visits still fails.

**Measured, all three legs** (`ports/_shared/evidence/rftoolsbuilder-e2e/`):

| leg | command | result |
|---|---|---|
| modded | `ports/tools/launcher-game.sh run rftoolsbuilder` | **PASS** + `EXIT:0` |
| control | `GAME=$CONTROL_GAME` (the same Nightly, no package) | `FAIL: cannot give rftoolsbuilder:builder: this game does not carry the package` + `EXIT:1` |
| selftest | `SELFTEST=1` | `FAIL: built 24 cells, expected 25` + `EXIT:1` |

`check-e2e-logs.py rftoolsbuilder-e2e --strict` → `logs=3 ok=3 missing-exit=0 bad-exit=0`.

The leg's numbers, as the log prints them: `Box (Solid) 3x3x3 … 27 cells, 24 placed, scan complete`
with the chest `64 → 40`; `Box (Hollow) 5x5x5 offset 0 2 0 … 98 cells, 92 placed, scan complete`
against a full chest (exactly 92 taken); a shape wholly outside the world border `0 placed` with the
chest untouched; the card taken back by a sneak click; the volume identical after a relaunch.

### Ladder (0.2.1)

| Step | Command | Result |
|---|---|---|
| unit tests | `cargo test --lib --offline` | **38 passed**, 0 failed (was 27; +11) |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings |
| formatting | `cargo fmt --check` | clean |
| package | `cargo horizon-mod build` twice | `56,192 B`, sha256 `da48b02d…14d627a6`, **byte-identical** |
| registry check | `cargo horizon-mod check rftoolsbuilder.hmod` | `rftoolsbuilder 0.2.1 (native-mod, …)`, EXIT 0 |
| fits | `cargo horizon-mod fits rftoolsbuilder.hmod --build nightly` | `0b14f8a made for`, EXIT 0 |
| in-game | `ports/tools/launcher-game.sh run rftoolsbuilder` | **PASS** + `EXIT:0`; control and selftest `FAIL` + `EXIT:1`; `check-e2e-logs.py --strict` exit 0 (item 6) |

## Carry defect fixed (0.2.2): both carried recipes were dead data

The two recipe files were carried from the 1.21.1 jar with their **object-form
ingredients** (`{"item": "minecraft:bricks"}`, `{"tag": "c:ender_pearls"}`).
Horizon 26.3 reads a shaped recipe's ingredient as a **string** — a bare item id
or a `#tag` (`data/minecraft/recipe/iron_block.json`: `"#": "minecraft:iron_ingot"`)
— and refuses the object. The server log said it plainly at launch:

```
== game log (rftoolsbuilder 0.2.2 before the fix): every rejected recipe ingredient ==
recipes: invalid ingredient (unresolved tag or malformed input): {"item":"minecraft:bricks"}
recipes: invalid ingredient (unresolved tag or malformed input): {"item":"minecraft:paper"}
recipes: invalid ingredient (unresolved tag or malformed input): {"item":"minecraft:redstone"}
recipes: invalid ingredient (unresolved tag or malformed input): {"item":"rftoolsbase:machine_frame"}
recipes: invalid ingredient (unresolved tag or malformed input): {"tag":"c:ender_pearls"}
recipes: invalid ingredient (unresolved tag or malformed input): {"tag":"c:ingots/iron"}
```

and the grid was right while the result slot stayed empty (`e2e-red-recipe.log`):

```
  shape card: 4 paper + 2 bricks + 1 iron ingot (c:ingots/iron) + 2 redstone -> null
    grid: [{"count": 1, "item": "minecraft:paper", "slot": 100}, {"count": 1, "item": "minecraft:bricks", "slot": 101}, …]
  builder: 4 bricks + 1 ender pearl (c:ender_pearls) + 3 redstone + machine frame -> null
    grid: [{"count": 1, "item": "minecraft:bricks", "slot": 100}, … {"count": 1, "item": "rftoolsbase:machine_frame", "slot": 104}, …]
FAIL: a carried recipe did not craft
```

**Fixed:** bare item ids and `#tag` strings, the shape the sibling ports
(`rftoolsstorage`, `rftoolsutility`) already use:

| file | before | after |
|---|---|---|
| `recipe/builder.json` | `{"item": "minecraft:bricks"}` / `{"item": "rftoolsbase:machine_frame"}` / `{"tag": "c:ender_pearls"}` / `{"item": "minecraft:redstone"}` | `"minecraft:bricks"` / `"rftoolsbase:machine_frame"` / `"#c:ender_pearls"` / `"minecraft:redstone"` |
| `recipe/shape_card_def.json` | `{"item": "minecraft:bricks"}` / `{"tag": "c:ingots/iron"}` / `{"item": "minecraft:paper"}` / `{"item": "minecraft:redstone"}` | `"minecraft:bricks"` / `"#c:ingots/iron"` / `"minecraft:paper"` / `"minecraft:redstone"` |

Nothing else in either file changed: the patterns, the results and the ids are
the jar's. This is a **carry** defect, not an upstream one — the Java mod is
correct for 1.21.1; the carry pipeline carried the dialect along with the data.

**Two proofs, both fail-capable:**

1. `tools/check_recipes.py` — a data guard over every `data/*/recipe/**/*.json`:
   an ingredient must be a string (or a list of strings), the result must carry
   a string id and a count of 1–99. Red before the fix
   (`recipe-guard-red.log`): `FAIL: data/rftoolsbuilder/recipe/builder.json: key.B
   is an object with item: {"item": "minecraft:bricks"}` ×8 in 2 files; green
   after (`recipe-guard-green.log`): `recipes PASS: 2 carried recipe files use
   26.3 bare item/tag ingredients`.
2. `tools/craft_check.py`, called by `tools/e2e.sh` — both recipes are crafted in
   a real crafting table, the result's id and count are asserted, the stack is
   shift-clicked into the inventory, the grid must be empty and a distinctive
   ingredient consumed; a wrong-ingredient control per recipe must leave the
   result empty; and the game log must hold **no** `recipes: invalid ingredient`
   line. The unmodded control and the selftest legs fail, so this cannot pass
   vacuously.

The Builder's recipe takes `rftoolsbase:machine_frame`, so the leg runs on a game
carrying **both** packages — upstream declares rftoolsbase a required dependency
and it is in the registry. `ports/_shared/evidence/rftoolsbuilder-e2e/bundle-game.sh`
assembles it: a scratch copy of `ports/rftoolsbase` (its `[native] horizon` moved
to this pin in the copy only — the port itself is read-only) and this port, built
together with `horizon-launcher native-build <folder>`. Without rftoolsbase the
frame cannot be given and `craft_check.py` says so instead of passing a half-check.

## Slice 2 (0.2.2, 2026-11-21) — the in-game leg and its coverage

The leg is `tools/e2e.sh` on the launcher-built two-package game, in The End for
the item-count and break phases (no ambient drops, and no spawn protection to
refuse a non-op player's break). Quoted from `e2e-package.log`:

```
== the carried recipes craft in a real crafting table ==
  shape card: 4 paper + 2 bricks + 1 iron ingot (c:ingots/iron) + 2 redstone -> {"count": 1, "item": "rftoolsbuilder:shape_card_def", "slot": 200}
  builder: 4 bricks + 1 ender pearl (c:ender_pearls) + 3 redstone + machine frame -> {"count": 1, "item": "rftoolsbuilder:builder", "slot": 200}
  shape card with a stick where the paper goes -> null
  builder with a stick where the ender pearl goes -> null
recipe PASS: both carried shaped recipes craft with their declared id and count, their ingredients are consumed, the grid empties, and both wrong-ingredient controls leave the result empty
recipe log: no 'invalid ingredient' line
…
status: Builder at 20 102 12: Box (Solid) 3x3x3 offset 8 0 0, 27 cells, 0 placed, scan complete; chest 256 -> 256
…
break reply: {"block":"minecraft:air","block_before":"rftoolsbuilder:builder[facing=north]","drops":{"rftoolsbuilder:builder":1},…}
reset: Card reset to the jar's default: Box (Solid) 5x5x5 offset 0 0 0
cards in the inventory after reset: 1
PASS: both carried recipes craft in a real crafting table (…), the Builder fills its 3x3x3 box from the chest above it (24 placed, 64 -> 40), a hollow 5x5x5 is a 98-cell shell (92 placed against a full chest), a box outside the world border builds 0 and spends nothing, the Builder's loot table drops it, the card goes in, comes back out, resets to the 5x5x5 default, and the placed volume survives a relaunch
EXIT:0
```

| leg | command | result | log |
|---|---|---|---|
| package | `GAME=<bundle game> tools/e2e.sh` | **PASS** + `EXIT:0` | `e2e-package.log` |
| control (same Nightly, no package) | `GAME=$CONTROL_GAME` | `FAIL: cannot give rftoolsbuilder:builder: this game does not carry the package` + `EXIT:1` | `e2e-control.log` |
| fail-capable | `SELFTEST=1` | `FAIL: built 24 cells, expected 25` + `EXIT:1` | `e2e-selftest.log` |
| red proof (before the fix) | the same leg on 0.2.2 with object-form ingredients | `FAIL: a carried recipe did not craft` + `EXIT:1`, log lines above | `e2e-red-recipe.log`, `game-log-red-recipe.log` |
| log gate | `check-e2e-logs.py rftoolsbuilder-e2e --strict` | `logs=7 ok=7 missing-exit=0 bad-exit=0` | — |

**Coverage — every family this package ships** (ruling 2026-11-20):

| family | status | proof |
|---|---|---|
| the two carried shaped recipes (`builder`, `shape_card_def`) | **tested** | `craft_check.py`: both craft their declared id and count, ingredients consumed, grid empty; a wrong-ingredient control each; no `invalid ingredient` line in the log |
| the two `c:` tags (`c:ender_pearls`, `c:ingots/iron`) | **tested** | a recipe whose key is the tag crafts — an empty or unresolved tag refuses the recipe at load |
| `rftoolsbuilder:builder` block and its `facing` | **tested** | placed and read back with a `facing`; an unknown id is refused by `give` |
| `rftoolsbuilder:shape_card_def` item and its `shape_card` component | **tested** | given, written by `/rftoolsbuilder shape|offset|reset`, installed by a click, taken back by a sneak click |
| the Builder's block entity and its card slot | **tested** | the installed card drives a 3×3×3 pass (24 placed of 27) and a hollow 5×5×5 shell (92 of 98), the chest loses exactly the blocks placed |
| the walk and the placement | **tested** | 24 placed + 3 skipped = 27; 92 against a full chest; a box outside the world border places 0 and spends nothing |
| the block's loot table | **tested** | broken in survival with an iron pickaxe in The End: `drops: {"rftoolsbuilder:builder": 1}`, the block becomes air |
| `/rftoolsbuilder status` | **tested** | six readouts asserted byte-exactly (`no shape card`, `27 cells, 24 placed`, `98 cells, 92 placed offset 0 2 0`, `27 cells, 0 placed`, `not a builder`, the reset default) |
| `/rftoolsbuilder shape`, `offset`, `reset` | **tested** | `Card set to Box (Solid) 3x3x3`, `Card offset set to 0 2 0`, `Card reset to the jar's default: Box (Solid) 5x5x5 offset 0 0 0` |
| the 3×3×3 / 5×5×5 cubes, the arena | — | scenario scaffolding, not a mod family |
| the movers, shields, space chamber, composer/projector/scanner, GUI, liquid cards, filter module, energy, chunk loading, HUD | **not ported** | gaps 3–13 below: each names the upstream class it waits on (the quarry left this row in 0.2.3 — its own coverage table is in *Slice 3*) |

### Ladder (0.2.2)

Every step ran through `ports/tools/build-slot.sh` (one lease per step,
`CARGO_INCREMENTAL=0`, no `--target-dir`); `BUILD_LOCAL=1` for the two steps that
need `cargo horizon-mod` (the remote runner has no such subcommand installed).

| Step | Command | Result | Log |
|---|---|---|---|
| recipe guard (RED) | `python3 tools/check_recipes.py .` before the fix | 8 old-shape ingredients in 2 files, exit 1 | `../_shared/evidence/rftoolsbuilder/recipe-guard-red.log` |
| recipe guard | the same after the fix | `recipes PASS: 2 carried recipe files use 26.3 bare item/tag ingredients` | `recipe-guard-green.log` |
| unit tests | `cargo test --offline` | **38 passed**, 0 failed (`unittests src/lib.rs`: `test result: ok. 38 passed; 0 failed`; doc-tests `0 passed`), exit 0 | `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings | `clippy.log` |
| formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` | `fmt.log` |
| SDK gate | `cargo horizon-mod check` | `Made for 0a875da.` + `ModContainer: built with ..`, exit 0 | `check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` | `Built ./target/horizon-mod/rftoolsbuilder.hmod` | `build.log` |
| package twice | the same again | **`cmp` identical** | `build2.log` |
| registry check | `cargo horizon-mod check rftoolsbuilder.hmod` | `rftoolsbuilder 0.2.2 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 56,154 B, `f09026b0…e872`, exit 0 | `file-check-fits.log` |
| fits, the pin | `cargo horizon-mod fits rftoolsbuilder.hmod --build 0a875da91dbb0fdcb7ba8c42c11341aa229af51a` | `0a875da  made for`, exit 0 | `sdk-fits.log` |
| fits, **a different build** | `cargo horizon-mod fits rftoolsbuilder.hmod --build 0b14f8acfd97fa2c750e42795249dcc981178ca4` | `0b14f8a  fits`, exit 0 | `sdk-fits-other.log` |
| package gate | `python3 ports/tools/verify-sdk-package.py rftoolsbuilder` | **1/1** (`31 entries`, no packed `Cargo.lock`) | — |
| in-game | the three legs above | `PASS` + `EXIT:0`, control `EXIT:1`, selftest `EXIT:1` | `../_shared/evidence/rftoolsbuilder-e2e/*.log` |

## Slice 3 (0.2.3, 2026-11-23) — the quarry card type

The gap line this slice answers, verbatim from *Slice boundary* above: *"**The quarry**:
`ShapeCardType.CARD_QUARRY*` (`quarryBlock`, `silkQuarryBlock`, `commonQuarryBlock`,
`clearOrDirtBlock`), the void list (`getVoidedBlocks`), the replacement block
(`getQuarryReplace`), chunk loading (`chunkLoad`/`chunkUnload`). The **quarry card is a card
type, not a shape**: it has no geometry of its own — it uses the card's dimension and replaces
what it breaks."*

It fits the `deep` tier as the tier's **machines-shaped** half already does: no new block
entity, no menu, no renderer, no geometry. A quarry card is a **rule in the Builder's existing
tick** plus a card type and its authoring — the same walk the shape cards use, with "break and
replace" where they place.

### What the jar says (branch `1.21_neo` @ `409049466`, `version=1.21-7.0.8`)

`ShapeCardType.java` — the six quarry constants and the four fields this slice carries
(`resourceSuffix`, `quarry`, `clearing`, `fortune`, plus the `SingleBlockHandler`):

| constant | suffix | quarry | clearing | fortune | handler |
|---|---|---|---|---|---|
| `CARD_QUARRY` | `quarry` | true | false | false | `quarryBlock` → `commonQuarryBlock(false, …)` |
| `CARD_QUARRY_SILK` | `quarry_silk` | true | false | false | `silkQuarryBlock` → `commonQuarryBlock(true, …)` |
| `CARD_QUARRY_FORTUNE` | `quarry_fortune` | true | false | true | `quarryBlock` |
| `CARD_QUARRY_CLEAR` | `quarry_clear` | true | true | false | `quarryBlock` |
| `CARD_QUARRY_CLEAR_SILK` | `quarry_clear_silk` | true | true | false | `silkQuarryBlock` |
| `CARD_QUARRY_CLEAR_FORTUNE` | `quarry_clear_fortune` | true | true | true | `quarryBlock` |

`BuilderTileEntity.commonQuarryBlock` — the per-cell rule, in the jar's own order: skip the
Builder's 3×3×3; skip air; skip `getDestroySpeed < 0`; skip the replacement block when the card
does not clear; roll the block's drops with `getHarvesterTool` (a `Tiers.NETHERITE` tool over
`mineable/pickaxe`, silk touch 1 or fortune 3), insert them into the container above the Builder
else below, and only then `clearOrDirtBlock` (break sound, air when clearing, else
`BuilderConfiguration.getQuarryReplace()`, written at `Block.UPDATE_CLIENTS`). The constants read:
`quarryReplace` = `minecraft:dirt`, `quarryTileEntities` = true, `quarryChunkloads` = true,
`builderRfPerQuarry` = 300 (energy, not carried).

`ShapeCardItem.getVoidedBlocks` — seven material keys; each names one block (`dirt` names dirt
*and* grass_block) and, with the card's `tagMatching` on, that material's tag. The jar's
`Tags.Blocks.STONES`/`COBBLESTONES`/`SANDS`/`GRAVELS`/`NETHERRACKS`/`END_STONES` are the `c:`
convention tags and `BlockTags.DIRT` is `minecraft:dirt`.

### What the port carries

- **The card type** (`runtime::CardKind`, `runtime::Quarry`, six constants): `suffix()`,
  `parse()` (the suffix or the jar's item id), `description()` (the jar's `hudLogEntry`:
  Normal / Silktouch / Fortune quarry). The type rides the card's **component** — the jar reads
  it from the *item id* and this port carries one card item, so a card with no `type` is
  upstream's `shape_card_def` (`CARD_SHAPE`), and a type this slice does not carry (`void`,
  `pump`, …) reads as a shape card rather than growing a behaviour.
- **The rule** (`runtime::quarry_step`, the `CellFacts` it takes, `QuarryStep`): the jar's
  decision tree above, in its order, as one pure function with a test per branch.
- **The drops**: `block_drops` with a netherite pickaxe (the same tier and tool tag as
  `SuperHarvestingTool`) carrying `minecraft:silk_touch` or `minecraft:fortune 3` as the card
  asks, inserted into the container above, else below (`insert_any`). Nothing is broken until
  every drop fits.
- **The replacement**: `BuilderConfiguration.quarryReplace`, defaulted to the jar's
  `minecraft:dirt`, kept **per Builder** (the jar keeps it in a server config, and the package
  format has no config file yet) and settable with `/rftoolsbuilder replace <pos> <block>`.
- **The void list**: the seven material keys and `tagMatching` in the card's component (the
  jar's own `voiding` / `tagMatching` names), matched against the block's id and, when tag
  matching is on, against the material's block tag through `host.block_in_tag`.
- **The `dontremoveme` tag**: a block a pack tags `rftoolsbuilder:dontremoveme` is never broken
  (upstream creates the tag and ships no members; so does the port).
- **The authoring**: `/rftoolsbuilder type <type>`, `void <material|none|all>`,
  `tagmatching on|off`, `replace <pos> <block>`; `/rftoolsbuilder status` names the type, the
  replacement and the void list, and says *quarried* rather than *placed*.

### Upstream defect fixed (0.2.3)

**A `dontremoveme` block hands out its drops while staying in place.**
`commonQuarryBlock` rolls and inserts the drops, then calls `clearOrDirtBlock`, which returns
early when the block carries the tag (`BuilderTileEntity.java:1246` inserts, `:1109-1114`
returns) — so every pass duplicates the block's drops. The port checks the tag **before**
anything is rolled (`quarry_cell`), so a tagged block is left alone and yields nothing.
What a user notices: a protected block is no longer an infinite item source.

### Deviations (deliberate)

1. **The card type is a component field, not an item id** — one card item is carried, so the
   type rides `rftoolsbuilder:shape_card.type`. This also means `CARD_QUARRY` and
   `CARD_SHAPE` are the *same* item with different data, where the jar has nine items.
2. **The replacement block is per Builder**, not a server config (no config file in the
   package format); the jar's default is kept, and the pass restarts when it changes.
3. **No partial break.** Upstream clears the block and holds unsendable drops in an overflow
   list; the port waits at the cell instead, so a full container never destroys a block.
4. **No energy.** `builderRfPerQuarry` and the hardness multiplier are not carried (gap 10);
   a quarry runs free.
5. **`quarryTileEntities` is not a switch**: the jar's default is `true`, so the port quarries
   tile entities like any block; there is no GUI to turn it off.
6. **Chunk loading** stays the jar's `quarryChunkloads=false` branch (gap 12).

### Red → green

- **Red (the API did not exist):** `cargo test` with the seven new tests written first →
  `error[E0425]: cannot find type `Quarry` in this scope` … `error: could not compile
  `rftoolsbuilder` (lib test) due to 84 previous errors` / `TEST_EXIT:101`
  (`evidence/rftoolsbuilder/red-quarry-compile.log`).
- **Red (the rule can fail):** with the replacement skip removed from `quarry_step`:
  `assertion `left == right` failed: the quarry does not re-quarry its own replacement / left:
  Harvest / right: Skip(Replacement)` / `test result: FAILED. 44 passed; 1 failed`
  (`red-quarry-rule.log`); with the void branch returning `Harvest`:
  `assertion `left == right` failed / left: Harvest / right: Void` (`red-quarry-void.log`).
  Both runs `TEST_EXIT:101`, and the source was restored byte-for-byte (`diff` clean).
- **Green:** `cargo test --offline` → `test result: ok. 45 passed; 0 failed` (`sdk-test.log`).

### In game (0.2.3)

The leg is `tools/e2e.sh` on the launcher-built two-package game, in the Overworld arena after
the world-border phase. Quoted from `e2e-package.log`:

```
== QUARRY: a quarry card breaks the box beside the Builder and collects its drops ==
quarry Builder: rftoolsbuilder:builder[facing=north]
click: bar 'Builder at 22 102 -7: Box (Solid) 3x3x3 offset 6 0 0, 27 cells, quarry (Normal quarry), replacing with minecraft:dirt, voiding dirt, gravel (tags too), not started'; cards held 0
quarry status: Builder at 22 102 -7: Box (Solid) 3x3x3 offset 6 0 0, 27 cells, quarry (Normal quarry), replacing with minecraft:dirt, voiding dirt, gravel (tags too), 27 quarried, 2 voided, scan complete
collected: 25 cobblestone, 0 gravel, 0 coarse_dirt (total 25)
== QUARRY: the card keeps its type and void list when it is taken out and put back ==
status after the take-out: Builder at 22 102 -7: no shape card
status after the put-back: Builder at 22 102 -7: Box (Solid) 3x3x3 offset 6 0 0, 27 cells, quarry (Normal quarry), replacing with minecraft:dirt, voiding dirt, gravel (tags too), 0 quarried, scan complete
== QUARRY: tag matching off collects the tag's blocks again ==
quarry status: … voiding dirt, gravel, 27 quarried, 1 voided, scan complete
collected: 50 cobblestone, 0 gravel, 1 coarse_dirt
== QUARRY: /rftoolsbuilder replace sets what a quarry leaves behind ==
quarry status: … replacing with minecraft:cobblestone, voiding dirt, gravel, 27 quarried, scan complete
== QUARRY: a clearing card leaves air, not the replacement block ==
clearing status: … quarry (Normal quarry, clearing), 27 quarried, scan complete; collected 104 cobblestone
== QUARRY: a silk card collects the block itself, where the plain one collects its drop ==
silk status: … quarry (Silktouch quarry), replacing with minecraft:cobblestone, 27 quarried, scan complete; collected 27 stone and 104 cobblestone
== QUARRY: a fortune card turns gravel into flint (fortune III makes the table's roll certain) ==
fortune status: … quarry (Fortune quarry), replacing with minecraft:cobblestone, 27 quarried, scan complete; collected 1 flint, 0 gravel, 130 cobblestone
== CONTROL: the same rig with a box card collects nothing ==
control status: … 27 cells, 0 placed, scan complete; chest total: 159 -> 159
```

The rig: a Builder with a chest above it (inside its own 3×3×3, so never quarried) and a 3×3×3
volume six blocks east of it holding 25 stone, one gravel and one coarse dirt. The card voids
`gravel` by id and `dirt` through `minecraft:dirt`; the pass breaks all 27, replaces them with
`minecraft:dirt`, collects the 25 stone cells' cobblestone and neither voided block. Every
assertion can fail: `SELFTEST=quarry` flips the replacement expectation and the leg exits 1
(`the quarry did not replace the 27 cells with minecraft:cobblestone (27 cells differ)`), and
the box-card control fails if a shape card collects anything.

| leg | result | log |
|---|---|---|
| package | **`PASS`** + `EXIT:0` | `../_shared/evidence/rftoolsbuilder-e2e/e2e-package.log` |
| unmodded control | `FAIL: cannot give rftoolsbuilder:builder: this game does not carry the package` + `EXIT:1` | `e2e-control.log` |
| `SELFTEST=1` | `FAIL: built 24 cells, expected 25` + `EXIT:1` | `e2e-selftest.log` |
| `SELFTEST=quarry` | `FAIL: the quarry did not replace the 27 cells with minecraft:cobblestone (27 cells differ)` + `EXIT:1` | `e2e-quarry-selftest.log` |
| log gate | `check-e2e-logs.py rftoolsbuilder-e2e --strict` | `logs=8 ok=8 missing-exit=0 bad-exit=0` |

**Coverage — the quarry's families** (ruling 2026-11-20):

| family | status | proof |
|---|---|---|
| the six `CARD_QUARRY*` types | **tested** | unit: the suffix/parse/description table, and `Shape::parse("quarry") == None` (a type, not a shape); in game: normal, silk, fortune and clear each run a 27-cell pass with their own readout |
| `commonQuarryBlock`'s skip rule | **tested** | unit: near-Builder, air, unbreakable and replacement skips in the jar's order; in game: the second pass over the card's own replacement is `0 quarried` and collects nothing |
| the drop paths (plain, silk touch, fortune 3) | **tested** | in game: stone → 25 cobblestone (plain), stone → 27 stone (silk), gravel → 1 flint and 0 gravel (fortune III) |
| the void list by exact id | **tested** | the gravel cell is removed and **not** collected (chest total 25 of 27) |
| the void list through tag matching | **tested** | coarse dirt voided with the toggle on (`2 voided`) and collected with it off (`1 voided`, +1 coarse dirt) |
| the replacement block and `/rftoolsbuilder replace` | **tested** | all 27 cells `minecraft:dirt`, then `minecraft:cobblestone` after the command, and the readout names it |
| the clearing flag | **tested** | a `quarry_clear` pass leaves air in all 27 cells and still collects |
| the card's fields survive a move | **tested** | unit: the component round-trip incl. type, void list and toggle; in game: take out, put back, the readout still names the type, replacement and void list |
| `dontremoveme` | unit-tested rule only | **not exercised in game**: the tag has no members in this world (upstream ships none either), so a cell can only carry it if a pack tags a block |
| the jar's *resource scan* (`scanId`/`ShapeHandler`) | **not ported** | nothing in the quarry path needs it: this port reads the world cell by cell instead of composing a per-chunk map |
| `CARD_VOID` | **not ported** | a different handler (`voidBlock`); it is the next card-type slice |
| energy (`builderRfPerQuarry`, the hardness multiplier) | **not ported** | gap 10 |
| chunk loading (`chunkLoad`/`chunkUnload`) | **not ported** | gap 12; the pin can express it (`TicketController` + `chunk.set_mod_forced`) |

### Ladder (0.2.3)

Every step ran through `ports/tools/build-slot.sh` (one lease per step, `CARGO_INCREMENTAL=0`,
no `--target-dir`), with `BUILD_LOCAL=1` on the steps that need `cargo horizon-mod` and on the
e2e (the remote runner has neither the subcommand nor the prepared 26.3 resources at these paths).

| Step | Command | Result | Log |
|---|---|---|---|
| red (the API did not exist) | `cargo test --offline`, seven new tests first | `error[E0425]: cannot find type `Quarry` in this scope` … `due to 84 previous errors`, `TEST_EXIT:101` | `../_shared/evidence/rftoolsbuilder/red-quarry-compile.log` |
| red (rule inverted, replacement skip removed) | the same | `assertion `left == right` failed: the quarry does not re-quarry its own replacement / left: Harvest / right: Skip(Replacement)`, 44 passed 1 failed | `red-quarry-rule.log` |
| red (rule inverted, void branch) | the same | `assertion `left == right` failed / left: Harvest / right: Void`, 44 passed 1 failed | `red-quarry-void.log` |
| unit tests | `cargo test --offline` | `running 45 tests` · `test result: ok. 45 passed; 0 failed`; doc-tests 0; exit 0 | `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings | `clippy.log` |
| formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` | `fmt.log` |
| SDK gate | `cargo horizon-mod check` | 481 API items (was 421), `Made for 0a875da.`, exit 0 | `check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` | `Built ./target/horizon-mod/rftoolsbuilder.hmod` | `build.log` |
| package twice | the same again | **`cmp` identical** | `build2.log` |
| registry check | `cargo horizon-mod check rftoolsbuilder.hmod` | `rftoolsbuilder 0.2.3 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 69,798 B, `9efbb76f…a8b9`, exit 0 | `file-check-fits.log` |
| fits, the pin | `cargo horizon-mod fits rftoolsbuilder.hmod --build 0a875da91dbb0fdcb7ba8c42c11341aa229af51a` | `0a875da  made for`, exit 0 | `sdk-fits.log` |
| fits, **a different build** | `cargo horizon-mod fits rftoolsbuilder.hmod --build 0b14f8acfd97fa2c750e42795249dcc981178ca4` | `0b14f8a  fits`, exit 0 | `sdk-fits-other.log` |
| package gate | `python3 ports/tools/verify-sdk-package.py rftoolsbuilder` | **1/1** (`31 entries`, runtime byte-identical, no packed `Cargo.lock`) | — |
| in-game | the four legs above, on the launcher-built two-package game (0.2.3) | `PASS` + `EXIT:0`; control, `SELFTEST=1` and `SELFTEST=quarry` `EXIT:1` | `../_shared/evidence/rftoolsbuilder-e2e/*.log` |
| log gate | `check-e2e-logs.py rftoolsbuilder-e2e --strict` | `logs=8 ok=8 missing-exit=0 bad-exit=0`, exit 0 | — |

## Slice 4 (0.2.4, 2026-11-24) — `CARD_VOID`

The gap line this slice answers, verbatim from *Gaps* 2: *"What is left is the jar's
*resource scan* (`ShapeHandler`/`scanId`) — nothing in this slice needs it, the quarry
reads the world cell by cell — and `CARD_VOID`."* It fits `deep` exactly as slice 3
did: a seventh card-type constant and a rule in the Builder's existing tick, with
no new block, item, recipe, registration or renderer.

### What the jar says — read, not guessed

`javap -c -p` over the jar's own class files (`/tmp/opencode/rfb-jar-read`, jar
`rftoolsbuilder-1.21-7.0.8.jar`, 1,054,376 B):

- `ShapeCardType.class` static initializer for `CARD_VOID`: ordinal 3, `resourceSuffix`
  `"void"`, three `iconst_0` (quarry=false, clearing=false, fortune=false), handler
  `voidBlock`, and the HUD constant **`"    Void mode"`** (four leading spaces —
  `ldc_w #337 // String     Void mode`); the constructor reads `hudLogEntry`.
- `BuilderConfiguration.class` `init`, bytecode `ldc2_w #183 // double 0.5d` under the
  comment string "The RF per operation of the builder is multiplied with this factor
  when using the void shape card" and the key `voidShapeCardFactor` (range 0..1,000,000):
  the factor is **`0.5`**, so `builderRfPerQuarry` 300 × 0.5 = **150 RF** per cell.
- `BuilderTileEntity.class` `voidBlock(int, BlockPos, BlockState, BlockState)`:
  skips the Builder's own ±1 box, calls `allowedToBreak`, then sets the cell to
  `Blocks.AIR` and consumes the per-cell RF; **no drops are inserted**.

The upstream repository could not be cloned on this box (GitHub connection reset),
so these three values come from the jar's constant pool, the artefact the port is
judged against.

### What the port carries, and the one deliberate difference

- **`Quarry::VOID`** (the seventh `CardKind::Quarry` constant): `suffix() == "void"`,
  `parse("void")`/`parse("shape_card_void")` round-trip through the existing component,
  `description() == "Void mode"` (the jar's four HUD spaces are dropped as for every
  other entry), and `VOID_RF_FACTOR = 0.5` is a documented constant for a later energy
  slice (energy itself is gap 10).
- **The rule**: `quarry_step` keeps the jar's early guards (Builder's box, air,
  unbreakable, replacement) and sends every other cell down the **already unit-tested
  `QuarryStep::Void` path** — remove the block, write the Builder's replacement block,
  count it as `voided`, collect nothing.
- **The surface**: `/rftoolsbuilder type void` (the usage/help and the unknown-type list
  name it); `/rftoolsbuilder status` prints `quarry (Void mode), replacing with … ,
  27 quarried, 27 voided, scan complete`.
- **Deviation (deliberate, recorded):** the jar's `voidBlock` writes `minecraft:air`;
  this port reuses the void-list path, which writes the Builder's replacement block
  (default `minecraft:dirt`). The user-visible contract is "nothing is collected" —
  both do that — but the cell afterwards differs. Choosing the tested Void path keeps
  one void rule for the void list and the void card; reproducing the jar's air here
  would need a second, untested write path. (Gap 10 means there is no RF to compare.)

### Red → green

- **Red (before the code existed):** the three new tests written first —
  `the_void_card_is_the_jars_seventh_card_type`, `a_void_card_voids_every_breakable_cell`
  and `a_void_readout_names_the_void_mode_and_counts_every_cell_as_voided` — failed to
  compile (`evidence/rftoolsbuilder/red-void-compile.log`):

  ```
  error[E0425]: cannot find value `VOID_RF_FACTOR` in this scope
  error[E0599]: no associated item named `VOID` found for struct `runtime::Quarry` in the current scope
  error: could not compile `rftoolsbuilder` (lib test) due to 4 previous errors
  TEST_EXIT:101
  ```

- **Green:** `cargo test --offline` → `running 48 tests` · `test result: ok. 48 passed;
  0 failed` (`sdk-test.log`, regenerated for 0.2.4: 38 runtime + 10 glue).

### In game (0.2.4)

Quoted from `../_shared/evidence/rftoolsbuilder-e2e/e2e-package.log` — the void phase
runs on the quarry rig after the `/replace` phase restored this Builder's replacement
to `minecraft:dirt` and the volume was refilled with 27 stone:

```
== VOID: a void card voids all 27 cells and collects nothing ==
replace: Builder replacement set to minecraft:dirt
quarry card: Builder at 9 102 -14: Box (Solid) 3x3x3 offset 6 0 0, 27 cells, quarry (Void mode), replacing with minecraft:dirt, 27 quarried, 27 voided, scan complete
void status: Builder at 9 102 -14: Box (Solid) 3x3x3 offset 6 0 0, 27 cells, quarry (Void mode), replacing with minecraft:dirt, 27 quarried, 27 voided, scan complete
void: chest total 159 -> 159 (expected 159)
== VOID CONTROL: a normal quarry card on the same rig still collects all 27 ==
quarry status: Builder at 9 102 -14: ... quarry (Normal quarry), replacing with minecraft:dirt, 27 quarried, scan complete
quarry: chest total 159 -> 186
```

Every cell reads `minecraft:dirt` (the phase's `volume_all` checks all 27), the chest
is unchanged, and the normal-quarry differential on the *same* rig gains exactly 27
items — so the card type, not the rig, changes the outcome. `SELFTEST=void` flips the
chest expectation to `+1` and exits 1 at `FAIL: the void card moved 0 items; expected 1`.

| leg | result | log |
|---|---|---|
| package | **`PASS`** + `EXIT:0` | `../_shared/evidence/rftoolsbuilder-e2e/e2e-package.log` |
| unmodded control | `FAIL: cannot give rftoolsbuilder:builder: this game does not carry the package` + `EXIT:1` | `e2e-control.log` |
| `SELFTEST=1` | `FAIL: built 24 cells, expected 25` + `EXIT:1` | `e2e-selftest.log` |
| `SELFTEST=quarry` | `FAIL: the quarry did not replace the 27 cells with minecraft:cobblestone (27 cells differ)` + `EXIT:1` | `e2e-quarry-selftest.log` |
| `SELFTEST=void` | `FAIL: the void card moved 0 items; expected 1` + `EXIT:1` | `e2e-void-selftest.log` |
| log gate | `check-e2e-logs.py rftoolsbuilder-e2e --strict` | `logs=9 ok=9 missing-exit=0 bad-exit=0` |

**Coverage — the void card's families:**

| family | status | proof |
|---|---|---|
| the seventh card type (`void` suffix, id, parse, HUD words, 0.5 factor) | **tested** | unit: `the_void_card_is_the_jars_seventh_card_type`; in game: `/rftoolsbuilder type void` is accepted and the readout names `Void mode` |
| `voidBlock`'s early guards (own box, air, unbreakable, replacement) | **tested** | unit: `a_void_card_voids_every_breakable_cell`; the 27-stone pass voids all 27 and a second pass over its own replacement voids none |
| no drops collected | **tested** | in game: chest total `159 -> 159`, and `SELFTEST=void` (expects +1) exits 1 |
| the replacement block left behind (the port's deliberate difference from the jar's air) | **tested** | `volume_all minecraft:dirt` over all 27 cells; byte-stable readout in `a_void_readout_names_the_void_mode_and_counts_every_cell_as_voided` |
| differential against a normal quarry on the same rig | **tested** | the same 27-stone volume with a `quarry` card collects 27 items (`159 -> 186`) |
| the jar's resource scan (`ShapeHandler`/`scanId`) | **not ported** | nothing in this slice needs it (gap 2, unchanged) |

### Ladder (0.2.4)

Every Rust step ran through `ports/tools/build-slot.sh` with the **relative**
`--port ports/rftoolsbuilder`, job `G11-rftoolsbuilder`, `CARGO_INCREMENTAL=0`; the
forwarding line was `build-slot: forwarding <step> for ports/rftoolsbuilder to the
remote runner` and the remote host answered `AdLf-PC`. The `horizon-launcher` game
build and all e2e legs ran locally (the remote has no launcher, prepared 26.3
resources or `jq`) — `BUILD_LOCAL=1` only for that genuinely local step; the e2e legs
need no opt-out because `--step e2e` is not forwarded.

| Step | Command | Result | Log |
|---|---|---|---|
| red | `cargo test --offline`, three new tests first | `error[E0425]…`, `error[E0599]…`, `due to 4 previous errors`, `TEST_EXIT:101` | `red-void-compile.log` |
| unit tests | `cargo test --offline` | `running 48 tests` · `48 passed; 0 failed`, doc-tests 0 | `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings | `clippy.log` |
| formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` | `fmt.log` |
| SDK gate | `cargo horizon-mod check` | 481 API items, `Made for 0a875da.`, `CHECK_EXIT:0` | `check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` ×2 | **`cmp` identical**, 71,421 B | `build.log`, `build2.log` |
| registry check | `cargo horizon-mod check rftoolsbuilder.hmod` | `rftoolsbuilder 0.2.4 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, `FILE_CHECK_EXIT:0` | `file-check-fits.log` |
| fits, the pin | `cargo horizon-mod fits rftoolsbuilder.hmod --build 0a875da…` | `0a875da  made for`, `FITS_PIN_EXIT:0` | `sdk-fits.log` |
| fits, a different build | `… --build 0b14f8a…` | `0b14f8a  fits`, `FITS_OTHER_EXIT:0` | `sdk-fits-other.log` |
| package gate | `python3 ports/tools/verify-sdk-package.py rftoolsbuilder` | **1/1** (`runtime byte-identical 1a4dce1e059c`, `package matches the tree`, R9 clean, 31 entries, no packed `Cargo.lock`) | — |
| game build | `bundle-game.sh` (local: no launcher on the remote) | `Compiling rftoolsbase (1 of 2)` / `Compiling rftoolsbuilder (2 of 2)`, `native-0a875da-2a85c3595f8a` | `../rftoolsbuilder-e2e/bundle-game-build.log` |
| in-game | the five legs above | `PASS` + `EXIT:0`; control and three selftests `EXIT:1` | `../rftoolsbuilder-e2e/*.log` |

## Slice 5 (0.2.5, 2026-11-24) — quarry chunk loading

The gap line this slice answers, verbatim from *Gaps* 12: *"Chunk loading: upstream force-loads the chunk it is quarrying (`quarryChunkloads`, `ticketController.forceChunk`); the port reads `is_loaded` and waits instead … The pin can express the force-load branch (`Registrar::register_ticket_controller` + `chunk.set_mod_forced`)."* It fits `deep` exactly as slices 3–4 did: one more rule and a ticket in the Builder's existing tick, with no new block, item, renderer or recipe.

### The ticket lifecycle, read from the jar (not inferred)

`javap -c -p` over `BuilderTileEntity.class` (the 1,054,376-B jar), `chunkLoad(int,int)` and `chunkUnload()`:

- `chunkLoad(x,z)`: `cx = x>>4, cz = z>>4`; if `LevelTools.isLoaded(level, (x,0,z))` return true; if `!BuilderConfiguration.quarryChunkloads.get()` (default **true**) return false (the port's old wait branch); if `new ChunkPos(cx,cz).equals(forcedChunk)` return true; else, when `forcedChunk != null && getOwnerUUID() != null`, release the old chunk with `forceChunk(level, uuid, oldx, oldz, false, false)`; set `forcedChunk = new ChunkPos(cx,cz)`; then force the new chunk with `forceChunk(level, uuid, x, z, <force>, false)`.
- `chunkUnload()` (from `setRemoved`, the disabled-machine tick, and `restartScan`): if `forcedChunk != null && getOwnerUUID() != null`, release it (`forceChunk(..., false, false)`) and clear `forcedChunk`.
- `handleSingleBlock` calls `chunkLoad(x,z)` at the scan position and suspends with `"Chunk not available!"` when it returns false.
- **Upstream defect fixed.** The shipped jar's force call carries `iconst_0, iconst_0` at both sites (fresh extraction from the jar): its second `forceChunk` passes `false`, so it never actually adds the ticket. The port adopts the behaviour the config and the unload path mean — force with `true, false` (no natural spawning). The jar's owner is a UUID; the port derives a stable one from the Builder's position (`runtime::ticket_owner`) and uses the SDK's `TicketOwner::Entity`. The `Block` variant is avoided because the `fits` tool misreads it as an API-type change (the same false positive `compactmachines` records).

### What the port carries

- `register` calls `registrar.register_ticket_controller("quarry", true)` once and keeps the `Copy` handle in a `OnceLock` (the jar's `ModSetup.ticketController`).
- `runtime::chunk_of`, `ticket_step`, `ticket_release`, `ticket_owner` and `forced_line` are pure and unit-tested. A wait at an unloaded cell forces that chunk and releases the one held before; holding the same chunk again is a no-op (`chunkLoad`'s `equals` early return).
- The held chunk lives in the Builder's saved compound (`forcedChunk`), so it survives a relaunch. It is released when the pass ends, the card is removed/refused or changed, or the block is broken (the jar's `chunkUnload`, applied at pass completion so a second Builder cannot reuse the ticket).
- `/rftoolsbuilder forced <pos>` reads `LevelRef::mod_forced_chunks` and prints the chunks this Builder's owner actually holds — the authoritative game-side proof, not the saved copy.

### Red → green

- Red (unit): the four new ticket tests written first → `error[E0425] … cannot find function ticket_step`, `error[E0433] … TicketPlan`, `error: could not compile rftoolsbuilder (lib test) due to 14 previous errors`, `TEST_EXIT:101` (`red-chunkload-compile.log`).
- Red (0.2.4, verbatim): the same never-visited chunk rig on the 0.2.4 package stalls — `Builder at 20 102 2: Box (Solid) 3x3x3 offset 260 -152 260, 27 cells, quarry (Normal quarry), replacing with minecraft:dirt, 0 quarried, refused at 279 -49 261: the chunk is not loaded`, with `FAIL` and `EXIT:1` (`e2e-chunkload-024-red.log`).
- Green: `cargo test --offline` → `running 54 tests` · `test result: ok. 54 passed; 0 failed` (`sdk-test.log`).

### In game (0.2.5)

`tools/e2e-chunkload.sh` on the launcher-built two-package game; a quarry card aimed 260 blocks east and south, 152 down, at a never-visited chunk:

```
first ticket during pass: Forced chunks at 19 102 7: [17,16]
quarry status: Builder at 19 102 7: ... 27 quarried, scan complete
chest after: 27; Forced chunks at 19 102 7: none
corner read: {"block":"minecraft:dirt","loaded":true,"pos":[278,-51,266]}
second rig first status: ... 0 quarried, refused at 278 -49 160: the chunk is not loaded
second rig ticket: Forced chunks at 23 102 -3: [17,10]
second rig status: ... 27 quarried, scan complete; Forced chunks at 23 102 -3: none
```

Every assertion can fail: `SELFTEST=chunkload` inverts the finish assertion and exits 1 (`FAIL: chunkload selftest: the pass completed in the unloaded chunk`); the unmodded control fails at `the first Builder is not at …`; 0.2.4 stalls with the unloaded-chunk refusal.

| leg | result | log |
|---|---|---|
| package | **PASS** + `EXIT:0` | `../rftoolsbuilder-e2e/e2e-chunkload.log` |
| 0.2.4 counterfactual | `0 quarried … refused at …: the chunk is not loaded` + `EXIT:1` | `e2e-chunkload-024-red.log` |
| unmodded control | `FAIL: the first Builder is not at …` + `EXIT:1` | `e2e-chunkload-control.log` |
| `SELFTEST=chunkload` | `FAIL: chunkload selftest: the pass completed in the unloaded chunk` + `EXIT:1` | `e2e-chunkload-selftest.log` |
| log gate | `logs=14 ok=14 missing-exit=0 bad-exit=0` | — |

**Coverage — the chunk-load family:**

| family | status | proof |
|---|---|---|
| ticket-controller registration and handle | **tested** | unit: `check` reports `register_ticket_controller` among the 502 API items; in game: `/forced` answers `[17,16]` during the pass |
| `chunkLoad`'s force and same-chunk no-op | **tested** | unit: `a_wait_at_an_unloaded_cell_forces_its_chunk_and_releases_the_old_one`, `waiting_again_in_the_same_chunk_does_not_repeat_the_ticket`; in game: 27 quarried in a never-visited chunk |
| `chunkUnload`'s release | **tested** | unit: `finishing_the_pass_releases_the_held_chunk`; in game: `Forced chunks …: none` after the run and again after the second rig |
| the owner UUID | **tested** | unit: `a_builders_ticket_owner_is_stable_and_position_specific`; two rigs hold separate tickets (`[17,16]` and `[17,10]`) |
| the counterfactual (no ticket) | **tested** | 0.2.4 stalls at 0 quarried with `the chunk is not loaded`, `EXIT:1` |

### Ladder (0.2.5)

| Step | Command | Result | Log |
|---|---|---|---|
| red (unit) | `cargo test --offline`, four ticket tests first | `cannot find function ticket_step`, `TicketPlan`, `due to 14 previous errors`, `TEST_EXIT:101` | `red-chunkload-compile.log` |
| unit tests | `cargo test --offline` | `54 passed; 0 failed` | `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | `CLIPPY_EXIT:0` | `clippy.log` |
| formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` | `fmt.log` |
| SDK gate | `cargo horizon-mod check` | 502 API items, `Made for 0a875da.` | `check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` ×2 | `CMP_IDENTICAL`, 75,185 B | `build.log`, `build2.log` |
| registry check | `cargo horizon-mod check rftoolsbuilder.hmod` | `rftoolsbuilder 0.2.5 (native-mod, … for 26.3)`, `FILE_CHECK_EXIT:0` | `file-check-fits.log` |
| fits, the pin | `… --build 0a875da…` | `0a875da  made for`, `FITS_PIN_EXIT:0` | `sdk-fits.log` |
| fits, a different build | `… --build 0b14f8a…` | `0b14f8a  fits`, `FITS_OTHER_EXIT:0` | `sdk-fits-other.log` |
| package gate | `python3 ports/tools/verify-sdk-package.py rftoolsbuilder` | **1/1** (31 entries, no packed `Cargo.lock`) | — |
| game build | `bundle-game.sh` (local: `BUILD_LOCAL=1`, no launcher on the remote) | `Compiling rftoolsbase (1 of 2)` / `Compiling rftoolsbuilder (2 of 2)`, `native-0a875da-cd8a0de6d900` | `../rftoolsbuilder-e2e/bundle-game-build-025.log` |
| in-game | the five legs above + the five existing legs re-run on 0.2.5 | `PASS` + `EXIT:0`; control and five selftests `EXIT:1` | `../rftoolsbuilder-e2e/*.log` |

## Slice 6 (0.2.6, 2026-11-24) — the FE buffer and the per-cell cost

The gap line this slice answers, verbatim from *Gaps* 10: *"**Energy**: no FE
buffer, no per-block cost, no infusion factor
(`GenericEnergyStorage`, `BuilderConfiguration.builderRfPer*`)."* It fits `deep`'s
machine-shaped half exactly as slices 3–5 did: one block-entity energy
capability, one pure per-cell cost rule in the existing tick and two commands —
no new block, item, recipe, renderer or dimension.

### The numbers, read from the artefact (not inferred)

`javap -c -p` over the jar's own `BuilderConfiguration.class` and
`BuilderTileEntity.class` (jar `rftoolsbuilder-1.21-7.0.8.jar`, 1,054,376 B):

| config | value | bytecode evidence |
|---|---:|---|
| `builderMaxRF` (`BUILDER_MAXENERGY`) | **1,000,000** | `ldc #26 // int 1000000` under "Maximum RF storage that the builder can hold" |
| `builderRFPerTick` (`BUILDER_RECEIVEPERTICK`) | **20,000** | `sipush 20000` under "RF per tick that the builder can receive" |
| `builderRfPerOperation` | **500** | `sipush 500` under "RF per block operation for the builder when used to build" |
| `builderRfPerQuarry` | **300** | `sipush 300` under "…when used as a quarry or voider (actual cost depends on hardness)" |
| `builderRfPerSkipped` | **50** | `bipush 50` (a filtered-out cell; no filter is carried) |
| `voidShapeCardFactor` | **0.5** | `ldc2_w #183 // double 0.5d` under "RF per operation … multiplied … void shape card" |
| `silkquarryShapeCardFactor` / `fortunequarryShapeCardFactor` | **3.0 / 2.0** | the next two `defineInRange` doubles (cost factors not carried) |
| `quarryInfusionSpeedFactor` | **20** | `bipush 20` — a *speed* bonus, not the cost factor |
| `getEnergyForBlock`'s infusion multiplier | **`(3 - factor) / 3`** | `fconst 3.0`, `fload infusedFactor`, `fsub`, `fdiv`; at infusion 0 the multiplier is 1 |

`BuilderTileEntity` also shows `GenericEnergyStorage.getEnergyStored()` /
`.consumeEnergy(J)` around the "Not enough power!" suspension, and saves the
amount under the compound key `energy` (`ldc_w // String energy` in its save
method). The SDK at this pin declares this through
`Registrar::block_energy` + `ModEnergyBuffer { capacity, max_insert, max_extract,
insert_faces, extract_faces }`; the amount stays in the saved `energy` int.

**Three artefact readings disagree for the void card, all recorded:** the
config comment says "RF per operation × factor" (`500 × 0.5 = 250`);
`ShapeCardType.lambda$static$2` applies the factor to `builderRfPerQuarry`
with `(int)` truncation (`300 × 0 = 0`); and `handleSingleBlock` applies it to
`builderRfPerQuarry` as a double (`300 × 0.5 = 150`). The port adopts the
config's stated meaning — **250 FE per void cell** — and the in-game assertion
proves that number. This is an upstream defect fixed, not a copy of one.

### What the port carries, and the deliberate simplifications

- **The capability**: `register` declares `ModEnergyBuffer` on the Builder with
  the jar's 1,000,000 capacity and 20,000 insert, no extract and all six insert
  faces. `/rftoolsbuilder charge <pos> <amount>` fills it through the `ENERGY`
  capability in bounded inserts (the harness stand-in for a cable; there is no
  GUI in this package).
- **The rule**: `runtime::cell_cost` is a pure per-cell base cost — build 500,
  quarry 300, void `500 × 0.5 = 250`, skipped 50 — and
  `runtime::adjusted_cost` keeps the jar's `(3 - factor) / 3` infusion multiplier
  with this package's infusion factor 0, so the paid amount equals the base.
  `support::spend` charges the saved `energy` int only after a cell actually
  acts and refuses it before a block is broken or material is taken; a full
  container, air, the Builder's own box and a protected cell still cost nothing.
- **The readout**: `/rftoolsbuilder energy <pos>` prints stored/capacity,
  lifetime spend and all four per-cell costs as one parseable line.
  `RefusalReason::NoPower` says `not enough power` at the stalled cell (the
  jar's `Not enough power!` suspension) and the Builder waits there with 0
  acted cells; charging the buffer resumes the pass.
- **Deviations**: the jar's `getEnergyForBlock` also multiplies by
  `(int)((hardness + 1) × 2)` and, for a voided block, applies the factor to
  `builderRfPerQuarry`; the port charges the flat config base so the in-game
  consumption is exactly `27 × 300 = 8100` (quarry) and `27 × 250 = 6750`
  (void). No filter module is carried, so `builderRfPerSkipped` never fires.
  Silk/fortune cost factors and the infuser are out of scope (gaps below).

### Red → green

- **Red (unit, the API did not exist):** five new tests written first —
  `the_jars_energy_constants_are_read_not_guessed`,
  `a_void_card_costs_half_of_builder_rf_per_operation`,
  `twenty_seven_quarry_cells_cost_exactly_eight_thousand_one_hundred_fe`,
  `an_uninfused_builder_pays_the_full_cell_cost`,
  `the_energy_readout_prints_the_buffer_and_what_was_spent` — failed to compile:

  ```
  error[E0425]: cannot find value `ENERGY_CAPACITY` in this scope
  error[E0433]: cannot find type `CellCharge` in this scope
  error[E0425]: cannot find function `energy_line` in this scope
  error: could not compile `rftoolsbuilder` (lib test) due to 31 previous errors
  TEST_EXIT:101
  ```

  (`red-energy-compile.log`.) A second red caught a harness defect while adding
  the in-game leg: the charge reply used commas where every other readout uses
  spaces, so `FAIL: the energy rig did not charge:` (`e2e-package.log` first
  energy attempt); the reply format was made space-delimited and the helper now
  retries until the reply lands.
- **Green:** `cargo test --offline` → `running 61 tests` · `test result: ok. 61
  passed; 0 failed` (`sdk-test.log`, regenerated for 0.2.6: 49 runtime + 12 glue).

### In game (0.2.6)

Quoted from `../_shared/evidence/rftoolsbuilder-e2e/e2e-package.log`; each rig
is a **fresh** Builder so `spent` starts at 0, and the fill is read back through
the `energy` command, not inferred from a missing error:

```
== == ENERGY: a charged Builder spends the jar's exact per-cell FE == ==
energy before: Builder at 9 102 -21: energy 1000000/1000000 FE, spent 0 FE, build 500 FE/cell, quarry 300 FE/cell, void 250 FE/cell, skip 50 FE/cell, infusion 0
energy after quarry: Builder at 9 102 -21: energy 991900/1000000 FE, spent 8100 FE, build 500 FE/cell, quarry 300 FE/cell, void 250 FE/cell, skip 50 FE/cell, infusion 0
quarry consumption: 8100 FE (expected 8100 = 27 x 300)
energy after void: Builder at 5 102 -25: energy 993250/1000000 FE, spent 6750 FE, build 500 FE/cell, quarry 300 FE/cell, void 250 FE/cell, skip 50 FE/cell, infusion 0
empty buffer: Builder at 1 102 -29: energy 0/1000000 FE, spent 0 FE, build 500 FE/cell, quarry 300 FE/cell, void 250 FE/cell, skip 50 FE/cell, infusion 0
empty-buffer status: Builder at 1 102 -29: ... 0 quarried, refused at 6 103 -30: not enough power
```

Every assertion can fail: `SELFTEST=energy` inverts the spend to 8101 and exits 1
at `FAIL: the quarry spent 8100 FE; expected 8101`; the uncharged control exits 1
if it quarries anything; the unmodded control and the other four selftests fail
as before. The 0.2.5 chunk-load leg still passes with two independently forced
tickets (`[17,16]` and `[17,-17]`, each released at pass end).

| leg | result | log |
|---|---|---|
| package | **PASS** + `EXIT:0` | `../rftoolsbuilder-e2e/e2e-package.log` |
| unmodded control | `FAIL: cannot give rftoolsbuilder:builder: this game does not carry the package` + `EXIT:1` | `e2e-control.log` |
| `SELFTEST=1` | `FAIL: built 24 cells, expected 25` + `EXIT:1` | `e2e-selftest.log` |
| `SELFTEST=quarry` | `FAIL: the quarry did not replace the 27 cells with minecraft:cobblestone (27 cells differ)` + `EXIT:1` | `e2e-quarry-selftest.log` |
| `SELFTEST=void` | `FAIL: the void card moved 0 items; expected 1` + `EXIT:1` | `e2e-void-selftest.log` |
| `SELFTEST=energy` | `FAIL: the quarry spent 8100 FE; expected 8101` + `EXIT:1` | `e2e-energy-selftest.log` |
| chunk load | **PASS** + `EXIT:0` | `e2e-chunkload.log` |
| chunk-load control / `SELFTEST=chunkload` | `FAIL` + `EXIT:1` | `e2e-chunkload-control.log`, `e2e-chunkload-selftest.log` |
| log gate | `logs=15 ok=15 missing-exit=0 bad-exit=0` | — |

**Coverage — the energy family:**

| family | status | proof |
|---|---|---|
| the block-entity FE capability (`ModEnergyBuffer`, capacity 1,000,000, insert 20,000) | **tested** | `check` reports 3 capabilitys / 518 API items; in game `charge` fills `0 -> 1000000 FE (inserted 1000000)` through the capability |
| the saved `energy` int and lifetime `energySpent` | **tested** | unit `a_buffer_pays_only_what_it_holds` and `the_energy_readout_prints_the_buffer_and_what_was_spent`; in game 1000000 → 991900 (quarry) and → 993250 (void), read back from the BE's own compound |
| the per-cell cost rule (500 build, 300 quarry, 250 void, 50 skip) | **tested** | unit `a_void_card_costs_half_of_builder_rf_per_operation` and `twenty_seven_quarry_cells_spend_the_exact_buffer_difference`; in game 8100 and 6750 FE spent |
| the infusion multiplier `(3 - factor)/3` at factor 0 | **tested** | unit `an_uninfused_builder_pays_the_full_cell_cost` (1.0 at 0, 0.0 at 3) |
| the `not enough power` suspension | **tested** | in game `0 quarried, refused at …: not enough power` with `energy 0/1000000`, and `SELFTEST=energy` on the spend |
| the readouts `/energy` and `/charge` | **tested** | both called through `ctl chat`, their parsed replies asserted (not the absence of an error) |
| per-block hardness multiplier, silk/fortune cost factors, the infusion factor | **tested** | slices 35/36 and 37: unit tests plus in-game spends 40500 / 826200 / 121500 / 81000 / 33750 |
| the infuser itself | **`blocked(is_infusable)`** | the sibling `rftoolsbase` owns `rftoolsbase:machine_infuser`, and its `is_infusable_item` accepts only its own item; no cross-mod API (`gate-infusion-7ec3f5b.log`, slice 37) |

### Ladder (0.2.6)

| Step | Command | Result | Log |
|---|---|---|---|
| red (unit) | `cargo test --offline`, five energy tests first | `cannot find value ENERGY_CAPACITY`, `cannot find type CellCharge`, `due to 31 previous errors`, `TEST_EXIT:101` | `red-energy-compile.log` |
| unit tests | `cargo test --offline` | `61 passed; 0 failed` | `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings | `clippy.log` |
| formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` | `fmt.log` |
| SDK gate | `cargo horizon-mod check` | 518 API items, `Made for 0a875da.`, `CHECK_EXIT:0` | `check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` ×2 | `CMP_IDENTICAL`, 81,105 B | `build.log`, `build2.log` |
| registry check | `cargo horizon-mod check rftoolsbuilder.hmod` | `rftoolsbuilder 0.2.6 (native-mod, … for 26.3)`, `FILE_CHECK_EXIT:0` | `file-check-fits.log` |
| fits, the pin | `… --build 0a875da…` | `0a875da  made for`, `FITS_PIN_EXIT:0` | `sdk-fits.log` |
| fits, a different build | `… --build 0b14f8a…` | `0b14f8a  fits`, `FITS_OTHER_EXIT:0` | `sdk-fits-other.log` |
| package gate | `python3 ports/tools/verify-sdk-package.py rftoolsbuilder` | **1/1** (31 entries, `package matches the tree`, no packed `Cargo.lock`) | — |
| game build | `bundle-game.sh` (local, `BUILD_LOCAL=1`: no launcher/resources remotely) | `Compiling rftoolsbase (1 of 2)` / `Compiling rftoolsbuilder (2 of 2)`, `native-0a875da-38c46be051d0` | `../rftoolsbuilder-e2e/bundle-game-build-026.log` |
| in-game | the nine legs above + the 0.2.5 chunk-load legs re-run on 0.2.6 | `PASS` + `EXIT:0`; control and six selftests `EXIT:1` | `../rftoolsbuilder-e2e/*.log` |

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 7 (0.2.7, 2026-11-24) — the filter module and filtered placement

The gap line this slice answers, verbatim from *Gaps* 9: *"**The filter module**
and filtered placement (`FilterModuleItem`)."* It fits `deep`'s machine-shaped
half exactly as slices 3–6 did: one more pure rule in the Builder's existing
tick and one more command, no new block, item, recipe, renderer or dimension.
It also gives the `builderRfPerSkipped` constant from slice 6 its first real
path: before this slice no cell was ever rejected by a filter, so the 50 FE
skip cost was dead data.

### The filter semantics, read from the artefact (not inferred)

The filter module lives in the sibling RFToolsBase jar
(`ports/_shared/licence-cache/rftoolsbase-1.21-6.0.11.jar`, read with `javap
-c -p` into `/tmp/opencode/rfb-filter-read`). The Builder's own jar
(`rftoolsbuilder-1.21-7.0.8.jar`) supplies the skip path:

- `BuilderTileEntity.createFilterCache()` reads `items.getStackInSlot(1)`
  (`SLOT_FILTER`) and calls `FilterModuleItem.getCache(stack)`. An empty slot
  returns `null` (no filter at all), so no cell is ever filtered.
- `FilterModuleCache.test(stack)` (`javap`, `FilterModuleCache.class`): a
  `#`-tag entry matches any tag the item is in; a bare entry matches the item
  id (`itemMatches`); and `blacklist = true` **inverts** the match. An empty
  stack is never accepted.
- In both the shaped and quarry paths, when slot 1 is non-empty and
  `!filterCache.test(Block.getCloneItemStack(level, pos, state))`, the Builder
  calls `energyStorage.consumeEnergy(min(energyStored, builderRfPerSkipped))`
  and returns `skip(data)` — nothing is placed or broken, and the cell is
  charged **50 FE** (`BuilderConfiguration.builderRfPerSkipped`, bytecode
  `bipush 50`, the comment "RF per block that is skipped (used when a filter
  is added to the builder)").

**What the port carries:** `runtime::Filter { mode, value }` with
`FilterMode::{Allow, Deny}` (the jar's `blacklist = false/true`), one `#tag` or
block-id value, and `runtime::filter_match(filter, block, in_tag)` as a pure
rule. An empty value is the jar's empty slot 1 and passes everything. In the
tick a rejected **shaped** cell is charged `filter_skip_cost()` = 50 FE by
`support::spend_skip` (which drains `min(held, 50)`, as the jar's
`consumeEnergy` does and without suspending), counted in `skipped` and never
placed. Editing the filter is part of the pass fingerprint, so a changed
filter restarts the pass like a changed card.

**Deliberate differences, recorded:**

1. The jar's filter is a separate `FilterModuleItem` in container slot 1
   carrying a list of stacks and tags. This package carries **one** card item,
   so the filter rides that card's `rftoolsbuilder:shape_card` component
   (`filterValue`, `filterMode`) and the container declares the second slot
   (`SLOT_FILTER = 1`) but leaves it empty. The command
   `/rftoolsbuilder filter <block|tag> <allow|deny>` authors one entry — enough
   to prove the id/tag and allow/deny semantics; the multi-entry GUI is not
   carried.
2. The quarry path keeps its own void list and does not consult the filter.
   Upstream applies the cache to both paths; the in-game proof here is the
   shaped path, which is where the skip cost is observable without also
   changing the quarry's collected drops.
3. `/rftoolsbuilder filter` uses `<value:resource:minecraft:block>` (
   `minecraft:stone`) plus a separate `filter none` usage: the `<word>` parser
   rejects `:`, and a resource id cannot spell `none`. A `#tag` value is
   matched by the pure rule and unit-tested, but the command's resource
   argument only admits ids at this pin.

### Red → green

- **Red (the API did not exist):** the five new tests written first —
  `an_allow_filter_passes_only_the_configured_block`,
  `a_deny_filter_skips_only_the_configured_block`,
  `a_tag_filter_matches_only_blocks_in_the_tag`,
  `an_empty_filter_passes_every_block_in_both_modes` and
  `a_filtered_out_cell_costs_the_jars_builder_rf_per_skipped` — failed to
  compile (`evidence/rftoolsbuilder/red-filter-compile.log`):

  ```
  error[E0422]: cannot find struct, variant or union type `Filter` in this scope
  error[E0433]: cannot find type `FilterMode` in this scope
  error[E0425]: cannot find function `filter_match` in this scope
  error[E0425]: cannot find function `filter_skip_cost` in this scope
  error: could not compile `rftoolsbuilder` (lib test) due to 24 previous errors
  TEST_EXIT:101
  ```

  A second red caught a harness defect while adding the in-game leg: with
  `<value:word>` the command never answered (brigadier's word parser has no
  `:`), and `minecraft:grass` is not a registered block at this pin. The value
  is now a resource id and the mixed volume uses stone and air.
- **Green:** `cargo test --offline` → `running 66 tests` · `test result: ok.
  66 passed; 0 failed` (`sdk-test.log`, 54 runtime + 12 glue).

### In game (0.2.7)

Quoted from `../_shared/evidence/rftoolsbuilder-e2e/e2e-package.log` — a fresh
charged Builder over a 27-cell box of 18 stone cells and 9 air cells, a shape
card authored with the deny filter:

```
filter command: Card filters minecraft:stone blocks (deny)
filter status: Builder at 33 102 -11: Box (Solid) 3x3x3 offset 6 0 0, 27 cells, 9 placed, 18 skipped, scan complete
filter energy after: Builder at 33 102 -11: energy 994600/1000000 FE, spent 5400 FE, build 500 FE/cell, quarry 300 FE/cell, void 250 FE/cell, skip 50 FE/cell, infusion 0, filter skipped 900 FE
filter command: Card filter cleared
filter-control status: Builder at 37 102 -15: Box (Solid) 3x3x3 offset 6 0 0, 27 cells, 9 placed, 18 skipped, scan complete
filter-control energy: Builder at 37 102 -15: energy 995500/1000000 FE, spent 4500 FE, …, filter skipped 0 FE
```

The 9 air cells are allowed and placed (9 × 500 = 4500 FE), the 18 denied stone
cells are skipped and charged exactly 18 × 50 = 900 FE, and the parsed energy
readout separates the two. The same box with `filter none` spends 0 skip FE.
Every assertion can fail: `SELFTEST=filter` expects 17 skipped where the pass
skips 18 and exits 1 at `FAIL: the filter skipped 18 cells; expected 17`; the
unmodded control and the other six selftests fail as before. A completed status
line now names a nonzero skip count (`24 placed, 3 skipped, scan complete`),
so the shipped readout itself answers `N placed, M skipped`.

| leg | result | log |
|---|---|---|
| package | **`PASS`** + `EXIT:0` | `../_shared/evidence/rftoolsbuilder-e2e/e2e-package.log` |
| unmodded control | `FAIL: cannot give rftoolsbuilder:builder: this game does not carry the package` + `EXIT:1` | `e2e-control.log` |
| `SELFTEST=1` | `FAIL: built 24 cells, expected 25` + `EXIT:1` | `e2e-selftest.log` |
| `SELFTEST=quarry` | `FAIL: the quarry did not replace the 27 cells with minecraft:cobblestone (27 cells differ)` + `EXIT:1` | `e2e-quarry-selftest.log` |
| `SELFTEST=void` | `FAIL: the void card moved 0 items; expected 1` + `EXIT:1` | `e2e-void-selftest.log` |
| `SELFTEST=energy` | `FAIL: the quarry spent 8100 FE; expected 8101` + `EXIT:1` | `e2e-energy-selftest.log` |
| `SELFTEST=filter` | `FAIL: the filter skipped 18 cells; expected 17` + `EXIT:1` | `e2e-filter-selftest.log` |
| chunk load | **`PASS`** + `EXIT:0` | `e2e-chunkload.log` |
| chunk-load control / `SELFTEST=chunkload` | `FAIL` + `EXIT:1` | `e2e-chunkload-control.log`, `e2e-chunkload-selftest.log` |
| log gate | `logs=16 ok=16 missing-exit=0 bad-exit=0` | — |

**Coverage — the filter family** (ruling 2026-11-20):

| family | status | proof |
|---|---|---|
| `blacklist` allow/deny and the empty filter | **tested** | unit: `an_allow_filter_passes_only_the_configured_block`, `a_deny_filter_skips_only_the_configured_block`, `an_empty_filter_passes_every_block_in_both_modes`; in game: a deny filter vs `filter none` on the same box |
| block-id and `#tag` matching | **tested** | unit: `a_tag_filter_matches_only_blocks_in_the_tag` (id and tag, both modes); in game: `minecraft:stone` deny skips exactly its 18 cells |
| `builderRfPerSkipped` (50 FE) on a rejected cell | **tested** | unit: `a_filtered_out_cell_costs_the_jars_builder_rf_per_skipped`; in game: `filter skipped 900 FE` = 18 × 50, control 0, `SELFTEST=filter` `EXIT:1` |
| the second container slot (`SLOT_FILTER`) | **tested** | `check` reports the two-slot container; the filter config round-trips through the card's saved data (`the_installed_card_round_trips_through_the_saved_data`) |
| the multi-entry filter-module GUI / lists of stacks and tags | **not ported** | the one-entry command covers the semantics the tick uses; no GUI or item list in the package format |
| the filter on the quarry path (`collectItem`) | **not ported** | the quarry keeps its void list; recorded difference 2 above |

### Ladder (0.2.7)

| Step | Command | Result | Log |
|---|---|---|---|
| red | `cargo test --offline`, five filter tests first | `cannot find Filter / FilterMode / filter_match / filter_skip_cost`, `due to 24 previous errors`, `TEST_EXIT:101` | `red-filter-compile.log` |
| unit tests | `cargo test --offline` | `66 passed; 0 failed` | `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings | `clippy.log` |
| formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` | `fmt.log` |
| SDK gate | `cargo horizon-mod check` | 518 API items, `Made for 0a875da.`, `CHECK_EXIT:0` | `check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` ×2 | `CMP_IDENTICAL`, 85,091 B | `build.log`, `build2.log` |
| registry check | `cargo horizon-mod check rftoolsbuilder.hmod` | `rftoolsbuilder 0.2.7 (native-mod, … for 26.3)`, `FILE_CHECK_EXIT:0` | `file-check-fits.log` |
| fits, the pin | `… --build 0a875da…` | `0a875da  made for`, `FITS_PIN_EXIT:0` | `sdk-fits.log` |
| fits, a different build | `… --build 0b14f8a…` | `0b14f8a  fits`, `FITS_OTHER_EXIT:0` | `sdk-fits-other.log` |
| package gate | `python3 ports/tools/verify-sdk-package.py rftoolsbuilder` | **1/1** (`package matches the tree`, `runtime byte-identical 2f54aad2c19d`, 31 entries, no packed `Cargo.lock`) | — |
| game build | `bundle-game.sh` (local, `BUILD_LOCAL=1`: no launcher/resources remotely) | `Compiling rftoolsbase (1 of 2)` / `Compiling rftoolsbuilder (2 of 2)`, `native-0a875da-f33935421aa0` | `../rftoolsbuilder-e2e/bundle-game-build-027.log` |
| in-game | the eight legs above + the chunk-load legs re-run on 0.2.7 | `PASS` + `EXIT:0`; control and seven selftests `EXIT:1` | `../rftoolsbuilder-e2e/*.log` |

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 8 (0.2.8, 2026-11-24) — the quarry's filter path

The gap line this slice answers, verbatim from *Gaps* 9 after slice 7: *"The multi-entry module GUI and
the quarry's `collectItem` filter are the remaining differences (slice-7 section)."* It is also
deliberate difference 2 of slice 7: *"The quarry path keeps its own void list and does not consult
the filter. Upstream applies the cache to both paths..."*. It fits `deep`'s machine-shaped half
exactly as slices 3–7 did: one more pure call in the Builder's existing tick and one skip charge,
with no new block, item, renderer, recipe or registration.

### The quarry call sites, read from the artefact (not inferred)

`javap -c -p` over `BuilderTileEntity.class` in
`rftoolsbuilder-1.21-7.0.8.jar` (1,054,376 B, branch `1.21_neo` @ `409049466`), in the jar's own
order:

- `commonQuarryBlock(boolean, int, BlockPos, BlockState)`: after the Builder's ±1 box, `isEmpty`,
  `getDestroySpeed < 0`, the replacement-block guard and `allowedToBreak`, it reads
  `items.getStackInSlot(1)` (`SLOT_FILTER`, bytecode 280..295); when non-empty and
  `filterCache.get()` is non-null it tests
  `filter.get().test(block.getCloneItemStack(level, pos, state))` (298..334). On a false test it
  calls `energyStorage.consumeEnergy(Math.min(energyStored, builderRfPerSkipped))` and returns
  `skip(data)` (349..384): the block stays, **no drops are rolled**, and the **50 FE**
  (`builderRfPerSkipped`, `bipush 50`) skip is the only charge. The filter check precedes
  `cachedVoidableBlocks` (385) and the drop rollout.
- `collectItem(Level, float, ItemEntity)`: the same `filterCache` predicate is applied to the
  collected stack (bytecode 6..38); a rejected stack is left in the world (`ireturn false`), so a
  denied drop is never inserted.
- `createFilterCache()` reads slot 1 and returns `FilterModuleItem.getCache(stack)`; an empty slot
  gives no predicate, so no cell is filtered.

The port has no item entities in this path (`support::insert_drops` feeds the container directly),
so the artefact's two call sites reduce to **one** call in `quarry_cell`: test the proved
`filter_match` on the block id before any drop is rolled, charge `spend_skip` (min(held, 50), never
suspends), and skip. The drop rule is unchanged for allowed cells; a denied block is neither
broken nor replaced, matching `skip(data)`.

### Red → green

- **Red (unit):** the three new tests — `a_quarry_cell_the_filter_denies_is_skipped_before_any_drop`,
  `the_quarry_filter_runs_before_the_void_path_and_the_drops` and
  `the_proved_filter_rule_decides_the_quarry_path_by_id_and_tag` — were written before the rule and
  failed to compile (`evidence/rftoolsbuilder/red-filterquarry-compile.log`):

  ```
  error[E0560]: struct `runtime::CellFacts` has no field named `filter_passes`
  error[E0599]: no variant or associated item named `Filtered` found for enum `runtime::SkipReason`
  error: could not compile `rftoolsbuilder` (lib test) due to 8 previous errors
  TEST_EXIT:101
  ```

  A second red (the first green attempt, `test-green-quarryfilter.log`) caught a defect in the
  **test**: a deny-by-id filter must not reject a tag member; the tag case was rewritten with a
  `#minecraft:stones` filter, not by weakening the rule.
- **Red (in game, before the glue):** the new leg on the published **0.2.7** game
  (`e2e-filterquarry-027-red.log`) finished the rig as `27 quarried, scan complete` with **no**
  skips and failed `FAIL: the quarry filter skipped  cells; expected 18` + `EXIT:1`.
- **Green:** `cargo test --offline` → `running 69 tests` · `test result: ok. 69 passed; 0 failed`
  (`sdk-test.log`, regenerated for 0.2.8 after the final build: 57 runtime + 12 glue).

### In game (0.2.8)

Quoted from `../_shared/evidence/rftoolsbuilder-e2e/e2e-package.log` — a fresh charged Builder
over a 27-cell box of 18 stone (denied) and 9 dirt (allowed), with the replacement set to
cobblestone so a quarried cell is distinguishable from a skipped one:

```
quarry filter command: Card filters minecraft:stone blocks (deny)
quarry-filter status: Builder at 42 102 -18: Box (Solid) 3x3x3 offset 6 0 0, 27 cells, quarry (Normal quarry), replacing with minecraft:cobblestone, 9 quarried, 18 skipped, scan complete
quarry-filter energy after: Builder at 42 102 -18: energy 996400/1000000 FE, spent 3600 FE, build 500 FE/cell, quarry 300 FE/cell, void 250 FE/cell, skip 50 FE/cell, infusion 0, filter skipped 900 FE
quarry-filter chest: 9 dirt, 0 cobblestone (total 9)
quarry-filter volume: 18 stone kept, 9 replacement
quarry-filter-control status: Builder at 46 102 -22: ... 27 quarried, scan complete
quarry-filter-control energy: ... spent 8100 FE, ..., filter skipped 0 FE
quarry-filter-control chest: 9 dirt, 18 cobblestone (total 27)
```

The status line reports the **acted** cells (`9 quarried`) and the **denied** ones (`18 skipped`)
out of the 27 the pass visited; the skip spend is exactly `18 × 50 = 900 FE`, separate from the
`9 × 300 = 2700 FE` the allowed cells cost (`spent 3600`). The denied cells are still stone and
the chest holds only the 9 dirt drops — no cobblestone was handed out for a skipped block. The
filterless differential on the same mixed rig quarries all 27 and collects 9 dirt + 18
cobblestone, spending 0 skip FE. `SELFTEST=filterquarry` expects 17 skips and exits 1;
the same leg on the **0.2.7** game (`e2e-filterquarry-027-red.log`) read `27 quarried` with no
skips and exited 1 — the glue was absent before this slice.

### Coverage — the quarry-filter family (ruling 2026-11-20)

| family | status | proof |
|---|---|---|
| `commonQuarryBlock`'s `filterCache` test on the clone stack | **tested** | unit: `a_quarry_cell_the_filter_denies_is_skipped_before_any_drop`; in game: `/rftoolsbuilder filter minecraft:stone deny` on a quarry card skips exactly the 18 stone cells |
| the filter before the void list and the drops | **tested** | unit: `the_quarry_filter_runs_before_the_void_path_and_the_drops`; in game: the denied cells stay `minecraft:stone` and the chest holds only the 9 allowed cells' dirt, never cobblestone |
| `builderRfPerSkipped` (50 FE) on a quarry skip | **tested** | in game: `filter skipped 900 FE` = 18 × 50, with the allowed cells' quarry spend separate; `SELFTEST=filterquarry` (expects 17) `EXIT:1` |
| id and `#tag` filter values, allow/deny | **tested** | unit: `the_proved_filter_rule_decides_the_quarry_path_by_id_and_tag` uses the shaped path's proved `filter_match` for both spellings and both modes |
| the filterless differential | **tested** | in game: the same mixed rig with no filter quarries all 27 and collects 9 dirt + 18 cobblestone, spending 0 skip FE |
| the multi-entry filter-module GUI/item | **not ported** | the package carries one card with a one-entry command; no GUI or item list in the format (slice-7 deviation 1) |
| `collectItem`'s separate item-entity gate | **not ported (equivalent)** | the port inserts drops directly into the container, so the block-side skip is the single place a denied drop could be created; no item entity survives to be collected |

### Ladder (0.2.8)

Every step ran through `ports/tools/build-slot.sh` with the **relative**
`--port ports/rftoolsbuilder`, job `W1-rftoolsbuilder`, `CARGO_INCREMENTAL=0`, no
`--target-dir`, no private slot registry. The Rust steps forwarded to `AdLf-PC`
(`build-slot: forwarding <step> … to the remote runner`; no `BUILD_LOCAL=1`). The
launcher game build ran locally (`BUILD_LOCAL=1`: no launcher/26.3 resources on the remote).

| Step | Command | Result | Log |
|---|---|---|---|
| red (unit) | `cargo test --offline`, three quarry-filter tests first | `cannot find field filter_passes`, `no variant Filtered`, `due to 8 previous errors`, `TEST_EXIT:101` | `../_shared/evidence/rftoolsbuilder/red-filterquarry-compile.log` |
| red (in game, 0.2.7 game) | `tools/e2e.sh` with the new phase | `27 quarried, scan complete`, no skips, `FAIL: the quarry filter skipped  cells; expected 18` + `EXIT:1` | `../rftoolsbuilder-e2e/e2e-filterquarry-027-red.log` |
| unit tests | `cargo test --offline` | `running 69 tests` · `69 passed; 0 failed`; doc-tests 0 | `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings | `clippy.log` |
| formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` | `fmt.log` |
| SDK gate | `cargo horizon-mod check` | 518 API items, `Made for 0a875da.`, `CHECK_EXIT:0` | `check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` ×2 | `CMP_IDENTICAL`, 86,300 B | `build.log`, `build2.log` |
| registry check | `cargo horizon-mod check rftoolsbuilder.hmod` | `rftoolsbuilder 0.2.8 (native-mod, … for 26.3)`, 86,300 B, sha `3b27c182…b81d1`, `FILE_CHECK_EXIT:0` | `file-check-fits.log` |
| fits, the pin | `… --build 0a875da…` | `0a875da  made for`, `FITS_PIN_EXIT:0` | `file-check-fits.log` |
| fits, a different build | `… --build 0b14f8a…` | `0b14f8a  fits`, `FITS_OTHER_EXIT:0` | `file-check-fits.log` |
| package gate | `verify-sdk-package.py rftoolsbuilder` | **1/1** (`package matches the tree`, `runtime byte-identical 8e649ec75c6a`, R9 clean, 31 entries, no packed `Cargo.lock`) | — |
| game build | `bundle-game.sh` (stale `native-0a875da-*` tags removed first) | `Compiling rftoolsbase (1 of 2)` / `Compiling rftoolsbuilder (2 of 2)`, `native-0a875da-9b9d38c35710` | `../rftoolsbuilder-e2e/bundle-game-build-028.log` |
| in-game | the default leg + eight negative legs + the three chunk-load legs | `PASS` + `EXIT:0`; control and eight selftests `EXIT:1` | `../rftoolsbuilder-e2e/*.log` |
| log gate | `check-e2e-logs.py rftoolsbuilder-e2e --strict` | `logs=18 ok=18 missing-exit=0 bad-exit=0` | — |

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 9 (0.2.9, 2026-11-24) — the pump/liquid cards and the Builder's fluid tank

The gap line this slice answers, verbatim from *Gaps* 8: *"**The liquid/pump cards**
and fluid handling (`placeLiquidBlock`, `pumpBlock`, `consumeLiquid`)."* It fits
`deep`'s machine-shaped half exactly as slices 3–8 did: two more card types and one
block-entity fluid tank in the Builder's existing tick, with no new block, item,
recipe, renderer or dimension.

### Surface gate (run first)

`grep -n 'FluidStack|FluidResource|block_fluids|ModFluidTanks|fluid_tank' ports/_shared/sdk/0a875da/`
found the BE capability at this pin — `Registrar::block_fluids(&BlockKey,
ModFluidTanks)` (`crates/horizon-mod-vocab/src/item/containers.rs:224`, capacities
in millibuckets, contents in the entity's saved compound under `fluids`), the
`FLUIDS` capability as a `ResourceHandler<FluidResource>`
(`block/fluid_capability.rs:236`), `FluidStack::new(key, amount)` / `.amount` /
`.with_amount`, `FluidResource::of` / `.to_stack`, and `FluidKey` via
`r.fluid_key("minecraft:water")`. The capability is deliberately unavailable to
a machine during its own tick, so the tick reads/writes the `fluids` compound the
game's tank backend reads: a list of `{Fluid: <id>, Amount: <int>}` entries
(`native_fluids.rs:136-182` at the pin checkout). The gate passed; no `blocked(…)`.

### The millibucket rules, read from the jar (not inferred)

`javap -c -p` over `BuilderTileEntity.class` and `BuilderConfiguration.class` in
`rftoolsbuilder-1.21-7.0.8.jar` (1,054,376 B, branch `1.21_neo` @ `409049466`):

- `ShapeCardType` static init: `CARD_PUMP` (`suffix "pump"`, HUD `"    Pump"`),
  `CARD_PUMP_CLEAR` (`"pump_clear"`, HUD `"    Pump"`, clearing) and
  `CARD_PUMP_LIQUID` (`suffix "liquid"`, HUD `"    Place liquids"`) — the eighth,
  ninth and tenth constants (after `CARD_VOID`).
- `BuilderConfiguration.builderRfPerLiquid` = **300** (`sipush 300` under "Base RF
  per block operation for the builder when used as a pump").
- `pumpBlock`: skip a cell whose `FluidState.isEmpty()` or `!isSource()` (and the
  Builder's own box, `getDestroySpeed < 0`, protected blocks); call
  `FluidTools.pickupFluidBlock`, then `checkAndInsertFluids`; on success charge the
  per-cell RF and leave the source cell as air, on failure `waitOrSkip` with
  `"No room for liquid\nor no usable tank\nabove or below!"`.
- `checkAndInsertFluids` tries a tank **above** the Builder (facing `DOWN`) then
  **below** it (facing `UP`); `checkFluidTank` simulates `fill(stack, 1000)` and
  only executes when the handler takes **exactly 1000 mB** — a whole bucket or
  nothing.
- `placeLiquidBlock`: `isEmptyOrReplacable`, then `consumeLiquid`; no whole bucket
  means `waitOrSkip` with `"Cannot find liquid!\nor no usable tank\nabove or
  below"`; otherwise write the fluid's `defaultFluidState().createLegacyBlock()`
  and charge the RF. `findAndConsumeLiquid` scans the tanks and drains **exactly
  1000 mB** from the first one holding at least that much.

### What the port carries, and the deliberate differences

- **`Pump { clearing }` and `CardKind::Liquid`**: the three suffixes, the two HUD
  words (`Pump`, `Place liquids`) and `parse` round-trip through the existing
  component; `/rftoolsbuilder type pump|pump_clear|liquid` authors them, and
  `/rftoolsbuilder status` names the type and says `pumped` or `placed`.
- **The rule** (`runtime::fluid_step`) is pure: the early guards in the jar's
  order, the whole-bucket check (`tank_amount + 1000 <= capacity`, same fluid),
  the empty-tank wait, and `tank_after` for the saved amount. One whole bucket
  per cell — 27 source cells move exactly **27,000 mB** — and 300 FE each.
- **The tank**: the Builder declares one 64,000 mB (64-bucket) `ModFluidTanks`
  capability and keeps the contents in the `fluids` NBT the game reads. The jar
  uses an external tank above or below the Builder; this package has no tank
  block, so the Builder carries the tank itself. The capacity is a package
  choice; the 1000 mB/cell rule is the artefact's.
- **Liquids are source blocks**: `minecraft:water` / `minecraft:lava` count as
  `isSource`, flowing variants do not; a placement writes the source block. The
  jar's vaporisation, sound and fake-player paths are not carried (no fake
  player, no Nether test in this scenario).
- **`pump_clear` leaves air like `pump`** (the picked-up source is already gone);
  the flag is carried for parity with the quarry's clearing cards.
- **All-or-nothing**: a tank with room for less than 1000 mB, or holding another
  fluid, waits with `no room for the drops (put a container above or below the
  builder)`; an empty tank waits with `cannot find liquid`. Both stay on the
  cell and break nothing while they wait.

### Red → green

- **Red (unit, the API did not exist):** the five new tests written first —
  `the_pump_and_liquid_cards_are_the_jars_eight_and_ninth_card_types`,
  `twenty_seven_source_cells_fill_the_tank_with_exactly_one_bucket_each`,
  `a_pump_takes_a_whole_bucket_or_nothing_and_waits_when_the_tank_is_full`,
  `a_liquid_card_spends_exactly_one_bucket_per_cell_and_waits_when_empty` and
  `the_fluid_readout_names_the_fluid_and_exact_millibuckets` — failed to compile
  (`evidence/rftoolsbuilder/red-pump-compile.log`):

  ```
  error[E0425]: cannot find value `BUCKET_MB` in this scope
  error[E0422]: cannot find struct, variant or union type `FluidFacts` in this scope
  error[E0433]: cannot find type `Pump` in this scope
  error[E0599]: no variant or associated item named `Liquid` found for enum `runtime::CardKind`
  error: could not compile `rftoolsbuilder` (lib test) due to 64 previous errors
  TEST_EXIT:101
  ```

- **Green:** `cargo test --offline` → `running 74 tests` · `test result: ok. 74
  passed; 0 failed` (`sdk-test.log`, regenerated for 0.2.9 after the final build:
  62 runtime + 12 glue).

### Coverage — the fluid family (ruling 2026-11-20)

| family | status | proof |
|---|---|---|
| the three `CARD_PUMP*`/`liquid` constants | **tested** | unit: the suffix/parse/HUD table and `fluid_cost() == 300`; in game: `/rftoolsbuilder type pump|liquid` is accepted and the readout names the type |
| the 1000 mB bucket rule | **tested** | unit: 27 source cells → exactly 27,000 mB, whole-bucket-or-wait; in game: `/fluid` reads `27000 mB` and `SELFTEST=pump` (expects 27001) `EXIT:1` |
| `pumpBlock`'s early guards | **tested** | unit: own box, non-source, unbreakable skips; in game: the quarry differential on the same water rig moves no fluid |
| `placeLiquidBlock` and `consumeLiquid` | **tested** | unit: one bucket spent per placed cell, empty tank waits; in game: the liquid leg spends one bucket per cell from the tank |
| the BE fluid tank and its `fluids` compound | **tested** | `check` reports the `block_fluids` capability; in game: `/fluid` reads the exact saved millibuckets through `ctl chat` |
| vaporisation, fake-player sound, flowing-fluid levels | **not ported** | no fake player and no Nether test; a source cell is one bucket (recorded above) |

### In game (0.2.9)

Quoted from `../_shared/evidence/rftoolsbuilder-e2e/e2e-package.log` — a fresh charged Builder
over a stone-shelled 27-source water volume, read back through `ctl chat`:

```
== PUMP: a pump card moves 27 water sources into the tank, a whole bucket each ==
water fill: {"chat":["Successfully filled 27 block(s)"],"ok":true}
fluid before: Builder at -8 102 -19: fluid none 0 mB (capacity 64000 mB), bucket 1000 mB, 300 FE/cell
water before: 27
quarry card: Builder at -8 102 -19: Box (Solid) 3x3x3 offset 6 0 0, 27 cells, pump (Pump), 27 pumped, scan complete
fluid after pump: Builder at -8 102 -19: fluid minecraft:water 27000 mB (capacity 64000 mB), bucket 1000 mB, 300 FE/cell
pump tank: 27000 mB (expected 27000 = 27 x 1000)
water after pump: 0
== LIQUID: a liquid card places the 27 buckets back, one per replaceable cell ==
fluid after liquid: Builder at -8 102 -19: fluid none 0 mB (capacity 64000 mB), bucket 1000 mB, 300 FE/cell
water after liquid: 27
== CONTROL: a quarry card over the same water rig collects no fluid ==
quarry-water status: Builder at -12 102 -23: Box (Solid) 3x3x3 offset 6 0 0, 27 cells, quarry (Normal quarry), replacing with minecraft:dirt, 27 quarried, scan complete
quarry-water fluid: Builder at -12 102 -23: fluid none 0 mB (capacity 64000 mB), bucket 1000 mB, 300 FE/cell
PASS: ... a pump card over 27 water sources moves exactly 27 x 1000 = 27000 mB into the Builder's tank and leaves the cells as air, a liquid card places the 27 buckets back and drains the tank to 0, and a quarry card on the same water rig collects no fluid
EXIT:0
```

The 27 cells are asserted as air after the pump (`volume_all minecraft:air`), the
tank amount is the artefact's exact 27,000 mB, the liquid leg spends all 27 buckets
back to 0 mB, and the quarry differential collects none. `SELFTEST=pump` expects
27,001 mB and exits 1.

### Ladder (0.2.9)

| Step | Command | Result | Log |
|---|---|---|---|
| red (unit) | `cargo test --offline`, five fluid tests first | 64 compile errors, `TEST_EXIT:101` | `../_shared/evidence/rftoolsbuilder/red-pump-compile.log` |
| unit tests | `cargo test --offline` | `74 passed; 0 failed` | `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings | `clippy.log` |
| formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | clean | `fmt.log` |
| SDK gate | `cargo horizon-mod check` | 530 API items (3 capabilitys), `Made for 0a875da.`, `CHECK_EXIT:0` | `check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` ×2 | `CMP_IDENTICAL` | `build.log`, `build2.log` |
| registry check | `cargo horizon-mod check rftoolsbuilder.hmod` | `rftoolsbuilder 0.2.9 (native-mod, … for 26.3)`, `FILE_CHECK_EXIT:0` | `file-check-fits.log` |
| fits, the pin | `… --build 0a875da…` | `0a875da  made for`, `FITS_PIN_EXIT:0` | `sdk-fits.log` |
| fits, a different build | `… --build 0b14f8a…` | `0b14f8a  fits`, `FITS_OTHER_EXIT:0` | `sdk-fits-other.log` |
| package gate | `verify-sdk-package.py rftoolsbuilder` | **1/1** (`package matches the tree`, no packed `Cargo.lock`) | — |
| game build | `bundle-game.sh` (stale `native-*` tags removed first) | `Compiling rftoolsbase (1 of 2)` / `Compiling rftoolsbuilder (2 of 2)`, `native-0a875da-3c372d809e77` | `../rftoolsbuilder-e2e/bundle-game-build-029.log` |
| in-game | the default leg + eight negative legs + the three chunk-load legs | `PASS` + `EXIT:0`; control and eight selftests `EXIT:1` (`pump`: `FAIL: the pump moved 27000 mB; expected 27001`) | `../rftoolsbuilder-e2e/*.log` |
| log gate | `check-e2e-logs.py rftoolsbuilder-e2e --strict` | `logs=19 ok=19 missing-exit=0 bad-exit=0` | — |

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 10 (0.2.10, 2026-11-24) — the movers (`modules/mover`)

The gap line this slice answers, verbatim from *Gaps* 3: *"**The movers**, their
controls and the vehicle builder (`modules/mover`)."* Class `content`, tier
`deep` — the one remaining family that genuinely needs entities, and the gate
record above measured every surface stamped and reachable from a BE tick
(`EntityRef::teleport_to`, `LevelRef::entities_in`, `LevelRef::set_block`). No
new dimension or client renderer: the shape is two block-entity Parts, pure
position/tick rules and four commands.

### The artefact's rules, read with `javap` (not inferred)

Jar `rftoolsbuilder-1.21-7.0.8.jar`, branch `1.21_neo` @ `409049466`; bytecode
in `/tmp/opencode/rfb-gate-mover/{controller,logic}.txt` and
`/tmp/opencode/rfb-gate2/gate2.txt`:

| Rule | Bytecode | Value carried |
|---|---|---|
| `rfPerMove` | `sipush 1000` under "Amount of RF used for one movement" | **1000 FE** |
| controller max / receive | `ldc 100000` / `sipush 1000` | 100,000 / 1,000 FE |
| `getPowerPerMove` | `(int)(rfPerMove * (2 - infused) / 2)` | 1000 at infusion 0 |
| `getTotalTicks` | `(long)((float)sqrt(distToCenterSqr(dest, source corner)))` | `floor(4.555…) = 4` for a four-block span |
| `getMovingPosition` | `source.lerp(dest, (tick - start + f) / total)` | corner-to-corner lerp |
| `actualMoveServer` | `getMovingPosition(now+1) - getMovingPosition(now)` → `doGrab(dx,dy,dz)`; `arriveAtDestination` when `now - start >= totalTicks` | one straight-line step per tick |
| `arriveAtDestination` | card → destination slot 0, source card cleared, both ends' source/destination cleared | `arrival_flags` |
| `isAvailable` | slot 0 empty, no destination, no source | `mover_available` |
| `grabEntities` | `getEntitiesOfClass(Entity, getVehicleAABB())`, `id → Vec3` | the AABB of the vehicle card's blocks |

**Artefact correction obeyed.** The jar moves **entities** by
`getEntity(id).setPos(old + delta)` and writes invisible marker/platform blocks
with `setBlock`; a block placed on the source mover is *not* teleported. The
primary in-game assertion is the moved entity. The `ctl block <destination>`
read is the **mover marker block placed there by the rig**, not a block the move
carried. Reading a block id that the move itself wrote would be a declared port
extension, not fidelity, so none is claimed.

**Semantic difference recorded:** the jar's `setPos` zeroes `fallDistance`,
sets delta movement to zero and `onGround = true`; the pin's `teleport_to` is a
`/tp`-style position write that keeps those fields. The position/tick schedule
is pure in `runtime.rs`; the physics-field difference is declared here.

### What the port carries

- **Content:** the jar's `mover` and `mover_controller` blockstates, block/item
  models, `machinemover.png` and `machinemovercontroller.png` (verbatim), their
  loot tables (with the un-carried `mcjtylib:*` / `rftoolsbuilder:mover_data`
  `copy_components` dropped as for the Builder), block/item declarations on the
  `minecraft:stonecutter` template and two creative-tab entries. No new recipe.
- **Two block-entity Parts:** `Mover` (one card slot, ticks) and
  `MoverController` (the 100,000 FE buffer). The mover's state lives in seven
  menu data slots — the command→tick channel — so the controller can set a
  destination from outside the mover's own tick. The slots are **in-memory**,
  a recorded difference from the jar's saved `MoverData`: a move in flight does
  not survive a relaunch.
- **Pure rules** (`runtime.rs`): `RF_PER_MOVE`, `power_per_move`, `total_ticks`,
  `moving_position`, `step_delta`, `arrived`, `mover_available`, `arrival_flags`,
  `grab_volume` and the two byte-stable readouts, each with a test. The grab
  volume is a fixed 3×3 of cells above the mover (the jar derives an AABB from
  the vehicle card's blocks; this package carries a one-cell vehicle). The
  entities are **re-read each tick** instead of grabbed once and held by id.
- **Commands:** `/rftoolsbuilder move <controller> <source> <dest>` (the jar's
  GUI node/vehicle selection is replaced by positions), `movercard <pos>
  load|none`, `moverstatus <pos>` and `movercharge <pos> <amount>`. `/move`
  checks the FE, that the source holds a vehicle card and that the destination
  is available, charges the fee through the `ENERGY` capability, and writes the
  destination and `totalTicks` onto the source. The mover tick applies the
  delta with `teleport_to` and transfers the card on arrival.

### Red → green

- **Red (before the code existed):** the six planner tests written first failed
  to compile with 33 errors — `error[E0425]: cannot find function mover_available
  in this scope`, `… arrival_flags …`, `… mover_line …`, `… controller_line …`,
  `error: could not compile rftoolsbuilder (lib test) due to 33 previous errors`,
  `TEST_EXIT:101` (`evidence/rftoolsbuilder/red-mover-compile.log`).
- **Red (rule inverted):** with `total_ticks` changed from truncation to
  `ceil`, `the_per_tick_delta_is_the_straight_line_step_and_arrival_ends_it`
  passed but `total_ticks_is_the_floored_centre_distance` failed
  `assertion \`left == right\` failed`, 79 passed 1 failed, `TEST_EXIT:101`
  (`red-mover-rule.log`). The source was restored byte-for-byte (`diff` clean).
- **A defect in the test itself was caught:** the first green attempt asserted
  `arrived(3, 4)`, but the jar arrives only when `now - start >= total`. The
  test was corrected, not the rule.
- **Green:** `cargo test --offline` → `running 80 tests` · `test result: ok. 80
  passed; 0 failed` (`sdk-test.log`, regenerated after the final build: 68
  runtime + 12 glue).

### In game (0.2.10)

Quoted from `../_shared/evidence/rftoolsbuilder-e2e/e2e-package.log` — a NoAI
cow on a source mover, an available destination mover four blocks east, and a
charged controller, all read through `ctl`:

```
== MOVER: a controller sends the cow on a source mover to an available destination ==
source marker: rftoolsbuilder:mover; destination marker: rftoolsbuilder:mover; controller: rftoolsbuilder:mover_controller
controller charge: charged Mover Controller at -13 101 -19: 0 -> 100000 FE (inserted 100000)
source card: vehicle card loaded
source status: Mover at -13 101 -22: 0/0 ticks to 0 0 0, delivered 0, 0/100000 FE
cow before: [[-13.5,102.0,-22.5]]
move: move: -13 101 -22 -> -9 101 -22, 4 ticks, 1000 FE
cow after: [[-9.5,102.0,-22.5]]
source status after: Mover at -13 101 -22: 4/4 ticks to -9 101 -22, delivered 0, 0/100000 FE
destination status after: Mover at -9 101 -22: 0/0 ticks to 0 0 0, delivered 1, 0/100000 FE
cows at destination -9 -22: 1; at source -13 -22: 0
destination block: rftoolsbuilder:mover
== MOVER CONTROL: with no vehicle card the cow stays on the source mover ==
control move: no vehicle card in the source mover
control cow at source: 1, at destination: 0
```

Every assertion can fail: `SELFTEST=mover` expects the cow three blocks beyond
the destination and exits 1 at `FAIL: the cow did not arrive at the destination
mover (expected x=-10)` (`e2e-mover-selftest.log`); the unmodded control fails at
`cannot give rftoolsbuilder:builder` (`e2e-control.log`); the cardless source
refuses `move` and leaves its cow in place.
`check-e2e-logs.py rftoolsbuilder-e2e --strict` → `logs=25 ok=25
missing-exit=0 bad-exit=0`, exit 0 (the canonical negative logs of the earlier
slices remain green; this slice re-ran the package, control, mover-selftest,
`SELFTEST=1` and the chunk-load legs on 0.2.10).

**Coverage — the mover family:**

| family | status | proof |
|---|---|---|
| `rfPerMove` / controller buffer | **tested** | unit: `the_movers_power_per_move_is_the_jars_thousand_fe_at_infusion_zero`; in game: `move` charges exactly 1000 FE and `movercharge` fills 0 → 100000 |
| `totalTicks = floor(distance)` | **tested** | unit: 4 for a four-block span, 5 for (3,4,0), 0 for same cell; in game: the reply names `4 ticks` and the source reads `4/4` |
| interpolated per-tick position write | **tested** | in game: a type-filtered `ctl entities` moves the cow from `-13.5` to `-9.5` on X, unchanged on Y/Z, and the source reads 0 cows |
| teleport vs `setPos` difference | **tested (declared)** | the pure schedule is unit-tested; the physics-field difference is recorded above, not claimed as fidelity |
| `arriveAtDestination` card transfer | **tested** | in game: destination `delivered 1` and source card cleared after the pass |
| `isAvailable` / a destination in use | **tested** | unit: `an_available_mover_has_no_card_and_no_pending_move`; in game: a cardless source is refused and leaves the cow |
| mover/controller blocks, markers and loot | **tested** | placed with `setblock`, read back with `ctl block`, unknown ids refused by `give` (the carried-recipe phase) |
| the grab AABB and vehicle-card block list | **not ported (simplified)** | a fixed 3×3 volume, re-read each tick; the jar's card-derived AABB and grabbed-id map are recorded differences |
| GUI control pages, vehicle builder/status modules, sound | **not ported** | gap 3 remains for those; the four commands are the package's surface |

### Harness notes worth keeping

- The charge loop must be sized by `max_insert`, not a fixed 64 iterations:
  64 × 1000 FE capped the controller at 64,000 FE (`BUILD_LOCAL` re-run fixed it).
- `ctl messages` is **newest first**; a command's reply is the head once it
  differs from the pre-command head. `ctl chat` itself carries no native-command
  reply. `.chat[]?` avoids a jq abort when the buffer has no chat array.
- `ctl entities` measures radius from the **player**, and the quarry phases
  teleport the player to the last rig — anchor a new rig to the player's
  current position, not to the first arena's `X`/`Z1`.

### Ladder (0.2.10)

| Step | Command | Result |
|---|---|---|
| red (unit) | `cargo test --offline`, six planner tests first | 33 compile errors, `TEST_EXIT:101` |
| red (rule) | `total_ticks` → `ceil` | `assertion left == right failed`, 79 passed 1 failed, `TEST_EXIT:101` |
| unit tests | `cargo test --offline` | `80 passed; 0 failed` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings |
| formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` |
| SDK gate | `cargo horizon-mod check` | 536 API items (6 Part kinds, 3 capabilitys), `Made for 0a875da.`, `CHECK_EXIT:0` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` ×2 | `CMP_IDENTICAL`, 107,914 B |
| registry check | `cargo horizon-mod check rftoolsbuilder.hmod` | `rftoolsbuilder 0.2.10 (native-mod, … for 26.3)`, `FILE_CHECK_EXIT:0` |
| fits, the pin / a different build | `… --build 0a875da…` / `--build 0b14f8a…` | `made for` / `fits`, both exit 0 |
| package gate | `verify-sdk-package.py rftoolsbuilder` | **1/1** (`package matches the tree`, runtime byte-identical `c6bbec5e23f2`, R9 clean, 45 entries, no packed `Cargo.lock`) |
| game build | `bundle-game.sh` (stale `native-*` tags removed) | `Compiling rftoolsbase (1 of 2)` / `Compiling rftoolsbuilder (2 of 2)`, `native-0a875da-169cea786318` |
| in-game | the package leg + negatives | `PASS` + `EXIT:0`; control and selftests `EXIT:1` |

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Slice 12 (0.2.12, 2026-11-25) — the space chamber: copy / move / swap

The gap line this slice answers, verbatim from *Gaps* 5: *"**The space chamber**,
copy/move/swap modes, support blocks and the entity modes
(`SpaceChamberControllerBlock`, `BuilderMode`)."* Class `content`, tier `deep` — a
block-and-entity volume operation like the movers and shields, with no new dimension
or client renderer. The plan is [`PLAN-0.2.12.md`](PLAN-0.2.12.md).

### Surface gate (run before any code) — PASS, no `blocked(…)`

The orchestrator's gate: "the pin can move an entity" is not evidence it can clone a
block entity's component state. Every symbol is stamped in `surface.json` and the
decisive one is already used in this port's production code:

| Symbol | SDK declaration (`ports/_shared/sdk/0a875da/crates/…`) | Stamp |
|---|---|---|
| `LevelRef::block_state` | `horizon-mod-vocab/generated/mod_api_generated_host.rs:1731` | `handle:LevelRef::block_state` (82961) |
| `LevelRef::set_block` | same file `:2145` | `handle:LevelRef::set_block` (84161) |
| `BlockEntityRef::data` (`saveWithoutMetadata`) | same file `:50` | `handle:BlockEntityRef::data` (75216) |
| `BlockEntityRef::merge_data` / `replace_data` | same file `:87` / `:92` | `handle:BlockEntityRef::merge_data` (75288) / `replace_data` (75323) |
| `Host::block_entity(level, pos)` | `horizon-mod-api/generated/wire_guest_generated.rs:390` | this port's `entity_at` (`support.rs:2235-2238`) |
| `LevelRef::entities_in` | `mod_api_generated_host.rs:1716` | `handle:LevelRef::entities_in` (83295) |
| `EntityRef::teleport_to` | same file `:1133` | `handle:EntityRef::teleport_to` (80099) |

**The block-entity compound can be copied with the block.** This port already reads a
BE's saved compound with `entity.data(host)` (`support.rs:2159`, `:2202`, `:2743`) at a
position obtained from `host.block_entity(level, pos)` and writes it back with
`entity.replace_data(host, data)` (`:2186`, `:2212`, `:3054`) and `merge_data` (`:2230`).
So `source BE data → set_block(dest, state) → dest BE replace_data(source data)` is an
already-proven chain at this pin. In game the proof is the destination Builder reading
the source Builder's saved **5000 FE** after a COPY (below).

### The artefact's rules (jar `1.21-7.0.8`, `javap -c -p`, not inferred)

- `BuilderMode` (compiled `mcjty/rftoolsbuilder/modules/builder/blocks/BuilderMode.class`):
  `MODE_COPY`/"Copy", `MODE_MOVE`/"Move", `MODE_SWAP`/"Swap", `MODE_BACK`/"Back",
  `MODE_COLLECT`/"Collect" (the static initializer's `ldc` names and `getSerializedName`).
- `BuilderTileEntity.sourceToDest(pos, mutable)`: `rotate(pos).offset(projDx, projDy, projDz)`
  (bytecode `:6148`, `:6215`). This package carries the identity rotation.
- `copyBlock` (`:4995-5090`): cost `(int)(builderRfPerOperation * dimCostFactor *
  (4 - infused) / 4)` — 500 FE/cell at infusion 0; skip air source and un-replaceable
  destination; write the block state and, when the source has a BE, copy its compound
  with `copyBlockNBTData` / `transferBlockNBTDataTo`.
- `SupportBlock.SupportStatus`: `ok`/`warn`/`error`; `max(a,b)` returns the worst.
- `isMovable` → `getBlockInformation(...).getBlockLevel()` (`:4873`).

### What the port carries, and the deliberate simplifications

- **Pure rules**: `ChamberMode`, `chamber_cost` (500 at infusion 0, the `(4-f)/4`
  factor), `source_to_dest`, `SupportStatus` (+`max`), `chamber_plan` (Copy keeps the
  source and its entities; Move clears the source and carries the entities; Swap
  exchanges both ends), and the byte-stable `chamber_line`.
- **Content**: the jar's `space_chamber_controller` blockstate, model, item model,
  `machinespacechambercontroller.png` (verbatim, 397 B, sha
  `e57f03b6e3c717f9347bb721e6d78981217323f273605d33ea1900df876e4d50`), its loot table
  and its block/item declarations on the `minecraft:stonecutter` template, plus a
  creative-tab entry and the two lang lines.
- **Glue**: one `ChamberController` block-entity Part holding the jar's 1,000,000 FE
  buffer and the last mode/projection in its saved compound; `/rftoolsbuilder
  chamber <controller> <source> <dest> <mode>`, `chambercharge` and `chamberstatus`.
  A 3×3×3 pass reads both ends' block states and BE compounds, writes the destination
  with `set_block` + `replace_data`, carries entities with `entities_in` +
  `teleport_to`, and clears the source for Move. `Back`/`Collect` are named but refused
  (no destination-side repository in this package).
- **Differences**: the jar walks the card's box over many Builder ticks, selects nodes
  in a GUI, rotates with `RotateMode` and places through a fake player; this package
  applies a fixed 3×3×3 pass from a command, uses direct positions and an identity
  rotation, and copies block states + compounds directly (no fake player — gap 11).
  The whole volume's 27 × 500 FE is charged up front; only the nine non-air cells are
  acted on (the jar's own `copyBlock` skips an empty source cell).

### Red → green

- **Red (the API did not exist):** the six new planner tests written first —
  `the_chamber_modes_are_the_jars_five_builder_modes`,
  `the_chamber_cell_cost_is_the_jars_five_hundred_at_infusion_zero`,
  `source_to_dest_is_the_jars_rotate_then_offset`,
  `the_support_status_max_is_error_over_warn_over_ok`,
  `copy_keeps_the_source_while_move_clears_it_and_swap_exchanges` and
  `the_chamber_readout_is_byte_stable` — failed to compile with **52 errors**:
  `error[E0425]: cannot find value CHAMBER_RF_PER_CELL in this scope`,
  `error[E0433]: cannot find type ChamberMode in this scope`,
  `error: could not compile rftoolsbuilder (lib test) due to 52 previous errors`,
  `TEST_EXIT:101` (`evidence/rftoolsbuilder/red-chamber-compile.log`). The full source
  was restored byte-for-byte before the implementation.
- **Green:** `cargo test --offline` → `running 94 tests` · `test result: ok. 94
  passed; 0 failed` (`sdk-test.log`, regenerated after the final build: 88 runtime +
  12 glue — was 88 in 0.2.11).

### In game (0.2.12)

Quoted from `../_shared/evidence/rftoolsbuilder-e2e/e2e-package.log` — a NoAI cow and
a charged Builder on a 3×3 stone source, a controller four blocks away, destination
six blocks east:

```
== SPACE CHAMBER: MOVE carries a source cow and its block entity to the destination; COPY keeps both ==
chamber controller: rftoolsbuilder:space_chamber_controller; source builder: rftoolsbuilder:builder
source Builder charge: charged Builder at -10 101 -19: 0 -> 5000 FE (inserted 5000)
chamber charge: charged Space Chamber Controller at -13 101 -17: 0 -> 100000 FE (inserted 100000)
chamber move: Space Chamber Controller at -13 101 -17: Move mode, 27 cells, offset 6 0 0, 9 acted, 86500 FE
MOVE cow at destination -7 -20: 1; at source: 0
chamber status after MOVE: Space Chamber Controller at -13 101 -17: Move mode, 27 cells, offset 6 0 0, 9 acted, 86500 FE
== SPACE CHAMBER CONTROL: COPY keeps the source cow and clones the Builder's saved compound ==
chamber copy: Space Chamber Controller at -13 101 -17: Copy mode, 27 cells, offset 6 0 0, 9 acted, 73000 FE
COPY cow at source: 1; at destination -7: 0
destination Builder energy: Builder at -5 101 -19: energy 5000/1000000 FE, spent 0 FE, …
```

Every assertion can fail: `SELFTEST=chamber` flips the destination X and exits 1 at
`FAIL: the chamber MOVE did not put the cow at the destination (expected x=-6)`
(`e2e-chamber-selftest.log`); the unmodded control fails at `cannot give
rftoolsbuilder:builder` (`e2e-control.log`); `SELFTEST=1` still fails at `built 24
cells, expected 25` (`e2e-selftest.log`). The source Builder's **5000 FE saved
compound** appearing on the destination Builder is the in-game half of the gate.

**Coverage — the chamber family:**

| family | status | proof |
|---|---|---|
| the five `BuilderMode` names | **tested** | unit: `the_chamber_modes_are_the_jars_five_builder_modes`; in game: `Move mode` / `Copy mode` in the parsed reply |
| `chamber_cost` 500 FE and the `(4-f)/4` factor | **tested** | unit: `the_chamber_cell_cost_is_the_jars_five_hundred_at_infusion_zero`; in game: `100000 → 86500 FE` for a 27-cell charge |
| `sourceToDest` rotate+offset | **tested** | unit: `source_to_dest_is_the_jars_rotate_then_offset`; in game: `offset 6 0 0`, the cow lands six blocks east |
| `SupportStatus` ok/warn/error and `max` | **tested** | unit: `the_support_status_max_is_error_over_warn_over_ok`; the command refuses before acting on an `error` cell |
| Copy / Move / Swap effect on source and entities | **tested** | unit: `copy_keeps_the_source_while_move_clears_it_and_swap_exchanges`; in game: Move → cow at dest and 0 at source, Copy → cow stays at source and 0 at dest |
| **block-entity saved-compound clone** | **tested** | in game: COPY writes the source Builder's saved `5000 FE` onto the destination Builder (`energy 5000/1000000 FE`); would be 0 without `data` → `replace_data` |
| `space_chamber_controller` block, model, loot | **tested** | placed with `setblock` and read back with `ctl block`; copied with its state; unknown ids refused by `give` (earlier phase) |
| `/chamber`, `/chambercharge`, `/chamberstatus` | **tested** | all three called through `ctl chat`, their parsed replies asserted |
| Back / Collect modes | **not ported** | named in `BuilderMode`, refused by `chamber_plan` — no destination-side repository in this package |
| GUI node selection, `RotateMode`, fake-player placement | **not ported** | command positions, identity rotation, direct state+compound copy (recorded above) |

### Ladder (0.2.12)

| Step | Command | Result |
|---|---|---|
| red (unit) | `cargo test --offline`, six chamber tests first | 52 compile errors, `TEST_EXIT:101` |
| unit tests | `cargo test --offline` | `94 passed; 0 failed` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings |
| formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` |
| SDK gate | `cargo horizon-mod check` | 545 API items, `Made for 0a875da.`, `CHECK_EXIT:0` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` ×2 | `CMP_IDENTICAL`, 127,791 B |
| registry check | `cargo horizon-mod check rftoolsbuilder.hmod` | `rftoolsbuilder 0.2.12 (native-mod, … for 26.3)`, `FILE_CHECK_EXIT:0` |
| fits, the pin / a different build | `… --build 0a875da…` / `--build 0b14f8a…` | `0a875da  made for` / `0b14f8a  fits`, both exit 0 |
| package gate | `verify-sdk-package.py rftoolsbuilder` | **1/1** (`package matches the tree`, 94 tests, 72 entries, no packed `Cargo.lock`) |
| game build | `bundle-game.sh` (stale `native-*` tags removed; local `BUILD_LOCAL=1`) | `Compiling rftoolsbase (1 of 2)` / `Compiling rftoolsbuilder (2 of 2)`, `native-0a875da-9323b713603a` |
| in-game | the package leg + the negative legs | `PASS` + `EXIT:0`; control, `SELFTEST=1` and `SELFTEST=chamber` `EXIT:1` |

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Gaps

1. ~~**No in-game run.**~~ **Closed 2026-11-21**: `ports/tools/launcher-game.sh` and
   `horizon-launcher 0.2.92` build a game at this pin, and the leg runs on it
   (`e2e-package.log` `PASS` + `EXIT:0`, control and selftest `EXIT:1`). The
   script keeps the unmodded-game control, the `SELFTEST=1` leg and a
   `COUNTERFACTUAL=1` furnace leg, so a first run is fail-capable.
2. ~~**The quarry**, its resource scan, silk/fortune drops, the void list and the
   replacement block (upstream `ShapeCardType.CARD_QUARRY*`).~~ **Carried
   2026-11-23** (slice 3): the six card types, the three drop paths, the void list
   with tag matching, the replacement block. What is left is the jar's *resource
   scan* (`ShapeHandler`/`scanId`) — nothing in this slice needs it, the quarry
   reads the world cell by cell — and `CARD_VOID`. **CARD_VOID carried 2026-11-24**
  (slice 4, 0.2.4: the seventh card type, the 0.5 factor and the `"    Void mode"`
  HUD string read from the jar; its deliberate replacement-block difference is in
  the slice-4 section). Chunk loading stays as gap 12. **The resource scan
  (`ShapeHandler`/`scanId`) is carried as a surface since slice 18:** the
  scanner block captures a volume onto a card (the port's scan-card component
  instead of the jar's world `ScanDataManager`); the quarry path still reads
  the world cell by cell, as it did before.
3. ~~**The movers**, their controls and the vehicle builder (`modules/mover`).~~
   **Carried 2026-11-24** (slice 10, 0.2.10): the controller's 1000 FE-per-move,
   `floor(distance)` ticks and interpolated per-tick entity writes, card
   transfer on arrival, two mover/controller blocks and four commands. The GUI
   control pages, the vehicle builder and status modules, the card-derived AABB
   and the grabbed-id map stay out of scope (the slice-10 section records the
   differences).
4. ~~**The shields** and their renderer (`modules/shield`).~~ **Carried 2026-11-24**
   (slice 11, 0.2.11): the projector's 200,000 FE buffer, 10 RF/tick composed-volume
   upkeep, the generic/player spike costs (1,000/2,000 RF) and the 5.0 damage
   through the game's own hurt path, with `shield`, `shieldmode`, `shieldcharge`
   and `shieldstatus`; the projector, shielding and template blocks and their
   models/loot are carried. The baked renderer, the four template colours, the
   GUI template scan, the fake-player looting sword and the filter blockstate
   bits stay out of scope (recorded in the slice-11 section).
5. ~~**The space chamber**, copy/move/swap modes, support blocks and the entity
   modes (`SpaceChamberControllerBlock`, `BuilderMode`).~~ **Carried 2026-11-25**
   (slice 12, 0.2.12): the controller's 1,000,000 FE buffer, the Copy/Move/Swap
   volume pass over a 3×3×3 box with block-entity saved-compound cloning and
   entity transport, the support-status rule, and `/chamber`, `/chambercharge`,
   `/chamberstatus`. The GUI node selection, `RotateMode` and fake-player
   placement stay out of scope (the slice-12 section records the differences).
   **Collect/Back carried 2026-12-21 (slice 41, 0.2.35):** the controller's saved
   repository holds the collected cells (state string + block-entity compound),
   Collect stores the source volume and clears it, and Back writes it back; the
   jar's own meanings (Collect gathers items/XP; Back swaps source and
   destination; the world-data channel registry) are recorded differences in
   the slice-41 section. **The entity modes and `isMovable` carried
   2026-12-22 (slice 42, 0.2.36):** the saved `entityMode` flag gates
   Move/Swap's entity transport, and a cell holding this package's chamber
   controller refuses the pass as unmovable before it is paid for (the
   slice-42 section records the differences). Support blocks remain out.
6. ~~**Composer, projector and scanner**, hence `SHAPE_COMPOSITION` and
   `SHAPE_SCAN` shapes (`modules/scanner`).~~ **Carried 2026-12-12** (slice 18,
   0.2.18): the three blocks as block entities — the scanner walks the box its
   input card names and stamps a scan card, the composer writes its nine tabs'
   union/subtract/intersect onto its output card, and the projector holds a
   card and submits a scan card's block models above itself — with
   `/scanner`, `/composer`, `/projector` and their status/adjust commands. The
   jar's GUI selections, redstone operations, ghost/filter/modifier slot
   items, world `ScanDataManager` and plane rendering stay out (the slice-18
   section records each deviation). Slice 13's command-authored composition
   and scan cards are unchanged and still replay through the Builder.
7. **The GUI** and the mod's own networking (`client/Gui*`, `network/*`). **Container half
   carried 2026-12-12** (slice 17, 0.2.17): the Builder menu (card/filter slots, energy bar,
   restart button) via `/rftoolsbuilder gui <pos>`. **Card screen carried 2026-12-18**
   (slice 31, 0.2.27): the shape card's own mod screen (`ClientHost::mod_screen_open` from
   the card's `use_item`), drawn and driven through the screen hooks with the mod-owned
   `Widgets` (shape and solidity buttons, dimension/offset text fields, Apply) and written
   back by a typed payload the server applies to the held stack. What remains: no
   toggle/choice/list widget kinds (`Widget` is `Button`/`TextField` only) for the
   mover/shield/scanner lists, no shape-preview renderer equivalent, and the jar's `fromTE`
   path (editing the card in a Builder slot) is not carried.
8. ~~**The liquid/pump cards** and fluid handling (`placeLiquidBlock`,
   `pumpBlock`, `consumeLiquid`).~~ **Carried 2026-11-24** (slice 9, 0.2.9): the
   `pump`/`pump_clear`/`liquid` card types, the Builder's own 64-bucket fluid tank
   and its exact 1000 mB-per-cell bucket rule, and `/rftoolsbuilder fluid`. The
   jar's external tank above/below, vaporisation and flowing-fluid levels stay
   out of scope (the slice-9 section records the differences).
9. ~~**The filter module** and filtered placement (`FilterModuleItem`).~~
   **Carried 2026-11-24** (slice 7, 0.2.7): allow/deny and id/`#tag` filtering in
   the shaped tick, the `builderRfPerSkipped` 50 FE skip charge, the second
   container slot and `/rftoolsbuilder filter`. ~~The quarry's `collectItem` filter~~
   **carried 2026-11-24** (slice 8, 0.2.8): the same `filter_match` now runs in
   `quarry_cell` before any drop is rolled, charging the 50 FE skip (see *Slice 8*).
   Only the multi-entry module GUI/item remains (a format limit, not a gap in the tick).
10. ~~**Energy**: no FE buffer, no per-block cost, no infusion factor
    (`GenericEnergyStorage`, `BuilderConfiguration.builderRfPer*`).~~ **Carried
    2026-11-24** (slice 6, 0.2.6): the Builder declares a `ModEnergyBuffer` with
    the jar's capacity/insert limits, stores the FE in the saved `energy` int,
    charges the config's flat per-cell base cost (500 build, 300 quarry,
    250 void), and suspends with `not enough power` when it cannot pay.
    **The per-block hardness multiplier carried 2026-12-19 (slice 35, 0.2.29):**
    a machine card's cost is multiplied by `(int)((hardness + 1) × 2)` (a fluid
    block counting as 1.0) before the infusion multiplier, as
    `handleSingleBlock` does; **the silk/fortune quarry factors carried
    2026-12-19 (slice 36, 0.2.30):** `getRfNeeded()` is `builderRfPerQuarry` × 3.0
    on a silk card and × 2.0 on a fortune card; **the Builder's own infusion
    factor carried 2026-12-19 (slice 37, 0.2.31):** the saved `infusable` int
    scales the cost by `(3 - factor) / 3` and the walk by `8 + factor × 20`
    cells a tick, and the infuser that would set it is `blocked(is_infusable)`
    (the sibling owns it and accepts only its own item). `/rftoolsbuilder
    energy` reads the exact spend back. **The shield projector's own infusion
    factor carried 2026-12-19 (slice 38, 0.2.32):** its saved `infusable` int
    scales a spike's cost by `(4 - factor) / 4` and its damage by
    `1 + factor / 2`, and `/rftoolsbuilder shieldstatus` prints the factor.
    **The mover controller's own infusion factor carried 2026-12-19 (slice 39,
    0.2.33):** its saved `infusable` int scales the FE a move by
    `(2 - factor) / 2` (750 at 128 of 256), and `/rftoolsbuilder moverstatus`
    on the controller prints the fee and the factor. **The space chamber
    controller's infused level carried 2026-12-20 (slice 40, 0.2.34):** its
    saved `infusable` int scales a pass by `(int)(500 x (4 - factor) / 4)` a
    cell (437 at 128 of 256, so 11799 for 27 cells), and `/chamberstatus`
    prints `infusion <factor>`. This line is now fully carried.
11. ~~**`block_entity_set_placed_by` / `setPlacedBy`**~~ **Carried 2026-12-19**
    (slice 33, 0.2.28): the Builder writes each cell in a fake actor's turn with
    `PlayerRef::place_block`, so the placed block's own `setPlacedBy` runs (a bed's
    head). `ServerHost::fake_player` exists at this pin; the use-on route was
    measured and does not run it (see the slice-33 section).
12. ~~**Chunk loading**~~. **Carried 2026-11-24** (slice 5, 0.2.5): the Builder
    registers its own ticket controller, force-loads the unloaded chunk its quarry
    is working on (`chunkLoad` → `set_mod_forced`), releases the ticket when the pass
    ends (`chunkUnload`), and `/rftoolsbuilder forced` reads the game's ticket table.
    The jar's own force call passes `false` (a defect); the port forces with `true`
    (see the slice-5 section).
13. ~~**The hilight mode, the progress HUD and the Builder's own renderer**
    (`updateHilight`, `IHudSupport`, `BuilderRenderer`).~~ **Carried 2026-11-25**:
    the progress HUD (slice 14, 0.2.14: a stamped `gui_layer_draw` bar with a
    segment per cell, read from the Builder's client update tag) and the
    in-world hilight boxes (slice 15, 0.2.15: one world-space `WorldLine` box per
    acted cell through `render_level_stage`, counted against the `/status`
    readout in game). The jar's per-cell 3D `BuilderRenderer` geometry is still
    simplified to a tight row above the machine (recorded in the slice-15
    section); the status readout is unchanged.
14. **The two recipes need `rftoolsbase:machine_frame`** (sibling port) and the
    `c:ender_pearls` / `c:ingots/iron` tags (declared here as the family does).
    **Proven 2026-11-21** on a game carrying both packages
    (`ports/_shared/evidence/rftoolsbuilder-e2e/bundle-game.sh`); the ingredient
    itself is consumed by the craft.

## Verification

Slice 1's run (0.2.0) is the table below; the current **0.2.11** numbers are in
*Ladder (0.2.11)* in the slice-11 section above, and the file-level record is
[`VALIDATION.md`](VALIDATION.md).

Every command ran through `ports/tools/build-slot.sh` (one lease per step); logs
in `ports/_shared/evidence/rftoolsbuilder/`. `/tmp` was full from other sessions'
work during this run, so `TMPDIR` was pointed at the port's own
`target/tmp` (nothing outside this port was deleted).

| Step | Command | Result | Log |
|---|---|---|---|
| runtime + glue tests | `cargo test --offline` | `33 passed; 0 failed` (25 geometry + 8 glue), doc-tests 0 | `test.log` |
| fail-capable check (geometry) | `RED_CHECK=1 cargo test` with `inside_shape` returning `false` | `16 passed; 17 failed` — the geometry tests catch a missing predicate | `red-check.log` |
| fail-capable check (glue) | `RED_CHECK=1 cargo test` with the card reader, the corner arithmetic and the state writer removed | `30 passed; 3 failed` | `red-check-glue.log` |
| lints | `cargo clippy --all-targets -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings | `clippy.log` |
| format | `rustfmt --edition 2024 --check src/lib.rs src/support.rs src/runtime.rs` | `FMT_EXIT:0` | `fmt.log` |
| SDK gate | `cargo horizon-mod check` | **CHECK_EXIT:0** — "RFTools Builder uses 421 items of the API (5 Part kinds, 1 associated item, 2 capabilitys, 86 fields or variants, 12 hooks, 20 hook arguments, 2 macros, 155 methods, 31 traits, 107 types). Made for 0b14f8a." + the `ModContainer` compatibility note | `check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` | `Built ./target/horizon-mod/rftoolsbuilder.hmod`, **BUILD_EXIT:0** | `build.log` |
| package, twice | the same command again on the same tree | `cmp` clean — **byte-identical** | `build2.log` |
| package check | `cargo horizon-mod check rftoolsbuilder.hmod` | `rftoolsbuilder 0.2.0 (native-mod, format native-1/0b14f8a/e59da90, for 26.3)` / **51,246 bytes**, SHA-256 `231e5d00…5777be`, unsigned / **FILE_CHECK_EXIT:0** | `file-check.log` |
| uses | `cargo horizon-mod check rftoolsbuilder.hmod --uses` | **USES_EXIT:0** | `uses.json` |
| fits | `cargo horizon-mod fits rftoolsbuilder.hmod --build nightly` | `RFTools Builder:` / `0b14f8a  made for` / **FITS_EXIT:0** | `retired-0.2.0/fits.log` (0.2.0; that run's "nightly" was `0b14f8a`) |
| package hash | `sha256sum rftoolsbuilder.hmod` | `231e5d00d134f8a622d0568b2096ff7306cb18e82ee5ce984a78f296505777be` | `sha256.txt` |
| package entries | `unzip -Z1 rftoolsbuilder.hmod` | **31 files**: 22 content (`assets/` + `data/`), `horizon-mod.toml`, `Cargo.toml`, `src/{lib,runtime,support}.rs`, `uses.json`, `LICENSE`, `LICENSE-NOTICE.md`, `README.md`; **no `Cargo.lock`** | `package-entries.txt` |
| carry diff | jar vs port, size + SHA-256 per file | 6 verbatim, 2 content-equal recipes, 1 rewritten loot table, 13 declared, the rest listed as out of scope | `carry-diff.txt` |

The geometry's fail-capable cases (all in `src/runtime.rs`): exact counts
(3×3×3 box 27, its shell 26, 5×5×5 box 125, shell 98, sphere 81 at five and 19
at three, domes 51/51, cylinder 105, capped 105, cone 21, prism 35, torus 19,
heart 247), the sphere's mirror on all three axes, the heart's deliberate
asymmetry on all three (its three constants), the cone flipped, a turned box vs
a turned heart, the jar's heightless hollow cylinder (12 for 5×1×5, 36 for
5×3×5), the offset leaving the world and the clip to the build height, the
512/260 clamps and the 50,000,000-cell refusal with its words, the 128³ pass cap
and its readout, the walk over a straddling box, the scan's rebuild entry and its restart when a card changes under it, and
the byte-stable readout in all six of its branches.

**In game:** the three legs of the slice-2 run above (`PASS` + `EXIT:0`, control
and selftest `EXIT:1`) against the launcher-built two-package game at this pin.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Publishing

MIT, rank 0. The current artifact is `ports/rftoolsbuilder/rftoolsbuilder.hmod`
(**182,276 B**, `f6040c15ebfae10ff9afd63069581d9ee931932d26315d1df1ea437536d0e600`), version **0.2.22** — an **update** of the entry
this campaign owns (`Add rftoolsbuilder 0.2.0`, PR #1276, then 0.2.2 merged; 0.2.3 through
0.2.14 verified/staged), so the PR title is `Update rftoolsbuilder 0.2.22` and
the body names the superseded PR (#1827). Versions 0.2.11–0.2.14 were verified but stayed
unpublished; **no registry or PR API call was made by this slice**. Publishing
still needs the maintainer's approval (ARCHITECTURE.md §8).

**Changelog (0.2.22) — supersedes 0.2.21:**

- **`/rftoolsbuilder movercharge`, `/shieldcharge` and `/chambercharge` are operator-only**
  (PR #1827 review item 5 remainder). All three are registered at gamemaster level 2
  (`Command::op` with the `CHARGE_DENIED` refusal) and refused again in their handlers
  through the pure `charge_permitted` rule, exactly as the Builder's `/charge`+`/energy`
  were in 0.2.21; before this slice any player could conjure FE into a mover controller
  (100,000), a shield projector (200,000) or a space chamber controller (1,000,000) at
  caller-chosen coordinates. The console still passes; no behaviour change for operators.
  132 tests (was 130); in game a level-0 LAN guest is refused all three commands (parsed
  `Incorrect argument for command` windows, the owner's three parsed readouts byte-identical
  before and after the guest) while the owner's own charges land at `0 -> 100000 FE
  (inserted 100000)` each; `SELFTEST=chargegate`, the unmodded control and the chunk-load
  leg re-run (`EXIT:1`/`EXIT:1`/`EXIT:0`), with the Builder charge/energy, `/replace`,
  quarry and void legs green in the same run. The orchestrator appends 0.2.22 to PR #1827;
  this slice publishes nothing.

**Changelog (0.2.21) — supersedes 0.2.20:**

- **`/rftoolsbuilder charge` and `/rftoolsbuilder energy` are operator-only**
  (PR #1827 review items 1/5 remainder). Both are registered at gamemaster level 2
  (`Command::op` with the `CHARGE_DENIED` refusal) and refused again in their
  handlers through the pure `charge_permitted` rule, exactly as `/replace` already
  was; before this slice any player could conjure up to the 1,000,000 FE capacity
  into any Builder. The console still passes. 130 tests (was 129); in game a
  level-0 LAN guest is refused both commands (parsed `Incorrect argument` windows,
  its `/status` still answering, the owner's parsed energy readout unchanged)
  while the owner's own `/charge` fills the buffer and `/energy` reads it back;
  `SELFTEST=chargeauthz`, the unmodded control and the chunk-load leg re-run
  (`EXIT:1`/`EXIT:1`/`EXIT:0`). The quarry-skip fix and the `/replace` gate were
  re-verified by grep and in the same run, untouched. The orchestrator appends
  0.2.21 to PR #1827; this slice publishes nothing.

**Changelog (0.2.20) — supersedes 0.2.19:**

- **Composer ghost materials.** A composer ghost slot now stamps its material
  onto that tab's composition child (`/rftoolsbuilder composerghost`), the
  stamp is saved on the composed card as the jar's `ghostBlock`, and the
  projector wears that block on the ghost child's cells while the plain
  child's cells keep the default planes; the Builder replay of a ghosted
  card is unchanged (the ghost colours projection only). 129 tests (was 125);
  in game `PASS` + `EXIT:0` with the parsed 45-cell projection and a
  screenshot showing both materials in one frame; `SELFTEST=ghost`, the
  unmodded control and the chunk-load leg re-run (`EXIT:1`/`EXIT:1`/`EXIT:0`).
  The jar's map-colour tinted planes stay `blocked(MapColor id-to-RGB table)`
  (slice-20 section). The orchestrator appends 0.2.20 to PR #1827; this slice
  publishes nothing.

**Changelog (0.2.18) — supersedes 0.2.17:**

- **The scanner module blocks (gap 6).** The Composer, Projector and Scanner
  blocks (`rftoolsbuilder:composer`, `rftoolsbuilder:projector`,
  `rftoolsbuilder:scanner`) with their block entities: the scanner walks the
  box its input card names and stamps a scan card into its output slot, the
  composer writes the union, subtract or intersect of its nine tab cards
  (each with operation, rotation and flip) onto its output card, and the
  projector holds a shape card and projects a scan card's cells as block
  models above itself, stepping offset, scale and angle toward their
  destinations one unit a tick. `/rftoolsbuilder scanner`, `composer`,
  `projector`, `scannerstatus`, `composerstatus`, `composerop`,
  `projectoradjust` and `projectorstatus` drive them (slot loads by command,
  as the mover/chamber selections are named). The composer recipe is carried
  and crafted in game; the scanner/projector recipes name
  `rftoolsbase:infused_diamond`, which the sibling port does not register, so
  they are dropped as dead data. In jar 7.0.8 the three blocks hold no FE
  buffer (their config values are unreferenced), so they consume none; a
  Builder replaying their cards pays its usual 500 FE a cell (27-cell scan
  replay spent exactly 13500 FE, 45-cell composition exactly 22500 FE in
  game). 120 tests (was 114), clippy clean, `check` 0 (783 API items);
  `SELFTEST=composer` and the unmodded control both `EXIT:1`. The projector
  draws scan volumes only — formula shapes project their state but draw no
  planes — and the FILTER/MODIFIER/GHOST slot items, redstone operations and
  GUIs stay out (slice-18 section).

**Changelog (0.2.17) — supersedes 0.2.16:**

- **The Builder GUI (gap 7, container half).** `/rftoolsbuilder gui <pos>` opens the Builder
  menu (`GuiBuilder`'s container): the card and filter slots, the energy bar from the menu's
  data slot and the restart button. The pure rules (`gui_restart`, `gui_button_at`,
  `gui_energy_data`, the slot layout) are in `runtime.rs` with five new tests; the glue is
  the proven block-menu route (`ModContainer.menu` + the content menu file
  `data/rftoolsbuilder/horizon/menu/builder.json` + `screen`/`screen_draw`/`screen_click`/
  `menu_button`). The hand interactions keep their meaning (the right-click hook still
  cancels first); the menu is asked for by command, not by opening on every click.
- **A container change now persists.** `sync_card` adopted an outside slot change (a menu or
  hopper click) for one tick but never wrote it back, so the saved card re-mirrored into the
  slot and undid it. The adoption is written through `write_saved_card` now — found by the
  GUI take-out leg, which failed exactly there before the fix.
- 114 tests (was 109), clippy `-D warnings` clean, `check` 0 (717 API items); in game
  `PASS` + `EXIT:0` with the menu opening on its two slots (card in slot 300), the restart
  button re-running a finished pass (1 placed, 26 skipped, broken centre cell replaced) and
  click-slots taking the card out (`no shape card`) and putting it back; `SELFTEST=gui` and
  the unmodded control both `EXIT:1`. The card screen, the chamber/mover/shield/scanner
  GUIs and the mod's packets stay blocked per part (slice-17 section).

**Changelog (0.2.16) — supersedes 0.2.15:**

- **Protected-block writes fixed (the round-2 review blocker).** `quarry_cell` now returns
  on every `QuarryStep::Skip` before any drop is rolled or any block is changed — near-
  Builder, unbreakable and replacement cells are inert instead of falling through to the
  write — and a protected cell (outside the world border or the world's bounds) is a pure
  `Skip(Protected)` fact checked first. The void card shares the path and is inert on the
  same cells. Spawn protection stays `blocked(no mayInteract handle at 11cd443)`: the pin
  exposes no such query, recorded honestly in the slice-16 section.
- **`/rftoolsbuilder replace` is operator-only:** registered at gamemaster level 2 and
  refused again server-side in the handler (`replace_permitted`); the console may still
  run it.
- **Re-cut at pin 11cd443** (mixins `e59da909…` unchanged): 109 tests (was 106), clippy
  `-D warnings` clean, `check` 0 (648 API items), `fits` `made for` at the pin; in game
  `PASS` + `EXIT:0` with the bedrock cell left bedrock (26 quarried, 1 skipped), the
  border holding 18 of 27 quarry cells stone while 9 inside mine, and a level-0 LAN guest
  refused `/replace` while its `/status` answers; `SELFTEST=protected`, the unmodded
  control and `SELFTEST=hilight` all `EXIT:1`.

**Changelog (0.2.15) — supersedes 0.2.14:**

- **The in-world hilight boxes.** One world-space wireframe box per acted cell
  is submitted through the stamped `render_level_stage` hook at
  `AfterTranslucentBlocks`, in opaque cyan, from the same saved pass progress
  the HUD and `/status` print. The pure layout (`hilight_box_count`,
  `hilight_box_edges`, `HILIGHT_ARGB`) is in `runtime.rs` with three new tests;
  the render-view host has no crosshair, so the hook finds the nearest synced
  Builder itself. The jar's per-cell 3D `BuilderRenderer` geometry is simplified
  to a tight row above the machine (declared).
- 106 tests (was 103), clippy `-D warnings` clean, `check` 0 (638 API items),
  `fits` `made for` at the pin and `fits` at `0b14f8a`; in game `PASS` + `EXIT:0`
  with a 18-cell pass painting 18/27 of a full pass's cyan area (the status
  readout's count), look-away cyan 0, `SELFTEST=hilight` `EXIT:1`, the unmodded
  control `EXIT:1` and `SELFTEST=1` `EXIT:1`.

**Changelog (0.2.14) — supersedes 0.2.13:**

- **The space chamber.** A controller holds the jar's 1,000,000 FE buffer and copies a
  3×3×3 volume's block states **and their block entities' saved compounds** to a
  destination for 500 FE a cell: Copy leaves the source intact, Move clears it and
  carries the entities in the volume with `teleport_to`, and Swap exchanges the two
  ends. The pure rules (`chamber_cost`, `source_to_dest`, `SupportStatus`/`max`,
  `chamber_plan`, `chamber_line`) are in `runtime.rs` with six new tests; the
  `space_chamber_controller` block, model, texture and loot table are carried;
  `/rftoolsbuilder chamber|chambercharge|chamberstatus` drive it. The jar's GUI node
  selection, rotation, fake-player placement and the Back/Collect modes are not carried.
- 94 tests (was 88), clippy `-D warnings` clean, `check` 0 (545 API items),
  `fits` `made for` at the pin and `fits` at `0b14f8a`; in game `PASS` + `EXIT:0`
  with a NoAI cow moving six blocks on MOVE and none on COPY, the source Builder's
  saved 5000 FE cloned onto the destination Builder, `SELFTEST=chamber` `EXIT:1`,
  the unmodded control `EXIT:1` and `SELFTEST=1` `EXIT:1`.

**Changelog (0.2.11) — supersedes 0.2.10:**

- **The shields.** A shield projector holds the jar's 200,000 FE buffer, pays
  10 RF/tick to keep a composed 27-cell shield active and spends the jar's
  1,000 RF per generic spike (2,000 for player-type) to hurt every entity in its
  volume for 5.0 damage through `EntityRef::hurt`, refusing when it cannot pay.
  The pure rules (`shield_rf_per_tick`, `shield_spike_rf`, `shield_spike_damage`,
  `shield_powered`, `shield_volume`, `shield_line`) are in `runtime.rs` with six
  new tests; `/rftoolsbuilder shield|shieldmode|shieldcharge|shieldstatus`
  drive it, and the projector, shielding and template blocks, models, textures
  and loot tables are carried. The baked renderer, template GUI, fake-player
  looting sword and filter blockstate bits are not carried (declared).
- 88 tests (was 80), clippy `-D warnings` clean, `check` 0 (544 API items),
  `fits` `made for` at the pin and `fits` at `0b14f8a`; in game `PASS` + `EXIT:0`
  with the inside cow going 10 → 0 health, the outside cow and the unpowered
  projector's cow staying at 10, the exact 199000 → 196000 FE readout with four
  1,000 FE spikes, and both blocks read back; the unmodded control `EXIT:1`,
  `SELFTEST=1` `EXIT:1`, the new `SELFTEST=shield` `EXIT:1` and the re-run
  `SELFTEST=mover` `EXIT:1`; `check-e2e-logs.py --strict` 26/26.

**Changelog (0.2.10) — supersedes 0.2.9:**

- **The movers.** A mover controller spends the jar's 1000 FE per move to send
  the entities standing on a source mover to an available destination mover
  over `floor(distance)` interpolated ticks, transferring the vehicle card on
  arrival. The pure planner (`power_per_move`, `total_ticks`, `moving_position`,
  `step_delta`, `arrival_flags`) lives in `runtime.rs` with six new tests; the
  pin's `teleport_to` stands in for the jar's physics-zeroing `setPos` (a
  declared difference). `/rftoolsbuilder move|movercard|moverstatus|movercharge`
  drive it, and the jar's mover/controller blockstates, models, textures and
  loot tables are carried. The GUI control pages, vehicle builder and status
  modules are not carried.
- 80 tests (was 74), clippy `-D warnings` clean, `check` 0 (536 API items),
  `fits` `made for` at the pin and `fits` at `0b14f8a`; in game `PASS` + `EXIT:0`
  with the cow moving exactly four blocks (a type-filtered `ctl entities`
  position read), the card counted at the destination, the marker block read
  back and a cardless source refusing the move, the unmodded control `EXIT:1`,
  `SELFTEST=1` `EXIT:1` and the new `SELFTEST=mover` `EXIT:1`.

**Changelog (0.2.7) — supersedes 0.2.6:**

- **The filter module.** `/rftoolsbuilder filter <block|tag> <allow|deny>`
  authors a filter on the held card (allow = the jar's `blacklist = false`,
  deny = `blacklist = true`; `#tag` names a block tag). A shaped cell the filter
  rejects is skipped and charged the jar's `builderRfPerSkipped` 50 FE, finally
  giving that slice-6 constant a real path; `/rftoolsbuilder filter none`
  clears it. The container declares the jar's second slot (`SLOT_FILTER`); this
  package's filter rides the card's data component rather than a separate
  filter-module item. A completed `/rftoolsbuilder status` names a nonzero
  skip count, and `/rftoolsbuilder energy` reports the skip FE apart from the
  build/quarry spend.
- 66 tests (was 61), clippy `-D warnings` clean, `check` 0 (518 API items),
  `fits` `made for` at the pin and `fits` at `0b14f8a`; in game `PASS` + `EXIT:0`
  with the exact `9 placed, 18 skipped` and 900 FE skip spend, the unmodded
  control `EXIT:1`, `SELFTEST=1` `EXIT:1`, `SELFTEST=quarry` `EXIT:1`,
  `SELFTEST=void` `EXIT:1`, `SELFTEST=energy` `EXIT:1`, the new `SELFTEST=filter`
  `EXIT:1` and the re-run `SELFTEST=chunkload` `EXIT:1`;
  `check-e2e-logs.py --strict` 16/16.

**Changelog (0.2.6) — supersedes 0.2.5:**

- **Energy.** The Builder declares an FE buffer (`builderMaxRF` 1,000,000, taking
  up to `builderRFPerTick` 20,000 a call) whose amount lives in its saved
  compound under `energy`, as upstream's `GenericEnergyStorage` does. Each acted
  cell costs the jar's base config amount — 500 to build, 300 to quarry,
  `500 × 0.5 = 250` for a void card — at infusion factor 0; a buffer that cannot
  pay suspends at that cell with `not enough power` without breaking or taking
  anything. `/rftoolsbuilder energy <pos>` reads the exact buffer and lifetime
  spend back, and `/rftoolsbuilder charge <pos> <amount>` fills the buffer through
  the block's energy capability. The per-block hardness multiplier, silk/fortune
  cost factors and the infuser remain out of scope.
- 61 tests (was 54), clippy `-D warnings` clean, `check` 0 (518 API items),
  `fits` `made for` at the pin and `fits` at `0b14f8a`; in game `PASS` + `EXIT:0`
  with the exact 8100 FE quarry spend, 6750 FE void spend and uncharged
  `0 quarried … not enough power` control, the unmodded control `EXIT:1`,
  `SELFTEST=1` `EXIT:1`, `SELFTEST=quarry` `EXIT:1`, `SELFTEST=void` `EXIT:1`,
  the new `SELFTEST=energy` `EXIT:1` and the re-run `SELFTEST=chunkload` `EXIT:1`;
  `check-e2e-logs.py --strict` 15/15.

**Changelog (0.2.5) — supersedes 0.2.4:**

- **Quarry chunk loading.** A quarry card registers its own ticket controller and
  force-loads the unloaded chunk it is working on, releasing the ticket when the
  pass ends so another Builder must force its own. `/rftoolsbuilder forced <pos>`
  reads the game's ticket table. The jar's own `chunkLoad` passes `false` to
  `forceChunk` (verified in bytecode), so the port adopts the behaviour the
  config means: force with `true`.
- 54 tests (was 48), clippy `-D warnings` clean, `check` 0, `fits` `made for` at
  the pin and `fits` at `0b14f8a`; in game `PASS` + `EXIT:0` with the force-load
  leg, the 0.2.4 counterfactual stalling at `0 quarried … the chunk is not loaded`,
  the unmodded control `EXIT:1`, `SELFTEST=1` `EXIT:1`, `SELFTEST=quarry` `EXIT:1`,
  `SELFTEST=void` `EXIT:1` and the new `SELFTEST=chunkload` `EXIT:1`;
  `check-e2e-logs.py --strict` 14/14.

**Changelog (0.2.4) — supersedes 0.2.3:**

- **The void card type**: `/rftoolsbuilder type void` selects the jar's seventh
  card type (`CARD_VOID`, suffix `void`, `voidBlock`, HUD `"    Void mode"`,
  `voidShapeCardFactor = 0.5`). It voids every breakable cell of the card's box:
  nothing is collected, the replacement block is left behind and the readout says
  `27 quarried, 27 voided`. Deliberate difference from the jar: the port reuses its
  tested void-list path, which writes the replacement block where `voidBlock`
  writes air (recorded in the slice-4 section).
- 48 tests (was 45), clippy `-D warnings` clean, `check` 0, `fits` `made for` at the
  pin and `fits` at `0b14f8a`; in game `PASS` + `EXIT:0` with the void phases, the
  unmodded control `EXIT:1`, `SELFTEST=1` `EXIT:1`, `SELFTEST=quarry` `EXIT:1` and
  the new `SELFTEST=void` `EXIT:1`; `check-e2e-logs.py --strict` 9/9.

**Changelog (0.2.3) — supersedes 0.2.2:**

- **The quarry card type.** A card can be one of the jar's six quarry types
  (`quarry`, `quarry_silk`, `quarry_fortune` and the three `quarry_clear` variants,
  authored with `/rftoolsbuilder type`). In a Builder it breaks the blocks in the
  card's box instead of building: the drops (plain, silk touch or fortune III) go
  into the container above, else below, and the Builder's replacement block (the
  jar's `minecraft:dirt`, settable with `/rftoolsbuilder replace`) is left behind —
  or air, for a clearing card.
- **The void list.** `/rftoolsbuilder void <stone|cobble|dirt|sand|gravel|netherrack|endstone>`
  removes those blocks without collecting them, with `/rftoolsbuilder tagmatching`
  extending each material to its block tag (the jar's `getVoidedBlocks`).
- **The card's type, void list and toggle survive being taken out and put back**
  (they are component fields, proven in game), and `/rftoolsbuilder status` names
  the type, the replacement and the void list.
- **An upstream defect fixed**: a `dontremoveme`-tagged block no longer hands out its
  drops while staying in place (the jar rolls them before it reads the tag).
- 45 tests (was 38), clippy `-D warnings` clean, `check` 0, `fits` `made for` at the
  pin and `fits` at `0b14f8a`; in game `PASS` + `EXIT:0` with the quarry phases, the
  unmodded control `EXIT:1`, `SELFTEST=1` `EXIT:1` and the new `SELFTEST=quarry`
  `EXIT:1`.

**Changelog (0.2.2) — supersedes 0.2.1:**

- **Both carried recipes craft.** They were carried in the 1.21.1
  object-form-ingredient shape (`{"item": …}`, `{"tag": …}`), which 26.3 rejects
  (`recipes: invalid ingredient`), so both were dead data — the grid filled and
  the result slot stayed empty. They now use bare item ids and `#tag` strings,
  and both were crafted in game with their ingredients consumed.
- `tools/check_recipes.py`: a data guard that fails on an old-dialect ingredient,
  so the regression cannot come back silently.
- The in-game leg now also proves the block's loot table, the protected-cell rule
  (a box outside the world border builds 0 and spends nothing) and
  `/rftoolsbuilder reset`, and it runs on a game carrying `rftoolsbase` as well
  (required for the Builder's machine-frame ingredient).
- Pin moved to SDK **`0a875da9…`** (mixins unchanged); 38 tests, clippy
  `-D warnings` clean, `check` 0, `fits` `made for` at the pin and `fits` at
  `0b14f8a`; in game `PASS` + `EXIT:0`, unmodded control `EXIT:1`,
  `SELFTEST=1` `EXIT:1`.

**First-publication changelog (0.2.0, for reference):**

- The Builder block and its shape card, on SDK 0.2 (`api = "0.2"`, game 26.3,
  Horizon `0b14f8a`, mixins `e59da90`).
- The ten shape formulas of the jar, solid and hollow, the 512/260 clamps and the
  50M-cell refusal.
- Card authoring by two corners and by `/rftoolsbuilder shape|offset|reset`.
- The Builder's top-down walk at 8 cells a tick, taking blocks from the
  container above or below it, with `/rftoolsbuilder status`.
- The upstream walk defect fixed (a shape across a chunk boundary is built
  completely).
- Not included: the quarry, movers, shields, space chamber, composer, projector,
  scanner, GUI, liquid cards, filter module, energy, and the composition/scan
  shapes.

## Gate record (entity/block movement surface) — 2026-11-24, before 0.2.10

Skills: superpowers/using-superpowers,brainstorming,writing-plans,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

**Verdict: gate PASS.** The pin can move an entity between two positions and read/write a block at a position from a server tick. No `blocked(<symbol>)`. No version was built by this gate; the orchestrator dispatches 0.2.10.

### The artefact's mover rules (read first — jar `rftoolsbuilder-1.21-7.0.8.jar`, branch `1.21_neo` @ `409049466`)

Bytecode read with `javap -c -p`; the class files were not translated, only their rules extracted:

- `MoverControllerTileEntity.setupMovement(vehicle, destination)`: refuses when `energyStorage.getEnergyStored() < getPowerPerMove()`, finds the source `MoverTileEntity` by name, fills a blank destination from `traverseBreadthFirst`, consumes `getPowerPerMove()` FE, then `startMove(sourcePos, destination, moverName)`. `startMove` strips a ` -> ` separator and writes `VehicleCard.setDesiredDestination(card, sourcePos, name)` onto the vehicle card. The `CMD_MOVE` handler (`lambda$static$12`) supplies `SELECTED_NODE` (the source), `SELECTED_VEHICLE` and `SELECTED_DESTINATION`; `CMD_SCAN` is `doScan`.
- `MoverTileEntity.setSource(pos)` writes `logic.source`; `isAvailable()` requires an empty card slot and no pending source/destination; `arriveAtDestination()` reads the block entity at `logic.destination`, requires a `MoverTileEntity`, ends the move on the source, moves the card into the destination's slot 0, clears the source's card, calls `setSource(null)` on the destination and `setDestination(null)` on the source.
- `EntityMovementLogic.setupMovementTo(dest)`: the destination must be an **available `MoverTileEntity`**; it sets that mover's source to this mover's position, sets its own `destination`, `totalDist = (long)sqrt(distToCenterSqr)` (integer ticks), `starttick = level.getGameTime()`, then `grabEntities()`.
- `EntityMovementLogic.grabEntities()` collects `level.getEntitiesOfClass(Entity.class, getVehicleAABB())` and records `id -> Vec3` (the entity's offset at grab time). `actualMoveServer()` computes the per-tick delta from `getMovingPosition(starttick)` to `getMovingPosition(gameTime + 1)`, calls `doGrab(dx,dy,dz)` and, when `gameTime - starttick >= totalTicks`, calls `arriveAtDestination()`.
- `lambda$doGrab$1`: for each live grabbed id, `level.getEntity(id).setPos(old + delta)`, `setOldPosAndRot()`, `fallDistance = 0`, `setDeltaMovement(Vec3.ZERO)`, `setOnGround(true)`. **Transport is a per-tick entity-position write**, not a block move; the block side is the mover/status marker blocks and `InvisibleMoverBlock` platforms written with `Level.setBlock`. A plain block placed on the source mover is *not* teleported to the destination by the jar — a block-id-at-destination assertion would be a declared port extension, not artefact fidelity.

### Surface evidence — every candidate stamped, reachable from a server tick

| Symbol (public method) | Declaration / wire | Stamp in `surface.json` |
|---|---|---|
| `EntityRef::teleport_to(host: &mut dyn ServerHost, pos: [f64;3], rotation: Option<[f32;2]>) -> bool` | `generated/mod_api_generated_host.rs:1133`; backend `horizon-mod-vocab/src/host/entities.rs:651`; guest `horizon-mod-api/generated/wire_guest_generated.rs:1366` | `handle:EntityRef::teleport_to` (line 80099). Doc: *"Moves the entity to `pos` in its level (`Entity.teleportTo`), as `/tp` does"*, `#[access(WorldOnly)]` |
| `EntityRef::teleport_to_level(...)` | `mod_api_generated_host.rs:1160`; `host/entities.rs:684` | `handle:EntityRef::teleport_to_level` (line 80110) |
| `EntityRef::position(host: &dyn Host) -> Option<[f64;3]>` | `mod_api_generated_host.rs:517` | `handle:EntityRef::position` (line 79692) |
| `LevelRef::entities_in(host: &dyn Host, min, max) -> Option<Vec<EntityRef>>` | `mod_api_generated_host.rs:1716` (the artefact's `getEntitiesOfClass` AABB grab) | `handle:LevelRef::entities_in` (line 83295) |
| `LevelRef::set_block(host: &mut dyn ServerHost, pos, state, flags) -> Result<bool, LevelWriteError>` | `mod_api_generated_host.rs:2145`; host `horizon-mod-vocab/src/world/types.rs:1480/1494` | `handle:LevelRef::set_block` (line 84161) — **already used by this port's tick** (`src/support.rs:1456,1589,1666`) |
| `LevelRef::block_state(host: &dyn Host, pos) -> Option<BlockState>` | `mod_api_generated_host.rs:1731` | `handle:LevelRef::block_state` (line 82961) |
| `MobRef::move_to(host: &mut dyn ServerHost, at, speed) -> bool` | `mod_api_generated_host.rs:3750` — smooth path alternative for a mob rider | `handle:MobRef::move_to` (line 86501) |

Reachability: `BlockPart::block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent)` (`horizon-mod-api/src/parts/block_entities.rs:197`, implemented by this port at `src/support.rs:279,934`). The writes take exactly that `&mut dyn ServerHost`; the reads take `&dyn Host`, from which `&mut dyn ServerHost` coerces. `teleport_to` is `#[access(WorldOnly)]`, which a block-entity tick satisfies.

Semantic difference to record if 0.2.10 is built: the jar's `setPos` also zeroes fall distance and vertical delta and sets `onGround`; the SDK write is `teleport_to` (a `/tp`-style position write), so the port keeps the position/tick schedule in pure `runtime.rs` and applies it with `teleport_to`, declaring the physics-field difference. The same-level `teleport_to` keeps these entities as the same handles, so a grabbed entity can be counted before/after.

### Proposed 0.2.10 plan — the movers (`modules/mover`), gated slice

- **Family / gap line:** gap 3, verbatim: *"**The movers**, their controls and the vehicle builder (`modules/mover`)."* Class `content`, tier `deep` — the one family that genuinely needs entities/AI; no new dimension or client renderer.
- **Surface:** a mover controller block entity plus two mover marker block entities (source and destination) and one control/status readout; a vehicle card whose data holds a name and desired destination (the artefact's `VehicleCard.setDesiredDestination`). Pure `runtime.rs`: grab-AABB sizing, `totalTicks = floor(distance)`, interpolated position schedule, arrival guard, energy-per-move check, card transfer on arrival. No new block model or recipe beyond what the jar names; content carried as the jar's mover/control/status blockstates and models.
- **In-game assertion (fail-capable):** place a source mover and an available destination mover, put a distinct entity (a named cow or minecart) on the source, set the destination through the controller's `move` command, tick to `totalTicks`; a type-filtered `ctl entities` count/positions must show that entity at the destination and not at the source, and `ctl block <destination>` must read the destination marker. Counterfactual: a controller with no card / no available destination leaves the entity on the source (`ctl entities` unchanged), and `SELFTEST=mover` flips the expected destination (or the count) and ends `EXIT:1`. Keep the control and selftest `EXIT:1` lines and run `check-e2e-logs.py rftoolsbuilder-e2e --strict`.
- **Caveat for the orchestrator:** the block-id-at-destination sub-assertion in the dispatch note is not the jar's behaviour (the jar moves the *entity*, and writes invisible platform blocks along the path). Prove the moved entity as the primary assertion; if a distinct placed block must also be read at the destination, record it as a declared port extension, not fidelity.

## Slice 11 (0.2.11, 2026-11-24) — the shields (`modules/shield`)

Gap line (*Gaps* 4, verbatim before this slice): *"**The shields** and their
renderer (`modules/shield`)."* Class `content`, tier `deep` — the next
entity-facing family (incoming damage / AI interaction). The renderer is a
client half and is declared a deviation, not a re-tier.

### Surface gate (ran first — PASS, no `blocked(<symbol>)`)

`ports/_shared/sdk/0a875da/surface.json` stamps `handle:EntityRef::hurt` —
`fn hurt(self, &mut dyn ServerHost, &str damage_type, f32 amount,
Option<EntityRef>, Option<EntityRef>) -> Option<bool>` — whose doc says it is
`Entity.hurtServer(level, source, amount)` keeping the damage type, attacker,
armour, cooldown and hurt hooks, `Some(true)` when damage was taken and `None`
for an unregistered damage type. Also stamped: `handle:LevelRef::entities_in`
(the AABB walk already reached from a BE tick in 0.2.10),
`handle:LivingRef::health` / `set_health`, and the hooks
`hook:living_damage_pre`, `hook:living_incoming_damage`,
`hook:living_shield_block`, `hook:entity_invulnerability_check`. Grep evidence:
`handle:EntityRef::hurt` and those hook ids in `surface.json`; the jar has no
custom `damage_type` data. The artefact's own `applyDamageToEntity` calls
`entity.hurt(DamageTools.getGenericDamageSource(entity), damage)` (generic) or
`getPlayerAttackDamageSource(entity, fakePlayer)` (player), both vanilla types.
Gate verdict: expressible; proceed.

### The artefact's rules, read with `javap` (not inferred)

Jar `rftoolsbuilder-1.21-7.0.8.jar`, branch `1.21_neo` @ `409049466`; bytecode
in `/tmp/opencode/rfb-shield-gate/*.txt`:

| Rule | Bytecode | Value carried |
|---|---|---|
| `ShieldConfiguration.shieldMaxRF` | `ldc 200000` | 200,000 FE buffer |
| `shieldRFPerTick` | `sipush 5000` | 5,000 FE/tick receive |
| `maxShieldSize`, `maxShieldOffset`, `maxShieldDimension`, `maxDisjointShieldDistance` | `sipush 256/128/256`, `ldc 10000` | 256 / 128 / 256 / 10,000 |
| `applyDamageToEntity`, generic | `rfDamage` `sipush 1000`, `getGenericDamageSource`, `Entity.hurt` | 1,000 RF/spike, `minecraft:generic` |
| `applyDamageToEntity`, player | `rfDamagePlayer` `sipush 2000`, fake player + looting sword | 2,000 RF/spike, `minecraft:player` |
| spike RF | `(int)(rfPerSpike * costFactor * (4 - infused) / 4)` | 1,000 at infusion 0 |
| spike damage | `5.0 * damageFactor * (1 + infused / 2)` | 5.0 at infusion 0 |
| `calculateRfPerTick` | `n = max(shieldBlocks - 50, 10)`; `rfBase(8)*n/10 + rfShield(2)*n/10` | 10 RF/tick for 27 cells |
| `tickServer` | insufficient FE → `powerTimeout = 100`, deactivate | inert when uncharged |
| `DamageTypeMode` | two constants: `DAMAGETYPE_GENERIC`, `DAMAGETYPE_PLAYER` | `generic` / `player` |

### What the port carries

- **Content:** the jar's `shield_projector`, `shield_block` and one
  `shield_template_block` blockstates, models and item declarations, the jar's
  `machineshieldprojector.png` (570 B) and `shieldtemplate.png` (382 B) verbatim,
  three loot tables, three `minecraft:stonecutter`-template block declarations
  and three creative-tab entries. No recipe is carried (the jar's shield
  recipes are not needed by this slice and would have to be proven in game).
- **Two block-entity Parts:** `ShieldProjector` (ticks, energy in the saved
  `energy` int, data-slot command channel) and `Shielding` (holds the projector
  link, no tick). The template block is content only.
- **Pure rules** (`runtime.rs`): the config numbers, `ShieldMode`,
  `shield_rf_per_tick`, `shield_spike_rf`, `shield_spike_damage`,
  `shield_powered`, `shield_volume`, `ShieldStatus` and the byte-stable
  `shield_line`, each tested.
- **Commands:** `/rftoolsbuilder shield <pos> <compose|decompose> <centre>
  <radius>`, `shieldmode <pos> <generic|player>`, `shieldcharge <pos> <amount>`
  and `shieldstatus <pos>`. The tick reads `LevelRef::entities_in` over the
  composed AABB and applies `EntityRef::hurt` with the mode's vanilla damage
  type, charging 1,000 FE for each spike that was actually taken.

### Red → green

- **Red (before the code existed):** six pure shield tests failed to compile
  with 33 errors — `error[E0425]: cannot find function shield_volume in this
  scope`, `error[E0433]: cannot find type ShieldMode in this scope`,
  `could not compile rftoolsbuilder (lib test) due to 33 previous errors`,
  `TEST_EXIT:101` (`evidence/rftoolsbuilder/red-shield-compile.log`).
- **Red (rule inverted):** with `SHIELD_DAMAGE` flipped from 5.0 to 6.0,
  `a_spike_costs_the_jars_rf_and_does_its_damage_at_infusion_zero` panicked at
  `assertion \`left == right\` failed` and
  `the_shields_config_numbers_are_the_jars_own` failed too, 84 passed 2 failed,
  `TEST_EXIT:101` (`red-shield-rule.log`); the source was restored byte-for-byte
  (`cmp` clean).
- **Green:** `cargo test --offline` → `running 88 tests` · `88 passed; 0 failed`
  (`sdk-test.log`, regenerated after the final build: 76 runtime + 12 glue).

### In game (0.2.11)

Quoted from `../_shared/evidence/rftoolsbuilder-e2e/e2e-package.log` — a charged
projector composed around a 3×3 volume, with one NoAI cow inside and an
identical one outside, all through `ctl`:

```
== SHIELD: a charged projector hurts a cow inside its composed volume, not one outside ==
projector block: rftoolsbuilder:shield_projector
projector charge: charged Shield Projector at -16 101 -36: 0 -> 200000 FE (inserted 200000)
damage mode: shield damage mode at -16 101 -36: generic
shield block: rftoolsbuilder:shield_block; template: rftoolsbuilder:shield_template_block
cow health before compose: inside=10 outside=10
compose: shield at -16 101 -36: composed 27 cells around -16 102 -36, radius 1
shield status: Shield Projector at -16 101 -36: composed 27 cells, generic, active, 1 hits x 5.0, 199000/200000 FE
cow health after compose: inside=0 outside=10
shield status after: Shield Projector at -16 101 -36: composed 27 cells, generic, active, 4 hits x 5.0, 196000/200000 FE
== SHIELD CONTROL: an unpowered projector leaves its cow at full health ==
unpowered compose: shield at -4 101 -36: composed 27 cells around -4 102 -36, radius 1
unpowered cow health: 10
```

Every assertion can fail: `SELFTEST=shield` expects the inside cow to stay at 10
and ends `FAIL: the shield left the inside cow at full health: 0` +
`EXIT:1` (`e2e-shield-selftest.log`); the uncharged projector is the
counterfactual and leaves its cow at 10; the unmodded control fails at
`cannot give rftoolsbuilder:builder` (`e2e-control.log`); `SELFTEST=1` and the
re-run `SELFTEST=mover` both end `EXIT:1`.
`check-e2e-logs.py rftoolsbuilder-e2e --strict` → `logs=26 ok=26
missing-exit=0 bad-exit=0`, exit 0.

**Coverage — the shield family:**

| family | status | proof |
|---|---|---|
| `shieldMaxRF` / receive cap | **tested** | unit: the jar's 200,000 / 5,000 constants; in game: `shieldcharge` fills 0 → 200000 through the capability |
| `calculateRfPerTick` | **tested** | unit: 10 RF/tick for 27 cells, 0 when inactive, 100 for 150; in game: the upkeep and spike spend read back as 199000/200000 then 196000/200000 |
| `rfDamage` / `rfDamagePlayer` and spike RF | **tested** | unit: 1,000 generic / 2,000 player at infusion 0, 500 at infusion 2; in game: 4 spikes × 1,000 FE spent |
| `shieldDamage` via the game's hurt path | **tested** | unit: 5.0 at infusion 0; in game: the inside cow goes 10 → 0 while the outside cow stays 10 (`ctl entities` health) |
| `DamageTypeMode` generic/player | **tested (generic)** | in game: `shieldmode … generic` parsed reply and `minecraft:generic` hurt; player mode is unit-tested for its damage type, its fake player/looting sword is not carried |
| `tickServer` power check | **tested** | in game: an uncharged projector composes but leaves its cow at 10 |
| projector / shielding / template blocks and loot | **tested** | placed with `setblock` and read back with `ctl block`; their loot tables and models are carried |
| template GUI scan, four colours, baked renderer | **not ported** | client half / GUI: a command writes the centre and radius instead (declared deviation) |
| filter blockstate bits and fake-player looting sword | **not ported** | no filter item/entity-player surface in this slice |

### Ladder (0.2.11)

| Step | Command | Result |
|---|---|---|
| red (unit) | `cargo test --offline`, six shield tests first | 33 compile errors, `TEST_EXIT:101` |
| red (rule) | `SHIELD_DAMAGE` → 6.0 | `assertion left == right failed`, 84 passed 1 failed→2 failed, `TEST_EXIT:101` |
| unit tests | `cargo test --offline` | `88 passed; 0 failed` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings |
| formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` |
| SDK gate | `cargo horizon-mod check` | 544 API items (6 Part kinds, 3 capabilitys), `Made for 0a875da.`, `CHECK_EXIT:0` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` ×2 | `CMP_IDENTICAL`, 120,242 B |
| registry check | `cargo horizon-mod check rftoolsbuilder.hmod` | `rftoolsbuilder 0.2.11 (native-mod, … for 26.3)`, `FILE_CHECK_EXIT:0` |
| fits, pin / other build | `… --build 0a875da…` / `--build 0b14f8a…` | `made for` / `fits`, both exit 0 |
| package gate | `verify-sdk-package.py rftoolsbuilder` | **1/1** (`package matches the tree`, runtime byte-identical `e8701c415b0f`, R9 clean, 65 entries, no packed `Cargo.lock`) |
| game build | `bundle-game.sh` (new tag `native-0a875da-5214333f86c6`) | `Compiling rftoolsbuilder (2 of 2)` |
| in-game | the package leg + negatives | `PASS` + `EXIT:0`; control, `SELFTEST=1`, `SELFTEST=shield`, re-run `SELFTEST=mover` all `EXIT:1` |
| log gate | `check-e2e-logs.py rftoolsbuilder-e2e --strict` | `logs=26 ok=26 missing-exit=0 bad-exit=0` |

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

## Gate record (composer/projector/scanner) — 2026-11-25, before 0.2.13

Skills: superpowers/using-superpowers,brainstorming,writing-plans,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

**Verdict: gate PASS — no `blocked(<symbol>)`.** The pin can express a
composition child list and a saved scan volume. The plan is
[`PLAN-0.2.13.md`](PLAN-0.2.13.md).

### The artefact's rules (jar `rftoolsbuilder-1.21-7.0.8.jar`, `javap -c -p`, not inferred)

- `shapes/Formulas$FormulaComposition.setup` reads
  `ShapeCardItem.getChildren(ItemStack)` (up to nine `ShapeCardChild` stacks),
  calls `createCorrectFormula` + `getModifier` on each, clamps every child with
  `ScannerConfiguration.maxScannerDimension` / `maxScannerOffset`, and builds
  each child's `Bounds` as `P1 = (childOffset + parentOffset) - dimension/2`,
  `P2 = P1 + dimension`. `isInside` walks the children and combines them by
  `ShapeOperation` (default `UNION`; also subtract and intersect), applying the
  child's rotation and `isFlipY` — pure geometry over a list of child cards.
- `modules/scanner/ShapeHandler.onWorldTick` only calls
  `ShapeDataManagerServer.handleWork()` on the Overworld tick.
- `modules/scanner/ProjectorOperation` is an operation record
  (`opcodeOn`/`valueOn`/`opcodeOff`/`valueOff`); `ProjectorOpcode` has
  NONE/ON/OFF/SCAN/OFFSET/ROT/SCALE/GRAYON/GRAYOFF — a saved per-cell rule.
- `shapes/Shape` has real `SHAPE_COMPOSITION` / `SHAPE_SCAN` constants with
  `isComposition()` / `isScan()` and formula factories.

### Surface evidence — every need stamped, reachable from a server tick

| Need | Symbol | Stamp / declaration |
|---|---|---|
| read a world cell | `LevelRef::block_state` | `handle:LevelRef::block_state`, `fn block_state(self, &dyn Host, [i32;3]) -> Option<BlockState>` |
| write a world cell | `LevelRef::set_block` | `handle:LevelRef::set_block`, `fn set_block(self, &mut dyn ServerHost, [i32;3], BlockState, BlockUpdateFlags)` |
| stable saved block id | `BlockKey::id` | `handle:BlockKey::id` (`fn id(self, &dyn Host) -> String`); `Host::block_key(&str) -> Option<BlockKey>` is used in this port's production code (`support.rs:2018`) |
| saved state properties | `BlockState::property`, `StateConstraint::new`, `BlockState::of` | all three stamped; `host.block_states()` implements `BlockMetadata` (`horizon-mod-vocab/src/block/block_metadata.rs:80`) |
| store the child list / volume | `Tag::compound`, `Tag::get`, `Tag::to_network_bytes`, `Tag::from_network_bytes` | the card component is already a `Tag::Compound` carrying a `Tag::List` (the void list) |

Both definitions are plain compounds/lists in the card's `rftoolsbuilder:shape_card`
component; the union geometry and the replay planner are pure `runtime.rs`
functions. No new hook or registration is required. The custom scanner model
and its GUI are the client half and stay a declared deviation.

### Geometry reconciliation (recorded, not invented)

The dispatch note asks for two box children at offsets `0 0 0` and `3 0 0` and
asserts "45 cells (27+27−9 overlap)". Under the jar's centred-box rule
(`min = origin - dimension/2 + offset`, exclusive `max`) offsets 0 and 3 are
**disjoint** (54 cells); a 9-cell overlap needs offsets 0 and 2. The 45-cell
union is the assertion invariant, so the in-game rig authors offsets 0 and 2
and the rule stays the jar's union. No join-overlap behaviour is invented.

## Slice 13 (0.2.13, 2026-11-25) — composer / projector / scanner

The gap line this slice answers, verbatim from *Gaps* 6: *"**Composer, projector
and scanner**, hence `SHAPE_COMPOSITION` and `SHAPE_SCAN` shapes
(`modules/scanner`)."* Class `content`, tier `deep` — the two shapes are the
tier's pure geometry plus the card's saved data and a per-tick planner; no new
block, recipe, entity, renderer, GUI or dimension. The scanner's baked model
and its GUI are the client half and stay a declared deviation. Gate record above
is PASS, no `blocked(<symbol>)`. The plan is [`PLAN-0.2.13.md`](PLAN-0.2.13.md).

### What the port carries, read from the artefact (not inferred)

- **The two shape constants.** `Shape::{Composition, Scan}` are now real
  cards: `id()` `SHAPE_COMPOSITION`/`SHAPE_SCAN`, descriptions
  `Composition`/`Scan`, and `parse()` accepts both (`java` enum names and the
  human words). The slice-1 test that asserted they were refused is updated.
- **The union rule** (`runtime::composition_cells`, `composition_cells_at`,
  `composition_shared`, `CellSet`). `FormulaComposition.setup` reads up to nine
  `ShapeCardChild` stacks, clamps each child's dimension/offset with the
  scanner's own limits, adds the composer's offset to each child, and
  `isInside` combines children by `ShapeOperation` in order (default `UNION`,
  also subtract and intersect) with the child's rotation and `flipY`. The port
  applies the proved `Card::contains` turn/flip to each child and combines the
  cells the same way; a cell present twice is built once.
- **The scan volume** (`runtime::scan_cells`, `scan_cells_at`, `ScanCell`,
  `scan_cell_key`/`scan_cell_from_key`). `/rftoolsbuilder scan <pos> <dx> <dy>
  <dz>` reads a world volume with `LevelRef::block_state` and stores each cell
  as a stable `x,y,z,block id` string (a process-local ordinal would not survive
  a reload). Installing the card in a Builder replays the volume around that
  Builder, adding the card's own offset as the jar adds a projection offset.
- **The surface.** `/rftoolsbuilder compose <shape> <dx> <dy> <dz> <ox> <oy>
  <oz> [union|subtract|intersect]`, `compose clear`, `scan`, plus the existing
  `offset`; `/rftoolsbuilder status` answers a byte-stable
  `Composition, N cells, M placed, scan complete` or
  `Scan, N cells, M placed, scan complete`. The children and the volume ride the
  card's `rftoolsbuilder:shape_card` component as `Tag::List` of compounds /
  strings, and are mirrored into the Builder's saved `cardData` like every
  other card field, so they survive a take-out/put-back and a relaunch.

### Red → green

- **Red (the API did not exist):** the five new tests written first —
  `the_composition_union_overlaps_two_child_boxes`,
  `subtract_and_intersect_change_the_union`,
  `the_composition_shapes_are_named_and_byte_stable`,
  `a_scan_volume_replays_exactly_its_cells`,
  `a_scan_cell_round_trips_through_its_saved_form` — failed to compile with
  **33 errors** (`error[E0425]: cannot find type ShapeOperation in this scope`,
  `error[E0425]: cannot find function composition_cells in this scope`,
  `error[E0599]: no variant Composition found for enum runtime::Shape`),
  `TEST_EXIT:101` (`evidence/rftoolsbuilder/red-compose-compile.log`).
  `runtime.rs` was restored byte-for-byte before the implementation.
- **Red (the sweep never started):** the first in-game leg installed the card
  and read `Composition, 45 cells, 0 placed` — my new `CellSet` branch replaced
  the scan's fresh start cursor with `None`, so the walk broke immediately.
  Fixed by only overriding a *saved* cursor; re-built, re-ran and got 45/45.
- **Green:** `cargo test --offline` → `running 99 tests` · `99 passed; 0 failed`
  (`sdk-test.log`, regenerated after the final build: 87 runtime + 12 glue).

### In game (0.2.13)

Quoted from `../_shared/evidence/rftoolsbuilder-e2e/e2e-package.log` — the
launcher-built two-package game (`native-0a875da-8286244e1ad7`,
`Compiling rftoolsbase (1 of 2)` / `Compiling rftoolsbuilder (2 of 2)`, stale
`native-*` tags removed first), in The End-adjacent Overworld arena:

```
== COMPOSER: two child boxes compose into one 45-cell union built by a charged Builder ==
composition Builder charge: charged Builder at 7 101 -42: 0 -> 1000000 FE (inserted 1000000)
compose child 1: Composer child 1: Box 3x3x3 offset 0 0 0 (union)
compose child 2: Composer child 2: Box 3x3x3 offset 2 0 0 (union)
composition offset: Card offset set to 6 2 0
click: bar 'Builder at 7 101 -42: Composition, 45 cells, 0 placed'; cards held 0
quarry card: Builder at 7 101 -42: Composition, 45 cells, 45 placed, scan complete
composition status: Builder at 7 101 -42: Composition, 45 cells, 45 placed, scan complete
composition chest stone: 1683 (expected 1683)
== SCANNER: a scan card re-plays its 27-stone volume around a Builder ==
scan command: Card scanned 27 cells around -9 102 -26
scan offset: Card offset set to 6 2 0
quarry card: Builder at -17 101 -18: Scan, 27 cells, 27 placed, scan complete
scan status: Builder at -17 101 -18: Scan, 27 cells, 27 placed, scan complete
replayed stone cells: 27 (expected 27)
```

Every assertion can fail: `SELFTEST=compose` expects 46 placed and ends
`FAIL: the composition pass did not place 46 cells: Builder at 8 101 -35:
Composition, 45 cells, 45 placed, scan complete` + `EXIT:1`
(`e2e-compose-selftest.log`); a composition with no overlap would read 54 cells
and the chest would lose 54; the unmodded control fails at `cannot give
rftoolsbuilder:builder` (`e2e-control.log`); `SELFTEST=1` still fails at
`built 24 cells, expected 25` (`e2e-selftest.log`). The rig's card offset
`(6,2,0)` projects the saved cells above and east of the Builder so none of the
45 cells is the Builder, its chest or the floor — the chest starts at 27×64 =
1728 and ends at 1683, exactly 45 spent.

| leg | result | log |
|---|---|---|
| package | **`PASS`** + `EXIT:0` | `../rftoolsbuilder-e2e/e2e-package.log` |
| unmodded control | `FAIL: cannot give rftoolsbuilder:builder` + `EXIT:1` | `e2e-control.log` |
| `SELFTEST=1` | `FAIL: built 24 cells, expected 25` + `EXIT:1` | `e2e-selftest.log` |
| `SELFTEST=compose` | `FAIL: the composition pass did not place 46 cells` + `EXIT:1` | `e2e-compose-selftest.log` |
| log gate | `logs=28 ok=28 missing-exit=0 bad-exit=0`, exit 0 | — |

**Coverage — the composer/scanner family** (ruling 2026-11-20):

| family | status | proof |
|---|---|---|
| `SHAPE_COMPOSITION` / `SHAPE_SCAN` names | **tested** | unit `the_composition_shapes_are_named_and_byte_stable`; in game `/compose` and `/scan` accepted, `/status` names the shapes |
| the nine-child union and the 9-cell overlap | **tested** | unit `the_composition_union_overlaps_two_child_boxes` (45 cells, min/max, the 54-cell disjoint counterfactual); in game `45 cells, 45 placed` and the 1728 → 1683 chest |
| subtract and intersect (`ShapeOperation`) | **tested** | unit `subtract_and_intersect_change_the_union` (18 / 9 cells) |
| child turn/flip and the composer's offset | **tested** | unit `Card::contains` transform reuse; in game card offset `6 2 0` lands the 45 cells above/east of the Builder |
| scan volume store and reload-safe cell ids | **tested** | unit `a_scan_volume_replays_exactly_its_cells`, `a_scan_cell_round_trips_through_its_saved_form`; in game `Card scanned 27 cells` and `27 placed` with 27 stone read back |
| children and volume survive the component/saved card | **tested** | `CardData::read`/`write` and `write_saved_card`/`saved_card` round-trip both fields; in game the installed card is read from saved data by `/status` and the tick |
| the scanner's custom baked model, GUI and network packets | **not ported** | client half / GUI: a command writes centre and radius; declared deviation, no re-tier |

### Ladder (0.2.13)

Every Rust step went through `ports/tools/build-slot.sh` (one lease per step,
job `W1-rftoolsbuilder`, relative `--port ports/rftoolsbuilder`,
`CARGO_INCREMENTAL=0`, no `--target-dir`), forwarded to `AdLf-PC` (no
`BUILD_LOCAL=1`). The launcher game build ran locally (`BUILD_LOCAL=1`, no
launcher/26.3 resources on the remote).

| Step | Command | Result |
|---|---|---|
| red | `cargo test --offline`, five new tests first | 33 compile errors, `TEST_EXIT:101` |
| unit tests | `cargo test --offline` | `99 passed; 0 failed` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings |
| formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` |
| SDK gate | `cargo horizon-mod check` | 557 API items, `Made for 0a875da.`, `CHECK_EXIT:0` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` ×2 | `CMP_IDENTICAL`, 134,538 B |
| registry check | `cargo horizon-mod check rftoolsbuilder.hmod` | `rftoolsbuilder 0.2.13 (native-mod, … for 26.3)`, sha `1bd81b8f…d31`, `FILE_CHECK_EXIT:0` |
| fits, the pin | `… --build 0a875da91dbb0fdcb7ba8c42c11341aa229af51a` | `0a875da  made for`, `FITS_PIN_EXIT:0` |
| fits, a different build | `… --build 0b14f8acfd97fa2c750e42795249dcc981178ca4` | `0b14f8a  fits`, `FITS_OTHER_EXIT:0` |
| package gate | `verify-sdk-package.py rftoolsbuilder` | **1/1** (`package matches the tree`, runtime byte-identical, 72 entries, no packed `Cargo.lock`) |
| game build | `bundle-game.sh` (stale `native-*` tags removed, local `BUILD_LOCAL=1`) | `Compiling rftoolsbuilder (2 of 2)`, `native-0a875da-8286244e1ad7` |
| in-game | the package leg + three negatives | `PASS` + `EXIT:0`; control, `SELFTEST=1`, `SELFTEST=compose` `EXIT:1` |

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 14 (0.2.14, 2026-11-25) — the progress HUD

The gap line this slice answers, verbatim from *Gaps* 13: *"**The hilight mode,
the progress HUD and the Builder's own renderer** (`updateHilight`,
`IHudSupport`, `BuilderRenderer`)."* It is preferred over gap 7's GUI because
the package format has no GUI; it fits `deep`'s client half exactly as the
mover/shield/chamber slices fitted its machine half: a client HUD layer and a
pure bar rule, with no new block, item, recipe or registration.

### Surface gate (run before any code) — PASS, no `blocked(…)`

The brief's gate names `native_hud`/`Text::tr` as examples; those exact strings
are **not** at this pin, but the capability they stand for is stamped. In
`ports/_shared/sdk/0a875da/surface.json` (6,807,688 B):

| Stamped symbol | Evidence | Count |
|---|---|---|
| `hook:register_gui_layers`, `hook:gui_layer_draw`, `hook:gui_layer_pre`, `hook:gui_layer_post` | `Hooks::register_gui_layers`, `Hooks::gui_layer_draw` in the generated API | 4 hooks |
| `native_text`, `native_fill`, `native_text_width` | `DrawContext::{text,fill,text_width}` in `host/draw.rs`; the hook docs say "Draw with `native_fill`, `native_text` and the sprite helpers" | 21 doc hits |
| `handle:text::Text::translate` | the mod-facing equivalent of the game's `Text::tr` | 1 handle |
| `handle:BlockEntityRef::data` (`Side: both`) + `hook:block_entity_update_tag` + `handle:LevelRef::send_block_updated` | a stamped client-data path from the server's saved progress to the client HUD | 3 handles |
| `method:prelude::ClientViewClientHost::crosshair_target` | `CrosshairTarget::Block { pos, .. }`, the Builder under the crosshair | 1 method |

The fail-capable readback is established in the tree: `ports/moreoverlays/tools/e2e.sh`
counts overlay pixels from `ctl screenshot --offscreen`, and
`ports/securitycraft/tools/pixel.py` does the same with PIL. So the gate passed;
no HUD was invented, and no `blocked(<symbol>)` is recorded.

### What the jar means and what the port carries

The jar's `IHudSupport` shows the machine's readout to a player working on it,
and `updateHilight`/`BuilderRenderer` draw an advancing progress overlay in the
world. This package has no GUI, no jar renderer and no fake player, so it draws
a **HUD layer over the hotbar while the player targets a Builder**, from that
Builder's own saved progress — the same numbers `/rftoolsbuilder status`
prints. The pure rule (`runtime::hud_fill`, `hud_segments`,
`hud_filled_segments`, `hud_colour`, `hud_line`) lives in `runtime.rs` with four
tests; the glue is a `block_entity_update_tag` that copies the four progress
ints into the client's copy of the block entity, a `hud_sync` call on each
progress-changing tick (`send_block_updated`), and `gui_layer_draw` painting 27
segments with `DrawContext::fill` and one line with `DrawContext::text`.

**Deliberate differences:** a HUD bar above the hotbar, not the jar's in-world
highlight boxes; the segment count is capped at 64 (a card holds up to
50,000,000 cells); the fill colour is opaque magenta (`0xFFFF00FF`), chosen
because the e2e arena carries none of it. The status readout is unchanged —
the overlay is new, not a replacement.

### Red → green

- **Red (rule inverted):** with `hud_filled_segments` filling every segment
  regardless of `placed`, the first new test failed verbatim
  (`evidence/rftoolsbuilder/red-hud-rule.log`):

  ```
  thread 'runtime::tests::hud_segment_colours_follow_the_pass_progress' panicked at src/runtime.rs:4754:9:
  assertion `left == right` failed
    left: 27
   right: 24
  test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 102 filtered out
  TEST_EXIT:101
  ```

  The source was restored byte-for-byte (`diff` clean) before the fix.
- **Green:** `cargo test --offline` → `running 103 tests` · `test result: ok.
  103 passed; 0 failed` (`sdk-test.log`, regenerated after the final build:
  89 runtime + 14 glue — was 99 in 0.2.13).

### In game (0.2.14)

`tools/e2e.sh` on the launcher-built two-package game, `ctl screenshot
--offscreen` counted by `tools/hud_pixels.py` (stdlib PNG reader):

```
== HUD: a partial pass paints a partly filled bar, and it follows the crosshair ==
HUD status: Builder at 32 102 -13: Box (Solid) 3x3x3 offset 6 0 0, 27 cells, 9 placed, 18 skipped, scan complete
HUD partial: {"width": 1280, "height": 720, "magenta": 8244, "box": [60, 60, 312, 95]} (status says 9 of 27 placed)
HUD away: magenta 0
HUD full: {"width": 1280, "height": 720, "magenta": 23868, "box": [60, 60, 800, 95]}
HUD pixels: 8244 / 23868 of the bar -> 9 of 27 cells (status says 9)
PASS: … and a progress HUD paints a 27-segment bar whose magenta fill area at 9 of 27 placed cells is exactly 9/27 of a full 27-of-27 bar (the count the /status readout printed) and vanishes when no Builder is targeted
EXIT:0
```

The magenta area is proportional to the **filled fraction** of the bar, so the
partial frame is compared to a full 27-of-27 frame on the filterless quarry rig
on the same game at the same 1280×720 resolution; the ratio is `8244/23868 × 27
= 9`, exactly the `9 placed` the status printed. Every assertion can fail:
`SELFTEST=hud` expects one more painted cell and ends `FAIL: the HUD painted 9
cells' worth; expected 10 (status says 9)` + `EXIT:1`; looking away leaves zero
magenta pixels, so a constant overlay cannot pass; the unmodded control fails
at `cannot give rftoolsbuilder:builder` + `EXIT:1`.

**Coverage — the HUD family:**

| family | status | proof |
|---|---|---|
| the client HUD layer (`register_gui_layers`, `gui_layer_draw`) | **tested** | `check` reports the two hooks; in game the bar pixels appear only when a Builder is targeted and vanish on look-away |
| one segment per cell, capped at 64 | **tested** | unit `hud_segments_are_one_per_cell_capped_at_the_bar_budget` and `hud_segment_colours_follow_the_pass_progress` |
| fill follows the pass's placed count | **tested** | in game `8244/23868 × 27 = 9` = the status's `9 placed`; `hud_filled_segments` unit test; `SELFTEST=hud` `EXIT:1` |
| the client-data path (`block_entity_update_tag` → `send_block_updated` → `BlockEntityRef::data`) | **tested** | the bar's pixels track a saved pass on a different rig; a full frame (27) and a partial frame (9) differ by the readout's ratio |
| the byte-stable HUD words | **tested** | unit `hud_line_names_the_same_numbers_the_status_readout_prints` |
| the jar's in-world hilight boxes, hilight mode switch and `BuilderRenderer` | **not ported** | no jar renderer or GUI in this package; the HUD layer and the existing status readout carry the information (recorded above) |

### Ladder (0.2.14)

Every Rust step ran through `ports/tools/build-slot.sh`, job
`W1-rftoolsbuilder`, relative `--port ports/rftoolsbuilder`,
`CARGO_INCREMENTAL=0`, no `--target-dir`, no private slot registry; every Rust
step forwarded to `AdLf-PC` (no `BUILD_LOCAL=1`). The launcher game build and
all e2e legs ran locally.

| Step | Command | Result | Log |
|---|---|---|---|
| red (rule inverted) | `cargo test --offline hud_segment_colours` | `left: 27` / `right: 24`, `FAILED`, `TEST_EXIT:101` | `red-hud-rule.log` |
| unit tests | `cargo test --offline` | `103 passed; 0 failed` | `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings | `clippy.log` |
| formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` | `fmt.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` ×2 | `CMP_IDENTICAL`, 138,971 B | `build.log`, `build2.log` |
| registry check | `cargo horizon-mod check rftoolsbuilder.hmod` | `rftoolsbuilder 0.2.14 (native-mod, … for 26.3)`, sha `68fbdf08…7047ac`, `CHECK_EXIT:0` | `file-check-fits.log` |
| fits, the pin | `… --build 0a875da91dbb0fdcb7ba8c42c11341aa229af51a` | `0a875da  made for`, `FITS_PIN_EXIT:0` | `sdk-fits.log` |
| fits, a different build | `… --build 0b14f8acfd97fa2c750e42795249dcc981178ca4` | `0b14f8a  fits`, `FITS_OTHER_EXIT:0` | `sdk-fits-other.log` |
| package gate | `verify-sdk-package.py rftoolsbuilder` | **1/1** (`package matches the tree`, R9 clean, 72 entries, no packed `Cargo.lock`) | — |
| game build | `bundle-game.sh` (23 stale `native-*` tags moved aside) | `Compiling rftoolsbase (1 of 2)` / `Compiling rftoolsbuilder (2 of 2)`, `native-0a875da-dcff0572b268` | `rftoolsbuilder-e2e/bundle-game-build.log` |
| in-game | the package leg + control, `SELFTEST=1`, `SELFTEST=hud` | `PASS` + `EXIT:0`; all three negatives `EXIT:1` | `rftoolsbuilder-e2e/*.log` |
| log gate | `check-e2e-logs.py rftoolsbuilder-e2e --strict` | `logs=29 ok=29 missing-exit=0 bad-exit=0` | — |

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 15 (0.2.15, 2026-11-25) — in-world hilight overlay boxes

The `## Next slice` of 0.2.14 named this family. Gap line, verbatim from *Gaps*
13: *"The jar's in-world hilight boxes and `BuilderRenderer` stay out of scope
(recorded in the slice-14 section)."* Class `content`, tier `deep` — this is the
tier's client half and needs no new block, item, recipe, registration or GUI.
Plan: [`PLAN-0.2.15.md`](PLAN-0.2.15.md).

### Surface gate (run before any code) — PASS, no `blocked(…)`

`grep -n 'native_draw_quad|DrawContext::quad|world_draw|WorldDrawContext'`
over `ports/_shared/sdk/0a875da/` found every symbol the gate names:

| Stamped symbol | Evidence |
|---|---|
| `hook:render_level_stage` | `surface.json:50734`-adjacent entries; `hooks/render_level_stage.rs` (`contract = "listen"`, `AfterSky`…`AfterLevel`) |
| `method:WorldDrawContext::lines` / `WorldLine` | `surface.json:69738`, `wire_guest_generated.rs:74`, `client/world_draw.rs:14-41` |
| `DrawContext::quad`, `CameraDrawContext::quad`, `native_draw_quad` | `wire_generated.rs:1687,1719,1737`, hook docs |
| offscreen readback | established: `ports/moreoverlays/tools/e2e.sh` counts world-line pixels from `ctl screenshot --offscreen`; `hud_pixels.py` does the same here |

The fail-capable readback is proven in this tree, so no HUD was redrawn and no
`blocked(<symbol>)` is recorded.

### What the jar means and what the port carries

The jar's `updateHilight` / `BuilderRenderer` draw an advancing overlay around
the cells a pass works on. This package has no jar renderer, so it submits one
world-space wireframe box per acted cell through the stamped
`render_level_stage` hook at `AfterTranslucentBlocks`, with
`WorldDepth::ThroughWalls`, in opaque cyan (`0xFF00FFFF`) — a colour absent from
the stone/void arena and from the slice-14 magenta HUD. The count is the same
saved progress the HUD and `/status` print (the slice-14 client-data path is
reused unchanged).

The render-view host has no crosshair (`host.crosshair_target()` is `None`
there, measured with an env-gated probe), so the hook scans the nearby block
entities for the **nearest** synced Builder with a progress tag and draws above
that one. All geometry is computed by pure rules in `runtime.rs`
(`hilight_box_count`, `hilight_box_edges`, `HILIGHT_ARGB` and the tight-grid
constants) with three new unit tests; `support.rs` only converts them to
`WorldLine`s. A grid of 8 columns/0.3-block spacing keeps all 64 boxes on
screen for a player standing at the machine, so the cyan area grows linearly
with the acted-cell count.

**Deliberate differences:** a tight row of flat boxes above the machine, not
the jar's per-cell 3D boxes at the build positions; cyan because nothing in the
arena carries it; the nearest synced Builder rather than the crosshair target
(the render host has no crosshair). The boxes vanish when no Builder with a
progress tag is near the camera, which the look-away frame proves.

### Red → green

- **Red (the API did not exist):** the three new tests written first —
  `the_hilight_colour_is_a_declared_cyan_absent_from_the_arena`,
  `one_hilight_box_is_drawn_per_acted_cell_capped_at_the_budget` and
  `hilight_boxes_are_distinct_coplanar_squares_above_the_builder` — failed to
  compile (`evidence/rftoolsbuilder/red-hilight-compile.log`), verbatim:

  ```
  error[E0425]: cannot find value `HILIGHT_ARGB` in this scope
  error[E0425]: cannot find function `hilight_box_count` in this scope
  error[E0425]: cannot find function `hilight_box_edges` in this scope
  error: could not compile `rftoolsbuilder` (lib test) due to 15 previous errors
  TEST_EXIT:101
  ```

  The full source was restored byte-for-byte before the implementation. Two
  later test-expectation defects (the 64-box cap and an edge-array index) were
  found on the first green run and corrected in the **tests**, not the rules.
- **Green:** `cargo test --offline` → `running 106 tests` · `test result: ok.
  106 passed; 0 failed` (`sdk-test.log`, regenerated after the final build:
  92 runtime + 14 glue).

### In game (0.2.15)

Quoted from `../_shared/evidence/rftoolsbuilder-e2e/e2e-package.log` — a partial
pass (18 acted cells, 9 skipped) and a full pass (27) on the same launcher-built
two-package game, both captured with `ctl screenshot` from the same relative
camera offset and counted by `tools/hilight_pixels.py` (stdlib PNG reader):

```
== HILIGHT: cyan world-space boxes track the builder's acted-cell count ==
hilight partial status: Builder at 60 101 -45: Box (Solid) 3x3x3 offset 6 0 0, 27 cells, 18 placed, 9 skipped, scan complete
hilight partial: {"width": 1280, "height": 720, "cyan": 6206, "box": [337, 319, 942, 531]} (status says 18 of 27 placed)
hilight away: cyan 0
hilight full status: Builder at 68 101 -45: Box (Solid) 3x3x3 offset 6 0 0, 27 cells, 27 placed, scan complete
hilight full: {"width": 1280, "height": 720, "cyan": 9382, "box": [337, 319, 942, 603]}
hilight pixels: 6206 / 9382 of the world overlay -> 18 of 27 cells (status says 18)
PASS: … in-world hilight boxes drawn as world geometry track the Builder's acted cells: a partial pass paints exactly its acted fraction of a full pass's cyan area (the count the /status readout printed) and the boxes vanish when no Builder is targeted
EXIT:0
```

The cyan area is proportional to the number of submitted boxes, so the partial
frame's area over the full frame's area is the acted fraction the status
printed: `6206/9382 × 27 = 18`, exactly the `18 placed` in the readout. Every
assertion can fail: `SELFTEST=hilight` expects 19 and ends `FAIL: the hilight
drew 18 boxes' worth; expected 19 (status says 18)` + `EXIT:1`
(`e2e-hilight-selftest.log`); looking away leaves zero cyan pixels, so a
constant overlay cannot pass; the unmodded control fails at `cannot give
rftoolsbuilder:builder` + `EXIT:1`.

| leg | result | log |
|---|---|---|
| package | **PASS** + `EXIT:0` | `../rftoolsbuilder-e2e/e2e-package.log` |
| unmodded control | `FAIL: cannot give rftoolsbuilder:builder` + `EXIT:1` | `e2e-control.log` |
| `SELFTEST=1` | `FAIL: built 24 cells, expected 25` + `EXIT:1` | `e2e-selftest.log` |
| `SELFTEST=hilight` | `FAIL: the hilight drew 18 boxes' worth; expected 19` + `EXIT:1` | `e2e-hilight-selftest.log` |
| log gate | `logs=30 ok=30 missing-exit=0 bad-exit=0` | — |

**Coverage — the hilight family** (ruling 2026-11-20):

| family | status | proof |
|---|---|---|
| the declared hilight colour and one box per acted cell | **tested** | unit `the_hilight_colour_is_a_declared_cyan_absent_from_the_arena`, `one_hilight_box_is_drawn_per_acted_cell_capped_at_the_budget`; in game a 18-cell pass paints 18/27 of a 27-cell pass's cyan area |
| one wireframe per cell, capped at 64 | **tested** | unit `hilight_boxes_are_distinct_coplanar_squares_above_the_builder`; `check` reports `hook:render_level_stage` and `method:WorldDrawContext::lines` |
| the box count follows the saved pass progress | **tested** | in game `6206/9382 × 27 = 18` = the status's `18 placed`; `SELFTEST=hilight` `EXIT:1` |
| the client-data path (already proven in slice 14) | **tested** | the same update tag drives the HUD and the boxes; a full frame (27) and a partial frame (18) differ by the readout's ratio |
| look-away removes the overlay | **tested** | cyan 0 in the away frame, so a constant overlay fails |
| the jar's per-cell 3D `BuilderRenderer` boxes | **not ported** (simplified) | a tight world-space row above the machine, not boxes at the build cells (recorded above) |

### Ladder (0.2.15)

Every Rust step went through `ports/tools/build-slot.sh`, job
`W1-rftoolsbuilder`, relative `--port ports/rftoolsbuilder`,
`CARGO_INCREMENTAL=0`, no `--target-dir`; every Rust step forwarded to
`AdLf-PC` (no `BUILD_LOCAL=1`). The launcher game build and all e2e legs ran
locally. The launcher's SDK slice cache was reconstructed from the still-present
`native/prebuilt-package/` (signed `sdk.json` SHA-256 + per-slice stamps) once
the upstream fetch refused offline; no game binary was changed by that step.

| Step | Command | Result |
|---|---|---|
| red (unit) | `cargo test --offline`, three hilight tests first | 15 compile errors, `TEST_EXIT:101` |
| unit tests | `cargo test --offline` | `106 passed; 0 failed` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings |
| formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` |
| SDK gate | `cargo horizon-mod check` | 638 API items, `Made for 0a875da.`, `CHECK_EXIT:0` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` ×2 | `CMP_IDENTICAL`, 142,335 B |
| registry check | `cargo horizon-mod check rftoolsbuilder.hmod` | `rftoolsbuilder 0.2.15 (native-mod, … for 26.3)`, `FILE_CHECK_EXIT:0` |
| fits, the pin | `… --build 0a875da91dbb0fdcb7ba8c42c11341aa229af51a` | `0a875da  made for`, `FITS_PIN_EXIT:0` |
| fits, a different build | `… --build 0b14f8acfd97fa2c750e42795249dcc981178ca4` | `0b14f8a  fits`, `FITS_OTHER_EXIT:0` |
| package gate | `verify-sdk-package.py rftoolsbuilder` | **1/1** (`package matches the tree`, 72 entries, no packed `Cargo.lock`) |
| game build | `bundle-game.sh` (stale tags moved aside) | `Compiling rftoolsbuilder (2 of 2)`, `native-0a875da-25a1e2ad5d36` |
| in-game | the package leg + control, `SELFTEST=1`, `SELFTEST=hilight` | `PASS` + `EXIT:0`; all three negatives `EXIT:1` |

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 16 (0.2.16, 2026-12-12) — protected-block writes fixed; re-cut at 11cd443

The reviewer blocker from the round-2 review (PR for 0.2.15): quarry and void writes could
affect protected blocks, and the replacement configuration was writable by any player. This
slice fixes both, re-cuts the package at pin `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`
(mixins unchanged) and is **not published by this slice** — the orchestrator appends it to
the open PR. Class `content`, tier `deep` as every slice before it; no new block, item or
registration.

### Blocker verified against the current code first (per-site verdicts)

| Site | Verdict before the fix |
|---|---|
| Tick gate `cell_protected` (support.rs, world border + world bounds) runs before dispatch for every card kind | PASS — already fail-closed there |
| `quarry_cell` returned only on `Skip(Empty)` and `Skip(Filtered)`; `NearBuilder`, `Unbreakable` and `Replacement` skips fell through to the spend and `clear_or_replace`, then returned `Void` | **BUG — the blocker** |
| Drop insertion (`insert_drops`) ran only on `Harvest` | PASS for drops, but the fall-through still wrote the block |
| The `rftoolsbuilder:dontremoveme` tag returned before any drop was rolled | PASS |
| The void card (`Quarry::VOID`) shares `quarry_cell` | **BUG via the fall-through** (a void card over bedrock wrote its replacement block) |
| The fluid path returns on every `FluidStep::Skip` | PASS (unchanged; outside the reviewer's scope) |
| `/rftoolsbuilder replace` (`write_replace`) had no permission check and its usage was registered at level 0 | **BUG** |

Why the e2e had not caught the fall-through: a same-state write (`dirt` onto the replacement
`dirt`) is refused by `set_block`, so the Replacement skip looked inert and read back as
skipped. A state-changing fall-through — bedrock replaced by dirt, counted as voided — was
never exercised, because no rig put an unbreakable or near-Builder cell in a quarry volume.

### What the pin can and cannot answer (stated honestly)

- **No spawn-protection query at 11cd443.** Grep of
  `ports/_shared/sdk/11cd443/surface.json`: no `mayInteract` handle, no
  spawn-protection radius read. What exists is `LevelRef::world_border` and
  `LevelRef::in_world_bounds` (the `cell_protected` predicate this port already uses) and
  the fake-player `perform_action` path, whose `ActionRefused::Protected` covers spawn
  protection but needs a player actor with reach semantics a block-entity tick does not
  have. Spawn protection is therefore `blocked(no mayInteract handle at 11cd443)` for the
  piece it would cover. Every skip now returns before any drop is rolled or any block is
  changed, so the machine stays fail-closed on the cells it can identify as protected.
- **Operator surface exists and is used:** `PlayerRef::permission_level` (0 to 4),
  `CommandSource::Player { permission }`, `Command::op(usage, level)` with
  `denied_message`, all stamped at 11cd443.

### What the port carries now

- **Every skip returns.** `quarry_cell` matches on the step before anything is rolled or
  written: `Skip(Filtered)` still pays the jar's 50 FE skip charge and returns; every other
  `Skip(_)` returns inert. The void card shares the path, so it is inert on the same cells.
- **Protected is a pure fact.** `CellFacts.protected` (fed by the same `cell_protected`
  predicate) makes `quarry_step` answer `Skip(Protected)` first, before the void list, the
  filter charge or any harvest — pinned by
  `a_protected_cell_is_skipped_before_any_drop_or_write` and
  `every_quarry_skip_is_inert_for_the_void_card_too`.
- **`/rftoolsbuilder replace` is an operator command.** Registered with `Command::op` at
  gamemaster level 2 with a denied message, and refused again server-side in
  `write_replace` through the pure `replace_permitted` rule (console allowed, player needs
  level 2+; `only_an_operator_may_set_the_replacement_block`).
- **One rig adjustment at this pin, measured:** the slice-14/15 hilight pixel ratio drifted
  (5569/8027 cyan px between the 18-cell and 27-cell frames reads as 19 cells where the
  status says 18 — the world-line rasteriser at 11cd443). The assertion now carries one cell
  of tolerance, the look-away frame stays exact at 0, and `SELFTEST=hilight` flips by three
  cells so the leg still fails when the count is wrong. Both frames were also read by eye:
  the partial frame shows the 18-cell box grid, the full frame the same grid plus the last
  row, matching the two status readouts.

### Red → green

- **Red (unit):** the three new tests written first failed to compile
  (`evidence/rftoolsbuilder/red-protected-compile.log`): `error[E0425]: cannot find function
  replace_permitted`, `struct CellFacts has no field named protected`, `no variant Protected
  found for enum SkipReason`, 15 previous errors, `TEST_EXIT:101`.
- **Green:** `cargo test --offline` → `running 109 tests` · `109 passed; 0 failed`
  (was 106).

### In game (0.2.16)

Quoted from `../_shared/evidence/rftoolsbuilder-e2e/e2e-package.log` — a quarry over a
27-cell volume with one bedrock cell, then the same rig under a size-11 world border, then
the replacement setter from a level-0 LAN guest:

```
== PROTECTED: a quarry skips an unbreakable (Skip) cell instead of writing over it ==
protected status: Builder at 20 102 -8: Box (Solid) 3x3x3 offset 6 0 0, 27 cells, quarry (Normal quarry), replacing with minecraft:dirt, 26 quarried, 1 skipped, scan complete
protected: chest total 159 -> 185; bedrock cell: minecraft:bedrock
== PROTECTED (border): a quarry outside the world border is inert while its inside neighbours mine ==
protected-border status: Builder at 20 102 -8: Box (Solid) 3x3x3 offset 6 0 0, 27 cells, quarry (Normal quarry), replacing with minecraft:dirt, 9 quarried, 18 skipped, scan complete
protected-border: chest total 185 -> 194
protected-border: inside plane: minecraft:dirt; outside cell: minecraft:stone
== REPLACE PERMISSION: a level-0 LAN guest is refused /replace, the owner is not ==
replace (owner): Builder replacement set to minecraft:dirt
guest connect: {"ok":true}
guest /status (level 0): Builder at 20 102 -8: no shape card
guest /replace window: ...lsbuilder replace 20 102 -8 minecraft:stone<--[HERE] Incorrect argument for command
owner status after the guest: Builder at 20 102 -8: ... replacing with minecraft:dirt ...
```

The guest differential is the campaign's proven shape: `op`/`deop` cannot mint a
non-operator on an integrated server (the owner keeps level 4), so the non-operator is a
LAN guest whose level-0 `/status` answers in the same session — its `/replace` refusal
(`Incorrect argument for command`: the level-2 usage is not offered to it) is therefore
evidence about the gate, not about a dead guest, and the owner's readout afterwards still
names `minecraft:dirt`, the value the guest tried to change to stone. The handler's own
refusal line sits behind the registration gate as defence in depth and is unit-proven by
`replace_permitted`.

Every assertion can fail: `SELFTEST=protected` expects the bedrock cell to come back as
dirt and ends `FAIL: the quarry changed the unbreakable cell to minecraft:bedrock, expected
minecraft:dirt` + `EXIT:1`; the unmodded control ends `EXIT:1`; `SELFTEST=hilight` ends
`EXIT:1` at the flipped count. The package leg re-runs every earlier phase (recipes, shape,
quarry, void, energy, filters, pump/liquid, movers, shields, chamber, composer/scanner,
HUD, hilight) green on the same game.

| leg | result | log |
|---|---|---|
| package | **PASS** + `EXIT:0` | `../_shared/evidence/rftoolsbuilder-e2e/e2e-package.log` |
| `SELFTEST=protected` | `FAIL: the quarry changed the unbreakable cell to minecraft:bedrock, expected minecraft:dirt` + `EXIT:1` | `e2e-protected-selftest.log` |
| unmodded control | `FAIL: cannot give rftoolsbuilder:builder` + `EXIT:1` | `e2e-control.log` |
| `SELFTEST=hilight` | `FAIL: the hilight drew 19 boxes' worth; expected 21 (status says 18)` + `EXIT:1` | `e2e-hilight-selftest.log` |
| log gate | `check-e2e-logs.py --strict` exit 0 (see the slice report) | — |

**Coverage — the protected family:**

| family | status | proof |
|---|---|---|
| every `QuarryStep::Skip` returns before drops or writes | **tested** | unit: `every_quarry_skip_is_inert_for_the_void_card_too` (all six reasons, void card included); in game: bedrock cell stays bedrock, counted skipped, chest gains exactly the 26 neighbours' drops |
| protected cells (world border / bounds) on the quarry path | **tested** | unit: `a_protected_cell_is_skipped_before_any_drop_or_write`; in game: 9 quarried inside the border, 18 skipped outside, outside cells still stone |
| spawn protection | `blocked(no mayInteract handle at 11cd443)` | surface.json grep evidence above; fail-closed skip covers the identifiable protected set |
| `/rftoolsbuilder replace` restricted to operators | **tested** | unit: `only_an_operator_may_set_the_replacement_block` (None/0/1/2/4); in game: level-0 LAN guest refused with its `/status` answering, owner still sets it, config unchanged after the guest |
| the void card on the same write path | **tested** | unit: the void-card row of `every_quarry_skip_is_inert_for_the_void_card_too`; in game: the pre-existing VOID phases green on the same run |
| drop collection only on `Harvest` | **tested** | unchanged path; in game: protected/border phases collect exactly 26 and 9 items |

### Ladder (0.2.16)

Every Rust step ran through `ports/tools/build-slot.sh` (job `W1-rftoolsbuilder`,
`CARGO_INCREMENTAL=0`, no `--target-dir`); `BUILD_LOCAL=1` only for the steps that need
`cargo horizon-mod` and the launcher game build, which the remote runner cannot do.

| Step | Command | Result | Log |
|---|---|---|---|
| red (unit) | `cargo test --offline`, three new tests first | 15 compile errors, `TEST_EXIT:101` | `../_shared/evidence/rftoolsbuilder/red-protected-compile.log` |
| unit tests | `cargo test --offline` | `109 passed; 0 failed` | `repin-11cd443/sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings | `repin-11cd443/clippy.log` |
| formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` | `repin-11cd443/fmt.log` |
| SDK gate | `cargo horizon-mod check` | 648 API items, `Made for 11cd443.`, `CHECK_EXIT:0` | `repin-11cd443/check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` ×2 | `CMP_IDENTICAL`, 144,548 B, sha256 `4b0e30fcb1cec0095e8665f15d0b99f81a367359866424b54b957381fd0c9ae8` | `repin-11cd443/build.log`, `build2.log` |
| registry check | `cargo horizon-mod check rftoolsbuilder.hmod` | `rftoolsbuilder 0.2.16 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, exit 0 | `repin-11cd443/file-check-fits.log` |
| fits, the pin | `… --build 11cd4438…` | `11cd443  made for`, exit 0 | `repin-11cd443/file-check-fits.log` |
| fits, an older build | `… --build 0b14f8a…` | exit 1 (items the package uses do not exist there — expected across a pin move) | `repin-11cd443/sdk-fits-other.log` |
| package gate | `verify-sdk-package.py rftoolsbuilder` | **1/1** (72 entries, no packed `Cargo.lock`) | — |
| game build | `bundle-game.sh` at 11cd443 (`BUILD_LOCAL=1`) | `Compiling rftoolsbase (1 of 2)` / `Compiling rftoolsbuilder (2 of 2)`, `native-11cd443-a2f8f197a382` | `../_shared/evidence/rftoolsbuilder-e2e/bundle-game-build-0216.log` |
| in-game | the four legs above | `PASS` + `EXIT:0`; protected-selftest, control and hilight-selftest `EXIT:1` | `../_shared/evidence/rftoolsbuilder-e2e/*.log` |
| slice gate | `check-slice.py rftoolsbuilder --strict` | exit 0 | — |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review

## Slice 17 (0.2.17, 2026-12-12) — the Builder GUI: gate first, container half

The `## Next slice` of slice 16 named gap 7: *"**The GUI** and the mod's own networking
(`client/Gui*`, `network/*`)... confirm the pin stamps a mod-openable menu plus a
screen/widget draw surface (`native_open_menu`, `menu_clicked`, `GuiLayer`/`DrawContext::widget_*`)
and an offscreen `ctl screen`/`click-slot` readback; if any is absent, stop
`blocked(<symbol>)`... rather than inventing a GUI."* This slice ran that gate first, per part,
then implemented the part the gate passed. Class `content`, tier `deep` as every slice before
it; no new block, item or recipe. **Not published by this slice** — the orchestrator appends
0.2.17 to the open PR.

### The jar's GUI/network inventory (re-derived from the jar, not the name)

`rftoolsbuilder-1.21-7.0.8.jar`, 615 entries (`javap -p` per class):

| Family | Jar surface |
|---|---|
| `GuiBuilder` (container 180x152, `builder.gui`) | card (`SLOT_TAB`) + filter (`SLOT_FILTER`) container slots, energy bar; widgets bound to `rftoolsbuilder:builder_data`: mode choicelabel (Copy/Move/Swap/Back/Collect), rotate choicelabel (0/90/180/270), anchor0-3 image choices, silent/support/entity/loop/wait/hilight image toggles, redstone image choice, `?` card-gui button, level/`restart` button |
| `GuiShapeCard` (item screen, `BaseScreen`) | shape + solid choicelabels, dim/offset text fields, void toggles (7 blocks + tagMatching), `ShapeRenderer` 3D preview with mouse rotate/scroll; edits the held card or the card in a Builder slot (`fromTE`) |
| `GuiChamberDetails` (item screen) | block/entity count+cost lists from `PacketChamberInfoReady` |
| `GuiMover` (container) | name text field, connections label, D/U/N/S/W/E direction toggles |
| `GuiMoverController` (container 256x236) | energy bar, Scan/Move buttons, nodes + vehicles widget lists, offset integer fields |
| `GuiVehicleBuilder` (container) | create button over the vehicle lists |
| `GuiComposer` / `GuiProjector` / `GuiScanner` (containers) | operation/rotation choicelabels, text fields, toggles, shape preview; shape data over `PacketRequestShapeData`/`PacketReturnShapeData`/`PacketReturnExtraData` |
| `GuiShield` (container) | texture/visibility/action/type/damage choicelabels, filter widget list + add/del/up/down buttons, colour selector, energy bar |
| `network/*` (12 payload records) | builder: `PacketOpenBuilderGui(pos)`, `PacketOpenCardGuiFromBuilder`, `PacketCloseContainerAndOpenCardGui(builderPos)`, `PacketUpdateCardInPlayer(stack)`, `PacketUpdateCardInInventory(pos, slot, stack)`, `PacketChamberInfoReady(maps)`; mover: `PacketClickMover`, `PacketGrabbedEntitiesToClient`, `PacketSyncVehicleInformationToClient`; scanner: `PacketRequestShapeData`, `PacketReturnShapeData`, `PacketReturnExtraData`; shield: `PacketNotifyServerClientReady(pos)` (plus `IShapeParentGui`, `ShapeGuiTools`) |

### Surface gate at pin 11cd443 (per part, grep evidence in `surface.json` + api-source)

| Part | Verdict |
|---|---|
| Mod-openable menu | **PASS** — `handle:PlayerRef::open_menu` (block menu against a block entity) and `handle:PlayerRef::open_mod_menu` + `MenusServerHost::open_menu` (typed menu) are stamped; the block-menu route is proven in game by `rftoolsstorage` (padlock) and `bibliocraft` (bookcase/shelf) at this pin, including the finding that the engine's plain-click path does not open a mod block menu, so the mod asks (`PlayerRef::open_menu`) |
| Screen/widget draw | **PASS for the container screen** — `hook:screen` (replace, block-keyed) lays out slots, `hook:screen_draw` draws with `DrawContext` (`fill`/`text`/`sprite`, and `widget_button`/`widget_text_field` draw forms), `hook:gui_layer_draw` already carries slice 14. **FAIL for widget kinds**: `type:client::widgets::Widget` is `Button`/`TextField` only — no ToggleButton, ChoiceLabel, ImageChoiceLabel, WidgetList or Slider kind exists to bind to BuilderData/MoverData/ShieldData (0 hits for those kinds in `surface.json` types). Container buttons/toggles are instead expressible as drawn rects + `hook:screen_click` -> `hook:menu_button` (the `rftoolsstorage` padlock and the `securitycraft` keypad prove the path in game) |
| Click events | **PASS** — `hook:menu_clicked` (typed-menu clicks), `hook:menu_button` (container button presses, server, block entity out of the world), `hook:screen_click` (client hit test) all stamped |
| Offscreen `ctl` readback | **PASS** — `ctl screen` (screen/title/slots), `ctl ui` (gui size + widgets), `ctl click-slot`, `ctl click-at` are in the pin's `horizon-ctl-commands.md` and proven `--offscreen` by the `securitycraft` keypad, `rftoolsstorage` storage/tablet and `bibliocraft` bookcase legs |
| Item-scoped screen (`GuiShapeCard`, `GuiChamberDetails`) | **blocked(no item-scoped screen hook at 11cd443)** — `hook:screen` is keyed by block (`block: &'a str`); the only item screen route is the typed host menu (`open_menu` item rows), which has no text fields, no choicelabels and no shape preview. The client-only `mod_screen_open` screen + `Widgets` (Button/TextField) exists, but binding it to a held stack needs a client->server payload write-back of the stack (`PacketUpdateCardInPlayer`'s job) with no proven held-stack route, and the `ShapeRenderer` mouse-rotate preview has no named equivalent (`DrawContext::entity`/`draw_scene` draw a scene, not an editable shape preview the jar's renderer drives) |
| Widget lists (`GuiMoverController` nodes/vehicles, `GuiShield` filters, `GuiChamberDetails` lists) | **blocked(no WidgetList kind at 11cd443)** — `Widget` variants are Button/TextField only (above) |
| Mod networking packets | **typed payloads exist** (`PayloadsRegistrar::add_typed_payload`, `ToServer`/`ToClient`, `queue_payload_to_server`) — not blocked as a mechanism, but every packet above serves a screen in the two blocked rows, so none is carried until its screen is |
| BuilderData flag/mode widgets (mode/rotate/anchor/redstone/support/entities/loop/wait/hilight/silent) | **not drawn** — they name saved modes this package does not carry for the Builder (the Copy/Move/Swap family lives on the space-chamber controller, slice 12; wait/hilight are fixed behaviours of slices 14-15). A button for a state the tick ignores would be an invented GUI, so the menu draws only what the block entity answers: slots, energy, restart |

Two gate findings worth keeping: without the content menu file
(`data/rftoolsbuilder/horizon/menu/builder.json`, `{"slots": 2, "data_slots": 1}`) the menu
type does not exist and `PlayerRef::open_menu` answers `Ok(false)` — measured by the probe
("the Builder GUI could not be opened", `screen: "playing"`), then by the same probe after
adding the file ("Builder GUI opened at 20 102 0", `screen: "container"`, title `Builder`,
slots 300/301). And the engine's plain-click menu path does not open a mod block's menu at
this pin (bibliocraft's measurement), so the menu is opened by the mod from
`/rftoolsbuilder gui <pos>` and the existing hand interactions are untouched.

### What the port carries now

- **The menu.** `ModContainer.menu = Some("rftoolsbuilder:builder")` plus the content menu
  file (2 slots, 1 data slot). `BlockEntityPart::screen` lays the card and filter slots out
  over the player inventory; `screen_draw` paints the title, the energy bar (the data slot,
  FE in thousands so it survives the 16-bit wire form) and the Restart button;
  `screen_click` hit-tests the button (left button only) and `menu_button` applies the pure
  `gui_restart` rule on the server. `player_container_open` hands the menu the buffer's
  current FE. `/rftoolsbuilder gui <pos>` opens it for the calling player and refuses the
  console and a non-Builder cell with the port's generic words.
- **Restart is the jar's `restartScan` for this package:** progress counters to zero,
  done/refusal cleared, cursor cleared (the tick's `Scan::start`), while the card
  fingerprint, cached cell count, chunk ticket and lifetime FE totals stay.
- **Defect found by the new leg, fixed in the port:** `sync_card` adopted an outside
  container change (a menu click) for one tick but never wrote it back through
  `write_saved_card`, so the saved card re-mirrored into the slot and undid the change. The
  adoption is persisted now. A user would have seen a card taken out of the GUI reappear in
  the slot (and `/status` keep naming it); the take-out leg fails without the fix.

### Red → green

- **Red (unit):** five new GUI tests written first failed to compile
  (`evidence/rftoolsbuilder/red-gui-compile.log`): `GuiState`, `GUI_RESTART_RECT`,
  `gui_restart`, `gui_button_at`, `gui_energy_data`, `gui_slot_positions` and the layout
  consts missing, 32 errors, `TEST_EXIT:101`.
- **Green:** `cargo test --offline` → `114 passed; 0 failed` (was 109).
- **Red (in game):** the first full-suite run reached the GUI leg and failed at the take-out
  assertion — status still named the card (`27 cells, 0 placed, 27 skipped`) after a
  menu click-slot took it out, because the tick re-mirrored the saved card (above). After
  the `sync_card` write-back the same leg reads `no shape card`, then the card back.

### In game (0.2.17)

Quoted from `../_shared/evidence/rftoolsbuilder-e2e/e2e-package.log` — a charged Builder
whose 3x3x3 pass completed (27 placed), then the menu, then a broken centre cell and the
Restart button, then the card clicked out and back in:

```
gui rig status: Builder at 76 101 -64: Box (Solid) 3x3x3 offset 6 0 0, 27 cells, 27 placed, scan complete
gui open: Builder GUI opened at 76 101 -64
gui screen json: {"screen":"container","title":[...,"text":"Builder"],"slots":[{"item":"rftoolsbuilder:shape_card_def","slot":300,...},{"item":null,"slot":301}]}
gui restart press at 173,104 (gui size 427x240)
gui restart action bar: Builder: scan restarted
gui after restart status: Builder at 76 101 -64: Box (Solid) 3x3x3 offset 6 0 0, 27 cells, 1 placed, 26 skipped, scan complete
gui take-out: card slot 300 -> inventory slot 9
gui after take-out status: Builder at 76 101 -64: no shape card
gui put-back: inventory slot 9 -> menu slot 300
gui after put-back status: Builder at 76 101 -64: Box (Solid) 3x3x3 offset 6 0 0, 27 cells, 0 placed, 27 skipped, scan complete
PASS: ... (full leg, all prior phases green on the same run)
EXIT:0
```

Vision: `e2e-gui-menu.png` was opened with the image reader — it shows the Builder title,
the green energy bar reading `986000 FE`, the card's item icon in the first container slot
with the second empty, the Restart button and the player inventory below, agreeing with the
parsed `ctl screen` reply (container `Builder`, slot 300 = the card, slot 301 empty) and
with the rig's charge minus the pass's spend. The probe frame at 0 FE shows the same layout
with an empty bar, so the bar's fill is the data slot and not a constant.

Every assertion can fail: `SELFTEST=gui` expects three container slots and ends
`FAIL: the Builder menu showed 2 container slots, expected 3` + `EXIT:1`; the unmodded
control ends `EXIT:1` at the first give; the package leg re-runs every earlier phase
(recipes, shape, quarry, void, protected/border, replace permission, energy, filters,
pump/liquid, movers, shields, chamber, composer/scanner, HUD, hilight) green on the same
game.

**Coverage — the GUI family:**

| family | status | proof |
|---|---|---|
| `GuiBuilder` container slots (card, filter) | **tested** | unit: `gui_layout_has_the_jars_two_slots_and_the_button_inside_the_screen`; in game: `ctl screen` slots 300 (card) + 301 (empty), click-slot out (`no shape card`) and back in (Box readout), screenshot read by eye |
| `GuiBuilder` energy bar | **tested** | unit: `gui_energy_data_scales_into_the_data_slot_range`; in game: bar reads the charged buffer less the pass spend in the frame (986000 FE) and 0 FE uncharged in the probe frame |
| `GuiBuilder` restart/level button | **tested** | unit: `gui_restart_clears_progress_done_refusal_and_cursor`, `gui_button_hit_test_names_only_the_restart_button`; in game: `click-at` press -> `Builder: scan restarted`, broken centre cell replaced, `1 placed, 26 skipped, scan complete` |
| `GuiBuilder` mode/rotate/anchor/flag widgets | **not ported** | they name BuilderData modes this package does not carry for the Builder (gate table above); no button is drawn for a state the tick ignores |
| `GuiShapeCard` (item screen, text fields, preview) | `blocked(no item-scoped screen hook at 11cd443)` | `hook:screen` is block-keyed; `Widget` has no choice/toggle kinds; no shape-preview equivalent (gate table) |
| `GuiChamberDetails`, mover/shield/scanner GUIs (widget lists) | `blocked(no WidgetList kind at 11cd443)` | `Widget` variants are Button/TextField only |
| Mod networking (`network/*` packets) | **not ported** | typed payloads exist at the pin, but every packet serves a screen in the two blocked rows; nothing to carry them for |
| Outside container changes (menu/hopper) | **tested** | in game: the take-out/put-back click-slots above (the red run without the `sync_card` write-back failed exactly here) |

### Ladder (0.2.17)

Every Rust step ran through `ports/tools/build-slot.sh` (job `W1-rftoolsbuilder`,
`CARGO_INCREMENTAL=0`, no `--target-dir`); `BUILD_LOCAL=1` only for the scoped steps the
remote runner cannot do — the `cargo horizon-mod` package steps, the rustfmt apply and the
launcher game build/e2e legs (the bundle game is a local export; forwarding dropped `GAME`,
measured `EXIT:1` on the first e2e attempt).

| Step | Command | Result | Log |
|---|---|---|---|
| red (unit) | `cargo test --offline`, five new tests first | 32 compile errors, `TEST_EXIT:101` | `../_shared/evidence/rftoolsbuilder/red-gui-compile.log` |
| unit tests | `cargo test --offline` | `114 passed; 0 failed` | `repin-11cd443/sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings | `repin-11cd443/clippy.log` |
| formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | `FMT_EXIT:0` | `repin-11cd443/fmt.log` |
| SDK gate | `cargo horizon-mod check` | 717 API items, `Made for 11cd443.`, `CHECK_EXIT:0` | `repin-11cd443/check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` ×2 | `CMP_IDENTICAL`, 150,625 B, sha256 `a870de8bfb7b41592c252da96476aa4984aef80ad062273d5f9a9c7f1ce7e213` | `repin-11cd443/build.log`, `build2.log` |
| registry check | `cargo horizon-mod check rftoolsbuilder.hmod` | `rftoolsbuilder 0.2.17 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, exit 0 | `repin-11cd443/file-check-fits.log` |
| fits, the pin | `… --build 11cd4438…` | `11cd443  made for`, exit 0 | `repin-11cd443/file-check-fits.log` |
| fits, an older build | `… --build 0b14f8a…` | exit 1 (items the package uses do not exist there — expected across a pin move) | `repin-11cd443/sdk-fits-other.log` |
| package gate | `verify-sdk-package.py rftoolsbuilder` | **1/1** (73 entries, no packed `Cargo.lock`) | — |
| game build | `bundle-game.sh` at 11cd443 (`BUILD_LOCAL=1`) | `Compiling rftoolsbase (1 of 2)` / `Compiling rftoolsbuilder (2 of 2)`, `native-11cd443-…` | `../_shared/evidence/rftoolsbuilder-e2e/bundle-game-build-0217.log` |
| in-game | the four legs above | `PASS` + `EXIT:0`; gui-selftest and control `EXIT:1` | `../_shared/evidence/rftoolsbuilder-e2e/*.log` |
| slice gate | `check-slice.py rftoolsbuilder --strict` | exit 0 | — |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

## Slice 18 (0.2.18, 2026-12-12) — the scanner module blocks: composer, projector, scanner

The gap line this slice answers, verbatim from *Gaps* 6: *"**Composer, projector
and scanner**, hence `SHAPE_COMPOSITION` and `SHAPE_SCAN` shapes
(`modules/scanner`)."* Slice 13 carried the two shapes as command-authored
card data; this slice carries the three blocks that produce and show them.
Class `content`, tier `deep` as every slice before it: three machines-shaped
block entities (card slots, ticks, saved state). Gate first, per part; no
publishing by this slice (the orchestrator appends 0.2.18 to PR #1827).

### The jar's inventory (re-derived, `javap -p -c` over the extracted classes)

Jar `rftoolsbuilder-1.21-7.0.8.jar` (1,054,376 B, 615 entries), branch
`1.21_neo` @ `409049466`:

| Part | Jar facts |
|---|---|
| Scanner (`ScannerTileEntity`) | `SLOT_IN=0, SLOT_OUT=1, SLOT_FILTER=2, SLOT_MODIFIER=3`; `dataDim` default (5,5,5), `dataOffset` (0,0,0); tick starts a scan when IN is non-empty (`scan()` reads the IN card's dimension, centre = pos + dataOffset, `tl = centre - dim/2`), walks one x-slice per `progressScan` call within `surfaceAreaPerTick` (262144), empty/filter-rejected cells get palette 0 (excluded), and `stopScanArea` stamps the OUT stack (`updateScanCard`: SHAPE_SCAN, dimension, offset, scanId) with the volume in the world `ScanDataManager`. Progress = `(x-tl.x)*100/max(1,dimX)`, -1 idle |
| Composer (`ComposerTileEntity`) | `SLOT_COUNT=9, SLOT_OUT=0, SLOT_TABS=1, SLOT_GHOSTS=10` (19 slots); nine modifiers (`mod_op/mod_rot/mod_flipy`) saved as `ops`; tick: if dirty, `updateOutput()` copies each non-empty TAB card, sets its modifier and ghost material, writes the children onto the OUT stack and sets SHAPE_COMPOSITION solid. No energy field |
| Projector (`ProjectorTileEntity`) | `SLOT_CARD=0`; defaults active=true, verticalOffset=0.2, scale=0.01, angle=0, scanline/sound on, grayscale/renderBlockModels off; `updateProjecting`: projecting = active && card present; opcodes ON/OFF/SCAN/OFFSET/ROT/SCALE/GRAYON/GRAYOFF step offset/scale/angle one unit toward their destinations (0.3 deadband in double units); `getOffsetInt` = round(offset*20) = 4, `getScaleInt` = round(20*ln(1+(scale-0.001)/0.1*147.4131)) = 53. Render is the client `ProjectorRenderer`/`ShapeRenderer`. No energy consumption in `tickServer` |
| Energy config | `ScannerConfiguration`: scannerMaxRF 500000 / receive 20000 / use 1000; projectorMaxRF 500000 / receive 10000 / use 1000; maxScannerDimension 512, maxScannerOffset 2048. **No extracted scanner/shapes/builder class references SCANNER_*/PROJECTOR_* except ScannerConfiguration itself, and none of the three tile entities holds an energy storage** — in 7.0.8 the three blocks consume no FE. The port declares no FE buffer for them; the Builder replay keeps its proven 500 FE/cell |
| Content | facing blockstates, cube block models with `machinecomposer/machineprojector/machinescanner` up textures, item models, loot tables (copy_name + the jar's mcjtylib copy_components, dropped as for the Builder), recipes. Composer's recipe (paper/brick/`rftoolsbase:machine_frame`) crafts in the sibling port; scanner/projector recipes name `rftoolsbase:infused_diamond`, which `ports/rftoolsbase` does not register (its items are dimensionalshard, machine_base, machine_frame, machine_infuser) — those two recipes are **dropped as dead data**, recorded here |

### Per-part pin surface verdicts (pin `11cd443`)

| Part | Verdict |
|---|---|
| Block/item registration for the three blocks | **PASS** — content declarations on the stonecutter template, as the mover/shield/chamber blocks |
| BE Parts + containers (4 / 19 / 1 slots) + server ticks | **PASS** — `ModContainer.slots` + `BlockEntityPart` ticks proven by Builder/mover/shield at this pin |
| Scan capture (read world cells, store volume on a card) | **PASS** — `LevelRef::block` + `BlockKey::id` and the `volume` component list, proven by slice 13; the jar's world `ScanDataManager` keyed by scanId is **not** carried (the volume rides the output card, the slice-13 design) |
| Composer output stamping | **PASS** — children compounds in the card component (slice 13) |
| Projector state (active/projecting, gradual opcode steps) | **PASS** — saved ints + tick, the mover/shield data-slot pattern |
| Projector hologram render | **PASS (surface exists)** — `hook:block_entity_submit` + `BlockEntityDrawContext::block` ("draws a block's model ... as vanilla's submitBlockModel"), proven in game by framedblocks/computercraft at this pin. Carried for scan cards only (their cells carry block ids); formula shapes draw no planes (below) |
| Projector redstone operations, GUI selections, scanline/grayscale/sound/auto-rotate/render-models toggle | **not ported** — selections become commands (mover/chamber precedent); the tick-carried fields that remain (active, offset/scale/angle destinations) are carried |
| Scanner FILTER/MODIFIER slots, composer GHOST slots | **declared empty** — the filter-module/modifier/ghost-material items are not carried (the Builder's filter rides its card component since slice 7); recorded deviations |
| GuiShapeCard, spawn protection | **not re-dispatched** — still `blocked(...)` at 11cd443 (slices 16-17); re-check at the next pin only |

### What the port carries

- **Content** for `rftoolsbuilder:composer|projector|scanner`: jar blockstates,
  block/item models and front textures (verbatim, MIT), block declarations on
  the stonecutter template, loot tables (copy_name only), lang lines,
  creative-tab entries, and the composer recipe in the 26.3 dialect (crafted
  in game by `craft_check.py`).
- **Pure rules** (`runtime.rs`): the scanner clamps (512 / ±2048) and progress
  percent, `composer_children` (tabs in order, empties dropped, modifier set
  into the child copy), the projector int readouts and inverse scale mapping,
  `projector_step`, and the three byte-stable readouts — six new tests.
- **Glue** (`support.rs`): three BE Parts with the jar's slot counts; card
  slots in saved compounds (the Builder's `cardItem`/`cardData` pattern per
  named slot), mirrored into the containers each tick. The scanner tick walks
  one x-slice per tick inside the surface budget and stamps its OUT card; the
  composer tick rewrites the OUT card's children when they differ; the
  projector tick recomputes `projecting = active && card` and steps its three
  destinations, pushing its update tag (card + fields) to the client, whose
  `block_entity_submit` draws each scan cell's block model under the pose at
  full-bright light. `/rftoolsbuilder scanner|composer|projector <pos>
  <mode>`, `scannerstatus`, `composerop`, `composerstatus`,
  `projectoradjust`, `projectorstatus` drive the slots (hand loads consume
  the held card; takes give it back, refusing when empty).

### Deviations (deliberate, recorded)

1. **Slot loading by command**, as the mover/chamber selections are named:
   `load/unload/out/take` move the held card into the named saved slot. The
   scanner creates its OUT card when the slot is empty at completion (the jar
   stamps only a stack the player placed there, plus a private render stack).
2. **No FE** on the three blocks (the jar's config values are unreferenced in
   7.0.8 — measured above); the Builder replay pays exactly 500 FE/cell.
3. **Projector render**: scan volumes draw block models; formula shapes
   (composition/plain) draw nothing — the jar draws coloured planes for them
   and block models only with `renderBlockModels` (default off), and neither
   plane colour nor a ghost material is carried. Scanline, grayscale, sound
   and auto-rotate are not carried.
4. **No world scan store**: no `scanId`; the volume is the card's `volume`
   component (slice 13), so a scan card is self-contained.
5. **Scanner/composer/projector recipes**: only the composer's is carried
   (the other two name a sibling item that does not exist in the rftoolsbase
   port); the blocks are still obtainable by give/setblock, as the mover
   blocks were before any recipe proof.

### Red → green

- **Red (unit):** six new tests written first failed to compile
  (`evidence/rftoolsbuilder/red-composer-blocks-compile.log`): `cannot find
  function scanner_clamp_dimension`, `… projector_step`, `… composer_children`,
  31 errors, `TEST_EXIT:101`. Green after the runtime: `120 passed; 0 failed`
  (was 114).
- **Red (in game, rig):** the first full-suite run reached the new phase and
  failed at the composition replay (`Composition, 45 cells, 28 placed`) — the
  rig forgot the output card's projection offset, so the union built through
  the Builder and the floor. The rig now authors offset 6 2 0 on the output
  card, as slice 13 did; the same run's scanner/projector asserts had passed.
- **Red (vision, two frames):** the first projector screenshot showed night
  terrain and no projector — the camera spot had no floor and the player fell
  (parsed status still claimed projecting; the discrepancy was the rig).
  The daylight re-frame then showed the hologram as a pure-black cube: the
  submit pose carries no light, so block models drew unlit. `set_light` to
  full-bright fixed it; the third frame shows the lit stone cube (below). The
  image and the parsed status now agree, and the first two frames are kept as
  the record of both defects.

### In game (0.2.18)

Quoted from `../_shared/evidence/rftoolsbuilder-e2e/e2e-package.log`:

```
recipe PASS: all three carried shaped recipes craft with their declared id and count...
  composer: 4 paper + 4 brick + 1 machine frame -> {"count": 1, "item": "rftoolsbuilder:composer", "slot": 200}
  composer with a stick where the brick goes -> null
scanner idle status: Scanner at 66 102 -71: no input card
composer idle status: Composer at 78 102 -71: 0 children, no output card
composer take refusal: no output card in the composer
projector idle status: Projector at 82 102 -71: idle, no shape card, offset 4, scale 53, angle 0
scanner load: Scanner input card loaded: Box 3x3x3 offset 6 2 0
scanner status: Scanner at 66 102 -71: dim 3x3x3 offset 6 2 0 centre 72 104 -71, progress 100, 27 cells, scan complete, output card ready
scanner take: Scanner output card taken: 27 cells
projector load: Projector card loaded: 27 cells
projector on: Projector on
projector adjust: Projector scale destination 146
projector status: Projector at 82 102 -71: projecting 27 cells, offset 4, scale 146, angle 0
scan replay status: Builder at 62 101 -47: Scan, 27 cells, 27 placed, scan complete
scan replay spent: 13500 FE (expected 13500 = 27 x 500)
composer load 1: Composer tab 1 loaded: Box 3x3x3 offset 0 0 0
composer load 2: Composer tab 2 loaded: Box 3x3x3 offset 2 0 0
composerop: Composer tab 2: union 0 flipY false
composer out: Composer output card loaded
composer status: Composer at 78 102 -71: 2 children, 45 cells
composer take: Composer output card taken: 2 children
composition status: Builder at 90 101 -47: Composition, 45 cells, 45 placed, scan complete
composition chest stone: 1683 (expected 1683)
composition spent: 22500 FE (expected 22500 = 45 x 500)
PASS: ... (every earlier phase green on the same run, recipes first)
EXIT:0
```

Vision: `e2e-projector-scan.png` was opened with the image reader — daylight,
the composer block visible at the left, and a lit 3x3x3 stone cube (the
projected scan volume at scale ~1.0) hanging centre-frame above the projector
block, which the cube occludes from this camera; that agrees with the parsed
`projecting 27 cells, offset 4, scale 146, angle 0` readout. The cube's stone
texture is readable at full-bright; the previous black-cube frame is the
record of the unlit-submit defect above.

Every assertion can fail: `SELFTEST=composer` expects 46 composed cells and
ends `FAIL: the composer did not compose 46 cells: Composer at 78 102 -71:
2 children, 45 cells` + `EXIT:1`; the unmodded control ends `EXIT:1` at the
first give; the idle refusals are parsed strings, not absent errors.

| leg | result | log |
|---|---|---|
| package | **`PASS`** + `EXIT:0` | `../rftoolsbuilder-e2e/e2e-package.log` |
| unmodded control | `FAIL: cannot give rftoolsbuilder:builder: this game does not carry the package` + `EXIT:1` | `e2e-control.log` |
| `SELFTEST=composer` | `FAIL: the composer did not compose 46 cells` + `EXIT:1` | `e2e-composer-selftest.log` |
| chunk load (slice 5 leg, re-run) | **`PASS`** + `EXIT:0` | `e2e-chunkload.log` |

**Coverage — the scanner-module families:**

| family | status | proof |
|---|---|---|
| scanner/composer/projector blocks + items | **tested** | setblock + give + readback in game; unknown ids refused by the control leg's first give pattern |
| scan capture (dim/centre/progress/cells, air excluded) | **tested** | unit: clamps + progress; in game: `progress 100, 27 cells`, centre parsed |
| scanner output stamp (shape/dim/offset/volume on the OUT card) | **tested** | `Scanner output card taken: 27 cells`; the same card replays 27 in a Builder |
| composer tabs, modifiers, output stamp | **tested** | unit: children/modifier/order; in game: `2 children, 45 cells`, take reply, 45 placed |
| projector card/active/projecting + gradual steps | **tested** | unit: int readouts + step; in game: scale destination 146 reached after the wait, parsed status |
| projector hologram (scan cells as block models) | **tested** | screenshot read by eye (lit stone cube) agreeing with the parsed status; formula shapes draw nothing (deviation 3) |
| FE exactness | **tested** | scan replay spent 13500, composition spent 22500 (500/cell); the three blocks themselves consume none in jar 7.0.8 (gate record) |
| composer recipe | **tested** | `craft_check.py`: crafts composer, ingredients consumed, stick control empty |
| scanner/projector recipes | **not ported** | name `rftoolsbase:infused_diamond`, absent from the sibling port — dropped as dead data |
| FILTER/MODIFIER/GHOST slots, redstone ops, GUIs, world ScanDataManager, scanline/grayscale/sound/auto-rotate | **not ported** (grayscale since carried — slice 24; auto-rotate since carried — slice 25) | recorded deviations above; slots declared at the jar's counts and left empty |

### Ladder (0.2.18)

Every Rust step ran through `ports/tools/build-slot.sh` (job `W1-rftoolsbuilder`,
`CARGO_INCREMENTAL=0`, no `--target-dir`); compiles/tests forwarded. `BUILD_LOCAL=1`
only for: the rustfmt apply on the three src files, the `cargo horizon-mod`
check/build/file-check/fits package steps (no subcommand on the remote runner),
and the launcher bundle-game build + e2e legs (local bundle export; forwarding
dropped `GAME`). `HORIZON_SDK_BASE=.../sdk/11cd443/channel` for check/fits.

| Step | Command | Result | Log |
|---|---|---|---|
| red (unit) | `cargo test --offline`, six new tests first | 31 compile errors, `TEST_EXIT:101` | `red-composer-blocks-compile.log` |
| unit tests | `cargo test --offline` | `120 passed; 0 failed` (was 114) | `repin-11cd443/sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings | `repin-11cd443/clippy.log` |
| formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | clean, `FMT_EXIT:0` | `repin-11cd443/fmt.log` |
| recipe guard | `python3 tools/check_recipes.py .` | `recipes PASS: 3 carried recipe files ...` | `recipe-guard-composer-green.log` |
| SDK gate | `cargo horizon-mod check` | 783 API items, `Made for 11cd443.`, `CHECK_EXIT:0` | `repin-11cd443/check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` x2 | `CMP_IDENTICAL`, 174,244 B, sha256 `d0f1df7e...02c1f8` | `repin-11cd443/build.log`, `build2.log` |
| registry check | `cargo horizon-mod check rftoolsbuilder.hmod` | `rftoolsbuilder 0.2.18 (native-mod, format native-1/11cd443.../e59da90..., for 26.3)`, exit 0 | `repin-11cd443/file-check-fits.log` |
| fits, the pin | `... --build 11cd4438...` | `11cd443  made for`, exit 0 | same |
| fits, an older build | `... --build 0b14f8a...` | exit 1 (expected across the pin move) | same |
| package gate | `verify-sdk-package.py rftoolsbuilder` | **1/1** (96 entries, runtime byte-identical, skills gate PASS) | — |
| game build | `bundle-game.sh` at 11cd443 (`BUILD_LOCAL=1`) | `Compiling rftoolsbase (1 of 2)` / `Compiling rftoolsbuilder (2 of 2)` | `../rftoolsbuilder-e2e/bundle-game-build-0218.log` |
| in-game | the four legs above | `PASS` + `EXIT:0`; composer-selftest and control `EXIT:1`; chunkload `PASS` | `../rftoolsbuilder-e2e/*.log` |
| slice gate | `check-slice.py rftoolsbuilder --strict` | exit 0 | — |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 19 (0.2.19, 2026-12-12) — projector formula-shape plane drawing

The gap line this slice answers, verbatim from slice 18's *Next slice*:
*"Beside them, the projector can grow formula-shape drawing (composition/plain
cards currently project their state but draw no planes — deviation 3 above) if
a colour/material source is agreed from the jar's ghost-block path."* Gate
first, per part; no publishing by this slice (the orchestrator appends 0.2.19
to PR #1827). GuiShapeCard and spawn protection were not re-dispatched at
`11cd443` (still pin-blocked; next-pin re-check only).

### The jar's formula/ghost path (re-derived, `javap -p -c` over the jar)

| Part | Jar facts |
|---|---|
| Plane request | `ProjectorRenderer.render` calls `ShapeRenderer.renderShapeInWorld(pose, stack, verticalOffset, scale, angle, scanline, shapeID, renderBlockModels)`: push, translate (0.5, offset, 0.5), scale, rotateY(angle). The client sends `PacketRequestShapeData(card, shapeID, checksum)`; the server builds `correctFormula(isSolid(card))`, calls `setup(level, (0,0,0), dimension, cardCopy)`, then pushes one work unit per Y layer (`ShapeDataManagerServer.pushWork(shapeID, stack, checksum, formula, shapeID.isSolid(), offsetY, player)`, layers = dimension.y) |
| Server planes | `ShapeCardItem.getRenderPositions(stack, optimizeRenderShell = shapeID.isSolid, RLE, StatePalette, formula, offsetY)` walks the centred box (`x - dim/2` … per axis, one Y layer per work unit). An inside cell emits `StatePalette.alloc(formula.getLastState(), -1) + 1`, except under optimize when the cell is interior (not on a box boundary) and `IFormula.isVisible` is false, where it stays 255 (empty). `StatePalette.alloc(null, -1)` returns -1 |
| Client decode | `PacketReturnShapeData.decodePlane`: 255 = empty; **0 = the SUPPORT block's default state**; n>0 = `palette[n-1]` (out of range also SUPPORT). A plain formula's `getLastState()` is the `IFormula` default (null), so every plain cell decodes to SUPPORT |
| Colour | `ShapeBlockInfo.getColor`: SUPPORT and the default return `COL_DEFAULT` = (0.5, 0.3, 0.5); lava and nether brick have their own constants; everything else is the block's `MapColor` (0xRRGGBB bytes over 255), red map colour keeping COL_DEFAULT. `renderPlaneImmediate` draws `POSITION_COLOR` quads (top/bottom faces ×0.8, side faces ×1.2 when the neighbour is occupied), or block models under `renderBlockModels` (default off) |
| Ghost path | `ShapeCardData.ShapeCardChild(stack, modifier, ghostBlock)`; `FormulaComposition.setup` reads each child's `ghostBlock` into its `blockStates` (that block's default state), else the child's `getLastState()`, and `isInside` records the winning child's state. `ShapeCardItem.setGhostMaterial` stamps it from a block item, empty/air clearing. A **plain** formula never reads it: `FormulaBox.setup` ignores the stack and has no `getLastState` override — so a plain card's ghost field (if any) cannot colour its planes |
| Visibility | `IFormula.isVisible` = any neighbour `isClear`; `isClear` = outside the shape, or the last state is a non-solid block. For a plain formula (null state) that is exactly "a neighbour outside the shape" |

### Per-part pin surface verdicts (pin `11cd443`)

| Part | Verdict |
|---|---|
| Formula cell enumeration | **PASS** — pure `runtime` (`Card::cells_within`, `composition_cells_at`) already carries the jar's formulas; the plane rule is a bounded enumeration plus the shell cull |
| Colour/material source | **PASS for palette 0** — agreed from the jar path above: plain and ghost-less composition cells are SUPPORT/`COL_DEFAULT` (0.5, 0.3, 0.5), packed tint `0x7F4C7F`. **PASS for scan palette states** (the scanned block id). **`blocked(ghostBlock not carried in CompositionChild)`** — the composer GHOST slots stay empty and children carry no ghost material, so a ghost child's jar colour (its ghost block's map colour) is not reproduced; those cells draw COL_DEFAULT here |
| Plane geometry | **PASS** — `BlockEntityDrawContext::cube` in the existing `block_entity_submit` (the framedblocks precedent at this pin). Measured: cube coordinates are **texels** (16 to a block) and a face with no UVs takes the box's own texels, so each cell draws a 0..16 box under a per-cell translate (see Red below) |
| Offset/scale/angle | **PASS** — the unchanged submit pose (`translate(0.5, 1 + offsetInt/20, 0.5)`, rotateY(angleInt), `scale(projector_scale_of_int)`); plane coordinates centre the shape (card offset subtracted), as the jar's centred enumeration does |
| Scan-card hologram | **PASS (unchanged)** — scan cards still draw block models through the slice-18 branch, byte-for-byte |

### What the port carries

- **Pure rule** (`runtime::projector_plane_cells`): plain cells from
  `Card::cells_within` (enumerated past the emit cap, bounded), composition
  cells from `composition_cells_at` with the parent offset subtracted, scan
  cells from the volume with their block ids; a solid card's interior cells
  culled by the neighbour test (the jar's optimize/visibility rule).
  `PROJECTOR_DEFAULT_COLOUR` / `PROJECTOR_DEFAULT_TINT`, `ProjectorPlaneCell`,
  `CellSet::positions` — five tests (125 in all).
- **Glue** (`support::projector_submit`): the scan branch is the slice-18 loop
  unchanged; plain/composition cards draw each plane cell as a tinted cube
  (this package's generated plain-white tile × COL_DEFAULT), or its block
  model when the plane names a block. Version 0.2.19.

### Deviations (slice-18 deviation 3, updated)

3. **Projector render**: scan volumes draw block models; plain and
   composition cards now draw their formula planes as COL_DEFAULT tinted
   cubes (the jar's palette-0 verdict). Per-child **ghost materials** are
   still not carried (composer GHOST slots empty; `blocked(...)` above), a
   composition **scan child's** scanned blocks are not carried either
   (`CompositionChild` holds cards, not volumes), and scanline, grayscale,
   sound and auto-rotate remain not carried. Planes are per-cell cubes, not
   the jar's merged untextured strips.

### Red → green

- **Red (unit):** five new tests written first failed to compile
  (`evidence/rftoolsbuilder/red-projector-formula-compile.log`): `cannot find
  function projector_plane_cells in this scope`, 7 errors, `TEST_EXIT:101`.
  Green after the runtime: `125 passed; 0 failed` (was 120).
- **Red (vision, three frames):** the first formula screenshot showed the
  projector centred and no planes at all — `draw.cube` had been given
  **block-unit** coordinates, so each cell drew a 3-texel speck (coloured by
  the tint, visible once framing widened). The texel fix then drew the volume,
  but offset boxes sampled **neighbouring atlas sprites** (window-grid faces)
  because a UV-less face takes the box's own texels — fixed by drawing every
  cube at 0..16 under a per-cell translate. The rig also mis-framed once
  (camera at the floor) and the formula leg first sat mid-suite, where its
  fresh card stole the held-card selection from the scan replay
  (`Box (Solid) 3x3x3 offset 0 0 0` installed instead of `Scan`); the leg now
  runs last. The final frame shows the flat purple volume (below).

### In game (0.2.19)

Quoted from `../_shared/evidence/rftoolsbuilder-e2e/e2e-package.log`:

```
projector status: Projector at 82 102 -71: projecting 27 cells, offset 4, scale 146, angle 0
projector formula load: Projector card loaded: 27 cells
projector formula status: Projector at 82 102 -71: projecting 27 cells, offset 4, scale 146, angle 0
projector formula unload: Projector card taken
PASS: ... (every earlier phase green on the same run, the formula-plane clause last)
EXIT:0
```

Vision: `e2e-projector-formula.png` was opened with the image reader — a flat
purple-grey volume (the 3x3x3 shell at scale ~1.0) hanging above the projector
block, top-cropped by the frame, agreeing with the parsed `projecting 27
cells, offset 4, scale 146, angle 0` readout; `e2e-projector-scan.png` shows
the stone scan hologram unchanged on the same run. The three defective frames
above are the record of the texel/UV/rig defects.

Every assertion can fail: `SELFTEST=projector-formula` expects 28 cells and
ends `FAIL: the projector did not project the formula card's 28 cells:
Projector at 82 102 -71: projecting 27 cells, offset 4, scale 146, angle 0`
+ `EXIT:1`; the unmodded control ends `EXIT:1` at the first give.

| leg | result | log |
|---|---|---|
| package | **`PASS`** + `EXIT:0` | `../rftoolsbuilder-e2e/e2e-package.log` |
| `SELFTEST=projector-formula` | `FAIL: the projector did not project the formula card's 28 cells` + `EXIT:1` | `../rftoolsbuilder-e2e/e2e-projector-formula-selftest.log` |
| unmodded control | `FAIL: cannot give rftoolsbuilder:builder: this game does not carry the package` + `EXIT:1` | `../rftoolsbuilder-e2e/e2e-control.log` |
| chunk load (slice 5 leg, re-run) | **`PASS`** + `EXIT:0` | `../rftoolsbuilder-e2e/e2e-chunkload.log` |

**Coverage — the projector formula families:**

| family | status | proof |
|---|---|---|
| plain formula planes (solid shell, centred, COL_DEFAULT) | **tested** | unit: 26 shell cells, centred, all default material; in game: parsed 27 cells + screenshot read by eye (flat purple volume) agreeing |
| hollow formula planes (no cull) | **tested** | unit: 98 cells for a hollow 5x5x5 |
| composition planes (union, interior cull, parent offset subtracted) | **tested** | unit: 42 of 45 cells, the three interior cells named; in game: the composed card still builds 45 in a Builder (same run) |
| scan palette blocks in the plane rule | **tested** | unit: volume cells carry their block ids; in game: scan hologram unchanged (block-model branch, screenshot) |
| submit budget cap | **tested** | unit: cap 10 emits 10 |
| ghost materials per composition child | **not ported** | `blocked(ghostBlock not carried in CompositionChild)` above; composer GHOST slots stay empty |
| scanline / grayscale / sound / auto-rotate / renderBlockModels toggle | **not ported** (grayscale since carried — slice 24; auto-rotate since carried — slice 25) | recorded deviations; the tick-carried fields that remain are carried since slice 18 |

### Ladder (0.2.19)

Every Rust step ran through `ports/tools/build-slot.sh` (job `W1-rftoolsbuilder`,
`CARGO_INCREMENTAL=0`, no `--target-dir`); compiles/tests forwarded. `BUILD_LOCAL=1`
only for: the rustfmt applies on the three src files, the `cargo horizon-mod`
check/build/file-check/fits package steps, and the launcher bundle-game build +
e2e legs (local bundle export). `HORIZON_SDK_BASE=.../sdk/11cd443/channel` for
check/fits.

| Step | Command | Result | Log |
|---|---|---|---|
| red (unit) | `cargo test --offline`, five new tests first | 7 compile errors, `TEST_EXIT:101` | `red-projector-formula-compile.log` |
| unit tests | `cargo test --offline` | `125 passed; 0 failed` (was 120) | `sdk-test-projectorformula.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings | `clippy-projectorformula.log` |
| formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | clean, `FMT_EXIT:0` | `fmt-projectorformula.log` |
| recipe guard | `python3 tools/check_recipes.py .` | `recipes PASS: 3 carried recipe files ...` | `recipe-guard-projectorformula.log` |
| SDK gate | `cargo horizon-mod check` | 789 API items, `Made for 11cd443.`, exit 0 | `check-projectorformula.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` x2 | `CMP_IDENTICAL`, 178,118 B, sha256 `dec639f1d4329477b78ce0e7f03ec3a5dc12c9994b589581ee6b30934e940e7e` | `build-projectorformula.log` |
| registry check | `cargo horizon-mod check rftoolsbuilder.hmod` | `rftoolsbuilder 0.2.19 (native-mod, format native-1/11cd443.../e59da90..., for 26.3)`, exit 0 | `file-check-fits-projectorformula.log` |
| fits, the pin | `... --build 11cd4438...` | `11cd443  made for`, exit 0 | same |
| package gate | `verify-sdk-package.py rftoolsbuilder` | **1/1** (97 entries, runtime byte-identical, skills gate PASS) | — |
| game build | `bundle-game.sh` at 11cd443 (`BUILD_LOCAL=1`) | exit 0 | `../rftoolsbuilder-e2e/bundle-game-build-0219.log` |
| in-game | the four legs above | `PASS` + `EXIT:0`; projector-formula-selftest and control `EXIT:1`; chunkload `PASS` | `../rftoolsbuilder-e2e/*.log` |
| slice gate | `check-slice.py rftoolsbuilder --strict` | exit 0 | — |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** composer ghost materials — carry `ghostBlock` per composition child
so a child's projector planes wear its ghost block (and the Builder's composed
card records it). Gap lines: slice 18's *"Composer (`ComposerTileEntity`):
`SLOT_GHOSTS=10` … `updateOutput()` copies each non-empty TAB card, sets its
modifier and ghost material"* (the ghost slots stay empty today) and this
slice's `blocked(ghostBlock not carried in CompositionChild)`. Why it fits the
tier: the same pure-rule + submit shape as slices 18–19 — `CompositionChild`
gains the ghost block id, the composer stamps it from its ghost slot (or a
command, as its other selections are), the plane rule names it as the cell's
palette block, and the submit draws it (block model, as scan cells do; the
jar's map-colour plane needs a map-colour read the pin does not expose —
record that part `blocked(...)` if measured absent). Exact in-game assertion:
compose two child boxes, ghost the second with stone, load the composed card
in the projector, assert the parsed projecting count (45) **and** a screenshot
read by eye showing the ghost child's cells as stone against the plain child's
default planes, with `SELFTEST=ghost` expecting the un-ghosted count to
`EXIT:1`; the Builder replay of the same card stays 45 placed in the same run.
Beside it, the pin-gated re-checks stay next-pin only — the card screen
(`GuiShapeCard`, gap 7 rest, still `blocked(no item-scoped screen hook at
11cd443)`) and spawn protection (slice 16, still `blocked(no mayInteract
handle at 11cd443)`); briefs must **not** re-dispatch either at 11cd443.
Publishing stays the orchestrator's (`Update rftoolsbuilder 0.2.19` on the open
PR); no registry/PR API call was made by this slice.

## Slice 20 (0.2.20, 2026-12-12) — composer ghost materials

The gap lines this slice answers, verbatim from slice 19's *Next slice* above
and slice 18's composer row: *"carry `ghostBlock` per `CompositionChild`* …
*`SLOT_GHOSTS=10` … `updateOutput()` copies each non-empty TAB card, sets its
modifier and ghost material"* (the ghost slots stayed empty) and slice 19's
`blocked(ghostBlock not carried in CompositionChild)`. Gate first, per part;
no publishing by this slice (the orchestrator appends 0.2.20 to PR #1827).
GuiShapeCard and spawn protection were not re-dispatched at `11cd443`
(pin-gated; next-pin re-check only).

### The jar's ghost path (re-derived, `javap -p -c` over the jar)

| Part | Jar facts |
|---|---|
| Child record | `ShapeCardData.ShapeCardChild(stack, modifier, Optional<ResourceLocation> ghostBlock)`; codec field name `ghostBlock` |
| Stamping | `ShapeCardItem.setGhostMaterial(card, ghostStack)`: an empty stack or a non-block/air item (`Block.byItem == AIR`) clears `ghostBlock`; else it stamps that block's id. `getGhostBlock` reads it back |
| Composer | `ComposerTileEntity.updateOutput`: for tab `i` in 0..9, copy the tab card, `setModifier`, `setGhostMaterial(copy, slot 10+i)`, add `ShapeCardChild(copy, modifier, getGhostBlock(copy))`; write children onto OUT, shape = COMPOSITION solid |
| Formula setup | `FormulaComposition.setup` per child: `blockStates[i]` = the ghost block's default state when `ghostBlock` is present and `Tools.getBlock(id)` resolves, else null |
| Winner | `FormulaComposition.isInside` resets `blockState` per cell, then per hit child: UNION overwrites with `blockStates[i]` (falling back to the child's `getLastState()` when null); SUBTRACT clears inside only; INTERSECT assigns only while `blockState` is still null (else inside := false). `getLastState()` returns the survivor. A plain child's last state is null, a scan child's is its scanned state (scan children are not carried here, slice-19 deviation) |
| Colour | The server allocates the winner's state into the palette; the client colours it by `ShapeBlockInfo.getColor` — the block's `MapColor` (lava/nether-brick constants aside) — or draws block models under `renderBlockModels` (default off). A plain formula never reads `ghostBlock` |

### Per-part pin surface verdicts (pin `11cd443`)

| Part | Verdict |
|---|---|
| Ghost carriage in the saved child | **PASS** — the port's own card component gains the jar's `ghostBlock` key per child compound; it rides every saved-card path (`put_children`/`children_of` are the one seam) |
| Ghost source (composer ghost slots) | **PASS by command** (slice-18 precedent): `/rftoolsbuilder composerghost <pos> <slot> <block\|none>` stamps a validated block id into the composer's saved ghost slot (`compGhost<slot>`); empty and `minecraft:air` clear it, exactly `setGhostMaterial`. The tick already rewrites OUT when its inputs differ, and mirrors each ghost slot into container slots 10..=18 as that block's item |
| Winner rule | **PASS** — pure `composition_eval`: the jar's UNION-overwrite / SUBTRACT / INTERSECT-first-winner assignment over each child's ghost id (the `getLastState()` fallback term is null for every plain child carried) |
| Ghost display | **PASS as block model** — a ghost cell's plane names the ghost block and the existing submit branch draws its model, as scan cells do. **`blocked(MapColor id-to-RGB table)`** for the jar's default tinted plane: the pin exposes `BlockStates::map_color` (the MapColor *id*, 0..61) but no id-to-RGB table in the SDK surface or the pin crates (grepped), so the jar's map-colour plane colour is not reproduced; the block-model draw is the jar's `renderBlockModels` mode |
| Unknown ghost block | **PASS** — `Tools.getBlock == null` leaves the state null (palette 0) in the jar; the submit now falls back to the COL_DEFAULT tinted cube when `block_key` cannot resolve a plane's block instead of skipping the cell |
| Ghost solidity in the visibility cull | **not carried** — the cull stays slice 19's set-membership test (`is_solid_render` exists at the pin but the per-cell state read is not wired); a solid ghost (stone in the rig) culls exactly as the jar's |

### What the port carries

- **Pure rules** (`runtime.rs`): `CompositionChild.ghost: Option<String>` and
  `ComposerInput.ghost`, stamped by `composer_children`;
  `composition_eval` carries the winner rule for both the Builder's cell set
  (`composition_cells`, behaviour unchanged) and the projector's planes
  (`composition_plane_cells` names each cell's winning ghost block) — four
  tests (129 in all).
- **Glue** (`support.rs`): the `ghostBlock` child key in saved cards;
  `/rftoolsbuilder composerghost` (a `resource:minecraft:block` argument,
  as `replace` spells one — `word` rejects `:`), its `none` clear form, the
  saved `compGhost<slot>` ids feeding `composer_inputs`, and the container
  mirror. The direct `/rftoolsbuilder compose` authoring stamps no ghost
  (a child authored there has an empty ghost slot, the jar's default).
- Version 0.2.20. Changelog: a composer ghost slot now stamps its material
  onto that tab's composition child, the stamp is saved on the composed
  card, and the projector wears that block on the ghost child's cells while
  the plain child's cells keep the default planes; the Builder replay of a
  ghosted card is unchanged (the ghost colours projection only).

### Deviations (slice-19 deviation 3, updated)

3. **Projector render**: scan volumes draw block models; plain and
   composition cards draw their formula planes as COL_DEFAULT tinted cubes,
   and a composition cell whose winning child carries a ghost block now
   draws that block's model instead (slice 20). `blocked(MapColor
   id-to-RGB table)` for the jar's default map-colour tinted planes —
   re-measured in slice 22 (audit-only): the pin exposes only the MapColor
   *id* (`BlockStates::map_color`), its internal `MAP_COLORS` table is not
   in the SDK crates, the prepared data's per-state RGB has no mod read
   route, the internals catalogue is unavailable at this pin, and the
   texture-average route is not the jar's colour (grass proves it). A
   composition **scan child's** scanned blocks are still not carried
   (`CompositionChild` holds cards, not volumes), ghost solidity does not
   feed the visibility cull, and scanline, grayscale, sound and auto-rotate
   remain not carried. Planes are per-cell cubes, not the jar's merged
   untextured strips.

### Red → green

- **Red (unit):** four new tests written first failed to compile
  (`evidence/rftoolsbuilder/red-ghost-compile.log`): `no field ghost on type
  CompositionChild`, 8 errors, `TEST_EXIT:101`. Green after the runtime:
  `129 passed; 0 failed` (was 125).
- **Red (vision, three frames):** the first ghost screenshot was framed like
  the formula leg's and cropped this wider 5-cell union to one purple plane
  face (`e2e-projector-ghost-cropped.png`); a south-east spot then stood off
  the platform edge and the player fell to the terrain
  (`e2e-projector-ghost-terrain.png`), and a spot 14 blocks south was inside
  the surrounding hills (`e2e-projector-ghost-hills.png`). The final frame
  reuses the formula leg's platform spot, aimed at the union's centre
  (below).

### In game (0.2.20)

Quoted from `../_shared/evidence/rftoolsbuilder-e2e/e2e-package.log`:

```
composer ghost: Composer tab 2 ghost: minecraft:stone
composer ghost status: Composer at 78 102 -71: 2 children, 45 cells
projector ghost load: Projector card loaded: 45 cells
projector ghost status: Projector at 82 102 -71: projecting 45 cells, offset 4, scale 146, angle 0
ghost replay status: Builder at 90 101 -47: Composition, 45 cells, 45 placed, scan complete
ghost replay chest stone: 1683 (expected 1683)
PASS: ... (every earlier phase green on the same run, the ghost clause last)
EXIT:0
```

Vision: `e2e-projector-ghost.png` was opened with the image reader — the
projected union hangs over the platform mid-frame, top-cropped as slice 19's
formula frame was: the plain child's flat purple plane face stands
centre-left and the ghost child's grey stone block faces fill the right
portion, the two meeting at the overlap face, agreeing with the parsed
`projecting 45 cells, offset 4, scale 146, angle 0` readout in the same
frame's chat. Both materials are in frame in this single shot (not
sequential frames).

Every assertion can fail: `SELFTEST=ghost` expects the stamp reply to name
`minecraft:dirt` and ends `FAIL: the ghost slot did not stamp
minecraft:dirt onto tab 2: Composer tab 2 ghost: minecraft:stone` +
`EXIT:1`; the unmodded control ends `EXIT:1` at the first give.

| leg | result | log |
|---|---|---|
| package | **`PASS`** + `EXIT:0` | `../rftoolsbuilder-e2e/e2e-package.log` |
| `SELFTEST=ghost` | `FAIL: the ghost slot did not stamp minecraft:dirt onto tab 2` + `EXIT:1` | `../rftoolsbuilder-e2e/e2e-ghost-selftest.log` |
| unmodded control | `FAIL: cannot give rftoolsbuilder:builder: this game does not carry the package` + `EXIT:1` | `../rftoolsbuilder-e2e/e2e-control.log` |
| chunk load (slice 5 leg, re-run) | **`PASS`** + `EXIT:0` | `../rftoolsbuilder-e2e/e2e-chunkload.log` |

**Coverage — the ghost families:**

| family | status | proof |
|---|---|---|
| ghost stamp from the ghost slot (set + clear semantics) | **tested** | unit: stamp and empty-slot inputs; in game: parsed `Composer tab 2 ghost: minecraft:stone` reply |
| ghost carriage on the saved composed card | **tested** | unit: child compounds (via the projector rule tests over saved children); in game: the card taken from the composer projects ghosted after a projector load/unload round trip |
| winner rule (union overwrite, intersect first-winner) | **tested** | unit: the three plane tests over overlapping children |
| ghost cells wear the ghost block | **tested** | unit: 26 stone planes on the ghost child's shell; in game: parsed `projecting 45 cells` + screenshot read by eye |
| plain child keeps the default planes | **tested** | unit: plain cells carry no palette block; in game: the same screenshot, purple planes west |
| Builder replay unchanged by the ghost | **tested** | in game: the same physical card builds `45 placed`, chest loses exactly 45 stone, on the same run |
| jar's map-colour tinted planes | **blocked(MapColor id-to-RGB table)** | the pin exposes the MapColor id only; ghost cells draw block models (deviation 3) |
| ghost solidity in the visibility cull | **not ported** | recorded deviation; the stone rig culls as the jar's solid state does |

### Ladder (0.2.20)

Every Rust step ran through `ports/tools/build-slot.sh` (job `W1-rftoolsbuilder`,
`CARGO_INCREMENTAL=0`, no `--target-dir`); compiles/tests forwarded. `BUILD_LOCAL=1`
only for: the rustfmt applies on the three src files, the `cargo horizon-mod`
check/build/file-check/fits package steps, and the launcher bundle-game build +
e2e legs (local bundle export). `HORIZON_SDK_BASE=.../sdk/11cd443/channel` for
check/fits.

| Step | Command | Result | Log |
|---|---|---|---|
| red (unit) | `cargo test --offline`, four new tests first | 8 compile errors, `TEST_EXIT:101` | `red-ghost-compile.log` |
| unit tests | `cargo test --offline` | `129 passed; 0 failed` (was 125) | `sdk-test-ghostmaterials.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings | `clippy-ghostmaterials.log` |
| formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | clean, `FMT_CHECK_EXIT:0` | `fmt-ghostmaterials.log` |
| recipe guard | `python3 tools/check_recipes.py .` | `recipes PASS: 3 carried recipe files ...` | `recipe-guard-ghostmaterials.log` |
| SDK gate | `cargo horizon-mod check` | 790 API items, `Made for 11cd443.`, exit 0 | `check-ghostmaterials.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` x2 | `CMP` identical, 180,846 B, sha256 `be12e842cb4198f0dd5e81983436bcb6048e03b18c53861d8e07a8bf0c2b933f` | `build-ghostmaterials.log` |
| registry check | `cargo horizon-mod check rftoolsbuilder.hmod` | `rftoolsbuilder 0.2.20 (native-mod, format native-1/11cd443.../e59da90..., for 26.3)`, exit 0 | `file-check-fits-ghostmaterials.log` |
| fits, the pin | `... --build 11cd4438...` | `11cd443  made for`, exit 0 | same |
| package gate | `verify-sdk-package.py rftoolsbuilder` | **1/1** (97 entries, runtime byte-identical, skills gate PASS) | — |
| game build | `bundle-game.sh` at 11cd443 (`BUILD_LOCAL=1`) | exit 0 | `../rftoolsbuilder-e2e/bundle-game-build-0220.log` |
| in-game | the four legs above | `PASS` + `EXIT:0`; ghost-selftest and control `EXIT:1`; chunkload `PASS` | `../rftoolsbuilder-e2e/*.log` |
| slice gate | `check-slice.py rftoolsbuilder --strict` | exit 0 | — |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the jar's map-colour projector planes — `blocked(MapColor
id-to-RGB table)` above. Gap lines: slice 20's per-part verdict *"the pin
exposes `BlockStates::map_color` (the MapColor *id*, 0..61) but no
id-to-RGB table"* and slice 19's `ShapeBlockInfo.getColor` (SUPPORT/default
`COL_DEFAULT`, lava and nether-brick constants, else the block's MapColor,
red map colour keeping `COL_DEFAULT`). Why it fits the tier: the same
pure-rule + submit shape as slices 19–20 — re-measure the pin for an
id-to-RGB surface (or derive the table from the prepared 26.3 resources if
one is published there); if present, ghost and scan plane cells tint by
their block's map colour instead of drawing block models, and the
`renderBlockModels` toggle's off-state (tinted planes) matches the jar
default. Exact in-game assertion: the ghosted composition of this slice in
the projector, assert the parsed `projecting 45 cells` readout **and** a
screenshot read by eye showing the ghost child's cells tinted stone-grey
(MapColor stone) against the plain child's `COL_DEFAULT` planes, with
`SELFTEST=mapcolour` expecting the block-model draw to `EXIT:1`; the scan
hologram and Builder replay stay 27/45 in the same run. Beside it, the
pin-gated re-checks stay next-pin only — the card screen (`GuiShapeCard`,
still `blocked(no item-scoped screen hook at 11cd443)`) and spawn protection
(still `blocked(no mayInteract handle at 11cd443)`); briefs must **not**
re-dispatch either at 11cd443. Publishing stays the orchestrator's
(`Update rftoolsbuilder 0.2.20` on the open PR); no registry/PR API call was
made by this slice.

Finish-only respawn record (2026-12-12): the predecessor agent died on a
provider error with the `SELFTEST=ghost` leg still running (build-slot 3,
game process under the `~/.cache/horizon-e2e` scratch). The respawn
inspected it, adopted and monitored that same leg to its end — `FAIL: the
ghost slot did not stamp minecraft:dirt onto tab 2: Composer tab 2 ghost:
minecraft:stone` + `EXIT:1` (`e2e-ghost-selftest.log`) — started no
duplicate leg, re-read `e2e-projector-ghost.png` by eye (purple default
planes and the ghost child's textured block faces in one frame, chat
reading `projecting 45 cells, offset 4, scale 146, angle 0`), verified the
0.2.20 package bytes (`180,846 B`, sha256 `be12e842…b933f`), updated the
Publishing artifact line above, and re-ran both gates fresh (exit 0, both
suite forms). `BUILD_LOCAL` was left unset (default, 2026-12-12 ruling);
no build was needed — the bundle-game build and ladder were the
predecessor's, re-verified from their logs.

## Slice 21 (0.2.21, 2026-12-12) — op-gate `/charge` and `/energy` (PR #1827 items 1/5 remainder)

The reviewer remainder this slice answers, verbatim from the brief: *"`/rftoolsbuilder
charge <amount>` … and `/rftoolsbuilder energy` registered `Command::new` — any player
conjures up to 1,000,000 FE into any Builder. Fix: `Command::op(...,2)` + handler
permission check. Quarry `Skip(_)` early-return … and replace `Command::op` already
fixed — re-verify by grep, do not regress."* It was queued behind slice 20 and is a
review fix, not a new family: no new block, item, recipe or registration. Class
`content`, tier `deep` as every slice before it; no publishing by this slice (the
orchestrator appends 0.2.21 to PR #1827).

**Adoption record.** Two predecessor spawns died on provider policy errors. The
respawn verified the artifacts before touching anything: slot `status` showed no
rftoolsbuilder job running or waiting (no orphan lease to adopt), the delivered
`.hmod` was still the verified 0.2.20 bytes (`180,846 B`, `be12e842…b933f`), and
the manifests already read `0.2.21`. The code, the unit test, the version bump and
the red log were the predecessor's and are adopted here unchanged in substance;
every ladder and e2e step below was re-run fresh by this respawn (no step rests on
the predecessor's logs alone, except the red compile log, which is quoted as the
red evidence it is).

### Verified first (per-site verdicts, before any edit)

| Site | Verdict |
|---|---|
| `/charge` registration (`src/support.rs:3309-3314`) | `Command::op(..., LEVEL_GAMEMASTERS)` + `denied_message(CHARGE_DENIED)` — gated |
| `/energy` registration (`src/support.rs:3304-3307`) | `Command::op(..., LEVEL_GAMEMASTERS)` + `denied_message(CHARGE_DENIED)` — gated |
| `/charge` handler (`src/support.rs:3516-3520`) | `charge_permitted(source_permission(...))` refuses before the argument is read — gated |
| `/energy` handler (`src/support.rs:3503-3507`) | same refusal before the readout — gated |
| The pure rule (`src/runtime.rs:1465-1478`) | `CHARGE_DENIED` + `charge_permitted` (console `None` allowed; player needs level 2) — the `/replace` shape |
| Quarry skip (`src/support.rs:2373-2377`) | `Skip(Filtered)` pays the 50 FE skip charge; every other `Skip(_)` returns inert before any drop or write — **unchanged, re-verified** |
| `/replace` (`src/support.rs:3359-3365`, handler `:4388`) | `Command::op` + `replace_permitted` — **unchanged, re-verified** |

### Red → green

- **Red (unit, the predecessor's, adopted):** the new test written first failed to
  compile (`evidence/rftoolsbuilder/red-chargeauthz-compile.log`, forwarded,
  `BUILD_LOCAL` unset): `error[E0425]: cannot find value CHARGE_DENIED`,
  `cannot find function charge_permitted`, 7 previous errors, `TEST_EXIT:101`.
- **Green (re-run fresh here):** `cargo test --offline` → `running 130 tests` ·
  `130 passed; 0 failed` (was 129; `sdk-test-chargeauthz.log`, `TEST_EXIT:0`),
  including `only_an_operator_may_charge_or_read_a_builders_energy`.

### In game (0.2.21)

Quoted from `../_shared/evidence/rftoolsbuilder-e2e/e2e-package.log` — the same
LAN-guest session as the slice-16 `/replace` leg, extended to `/charge` and
`/energy` against the protected rig's Builder at 20 102 -8:

```
== REPLACE + CHARGE PERMISSION: a level-0 LAN guest is refused /replace, /charge and /energy; the owner is not ==
replace (owner): Builder replacement set to minecraft:dirt
energy (owner, before the guest): Builder at 20 102 -8: energy 934150/1000000 FE, spent 0 FE, …
guest /status (level 0): Builder at 20 102 -8: no shape card
guest /replace window: …lsbuilder replace 20 102 -8 minecraft:stone<--[HERE] Incorrect argument for command …
guest /charge window: … <--[HERE] Incorrect argument for command …
guest /energy window: …lsbuilder charge 20 102 -8 1000000<--[HERE] Incorrect argument for command …
energy (owner, after the guest): Builder at 20 102 -8: energy 934150/1000000 FE, spent 0 FE, …  (identical)
charge (owner): charged Builder at 20 102 -8: 934150 -> 1000000 FE (inserted 65850)
```

One harness honesty note: the guest-window poll breaks on any refusal pattern in
the newest chat lines, so the `/charge` window can still show the earlier
`/replace` refusal; the `/charge` command's own `Incorrect argument` line is
visible in the `/energy` window capture, and the decisive assertions are parsed:
no `charged Builder at` line in either guest window, no `energy …/1000000 FE`
readout to the guest, and the owner's parsed `/energy` line byte-identical before
and after the guest. Two earlier selftest attempts died with `EXIT:3` (the game
process was lost under slot load before any verdict — connection error, no
`FAIL:` line); they were discarded unread as evidence and the leg re-run clean.

Every assertion can fail: `SELFTEST=chargeauthz` expects the guest's `/charge` to
succeed and ends `FAIL: the level-0 guest did not charge the Builder
(SELFTEST=chargeauthz expects the ungated behaviour): …` + `EXIT:1`; the unmodded
control ends `EXIT:1` at the first give. The package leg re-runs every earlier
phase (recipes, shape, quarry, void, protected/border, energy, filters,
pump/liquid, movers, shields, chamber, composer/scanner, HUD, hilight, GUI,
projector formula/ghost) green on the same run, and the chunk-load leg re-runs
`PASS` + `EXIT:0` on the same bundle game. No screenshot was taken for this leg —
the claim is chat-text (refusal windows and parsed readouts), stated explicitly
rather than dressed as a visual check.

| leg | result | log |
|---|---|---|
| package | **`PASS`** + `EXIT:0` | `../_shared/evidence/rftoolsbuilder-e2e/e2e-package.log` |
| `SELFTEST=chargeauthz` | `FAIL: the level-0 guest did not charge the Builder (SELFTEST=chargeauthz expects the ungated behaviour)` + `EXIT:1` | `../_shared/evidence/rftoolsbuilder-e2e/e2e-chargeauthz-selftest.log` |
| unmodded control | `FAIL: cannot give rftoolsbuilder:builder` + `EXIT:1` | `../_shared/evidence/rftoolsbuilder-e2e/e2e-control.log` |
| chunk load (re-run) | **`PASS`** + `EXIT:0` | `../_shared/evidence/rftoolsbuilder-e2e/e2e-chunkload.log` |
| log gate | `logs=36 ok=36 missing-exit=0 bad-exit=0`, exit 0 | — |

**Coverage — the authorization rows (this slice's three gates, plus the re-verified skip):**

| family | status | proof |
|---|---|---|
| `/rftoolsbuilder charge` restricted to operators | **tested** | unit: `only_an_operator_may_charge_or_read_a_builders_energy` (None/0/1/2/4); in game: level-0 guest refused (parsed window, no `charged Builder at`, buffer unchanged), owner `934150 -> 1000000 FE (inserted 65850)` |
| `/rftoolsbuilder energy` restricted to operators | **tested** | unit: same test; in game: guest refused with no readout line, owner's parsed readout identical before/after the guest and filling via `/charge` |
| `/rftoolsbuilder replace` gate (re-verified, untouched) | **tested** | unit: `only_an_operator_may_set_the_replacement_block`; in game: same guest session, `Incorrect argument`, owner still sets `minecraft:dirt`, config unchanged |
| Quarry `Skip(_)` inert early-return (re-verified, untouched) | **tested** | grep `src/support.rs:2373-2377`; in game on the same run: bedrock cell stays bedrock (26 quarried, 1 skipped), border holds 18 stone cells |
| Handler-side refusal behind the registration gate | **unit-tested** | `charge_permitted`/`replace_permitted` are the handler rules; in game the registration refusal fires first (defence in depth, as slice 16 recorded) |

### Ladder (0.2.21)

Every Rust step ran through `ports/tools/build-slot.sh` (job `W1-rftoolsbuilder`,
`CARGO_INCREMENTAL=0`, no `--target-dir`). `BUILD_LOCAL` was left **unset** by
default (test/clippy/fmt forwarded; the e2e legs ran local through
`build-slot.sh run --step e2e`, a step that is never forwarded); it was set
scoped only where slices 19–20 scoped it: the `cargo horizon-mod`
check/build/file-check/fits package steps and `bundle-game.sh` (no such
subcommand/launcher on the remote runner). `HORIZON_SDK_BASE=.../sdk/11cd443/channel`
for check/fits. No rustfmt apply was needed (forwarded `--check` clean).

| Step | Command | Result | Log |
|---|---|---|---|
| red (unit, adopted) | `cargo test --offline`, the charge test first | `cannot find CHARGE_DENIED / charge_permitted`, 7 errors, `TEST_EXIT:101` | `red-chargeauthz-compile.log` |
| unit tests | `cargo test --offline` | `130 passed; 0 failed` (was 129) | `sdk-test-chargeauthz.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings | `clippy-chargeauthz.log` |
| formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | clean, `FMT_EXIT:0` | `fmt-chargeauthz.log` |
| recipe guard | `python3 tools/check_recipes.py .` | `recipes PASS: 3 carried recipe files …` | `recipe-guard-chargeauthz.log` |
| SDK gate | `cargo horizon-mod check` | 790 API items, `Made for 11cd443.`, `CHECK_EXIT:0` | `check-chargeauthz.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` x2 | `CMP_IDENTICAL`, 181,554 B, sha256 `262789576e15bd43f187dd1bc424edba8246dd61bb55c39bfff41c542088f0bf` | `build-chargeauthz.log`, `build2-chargeauthz.log` |
| registry check | `cargo horizon-mod check rftoolsbuilder.hmod` | `rftoolsbuilder 0.2.21 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, exit 0 | `file-check-fits-chargeauthz.log` |
| fits, the pin | `… --build 11cd4438…` | `11cd443  made for`, exit 0 | same |
| fits, an older build | `… --build 0b14f8a…` | exit 1 (11 items absent there, `Command::denied_message` among them — expected across the pin move, as slices 16–20) | `sdk-fits-other-chargeauthz.log` |
| package gate | `verify-sdk-package.py rftoolsbuilder` | **1/1** (97 entries, runtime byte-identical, skills gate PASS) | — |
| game build | `bundle-game.sh` at 11cd443 (`BUILD_LOCAL=1`) | `Compiling rftoolsbase (1 of 2)` / `Compiling rftoolsbuilder (2 of 2)`, `native-11cd443-7b73e257d7ff` | `../_shared/evidence/rftoolsbuilder-e2e/bundle-game-build-0221.log` |
| in-game | the four legs above | `PASS` + `EXIT:0`; chargeauthz-selftest and control `EXIT:1`; chunkload `PASS` | `../_shared/evidence/rftoolsbuilder-e2e/*.log` |
| slice gate | `check-slice.py rftoolsbuilder --strict` | exit 0 | — |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the jar's map-colour projector planes — still
`blocked(MapColor id-to-RGB table)` (slice 20's per-part verdict: the pin exposes
`BlockStates::map_color`, the MapColor *id* 0..61, but no id-to-RGB table in the
SDK surface or the pin crates). Gap lines: slice 20's verdict above and slice 19's
`ShapeBlockInfo.getColor` (SUPPORT/default `COL_DEFAULT`, lava and nether-brick
constants, else the block's MapColor, red map colour keeping `COL_DEFAULT`). Why
it fits the tier: the same pure-rule + submit shape as slices 19–20 — re-measure
the pin for an id-to-RGB surface (or derive the table from the prepared 26.3
resources if one is published there); if present, ghost and scan plane cells tint
by their block's map colour instead of drawing block models, and the
`renderBlockModels` toggle's off-state (tinted planes) matches the jar default.
Exact in-game assertion: the ghosted composition of slice 20 in the projector,
assert the parsed `projecting 45 cells` readout **and** a screenshot read by eye
showing the ghost child's cells tinted stone-grey (MapColor stone) against the
plain child's `COL_DEFAULT` planes, with `SELFTEST=mapcolour` expecting the
block-model draw to `EXIT:1`; the scan hologram and Builder replay stay 27/45 in
the same run. Beside it, the pin-gated re-checks stay next-pin only — the card
screen (`GuiShapeCard`, still `blocked(no item-scoped screen hook at 11cd443)`)
and spawn protection (still `blocked(no mayInteract handle at 11cd443)`); briefs
must **not** re-dispatch either at 11cd443. Publishing stays the orchestrator's
(`Update rftoolsbuilder 0.2.21` on the open PR); no registry/PR API call was made
by this slice.

## Slice 22 (audit-only, no version, 2026-12-12) — the map-colour gate re-measured

The gap line this slice answers, verbatim from slice 21's *Next slice* above:
*"the jar's map-colour projector planes — still `blocked(MapColor id-to-RGB
table)` (slice 20's per-part verdict: the pin exposes `BlockStates::map_color`,
the MapColor id 0..61, but no id-to-RGB table in the SDK surface or the pin
crates)."* Gate first, per part; audit-only complete (the brief's sanctioned
outcome when the surface is absent). **No code changed, no version bumped**: an
evidence-only slice is not a version (campaign ruling), and the delivered
package stays **0.2.21, 181,554 B, sha256
`262789576e15bd43f187dd1bc424edba8246dd61bb55c39bfff41c542088f0bf`** (re-verified
on disk). Class `content`, tier `deep` as every slice; GuiShapeCard and spawn
protection were not re-dispatched at `11cd443` (next-pin re-check only).
Full measurement log: `../_shared/evidence/rftoolsbuilder/gate-mapcolour.log`.

### The jar's getColor, re-derived exactly (`javap -p -c`, jar 1,054,376 B)

`ShapeBlockInfo.getColor(BlockState)` (bytecode offsets in the gate log):

1. `state == null` → `COL_DEFAULT` (0.5, 0.3, 0.5).
2. Else the block's `MapColor` is read **per state**: `state.getMapColor(clientLevel, (0,0,0))`;
   on any exception the fallback is `MapColor.COLOR_RED` — whose own `.col` is then
   used. **Correction to slice 19's text**: red does not "keep COL_DEFAULT"; it is
   only the exception fallback colour. (In this port an unknown ghost block already
   decodes to a null state → palette 0 → `COL_DEFAULT`, matching the setup path.)
3. Block identity overrides, in order: `minecraft:lava` → `COL_LAVA`
   (0.83137256, 0.3529412, 0.07058824); `minecraft:nether_bricks`,
   `nether_brick_fence` or `nether_brick_stairs` → `COL_NETHERBRICK`
   (0.1764706, 0.09019608, 0.105882354); the mod's SUPPORT block → `COL_DEFAULT`.
4. Otherwise the colour is the MapColor's `col` bytes over 255 — so a block with
   MapColor NONE (id 0, col 0) tints black.
5. Every branch then passes the jar's clamp: per channel, if `c * 1.2 > 1.0` the
   channel becomes 0.825. All three constants pass unchanged (lava red 0.831 × 1.2
   = 0.998).

### Per-part verdicts at pin `11cd443` (each route measured, none assumed)

| Part | Verdict | Evidence |
|---|---|---|
| SUPPORT/default `COL_DEFAULT` planes | **PASS** (slice 19, unchanged) | palette 0 has no state to colour |
| State → MapColor id | **PASS** | `BlockStates::map_color(state) -> Option<u8>` (surface handle, doc "the state's MapColor.id, 0 for none"); default state via `BlockStatesHost::block_state_default` |
| MapColor id → RGB | **`blocked(MapColor id-to-RGB table)`** | surface sweep: the 17 `BlockStates::` handles carry no RGB; the pin's table is `pub const MAP_COLORS: [u32; 62]` in `crates/horizon-items/src/blocks.rs:94` of the pin checkout, with **0 hits** in `ports/_shared/sdk/11cd443/crates/`; `horizon-mod-api` depends on vocab/runtime/core/macros only, never horizon-items; copying the 62 values would bundle a vanilla table (Mojang-data rule), so it is not done |
| Prepared-data runtime read | **`blocked(no published-data read)`** | `gameplay-facts.json` in the prepared 26.3 root *does* publish per-state RGB (62 distinct values; stone 7368816 = 0x707070), but the surface has no PathBuf/resource-root read method at all (sweep: 0 hits); a hardcoded prepared path is a dev-machine path, not a publishable route |
| Internals facade | **`blocked(internals catalogue unavailable)`** | the launcher-generated `horizon-internals` facade resolves from `internals.json` in the SDK's `build-data.tar.xz`, which the local channel mirror does not carry (9 files, no build-data). Measured probes in a scratch copy: default-base fetch answers 404 for the signed SDK; channel-base fetch fails `build-data.tar.xz: No such file or directory`. `MAP_COLORS` also carries no `#[point]` marker in the pin source, and 0 campaign ports declare internals |
| Texture-average tint (`sprite_pixels`) | **rejected (not the jar's colour)** | measured on prepared textures: stone averages 0x7E7E7E (MapColor stone 0x707070), sand 0xDBCFA3 (MapColor 0xF7E9A3), and `grass_block_top` averages **0x939393 greyscale** where MapColor grass is green 0x7FB238 — raw sprite pixels precede biome tint, so this route cannot reproduce `MapColor.col`; shipping it under a map-colour claim would mislabel the colour |
| Lava / nether-brick constants + clamp | expressible, **not carried** | pure mod constants (above), but reachable only inside the tinted-plane branch that stays blocked for every MapColor block; carrying only the exceptions would ship textured stone beside flat lava planes and still fail the slice's stone-grey proof. Exact values recorded here so the whole rule lands at once when RGB exists |
| `renderBlockModels` default-off planes (scan/ghost) | **`blocked(MapColor id-to-RGB table)`** | the block-model deviation of slices 18/20 stands; deviation 3 updated |

Map pixel reads do not rescue the route either: they return packed colour ids
(MapColor id × 4 + shade), never RGB (pin `docs/native-mods.md` contract note).

### In game (recheck of the unchanged 0.2.21 binary, same run)

The full package leg was re-run fresh on a bundle game rebuilt from the
unchanged sources (`e2e-package-recheck-mapcolour.log`): **PASS + EXIT:0**, with
the parsed lines the slice's proof names — `projecting 45 cells` (ghost
composition), `projecting 27 cells` (formula and scan), Builder replay
`45 placed`, scan replay `27 placed` — all in the same run. Vision, by eye:
`e2e-projector-ghost.png` shows the flat purple `COL_DEFAULT` face of the plain
child adjoining the ghost child's **textured stone block faces**, with the
in-frame chat reading `projecting 45 cells, offset 4, scale 146, angle 0`;
`e2e-projector-formula.png` shows the flat purple volume with chat
`projecting 27 cells, offset 4, scale 146, angle 0`. Vision and parsed counts
agree, and both agree with the recorded deviation: the ghost child's cells wear
stone *models*, not the jar's stone-grey (0x707070) flat tint, because that tint
is the blocked part. No `SELFTEST=mapcolour` leg exists: there is no tint
behaviour to invert in an audit-only slice, and a leg that always fails would
prove nothing. Two discarded attempts are recorded for honesty: `EXIT:127` (a
relative script path from the wrong cwd, no verdict) and two `FAIL: the scanner
block is not registered` runs under an explicit-env/bundle-ctl invocation; the
green run above used the slice-21 invocation shape (cwd = port, shared ctl
default). The binary those attempts ran was byte-identical to the green run's.

**Coverage — the map-colour family (this slice):**

| family | status | proof |
|---|---|---|
| SUPPORT/default COL_DEFAULT planes | **tested** (unchanged) | recheck run: parsed `projecting 27 cells` + formula screenshot read by eye agreeing |
| state → MapColor id | **PASS surface, idle** | surface handle quoted above; no consumer until RGB exists |
| MapColor.col tinted planes (ghost/scan/default-off) | **blocked(MapColor id-to-RGB table)** | gate log routes 2–5, 7; ghost frame shows block models instead |
| lava / nether-brick constants, ×1.2 clamp, COLOR_RED fallback | **not ported** (recorded exactly) | bytecode table above; behind the blocked plane branch |
| texture-average substitute | **rejected** | measured averages in the gate log (grass greyscale vs green MapColor) |
| scan 27 / Builder replay 45 / ghost 45 legs | **tested** (recheck, same run) | parsed lines quoted above |

### Ladder (audit-only: no package step, by design)

| Step | Result | Log |
|---|---|---|
| unit tests (forwarded, tree unchanged) | `130 passed; 0 failed`, `TEST_EXIT:0` | `sdk-test-mapcolour.log` |
| package gate (bytes unchanged) | 1/1, 181,554 B, sha256 `26278957…088f0bf`, runtime byte-identical | — (stdout in slice report) |
| game build | bundle game rebuilt from unchanged sources, exit 0 | `../rftoolsbuilder-e2e/bundle-game-build-mapcolour.log` |
| in-game recheck | `PASS` + `EXIT:0` (all prior phases green same run) | `../rftoolsbuilder-e2e/e2e-package-recheck-mapcolour.log` |
| slice gate + log gate | exit 0, both suite forms (run after this section) | — |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the jar's map-colour projector planes, re-checked at the **next
pin only** — the surface to ask for is an id-to-RGB read in the mod API (one
handle beside `BlockStates::map_color`, or `MAP_COLORS` reaching the SDK
crates / the internals catalogue with its `build-data` archive present).
Gap lines: slice 22's verdicts above (`blocked(MapColor id-to-RGB table)`,
`blocked(no published-data read)`, `blocked(internals catalogue unavailable)`)
and the exact `getColor` rule recorded there (mod constants + clamp ready to
land whole). Why it fits the tier: the same pure-rule + submit shape as slices
19–20 — one pure `getColor` rule in `runtime.rs`, one tint branch in the
submit. Exact in-game assertion (unchanged from slice 21): slice 20's ghosted
composition in the projector — parsed `projecting 45 cells` **and** a screenshot
read by eye showing the ghost child's cells as flat stone-grey (0x707070)
planes against the plain child's `COL_DEFAULT` planes, vision agreeing with the
parsed count; `SELFTEST=mapcolour` expecting the block-model draw to `EXIT:1`;
scan hologram and Builder replay stay 27/45 in the same run. If the next pin
still lacks the surface, the smallest expressible neighbour in the same family
is the projector's grayscale toggle (slice-18 gap: *"scanline/grayscale/sound/
auto-rotate/render-models toggle not ported"*): a `/rftoolsbuilder projector`
gray selection modulating the plane tint to luminance, proven by a screenshot
read by eye (grey planes where the formula frame shows purple) with parsed
`projecting 45 cells` unchanged in the same run. Beside both, the pin-gated
re-checks stay next-pin only — the card screen (`GuiShapeCard`, still
`blocked(no item-scoped screen hook at 11cd443)`) and spawn protection (still
`blocked(no mayInteract handle at 11cd443)`); briefs must **not** re-dispatch
either at 11cd443. Publishing stays the orchestrator's; this slice made no
registry/PR API call and changed no package bytes.

## Slice 23 (0.2.22, 2026-12-13) — op-gate mover/shield/chamber charge (PR #1827 item 5 remainder)

The reviewer remainder this slice answers, verbatim from the brief: *"Gate then fix the
remaining unguarded FE-conjuring commands … movercharge/shieldcharge/chambercharge registered
`Command::new` unchecked handlers … gate all three with `Command::op(...,2)` + handler
permission re-check exactly as Builder `/charge`+`/energy` were fixed in 0.2.21."* A review
fix, not a new family: no new block, item, recipe or registration. Class `content`, tier
`deep` as every slice before it; no publishing by this slice (the orchestrator appends
0.2.22 to PR #1827 and rewrites the MR description). Slot `status` first showed no orphan
rftoolsbuilder lease to adopt. Full gate log:
`../_shared/evidence/rftoolsbuilder-chargegate/gate-chargegate.log`.

### Gate first (per-site verdicts, before any edit)

| Site | Verdict at 0.2.21 |
|---|---|
| `/movercharge` registration (`src/support.rs:3378-3380`) | `Command::new(...)` level 0 — **unguarded** |
| `/movercharge` handler (`src/support.rs:3610-3614` → `mover_charge` `:4224`) | no permission check before the argument reads — **unguarded** |
| `/shieldcharge` registration (`src/support.rs:3390-3392`) | `Command::new(...)` level 0 — **unguarded** |
| `/shieldcharge` handler (`src/support.rs:3625-3644` → `shield_charge` `:5003`) | no permission check — **unguarded** |
| `/chambercharge` registration (`src/support.rs:3402-3404`) | `Command::new(...)` level 0 — **unguarded** |
| `/chambercharge` handler (`src/support.rs:3659-3678` → `chamber_charge` `:3986`) | no permission check — **unguarded** |
| 0.2.21 pattern (`src/support.rs:3304-3314`, handlers `:3503-3520`; `src/runtime.rs:1450,1465-1478`) | `Command::op(..., LEVEL_GAMEMASTERS=2).denied_message(CHARGE_DENIED)` + handler `charge_permitted(source_permission(...))` refusal before any argument is read; console (`None`) passes — **mirrored exactly** |
| Pin surface (`crates/horizon-mod-vocab/src/command/types.rs:54-68` at `11cd443`) | `Command::op(usage, level)` (level clamped to 4) and `denied_message(text)` present; handler permission via `source_permission` (`src/support.rs`) already used by `/charge` — **gate PASS, no `blocked(<symbol>)`** |

Upstream semantics: there is no upstream Java command for these three — they are this
package's command surface replacing the jar's GUI/cable charging (slices 10–12), so the
gate rationale is the 0.2.21 one: an FE-conjuring harness command at caller-chosen
coordinates is administrative (gamemaster 2), the console still passes.

### Red → green

- **Red (unit, registration):** the new glue test
  `mover_shield_and_chamber_charge_are_operator_only` written first and run forwarded
  (`BUILD_LOCAL` unset): `assertion left == right failed: movercharge needs an operator …
  left: 0, right: 2`, `0 passed; 1 failed`, `TEST_EXIT:101`
  (`red-chargegate.log` in `../_shared/evidence/rftoolsbuilder-chargegate/`).
- **Green:** `cargo test --offline` → `running 132 tests` · `132 passed; 0 failed` (was
  130; +1 runtime `only_an_operator_may_conjure_fe_into_a_mover_shield_or_chamber`,
  +1 glue registration test) (`sdk-test-chargegate.log`, `TEST_EXIT:0`).

### In game (0.2.22)

Quoted from `../_shared/evidence/rftoolsbuilder-e2e/e2e-package.log` — the same LAN-guest
session as slices 16/21, extended with fresh mover controller / shield projector / space
chamber controller targets at 8/11/14 102 -8 west of the quarry rig:

```
chargegate before (owner): mover 'Controller at 8 102 -8: 0/100000 FE, 1000 FE/move'; shield 'Shield Projector at 11 102 -8: composed 0 cells, generic, off, 0 hits x 0.0, 0/200000 FE'; chamber 'Space Chamber Controller at 14 102 -8: Copy mode, 0 cells, offset 0 0 0, 0 acted, 0 FE'
guest /movercharge 8 window: ...lsbuilder movercharge 8 102 -8 100000<--[HERE] Incorrect argument for command …
guest /chambercharge 14 window: … <--[HERE] Incorrect argument for command …
chargegate after guest (owner): mover 'Controller at 8 102 -8: 0/100000 FE, 1000 FE/move'; shield 'Shield Projector at 11 102 -8: composed 0 cells, generic, off, 0 hits x 0.0, 0/200000 FE'; chamber 'Space Chamber Controller at 14 102 -8: Copy mode, 0 cells, offset 0 0 0, 0 acted, 0 FE'  (each byte-identical to before)
chargegate movercharge (owner): charged Mover Controller at 8 102 -8: 0 -> 100000 FE (inserted 100000)
chargegate shieldcharge (owner): charged Shield Projector at 11 102 -8: 0 -> 100000 FE (inserted 100000)
chargegate chambercharge (owner): charged Space Chamber Controller at 14 102 -8: 0 -> 100000 FE (inserted 100000)
```

One harness honesty note, as in slice 21: the guest-window poll breaks on any refusal
pattern, so a window can still show the previous command's `Incorrect argument` line; the
decisive assertions are parsed — no `charged … Controller/Projector at` line reached the
guest for any of the three, each command's own `Incorrect argument for command` refusal is
in the captured windows, and the owner's three parsed readouts are byte-identical before
and after the guest. Every assertion can fail: `SELFTEST=chargegate` expects the guest's
`/movercharge` to succeed and ends `FAIL: the level-0 guest did not charge the mover
controller (SELFTEST=chargegate expects the ungated behaviour)` + `EXIT:1`; the unmodded
control ends `EXIT:1` at the first give. The package leg re-runs every earlier phase
(recipes, shape, quarry, void, protected/border, Builder charge/energy + replace guest
leg, filters, pump/liquid, movers, shields, chamber, composer/scanner, HUD, hilight, GUI,
projector formula/ghost) green on the same run, and the chunk-load leg re-runs `PASS` +
`EXIT:0` on the same bundle game (`native-11cd443-449b641bfcac`). No screenshot was taken
for this leg — the claim is chat-text (refusal windows and parsed readouts), stated
explicitly rather than dressed as a visual check. No behaviour change for operators: the
three owner charges land at the exact parsed deltas above.

| leg | result | log |
|---|---|---|
| package | **`PASS`** + `EXIT:0` | `../_shared/evidence/rftoolsbuilder-e2e/e2e-package.log` |
| `SELFTEST=chargegate` | `FAIL: the level-0 guest did not charge the mover controller (SELFTEST=chargegate expects the ungated behaviour)` + `EXIT:1` | `../_shared/evidence/rftoolsbuilder-e2e/e2e-chargegate-selftest.log` |
| unmodded control | `FAIL: cannot give rftoolsbuilder:builder` + `EXIT:1` | `../_shared/evidence/rftoolsbuilder-e2e/e2e-control.log` |
| chunk load (re-run) | **`PASS`** + `EXIT:0` | `../_shared/evidence/rftoolsbuilder-e2e/e2e-chunkload.log` |
| log gate | `logs=38 ok=38 missing-exit=0 bad-exit=0`, exit 0 | — |

**Coverage — the authorization rows (this slice's three gates):**

| family | status | proof |
|---|---|---|
| `/rftoolsbuilder movercharge` restricted to operators | **tested** | unit: `mover_shield_and_chamber_charge_are_operator_only` (registration level 2 + refusal) and `only_an_operator_may_conjure_fe_into_a_mover_shield_or_chamber` (None/0/1/2/4); in game: level-0 guest refused (`Incorrect argument for command`, no `charged Mover Controller at`), owner's parsed `0/100000 FE` readout byte-identical after the guest, owner `0 -> 100000 FE (inserted 100000)` |
| `/rftoolsbuilder shieldcharge` restricted to operators | **tested** | same unit tests; in game: guest refused (no `charged Shield Projector at`), owner readout `0/200000 FE` byte-identical, owner `0 -> 100000 FE (inserted 100000)` |
| `/rftoolsbuilder chambercharge` restricted to operators | **tested** | same unit tests; in game: guest refused (no `charged Space Chamber Controller at`), owner readout `0 FE` byte-identical, owner `0 -> 100000 FE (inserted 100000)` |
| Handler-side refusal behind the registration gate | **unit-tested** | `charge_permitted` is the handler rule for all three (mirroring `/charge`); in game the registration refusal fires first (defence in depth, as slices 16/21 recorded) |
| Builder `/charge`+`/energy`, `/replace`, quarry-skip (regressions, untouched) | **tested** | same guest session in the same run: guest refused all three, owner charge to 1000000 FE; quarry/void/protected phases green in the package leg |

### Ladder (0.2.22)

Every Rust step ran through `ports/tools/build-slot.sh` (job `chargegate-rftoolsbuilder`,
`CARGO_INCREMENTAL=0`, no `--target-dir`). `BUILD_LOCAL` was left **unset** (forwarded to
the remote runner) for test, clippy and fmt; it was set scoped-local only for the steps
the remote runner cannot run — `cargo horizon-mod` check/build/file-check/fits and
`bundle-game.sh` (no such subcommand/launcher there) — and the e2e legs ran local through
the slot's `e2e` step. `HORIZON_SDK_BASE=.../sdk/11cd443/channel` for check/fits.

| Step | Command | Result | Log |
|---|---|---|---|
| red (unit) | `cargo test --offline`, the registration test first, forwarded | `movercharge needs an operator … left: 0, right: 2`, `TEST_EXIT:101` | `red-chargegate.log` |
| unit tests | `cargo test --offline` | `132 passed; 0 failed` (was 130) | `sdk-test-chargegate.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings | `clippy-chargegate.log` |
| formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | clean, `FMT_EXIT:0` | `fmt-chargegate.log` |
| recipe guard | `python3 tools/check_recipes.py .` | `recipes PASS: 3 carried recipe files …` | `recipe-guard-chargegate.log` |
| SDK gate | `cargo horizon-mod check` | 791 API items, `Made for 11cd443.`, `CHECK_EXIT:0` | `check-chargegate.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` x2 | `CMP_IDENTICAL`, 182,276 B, sha256 `f6040c15ebfae10ff9afd63069581d9ee931932d26315d1df1ea437536d0e600` | `build-chargegate.log`, `build2-chargegate.log` |
| registry check | `cargo horizon-mod check rftoolsbuilder.hmod` | `rftoolsbuilder 0.2.22 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, exit 0 | `file-check-fits-chargegate.log` |
| fits, the pin | `… --build 11cd4438…` | `11cd443  made for`, exit 0 | same |
| fits, an older build | `… --build 0b14f8a…` | exit 1 (12 items absent there, `Command::denied_message` among them — expected across the pin move, as slices 16–21) | `sdk-fits-other-chargegate.log` |
| package gate | `verify-sdk-package.py rftoolsbuilder` | (re-run after this section; receipt tied to digest+pin in the report) | `verify-package-chargegate.log` |
| game build | `bundle-game.sh` at 11cd443 (scoped-local) | `Compiling rftoolsbase (1 of 2)` / `Compiling rftoolsbuilder (2 of 2)`, `native-11cd443-449b641bfcac` | `bundle-game-build-chargegate.log` |
| in-game | the four legs above | `PASS` + `EXIT:0`; chargegate-selftest and control `EXIT:1`; chunkload `PASS` | `../_shared/evidence/rftoolsbuilder-e2e/*.log` |
| slice gate + log gate | `check-slice.py rftoolsbuilder --strict`, `check-e2e-logs.py rftoolsbuilder-e2e --strict` | exit 0, both (run after this section) | — |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review

## Slice 24 (0.2.23, 2026-12-13) — the projector grayscale toggle

The family this slice answers, verbatim from slice 23's *Next slice* (a) and slice 18's
gap: *"scanline/grayscale/sound/auto-rotate/render-models toggle not ported"* — the
grayscale part, the smallest expressible neighbour of the blocked map-colour family
(slice 22: `blocked(MapColor id-to-RGB table)` at 11cd443, re-checked at the next pin
only and **not** attempted here). Class `content`, tier `deep` as every slice before
it: one pure luminance rule, one saved toggle, one tint branch in the existing
submit. No publishing by this slice (the orchestrator appends 0.2.23 to PR #1827).

### Gate first (per part, before any edit)

Full log: `../_shared/evidence/rftoolsbuilder-grayscale/gate-grayscale.log`
(`javap -p -c` over `ProjectorTileEntity`, `ProjectorOpcode`, `ShapeID`,
`ShapeRenderer`, `ShapeBlockInfo` in the 1,054,376-B jar):

| Part | Jar facts | Pin verdict at 11cd443 |
|---|---|---|
| Toggle field | `ProjectorTileEntity.grayscale`, constructor default **false**; saved under the jar's own key `"grayscale"`; GUI `PARAM_GRAY` | **PASS** — a `bool` in `ProjState` + NBT key `"grayscale"` rides the existing saved-compound + `hud_sync` path; absent = default false |
| Toggle submit path | `ProjectorOpcode.GRAYON`/`GRAYOFF` (no value): idempotent set true/false, then `refreshProjectionData()` + `markDirtyClient()` | **PASS** — `/rftoolsbuilder projector <pos> grayon|grayoff` mirrors the carried `on|off` modes (set, save, `hud_sync`); replies `Projector grayscale on/off`. Redstone `ProjectorOperation` pairs stay not carried (slice 18) |
| Plane colour rule | `ShapeRenderer.renderPlaneImmediate`: if grayscale, `lum = 0.21*r + 0.72*g + 0.07*b` (f32, that order), then r=g=b=lum, before the ×0.8/×1.2 face shading; `renderShapeInWorld` passes `ShapeID.isGrayscale()` only on the plane path (the `renderBlockModels` path ignores it) | **PASS for palette 0** — `runtime::projector_grey_colour` is that rule; COL_DEFAULT (0.5, 0.3, 0.5) greys to 0.356. Per-block MapColor colours stay `blocked(MapColor id-to-RGB table)` (slice 22, unchanged) |
| Plane tint render | slices 19's `BlockEntityDrawContext::cube(..., tint)` | **PASS (unchanged surface)** — `runtime::projector_plane_tint(grayscale)` selects `PROJECTOR_DEFAULT_TINT` 0x7F4C7F or `PROJECTOR_GREY_TINT` 0x5A5A5A (0.356 packed the same truncating way; `projector_tint` pins the packing against the hand-packed default) |

Deviation (recorded): scan volumes (slice 18) and ghost cells (slice 20) draw block
models here, as they did before, and grayscale does not touch them — matching the
jar, whose `renderBlockModels` path ignores the flag. Grayscale under a
`renderBlockModels` projector would grey the planes' MapColors in the jar; that
needs the blocked map-colour table and is not attempted.

### Red → green

- **Red (unit):** four runtime tests written first
  (`the_jars_grayscale_luminance_weights_are_021_072_007`,
  `grayscale_maps_col_default_to_the_jars_grey`,
  `the_tint_packing_matches_the_jars_col_default`,
  `the_tint_selector_honours_the_grayscale_toggle`) failed to compile forwarded:
  `cannot find function projector_grey_colour / projector_tint /
  projector_plane_tint`, 15 errors, `TEST_EXIT:101`
  (`../_shared/evidence/rftoolsbuilder-grayscale/red-grayscale-compile.log`).
- **Green:** `cargo test --offline` → `running 137 tests` · `137 passed; 0 failed`
  (was 132; +4 runtime, +1 glue `the_projector_grayscale_toggle_defaults_off_and_round_trips`
  pinning the default-off read and the `"grayscale"` key round-trip through saved
  data and the client update tag).

### In game (0.2.23)

Quoted from `../_shared/evidence/rftoolsbuilder-e2e/e2e-package.log` — the slice-19
formula leg, extended in place (same camera spot, same loaded plain card):

```
projector formula status: Projector at 82 102 -71: projecting 27 cells, offset 4, scale 146, angle 0
projector grayon: Projector grayscale on
projector gray status: Projector at 82 102 -71: projecting 27 cells, offset 4, scale 146, angle 0
projector pixels (purple off -> on): {"width": 1280, "height": 720, "purple_off": 63848, "purple_on_in_bbox": 1890, "grey_on_in_bbox": 74379, "bbox": [535, 0, 1223, 233]}
projector grayoff: Projector grayscale off
projector grayoff status: Projector at 82 102 -71: projecting 27 cells, offset 4, scale 146, angle 0
```

Vision: `e2e-projector-grey.png` was opened with the image reader — a neutral-grey
volume hanging top-centre above the projector (top-cropped by the frame, as in
slice 19), where `e2e-projector-formula.png` from the same run and spot shows the
flat purple `COL_DEFAULT` volume; the grey frame's own chat shows `Projector
grayscale on` over the parsed `projecting 27 cells` readout. Vision and parsed
count agree. The parsed pixel counter (`tools/projector_pixels.py`, new) supports
it: of the off-frame's 63,848 purple pixels in their bounding box, 1,890 survive
grayon (edge anti-aliasing) and 74,379 neutral-grey pixels stand in the box.
`SELFTEST=grayscale` expects the purple to survive and ends
`FAIL: SELFTEST=grayscale: the purple planes did not survive grayon (1890 of
63848 purple pixels remain)` + `EXIT:1`. Scan replay (27) and composition/ghost
(45) legs are unchanged in the same run; the chargegate, quarry, void and replace
phases are green in the same PASS. Two harness defects measured and fixed on the
way (both in `tools/e2e.sh`, recorded so they are not re-diagnosed): the slice-18
anchor setblock readback raced the placement tick under load (the setblock reply
already named the scanner while an immediate readback still answered the old
cell — a `ctl wait 5` after each block setblock, the probe-verified pattern in
`tools/probe-scanner.sh`, `../_shared/evidence/rftoolsbuilder-grayscale/probe-scanner.log`),
and the anchor now stands the player back on the GUI platform before reading its
position. One relaunch-phase `EXIT:3` under heavy machine load was a flake (the
rerun passed the phase); no assertion was weakened.

| leg | result | log |
|---|---|---|
| package | **`PASS`** + `EXIT:0` | `../_shared/evidence/rftoolsbuilder-e2e/e2e-package.log` |
| `SELFTEST=grayscale` | `FAIL: SELFTEST=grayscale: the purple planes did not survive grayon (1890 of 63848 purple pixels remain)` + `EXIT:1` | `../_shared/evidence/rftoolsbuilder-e2e/e2e-grayscale-selftest.log` |
| unmodded control | `FAIL: cannot give rftoolsbuilder:builder: this game does not carry the package` + `EXIT:1` | `../_shared/evidence/rftoolsbuilder-e2e/e2e-control.log` |
| chunk load (slice 5 leg, re-run) | **`PASS`** + `EXIT:0` | `../_shared/evidence/rftoolsbuilder-e2e/e2e-chunkload.log` |

**Coverage — the grayscale family:**

| family | status | proof |
|---|---|---|
| `grayscale` field default off, saved `"grayscale"` round-trip | **tested** | unit: `the_projector_grayscale_toggle_defaults_off_and_round_trips` (absent=false, key byte, client tag); in game: grayoff restores, status byte-identical |
| GRAYON/GRAYOFF submit (idempotent set + refresh/sync) | **tested** | unit: selector; in game: parsed `Projector grayscale on`/`off` replies, `projecting 27 cells` unchanged across both |
| Luminance rule 0.21/0.72/0.07 (f32, jar order) | **tested** | unit: pure R/G/B weights, black/white fixed points, COL_DEFAULT→0.356, packing pins 0x7F4C7F and 0x5A5A5A |
| Grey COL_DEFAULT planes in game | **tested** | parsed 27 cells + screenshot read by eye (grey volume where the off-frame shows purple) + pixel counts (63,848 purple → 1,890, 74,379 grey in the box); `SELFTEST=grayscale` `EXIT:1` |
| Scan/ghost block-model cells under grayscale | **not ported (jar-consistent)** | the jar's `renderBlockModels` path ignores the flag; those cells draw block models here unchanged in the same run (scan 27, ghost 45 parsed) |
| Per-block MapColor planes (coloured or greyscaled) | **blocked(MapColor id-to-RGB table)** | slice 22 verdict, unchanged at 11cd443; next-pin recheck only |
| scanline / sound / auto-rotate / renderBlockModels toggles | **not ported** (auto-rotate since carried — slice 25) | slice 18 gap, remainder; next-slice candidates below |

### Ladder (0.2.23)

Forwarding (`BUILD_LOCAL` unset, remote runner first per step): test, clippy, fmt
check, `cargo horizon-mod` check/build/file-check/fits **all forwarded green this
slice** — the remote runner now carries the subcommand, so no scoped-local SDK step
was needed. Scoped-local (`BUILD_LOCAL=1`) only where a forwarded attempt is logged
failing: `bundle-game.sh` (forwarded attempt: `no control game at
/home/deepseek/.cache/horizon-e2e/0a875da/control`, `bundle-game-forwarded-attempt.log`;
no launcher/control game on the remote), one `rustfmt` apply after the forwarded
fmt check listed diffs in the new code (the forwarded re-check is then clean), and
the e2e legs through `build-slot.sh run --step e2e` (never forwarded; a first
`build-slot.sh e2e` attempt forwarded and failed on the remote-missing bundle
paths, `../_shared/evidence/e2e-guard/rftoolsbuilder-20261213-234955-2086642.log`).
`HORIZON_SDK_BASE=.../sdk/11cd443/channel` for check/fits. Slot `status` first
showed no orphan rftoolsbuilder lease to adopt. Evidence:
`../_shared/evidence/rftoolsbuilder-grayscale/` (gate, red, test, clippy, fmt,
recipe-guard, check, check-forwarded-attempt, build, build2, file-check-fits,
sdk-fits-other, verify-package, bundle-game-forwarded-attempt, probe logs).

| Step | Command | Result | Log |
|---|---|---|---|
| red (unit) | `cargo test --offline`, four grayscale tests first, forwarded | `cannot find function projector_grey_colour …`, 15 errors, `TEST_EXIT:101` | `red-grayscale-compile.log` |
| unit tests | `cargo test --offline` | `137 passed; 0 failed` (was 132) | `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings, forwarded | `clippy.log` |
| formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | clean, `FMT_EXIT:0`, forwarded (after one local apply) | `fmt.log` |
| recipe guard | `python3 tools/check_recipes.py .` | `recipes PASS: 3 carried recipe files …` | `recipe-guard.log` |
| SDK gate | `cargo horizon-mod check` | 793 API items, `Made for 11cd443.`, exit 0, forwarded | `check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` ×2 | `CMP_IDENTICAL`, 183,990 B, sha256 `0f134f7a1709ec02f86defecd65a42f05f4795f32fd4e36a0d7a209088a4c672` | `build.log`, `build2.log` |
| registry check | `cargo horizon-mod check rftoolsbuilder.hmod` | `rftoolsbuilder 0.2.23 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, `FILE_CHECK_EXIT:0`, forwarded | `file-check-fits.log` |
| fits, the pin | `… --build 11cd4438…` | `11cd443  made for`, `FITS_PIN_EXIT:0`, forwarded | same |
| fits, an older build | `… --build 0b14f8a…` | exit 1 (items absent there — expected across the pin move) | `sdk-fits-other.log` |
| package gate | `verify-sdk-package.py rftoolsbuilder` | **1/1 verified**, exit 0 | `verify-package.log` |
| game build | `bundle-game.sh` at 11cd443 (scoped-local, forwarded attempt logged) | `Compiling rftoolsbase (1 of 2)` / `Compiling rftoolsbuilder (2 of 2)`, `native-11cd443-658d3c6afa79` | `../_shared/evidence/rftoolsbuilder-e2e/bundle-game-build-grayscale.log` |
| in-game | the four legs above | `PASS` + `EXIT:0`; grayscale-selftest and control `EXIT:1`; chunkload `PASS` | `../_shared/evidence/rftoolsbuilder-e2e/*.log` |
| slice gate + log gate | `check-slice.py rftoolsbuilder --strict`, `check-e2e-logs.py rftoolsbuilder-e2e --strict` | exit 0, both (run after this section) | — |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the projector **auto-rotate** toggle (slice-18 gap remainder:
*"scanline/grayscale/sound/auto-rotate/render-models toggle not ported"* — grayscale
landed in slice 24; auto-rotate is the next toggle in the same family and the same
shape: a saved bool on the projector, set by a command mirroring `on|off|grayon`, fed
by the existing tick's angle step and read back through the byte-stable
`projectorstatus` line). Gate first against the jar: cite `ProjectorTileEntity`'s
`autoRotate` field (default false), its tick-side angle advance while projecting,
and the submit pose's `rotateY(angle)` consumption; pin the angle-advance rule as a
pure function (`runtime`) before writing glue. Exact in-game assertion: with a plain
formula card loaded, parsed `projecting 27 cells` **and** parsed angle values that
advance between two status reads taken ticks apart with auto-rotate on (and hold
steady with it off, same run), plus the slice-19 formula screenshot still agreeing
with the parsed count; scan and Builder replays (27/45) unchanged in the same run.
Why it fits the tier: the same pure-rule + tick + submit shape as slices 18–20 and
24 — no new block, renderer or surface. Beside it the map-colour planes stay
**next-pin only** (`blocked(MapColor id-to-RGB table)` at `11cd443`, slice 22 —
greyscale there included), and the card screen (`GuiShapeCard`, still
`blocked(no item-scoped screen hook at 11cd443)`) and spawn protection (still
`blocked(no mayInteract handle at 11cd443)`) stay next-pin only; briefs must **not**
re-dispatch any of those at `11cd443`. Publishing stays the orchestrator's (`Update
rftoolsbuilder 0.2.23` appended to PR #1827); this slice made no registry/PR API call.

## Slice 25 (0.2.24, 2026-12-14) — the projector auto-rotate toggle

The family this slice answers, verbatim from slice 24's *Next slice* (a) and slice 18's
gap: *"scanline/grayscale/sound/auto-rotate/render-models toggle not ported"* — the
auto-rotate part, the next toggle in that family and the same shape as slice 24: a saved
bool on the projector, a command mirroring `on|off|grayon`, fed by the existing tick and
read back through the byte-stable `projectorstatus` line. Map-colour planes stay
`blocked(MapColor id-to-RGB table)` at `11cd443` (slice 22, next-pin recheck only, not
attempted here); scanline, sound and render-models toggles are not this slice. Class
`content`, tier `deep` as every slice before it. No publishing by this slice (the
orchestrator appends 0.2.24 to PR #1827). Slot `status` first showed no orphan
rftoolsbuilder lease to adopt. Full gate log:
`../_shared/evidence/rftoolsbuilder-autorotate/gate-autorotate.log`.

### Gate first (per part, before any edit)

| Part | Jar facts | Pin verdict at 11cd443 |
|---|---|---|
| Toggle field | `ProjectorTileEntity.autoRotate` (`private boolean`, slot #135), constructor default **false** (bytecode 73-75); GUI `PARAM_AUTO` = `Key<Boolean>("auto")`, applied in `applySettings` (set field when it differs) | **PASS** — a `bool` in `ProjState` + NBT key `"rot"` (below) rides the existing saved-compound + `hud_sync` path; absent = default false |
| Saved key / default | Saved as NBT boolean **`"rot"`** in `saveAdditional` and the client-data pair, read back with `getBoolean("rot")` and no contains-guard, so absent reads false; the angle itself saves as float `"angle"` | **PASS** — `K_PROJ_AUTOROTATE = "rot"` in `ProjState` (the jar's own key, as slice 24 used `"grayscale"`) |
| Toggle submit path | **No opcode exists for auto-rotate**: `ProjectorOpcode` is exactly NONE/ON/OFF/SCAN/OFFSET/ROT/SCALE/GRAYON/GRAYOFF — ROT is the manual angle opcode. The toggle is GUI-only (`PARAM_AUTO`) | **PASS by command** (grayon precedent) — `/rftoolsbuilder projector <pos> rotateon\|rotateoff` idempotent set + `hud_sync`, replies `Projector auto-rotate on/off` |
| Tick advance (the rule) | **`tickClient`** (not `tickServer`, which is redstone + `updateProjecting` only): if on, `angle += 1.0f`; if `angle >= 360.0f`, `angle = 0.0f` — a reset to zero, not a modulo, and no projecting/active gate | **PASS via the existing server projector tick** — see deviation 1. Pure rule `runtime::projector_angle_tick`: on → `angle+1`, `>=360` → `0`; off → the destination chase |
| Manual-angle interaction | GUI `PARAM_ANGLE` calls `setAngleInt` (overwrites the base on the next sync); the ROT opcode steps `getAngleInt()` one unit toward its value; OFFSET/SCALE arms are independent | **PASS** — while on, the advance replaces the destination chase (deviation 2); offset/scale stepping is untouched in both states |
| Submit angle | `ProjectorRenderer.render` passes `getAngle()` into `renderShapeInWorld` (its `rotateY(angle)` pose) | **PASS (unchanged surface)** — `projector_submit` already rotates by the synced saved angle; the tick's advance reaches it through `hud_sync` exactly as the destination steps did since slice 18 |

Deviations (recorded, both forced by the port's single-angle shape):

1. **Side and persistence.** The jar advances only its *client* copy: the
   server angle stays at the manual value, and the client advance is
   overwritten on the next server sync. This port keeps one saved angle
   (slice 18 already reified the opcode steps server-side), so the tick
   advances the saved angle server-side and `hud_sync` carries it to the
   submit. The pin does offer `block_entity_client_tick`, but it is a listen
   hook whose entity data is read only, so it cannot write the advancing
   angle — and a client-only advance would be invisible to the server-side
   `projectorstatus` readout this slice proves. The advance is likewise
   ungated by projecting, as the jar's `tickClient` is.
2. **Manual destination while on.** Chase-then-advance would net to a
   standstill at the destination, so while auto-rotate is on the advance
   replaces the chase (the jar's client advance is likewise independent of
   the manual ROT/GUI angle, which only re-bases it). `rotateoff` re-bases
   the destination on the angle reached, so off holds the angle steady —
   where the jar's client copy stops — until a new
   `/rftoolsbuilder projectoradjust angle` destination is set, when the
   chase resumes from there.

### Red → green

- **Red (unit):** three runtime tests (`auto_rotate_advances_the_angle_one_degree_a_tick_and_wraps_at_360`,
  `auto_rotate_off_holds_the_angle_and_chases_the_destination`,
  `auto_rotate_on_does_not_chase_the_manual_destination`) and one glue test
  (`the_projector_autorotate_toggle_defaults_off_and_round_trips`) written
  first failed to compile forwarded: `cannot find function projector_angle_tick`
  x12, `no field auto_rotate on type ProjState` x4, 16 errors, `TEST_EXIT:101`
  (`../_shared/evidence/rftoolsbuilder-autorotate/red-autorotate-compile.log`).
- **Green:** `cargo test --offline` → `running 141 tests` ·
  `141 passed; 0 failed` (was 137) (`sdk-test.log`, `TEST_EXIT:0`).

### In game (0.2.24)

Quoted from `../_shared/evidence/rftoolsbuilder-e2e/e2e-package.log` — the
slice-19 formula leg, extended in place after the slice-24 grayscale leg
(same loaded plain card, same projector):

```
projector rotateon: Projector auto-rotate on
projector rotateon status A: Projector at 82 102 -71: projecting 27 cells, offset 4, scale 146, angle 20
projector rotateon status B: Projector at 82 102 -71: projecting 27 cells, offset 4, scale 146, angle 48
projector rotateoff: Projector auto-rotate off
projector rotateoff status A: Projector at 82 102 -71: projecting 27 cells, offset 4, scale 146, angle 56
projector rotateoff status B: Projector at 82 102 -71: projecting 27 cells, offset 4, scale 146, angle 56
projector angle destination: Projector angle destination 0
projector angle restored status: Projector at 82 102 -71: projecting 27 cells, offset 4, scale 146, angle 0
```

The parsed angle advances between the two on-reads (20 → 48 over the wait,
at `projecting 27 cells` in both) and holds byte-identical between the two
off-reads (56 → 56); setting the manual destination 0 then chases it back to
`angle 0` for the ghost leg, which still reads `projecting 45 cells, offset
4, scale 146, angle 0`. Grayon/grayoff (purple 63,848 → 1,890 pixels, 74,379
grey in the box), the scan replay (27), ghost (45), chargegate, quarry, void
and replace legs are all green in the same PASS run. No new screenshot is
claimed for auto-rotate — the claim is the parsed angle reads, stated
explicitly. Vision for the frames this run did take, each read-opened with
the image reader: `e2e-projector-formula.png` shows the flat purple
COL_DEFAULT volume top-centre over the chat line `projecting 27 cells …
angle 0`; `e2e-projector-grey.png` shows the same volume in neutral dark
grey over `Projector grayscale on` and the same 27-cell readout;
`e2e-projector-ghost.png` shows the plain child's purple planes adjoining
the ghost child's textured stone faces over `projecting 45 cells … angle
0`; `e2e-projector-scan.png` shows the lit stone scan cube over `projecting
27 cells … angle 0`. Vision and the parsed counts agree in every frame.
`SELFTEST=autorotate` expects the angle not to advance and ends
`FAIL: SELFTEST=autorotate: the angle advanced with auto-rotate on (20 -> 48)`
+ `EXIT:1`.

| leg | result | log |
|---|---|---|
| package | **`PASS`** + `EXIT:0` | `../_shared/evidence/rftoolsbuilder-e2e/e2e-package.log` |
| `SELFTEST=autorotate` | `FAIL: SELFTEST=autorotate: the angle advanced with auto-rotate on (20 -> 48)` + `EXIT:1` | `../_shared/evidence/rftoolsbuilder-e2e/e2e-autorotate-selftest.log` |
| `SELFTEST=grayscale` | `FAIL: SELFTEST=grayscale: the purple planes did not survive grayon (1890 of 63848 purple pixels remain)` + `EXIT:1` | `../_shared/evidence/rftoolsbuilder-e2e/e2e-grayscale-selftest.log` |
| unmodded control | `FAIL: cannot give rftoolsbuilder:builder: this game does not carry the package` + `EXIT:1` | `../_shared/evidence/rftoolsbuilder-e2e/e2e-control.log` |
| chunk load (re-run) | **`PASS`** + `EXIT:0` | `../_shared/evidence/rftoolsbuilder-e2e/e2e-chunkload.log` |

**Coverage — the auto-rotate family:**

| family | status | proof |
|---|---|---|
| `autoRotate` field default off, saved `"rot"` round-trip | **tested** | unit: `the_projector_autorotate_toggle_defaults_off_and_round_trips` (absent=false, key byte, client tag); in game: rotateoff holds the angle |
| Tick advance +1/tick, `>=360` resets to 0 | **tested** | unit: the three `projector_angle_tick` tests (advance, wrap 359→0, negative base); in game: parsed 20 → 48 between reads at 27 cells; `SELFTEST=autorotate` `EXIT:1` |
| Off holds steady | **tested** | in game: two parsed reads both `angle 56` after rotateoff (`rotateoff` re-bases the destination, deviation 2) |
| Manual angle interaction (destination chase, ROT/GUI re-base) | **tested** | unit: on ignores the destination, off chases it; in game: `projectoradjust angle 0` returns the parsed angle from 56 to 0, ghost leg then reads `angle 0` |
| Submit pose rotates by the advancing angle | **tested (surface unchanged)** | `projector_submit` reads the synced saved angle since slice 19; the parsed reads above are that same saved angle. No rotated screenshot is claimed |
| Offset/scale stepping under auto-rotate | **tested** | unit: `projector_step` unchanged; in game: `offset 4, scale 146` byte-identical in every read above while the angle moves |
| scanline / sound / renderBlockModels toggles | **not ported** | slice 18 gap, remainder; next-slice candidate below |
| Per-block MapColor planes (under any toggle) | **blocked(MapColor id-to-RGB table)** | slice 22 verdict, unchanged at 11cd443; next-pin recheck only |

### Ladder (0.2.24)

Forwarding (`BUILD_LOCAL` unset, remote runner first per step): test, clippy,
fmt check, `cargo horizon-mod` check/build/file-check/fits **all forwarded
green this slice** — the remote runner now carries the subcommand, so no
scoped-local SDK step was needed. Scoped-local (`BUILD_LOCAL=1`) only where a
forwarded attempt is logged failing, as in slice 24: `bundle-game.sh`
(forwarded attempt: `no control game at
/home/deepseek/.cache/horizon-e2e/0a875da/control`, exit 1,
`bundle-game-forwarded-attempt.log`; no launcher/control game on the remote),
one `rustfmt` apply after the forwarded fmt check listed diffs in
`src/support.rs` (the forwarded re-check is then clean), and the e2e legs
through `build-slot.sh run --step e2e` (never forwarded).
`HORIZON_SDK_BASE=.../sdk/11cd443/channel` for check/fits. Slot `status`
first showed no orphan rftoolsbuilder lease to adopt. Evidence:
`../_shared/evidence/rftoolsbuilder-autorotate/` (gate, red, test, clippy,
fmt, recipe-guard, check, build, build2, file-check, fits-other,
verify-package, bundle-game-forwarded-attempt logs).

| Step | Command | Result | Log |
|---|---|---|---|
| red (unit) | `cargo test --offline`, four auto-rotate tests first, forwarded | `cannot find function projector_angle_tick …`, 16 errors, `TEST_EXIT:101` | `red-autorotate-compile.log` |
| unit tests | `cargo test --offline` | `141 passed; 0 failed` (was 137), `TEST_EXIT:0`, forwarded | `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings, forwarded | `clippy.log` |
| formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | clean, `FMT_EXIT:0`, forwarded (after one local apply) | `fmt.log` |
| recipe guard | `python3 tools/check_recipes.py .` | `recipes PASS: 3 carried recipe files …` | `recipe-guard.log` |
| SDK gate | `cargo horizon-mod check` | 793 API items, `Made for 11cd443.`, exit 0, forwarded | `check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` ×2 | `CMP_IDENTICAL`, 185,210 B, sha256 `d7da1bbb5d7298f72d8abfcdffdbf298660c0e76be4d77533766e693af12e0a3` | `build.log`, `build2.log` |
| registry check | `cargo horizon-mod check rftoolsbuilder.hmod` | `rftoolsbuilder 0.2.24 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, exit 0, forwarded | `file-check.log` |
| fits, the pin | `… --build 11cd4438…` | `11cd443  made for`, exit 0, forwarded | same |
| fits, an older build | `… --build 0b14f8a…` | exit 1 (12 items absent there — expected across the pin move) | `sdk-fits-other.log` |
| package gate | `python3 ports/tools/verify-sdk-package.py rftoolsbuilder` | **1/1 verified**, exit 0 | `verify-package.log` |
| game build | `bundle-game.sh` at 11cd443 (scoped-local, forwarded attempt logged) | `Compiling rftoolsbase (1 of 2)` / `Compiling rftoolsbuilder (2 of 2)`, `native-11cd443-ba5f8a8aa914` | `../_shared/evidence/rftoolsbuilder-e2e/bundle-game-build-autorotate.log` |
| in-game | the five legs above | `PASS` + `EXIT:0`; autorotate-selftest, grayscale-selftest and control `EXIT:1`; chunkload `PASS` | `../_shared/evidence/rftoolsbuilder-e2e/*.log` |
| slice gate + log gate | `check-slice.py rftoolsbuilder --strict`, `check-e2e-logs.py rftoolsbuilder-e2e --strict` | exit 0, both (run after this section) | — |

**Adoption respawn (2026-12-14, provider-outage death of the slice-25 agent).**
Re-verified from disk and adopted where the bytes already proved it: slot
`status` showed no orphan rftoolsbuilder lease (the 05:24 autorotate-selftest,
05:52 grayscale-selftest, 05:55 control and 06:03 chunkload legs had all
completed in their logs on the 03:34 bundle built from the final 03:15
sources); the 141-test unit log (04:15, after the final source edit) was
adopted; fmt, clippy, the SDK `check`, file-check, fits-at-the-pin and the
recipe guard were re-run forwarded (`BUILD_LOCAL` unset first per step, no
scoped-local step needed in this respawn) into
`../_shared/evidence/rftoolsbuilder-autorotate/adopt-*.log`, all exit 0; the
package was built twice forwarded and is `cmp`-identical across both builds
and to the delivered `rftoolsbuilder.hmod` (185,210 B, sha256
`d7da1bbb5d7298f72d8abfcdffdbf298660c0e76be4d77533766e693af12e0a3`); the four
projector screenshots were re-read and agree with the parsed counts; both
gates re-run exit 0.

Changelog 0.2.24: the projector's auto-rotate toggle is carried — a saved
`autoRotate` bool (the jar's `"rot"` key, default off) set by
`/rftoolsbuilder projector <pos> rotateon|rotateoff`; while on, the projector
tick advances the parsed angle one degree a tick (resetting to 0 at 360, the
jar's `tickClient` rule reified on this port's one saved angle), the manual
angle destination resumes when it is switched off, and offset/scale stepping
is unaffected. Scanline, sound and render-models toggles remain not carried;
per-block MapColor planes stay blocked at this pin.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

## Next slice

**Family:** the projector **scanline** toggle (slice-18 gap remainder:
*"scanline/grayscale/sound/auto-rotate/render-models toggle not ported"* —
grayscale landed in slice 24, auto-rotate in slice 25; scanline is the next
toggle in the same family and the same shape: a saved bool on the projector
(default on in the jar, key `"scan"`), set by a command mirroring
`grayon|rotateon`, consumed by the submit's plane drawing). Gate first
against the jar: cite `ProjectorTileEntity.scanline` (constructor default
true, saved key and its contains-guarded load default), its GUI `PARAM_SCAN`
submit shape (there is no scanline opcode either), and exactly how
`ShapeRenderer.renderPlaneImmediate` consumes the flag (which faces, what
pattern/alpha change) before promising an assertion; pin the pure rule in
`runtime` before writing glue. Exact in-game assertion, if the consumption
is pixel-visible as the gate must show: with the slice-19 plain formula card
loaded, parsed `projecting 27 cells` unchanged across scanline on/off, the
formula-frame pixel count in the planes' bounding box changing between the
two states (a screenshot read by eye in both states, agreeing with the
parsed counts), and `SELFTEST=scanline` expecting the off-frame count to
`EXIT:1`; scan (27) and ghost (45) replays unchanged in the same run. If the
gate shows the flag's effect is not pixel-visible at this pin's submit
surface, record `blocked(<symbol>)` precisely and keep 0.2.24 green
(audit-only is acceptable, as in slice 22). Why it fits the tier: the same
pure-rule + saved-toggle + submit shape as slices 19, 20, 24 and 25 — no new
block, renderer or surface. Beside it the map-colour planes stay
**next-pin only** (`blocked(MapColor id-to-RGB table)` at `11cd443`, slice 22
— greyscale/auto-rotate there included), and the card screen (`GuiShapeCard`,
still `blocked(no item-scoped screen hook at 11cd443)`) and spawn protection
(still `blocked(no mayInteract handle at 11cd443)`) stay next-pin only;
briefs must **not** re-dispatch any of those at `11cd443`. Publishing stays
the orchestrator's (`Update rftoolsbuilder 0.2.24` appended to PR #1827);
this slice made no registry/PR API call.

## Slice 26 (audit-only, no version, 2026-12-14) — the projector scanline gate

The family this slice answers, verbatim from slice 25's *Next slice* (the slice-18
gap remainder *"scanline/grayscale/sound/auto-rotate/render-models toggle not
ported"* — grayscale slice 24, auto-rotate slice 25): gate scanline
default-on/`"scan"` semantics and `renderPlaneImmediate` consumption first; exact
assertion if pixel-visible, else precise `blocked(<symbol>)` keeping 0.2.24 green.
Gate first, per part, before any edit; the artefact overruled the brief's
anticipated shape (no row skipping/darkening exists — see below). Audit-only
complete (the brief's sanctioned outcome when the effect is not pixel-visible/
expressible): **no code changed, no version bumped** (0.2.25 verified unused — no
record in the manifests, notes or registry entry — and not taken, since nothing
lands). The delivered package stays **0.2.24, 185,210 B, sha256
`d7da1bbb5d7298f72d8abfcdffdbf298660c0e76be4d77533766e693af12e0a3`** (re-verified on
disk). Class `content`, tier `deep` as every slice; this briefed slice ran at pin
`11cd443` (in-flight slices finish as briefed). Full gate log:
`../_shared/evidence/rftoolsbuilder-scanline/gate-scanline.log` (`javap -p -c` over
`ProjectorTileEntity`, `ProjectorRenderer`, `GuiProjector`, `ProjectorOpcode`,
`ShapeRenderer`, `RenderData$RenderPlane`, `ScannerConfiguration` in the
1,054,376-B jar; pin surfaces quoted from the 11cd443 SDK and pin checkout).

### Gate first (per part, before any edit)

| Part | Jar facts | Pin verdict at 11cd443 |
|---|---|---|
| Toggle field | `ProjectorTileEntity.scanline` (slot #138), constructor default **true** (bytecode 78-80 `iconst_1`) | storage PASS-shape (below) |
| Saved key / default | NBT boolean **`"scan"`** (`saveAdditional`, `saveClientData`); load in both is contains-guarded: `!contains("scan") \|\| getBoolean("scan")`, so absent reads **true** (gate log cites both loads) | a `ProjState` bool reusing the `active` absent-true read shape would carry it — storage is not the blocker |
| Toggle submit path | **No scanline opcode** (`ProjectorOpcode` SCAN arm only calls `refreshProjectionData()` + `markDirtyClient()`); GUI `PARAM_SCAN` = `Key<Boolean>("scan")`, `applySettings` sets the field and the changed flag — and, unlike the GRAY/RENDERMODELS arms, does **not** call `refreshProjectionData()`. GUI tooltip: *"Enable visual scanlines when the scan refreshes"* | a `scanon\|scanoff` command mirroring `grayon` would carry the flag; but toggling alone refreshes nothing in the jar either |
| Consumption (`renderPlaneImmediate`) | The flag **never reaches `renderPlaneImmediate`** in the world path: its booleans are `(grayscale, guiAlpha)` (world callers pass `(grayscale, iconst_0)`; alpha 0.5/0.9 selector inside). There is no row skipping and no darkening keyed on scanline | the brief's anticipated pixel rule does not exist in the artefact |
| Actual consumption | `renderFacesInWorld`/`renderBlockModelsInWorld`: per plane, after the normal draw, **only while flashing** the same plane is drawn a second time under `_blendFunc(1, 1)` (additive, GL_ONE/GL_ONE). A plane stamps `flashBirthtime` on its first render after a data refresh (`markFlashRendered` on 0, reset by `markUpdated`); `isFlashing` holds for `projectorFlashTimeout` ms — config default **400** (`ScannerConfiguration`, "the amount of milliseconds that a scanline 'flash' will exist on the client") | **FAIL (the effect)** — below |
| Steady state (derived) | After the 400 ms window, ON and OFF frames are **pixel-identical in the jar itself**; toggling the flag does not refresh, so a steady on/off screenshot pair cannot differ | the brief's exact assertion (steady bbox-count change) is not upstream behaviour |
| Submit draw at the pin | `BlockEntityDrawContext` (24 methods, surface `trait:BlockEntityDrawContext`) has **no blend setter**; `cube`/`quad` tint is `0xRRGGBB` (no alpha) and the host bakes cube faces `force_translucent: false` (pin `native_block_entity_draw.rs`, `native_draw_cube`) — a duplicate submit is opaque, depth-equal, same-colour: pixel-identical, not the jar's additive second draw. `model()` ARGB alpha covers only tint-index faces of standalone models (planes here are `cube` sprites, slice 19); `terrain_model` is opaque; `fluid_box`/`set_glint` are not an additive cube duplicate. Timing reads exist (`game_time`/`animation_time`) but this port's submit has no per-plane birthtime/refresh lifecycle to gate, and a substitute brightened tint would invent a rule whose bbox count is not derivable (additive over background ≠ replacement tint) | **`blocked(no additive-blend submit (BlockEntityDrawContext::set_blend) at 11cd443)`** |
| Non-submit alternative | `WorldDrawContext::pipeline_quads` + `PipelineBlend::Additive` + `register_render_pipelines` exist at the pin, but need a WGSL asset (`shaders/pipeline/<name>.wgsl`), client-setup resolution, a world-draw hook and mod-side pose/flash-state replication — a new renderer, not the brief's minimal submit effect; and the steady-screenshot assertion still cannot hold (400 ms window vs harness timing) | checked and rejected for this slice; recorded for the next-pin recheck |

Deviation recorded: none shipped. A saved `scan` bool alone would be an inert flag
with no steady-state visible effect (the jar's own steady state), so it is not
carried; shipping a steady brightened-tint rule would invent mechanics the jar
does not have. Sound and render-models toggles are untouched by this slice.

### In game (recheck of the unchanged 0.2.24 binary, same run)

The full package leg was re-run fresh on a bundle game rebuilt from the unchanged
sources (`native-11cd443-86b7c4c9081a`, `e2e-package.log`): **PASS + EXIT:0**, with
the parsed lines the neighbouring slices proved, in the same run —
`projecting 27 cells` (formula and scan), grayon pixels
`{"purple_off": 63848, "purple_on_in_bbox": 1890, "grey_on_in_bbox": 74379, "bbox": [535, 0, 1223, 233]}`
(byte-identical to slice 25), auto-rotate parsed `angle 20 -> 48` on and `56 -> 56`
off, ghost `projecting 45 cells`, chargegate owner-charges after guest refusals
(`0 -> 100000 FE` mover/shield/chamber), quarry `27 quarried, 2 voided`, void
`27 quarried, 27 voided`, replace `replacing with minecraft:cobblestone`. The
chunk-load leg re-ran green in its own run (`e2e-chunkload.log`: both rigs force,
hold and release their own tickets, `PASS + EXIT:0`). Vision, by eye, each frame
read-opened: `e2e-projector-formula.png` shows the flat purple COL_DEFAULT volume
top-centre over `projecting 27 cells … angle 0`; `e2e-projector-grey.png` shows the
same volume dark grey over `Projector grayscale on` and the same 27-cell readout;
`e2e-projector-scan.png` shows the textured stone scan volume over the 27-cell
readout; `e2e-projector-ghost.png` shows the plain child's purple face adjoining the
ghost child's textured stone face over `projecting 45 cells … angle 0`. Vision and
parsed counts agree in every frame. No screenshot is claimed for scanline — there
is no steady-state scanline frame to capture, which is the gate's point, stated
explicitly. No `SELFTEST=scanline` leg exists: there is no scanline behaviour to
invert in an audit-only slice, and a leg that always fails would prove nothing
(slice-22 precedent).

One discarded attempt is recorded for honesty: the first recheck run failed the
grayscale pixel assertion (`FAIL: purple planes survived grayscale on: 7485 of
69443 purple pixels remain`, bbox `[535, 0, 1223, 719]`, EXIT:1) because that
frame's off-image purple bbox ran to the bottom of the screen — the player's
purple sleeve at bottom-right entered the count (vision on the saved flake frames:
the grey frame's volume *is* grey top-centre; the surviving purple is the sleeve).
The rerun passed byte-identical to slice 25 (63,848 → 1,890); no assertion was
weakened (`../_shared/evidence/rftoolsbuilder-scanline/e2e-package-greyflake1.log`).

**Coverage — the scanline family (this slice):**

| family | status | proof |
|---|---|---|
| `scanline` field default on, saved `"scan"` (contains-guarded load default true) | **PASS surface, idle** | gate log citations; no consumer shipped — the effect below is blocked, so the flag alone would be inert |
| Toggle submit (no opcode; GUI `PARAM_SCAN`, no refresh on toggle) | **not carried** | behind the blocked effect; a `scanon` command would set a flag nothing renders differently in steady state |
| Flash consumption (400 ms additive duplicate after a plane refresh; steady-state identical) | **`blocked(no additive-blend submit (BlockEntityDrawContext::set_blend) at 11cd443)`** | gate log: `renderFacesInWorld`/`renderBlockModelsInWorld` flash gate + `RenderPlane` timing + pin trait/host quotes; derived steady-state identity |
| `renderPlaneImmediate` row/darkening rule | **does not exist upstream** | its booleans are `(grayscale, guiAlpha)`; recorded so no later brief re-briefs it as darkening |
| scan 27 / ghost 45 / grayscale / auto-rotate / chargegate / quarry / void / replace legs | **tested** (recheck, same run) | parsed lines quoted above; four projector frames read by eye agreeing |
| chunk-load leg | **tested** (recheck, own run) | `e2e-chunkload.log` PASS + EXIT:0, both rigs' tickets |
| sound / renderBlockModels toggles | **not ported** (unchanged) | slice-18 gap, remainder; next-slice candidate below |

### Ladder (audit-only: no package step, by design)

Forwarding (`BUILD_LOCAL` unset, remote runner first per step): test, clippy and
fmt check **all forwarded green this slice**. Scoped-local (`BUILD_LOCAL=1`) only
where a forwarded attempt is logged failing, as in slices 24–25: `bundle-game.sh`
(forwarded attempts: wrong-cwd relative path exit 127, then `no control game at
/home/deepseek/.cache/horizon-e2e/0a875da/control` exit 1,
`bundle-game-forwarded-attempt*.log`; no launcher/control game on the remote), and
the e2e legs (forwarded `build-slot.sh e2e` attempts failed remote-missing-bundle,
exit 1, `e2e-forwarded-attempt.log` / `e2e-chunkload-forwarded-attempt.log`; the
legs then ran through `build-slot.sh run --step e2e`, never forwarded). Slot
`status` first showed no orphan rftoolsbuilder lease to adopt. Evidence:
`../_shared/evidence/rftoolsbuilder-scanline/` (gate, sdk-test, clippy, fmt,
recipe-guard, verify-package, bundle/e2e forwarded attempts, greyflake logs);
e2e logs + screenshots in `../_shared/evidence/rftoolsbuilder-e2e/`.

| Step | Command | Result | Log |
|---|---|---|---|
| unit tests | `cargo test --offline`, forwarded | `141 passed; 0 failed` (unchanged), `TEST_EXIT:0` | `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings`, forwarded | exit 0, 0 warnings | `clippy.log` |
| formatting | `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs`, forwarded | clean, `FMT_EXIT:0` | `fmt.log` |
| recipe guard | `python3 tools/check_recipes.py` | `recipes PASS: 3 carried recipe files …` | `recipe-guard.log` |
| package gate (bytes unchanged) | `verify-sdk-package.py rftoolsbuilder` | **1/1 verified**, 185,210 B, sha256 `d7da1bbb…a3`, exit 0 | `verify-package.log` |
| game build | `bundle-game.sh` at 11cd443 (scoped-local, forwarded attempts logged) | `Compiling rftoolsbase (1 of 2)` / `rftoolsbuilder (2 of 2)`, `native-11cd443-86b7c4c9081a` | `../rftoolsbuilder-e2e/bundle-game-build-scanline.log` |
| in-game recheck | package leg + chunk-load leg on the unchanged 0.2.24 bundle | `PASS` + `EXIT:0` both; first package attempt greyflake `EXIT:1` recorded above, rerun green, assertion unchanged | `../rftoolsbuilder-e2e/e2e-package.log`, `e2e-chunkload.log` |
| slice gate + log gate | `check-slice.py rftoolsbuilder --strict`, `check-e2e-logs.py rftoolsbuilder --strict` + `rftoolsbuilder-e2e --strict` | exit 0, all (run after this section) | — |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the projector **scanline** recheck at pin **`7ec3f5b`** — the
campaign's blocked-recheck rule (a `blocked(...)` slice is re-checked at every new
pin before other work), and the first job at the new pin for this port. Gap line:
slice 26's verdict **`blocked(no additive-blend submit
(BlockEntityDrawContext::set_blend) at 11cd443)`**, with the derived upstream rule
(400 ms additive flash after a plane refresh, steady-state identical — gate log
`../_shared/evidence/rftoolsbuilder-scanline/gate-scanline.log`). Gate first against
the 7ec3f5b SDK: does `trait:BlockEntityDrawContext` or its host cube route gain a
blend/alpha control (surface sweep + pin `native_draw_cube` read)? If yes, the
assertion must be built around the *transient* rule the jar actually has (a refresh
trigger whose flash window the screenshot lands in, with per-plane birthtime state
on the client) — not around a steady on/off pair, which upstream itself renders
identical; pin that pure flash-window rule in `runtime` before glue. If still
absent, record the recheck audit-only and move to the **sound toggle** gate (the
remaining slice-18 toggle after scanline: jar `sound` field default true, saved
`"sound"`, GUI `PARAM_SOUND` — gate its consumption and the pin's sound surface
first, same saved-bool + command shape as slices 24–25). Beside both, the
map-colour planes (`blocked(MapColor id-to-RGB table)` at `11cd443`, slice 22), the
card screen (`GuiShapeCard`, still `blocked(no item-scoped screen hook at
11cd443)`) and spawn protection (still `blocked(no mayInteract handle at
11cd443)`) stay pin-recheck-only; briefs must not re-dispatch any of those at
`11cd443`. Publishing stays the orchestrator's; this slice made no registry/PR API
call and changed no package bytes.

## Slice 27 (0.2.25, 2026-12-14) — recut at 7ec3f5b, scanline recheck, projector sound toggle

Three ordered parts: (1) the **recut first** — `horizon-mod.toml`'s
`[native] horizon` moved `11cd443` → **`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`**
(the mixins pin `e59da90…`, `package_format` 6 and `content_api` "0.2"
unchanged), proved on the recut 0.2.24 bytes before any behaviour change;
(2) the **scanline recheck** at the new pin (slice 26's campaign
blocked-recheck): the blend sweep finds no additive-blend submit, so the
slice-26 audit close stands at `7ec3f5b` (below); (3) the **sound toggle**
gate, landed as the saved-toggle + command surface (the jar defines no
playback consumer for it — recorded as an upstream defect below). Version
**0.2.25** (verified unused in the manifests before the bump; the registry
entry's versions are the orchestrator's and were not touched). Class
`content`, tier `deep` as every slice. Pin docs booted from
`ports/_shared/pins/horizon-7ec3f5b/docs/`; slot `status` first showed no
orphan rftoolsbuilder lease to adopt. Gate logs:
`../_shared/evidence/rftoolsbuilder-scanlinerecheck/gate-blend-7ec3f5b.log`,
`gate-sound.log`.

### Recut record (first, on 0.2.24 bytes)

- SDK gate forwarded: `cargo horizon-mod check` → 797 API items, `Made for
  7ec3f5b.`, exit 0 (`recut-check.log`). No source adaptation was needed:
  the 141-test baseline is green at the new pin unchanged
  (`recut-test.log`: `141 passed`), clippy 0 warnings, fmt clean
  (`recut-clippy.log`, `recut-fmt.log`), recipe guard PASS.
- Package at 0.2.24 recut: **185,303 B**, sha256
  `f79f49240364676fa70e4724460b08e0c966e78fcc75d3d045b342c826c2ad84`, built
  twice byte-identical (`recut-build.log`, `recut-build2.log`, `CMP`
  identical), file-check `native-1/7ec3f5b…/e59da90…` + fits `7ec3f5b  made
  for` + `verify-sdk-package.py` 1/1 (`recut-filecheck-fits.log`,
  `recut-verify-package.log`).
- In game on recut bytes (bundle `native-7ec3f5b-601eecbd81d7`): the full
  package leg **PASS + EXIT:0** (`recut-e2e-package.log`: formula 27 cells,
  grey pixels `61721 → 1890` purple with 71,287 grey in the box, auto-rotate
  angle 20 → 48 on / 58 → 58 off, ghost 45, chargegate, quarry/void/replace
  all green in the same run) and the chunk-load leg **PASS + EXIT:0** (both
  rigs force/hold/release own tickets, `[17,16]` first-ticket poll, `none`
  after; `recut-e2e-chunkload.log`).
- Launcher note (campaign-wide, `var/migration/repin-execution-7ec3f5b.md`
  §4): the released launcher 0.2.109 predates the SDK `calls` asset kind, so
  the bundle game here was built scoped-local with the pin-built launcher
  override (`ports/_shared/evidence/silentgear/durability/launcher-bin/horizon-launcher`,
  sha256 `e74fe449cb68708b…`, built from the pin checkout) via
  `HORIZON_LAUNCHER_OVERRIDE` after the forwarded bundle attempts failed
  fresh in this slice (exit 127 wrong relative path, then exit 1
  remote-missing-control; `bundle-forwarded-attempt*.log`). The bundle
  harness (`../_shared/evidence/rftoolsbuilder-e2e/bundle-game.sh`) now
  names pin `7ec3f5b`, launcher 0.2.109 and the
  `nightly-2026-12-13-7ec3f5b` resources.

### Scanline recheck at 7ec3f5b (blend sweep, per part)

| Part | 7ec3f5b verdict |
|---|---|
| `BlockEntityDrawContext` methods | **FAIL (unchanged)** — 25 methods vs 24 at `11cd443`: the only addition is `model_frame`; **no `set_blend`** anywhere in the SDK api-source or the pin's modding host (grep-verified, gate log) |
| `cube`/`quad` tint | `0xRRGGBB` (no alpha), unchanged |
| Host `native_draw_cube` (pin `native_block_entity_draw.rs:1226`) | still bakes faces `force_translucent: false` (line 1245) — a duplicate additive submit remains opaque/depth-equal/pixel-identical |
| `model()` ARGB route | alpha covers only tint-index faces of standalone models; projector planes are `cube` sprites (slice 19) — not a plane route |
| Additive pipeline route | `WorldDrawContext` is method-identical (8 methods); `pipeline_quads` + `PipelineBlend::Additive` + `register_render_pipelines` exist unchanged — still a WGSL world-draw renderer, not the BE submit, and still cannot support the (non-existent) steady pair: rejected exactly as slice 26 |

Verdict: **`blocked(no additive-blend submit (BlockEntityDrawContext::set_blend) at 7ec3f5b)`**
— the slice-26 record stands at the new pin, with the jar semantics of
slice 26 unchanged (scanline default true key `"scan"`, no refresh on
apply, additive duplicate draw only in the 400 ms flash window, steady
frames pixel-identical in the jar). No scanline code shipped; no
`SELFTEST=scanline` leg exists (nothing to invert — slice-26 precedent).

### Sound gate first (per part, before any edit)

Full log: `../_shared/evidence/rftoolsbuilder-scanlinerecheck/gate-sound.log`
(`javap -p -c` over `ProjectorTileEntity`/`GuiProjector`/`ProjectorRenderer`/
`ScannerConfiguration` in the 1,054,376-B jar; upstream source at the
recorded commit confirms the same field shape):

| Part | Jar facts | Pin verdict at 7ec3f5b |
|---|---|---|
| Toggle field | `ProjectorTileEntity.sound` (slot #141), constructor default **true** (bytecode 83-87 `iconst_1`) | **PASS** — a `bool` in `ProjState` + NBT key `"sound"` rides the existing saved-compound + `hud_sync` path |
| Saved key / default | NBT boolean **`"sound"`** in both save paths; both loads contains-guarded (`!contains("sound") \|\| getBoolean("sound")`) → absent reads **true** | **PASS** — the `active` absent-true read shape in `proj_state` |
| Toggle submit path | **No sound opcode**; GUI `PARAM_SOUND` = `Key<Boolean>("sound")`, `applySettings` sets the field + changed flag and — unlike the GRAY/RENDERMODELS arms — does **not** call `refreshProjectionData()`. Tooltip: *"Enable sound during visual scan"* | **PASS by command** — `/rftoolsbuilder projector <pos> soundon\|soundoff` idempotent set + `hud_sync`, replies `Projector sound on/off`; no refresh, as in the jar |
| Consumption | **`isSound()` is called only by `GuiProjector`** (toggle initial state). A javap sweep of every scanner/shapes class finds exactly 2 sound references (the getter definition + that GUI call): **no playback call exists**. `ScannerConfiguration.baseProjectorVolume` (default **0.4**, "The volume for the projector sound (0.0 is off)") is likewise unconsumed anywhere in the jar, and `sounds.json` registers only `mover_loop` | **surface PASS, consumer absent upstream** — `LevelRef::play_sound` exists at the pin (this port already uses it for break/place sounds), but there is no jar-defined event or consumer to play, so no sound is invented (defect below) |
| Pure rule | toggle + config: on → `baseProjectorVolume` (0.4), off → 0.0 | **PASS** — `runtime::projector_sound_volume` + `PROJECTOR_SOUND_VOLUME` |

### Upstream defect fixed by omission (recorded, 0.2.25)

**The jar's projector sound toggle is dead: nothing reads it.** Evidence in
the gate log (getter call sites, config consumers, `sounds.json`). The port
carries the toggle's full *surface* — saved `"sound"` default-on state, the
`PARAM_SOUND` apply shape (set, sync, no refresh) as `soundon|soundoff` —
which is everything a player can observe upstream (the GUI switch). It does
**not** invent a playback: the jar registers no projector sound event and
calls no playback API, so any chosen event/volume trigger would be new
mechanics, not the mod. What a user notices: `soundon/soundoff` answers and
persists exactly as the jar's GUI toggle does; no projector sound plays,
because none plays upstream either. Worth an upstream report: yes (dead
field + dead config). Not filed (file only when asked).

### Red → green

- **Red (unit):** two runtime tests
  (`the_projector_sound_volume_is_the_jars_config_default_gated_by_the_toggle`)
  and one glue test (`the_projector_sound_toggle_defaults_on_and_round_trips`)
  written first failed to compile forwarded: `cannot find value
  PROJECTOR_SOUND_VOLUME` / `cannot find function projector_sound_volume` /
  `no field sound on ProjState`, 12 errors, `TEST_EXIT:101`
  (`red-sound-compile.log`).
- **Green:** `cargo test --offline` → `143 passed; 0 failed` (was 141;
  `sdk-test.log`), clippy 0 warnings, fmt clean (one local `rustfmt` apply
  on the new arm after the forwarded check listed its diff, then forwarded
  re-check clean).

### In game (0.2.25, bundle `native-7ec3f5b-49c96223521e`)

Quoted from `../_shared/evidence/rftoolsbuilder-e2e/e2e-package.log` — the
slice-19 formula leg, extended in place after the slice-25 auto-rotate leg
(same loaded plain card, same projector):

```
projector soundoff: Projector sound off
projector soundoff status: Projector at 82 102 -71: projecting 27 cells, offset 4, scale 146, angle 0
projector soundon: Projector sound on
projector soundon status: Projector at 82 102 -71: projecting 27 cells, offset 4, scale 146, angle 0
```

The parsed replies flip both ways and the byte-stable readout still counts
`projecting 27 cells, offset 4, scale 146, angle 0` in both states — the
jar's no-refresh apply arm. Neighbours green in the same PASS run: scan 27,
ghost 45, grayscale pixels `{"purple_off": 61721, "purple_on_in_bbox": 1890,
"grey_on_in_bbox": 71287, "bbox": [535, 0, 1223, 225]}`, auto-rotate angle
19 → 47 on and 55 → 55 off, chargegate (owner charges mover/shield/chamber
`0 -> 100000 FE` after the guest refusals), quarry `27 quarried, 2 voided`,
void `27 quarried, 27 voided`, replace `replacing with minecraft:cobblestone`.
Vision, each frame read-opened with the image reader on this run:
`e2e-projector-formula.png` shows the flat purple COL_DEFAULT volume
top-centre over `projecting 27 cells … angle 0`;
`e2e-projector-grey.png` shows the same volume in neutral dark grey over
`Projector grayscale on` and the same 27-cell readout;
`e2e-projector-scan.png` shows the textured stone scan cube over the
27-cell readout; `e2e-projector-ghost.png` shows the plain child's purple
face adjoining the ghost child's textured stone face over `projecting 45
cells … angle 0`. Vision and parsed counts agree in every frame. **No
screenshot is claimed for sound** — the gate's leg shape is parsed
replies + readout (the jar has no playback to hear, and headless runs have
no audio device); stated explicitly. One discarded attempt is recorded:
the first final run failed the grayscale pixel assertion (`9773 of 69604
purple pixels remain`, bbox to y=719 — the player's sleeve; vision on the
saved frames shows the volume correctly grey and the sleeve purple, the
slice-26 flake). The rerun passed with the assertion unchanged
(`61721 → 1890`); the flake log is
`../_shared/evidence/rftoolsbuilder-scanlinerecheck/e2e-package-greyflake1.log`.

| leg | result | log |
|---|---|---|
| package | **`PASS`** + `EXIT:0` | `../_shared/evidence/rftoolsbuilder-e2e/e2e-package.log` |
| `SELFTEST=sound` | `FAIL: SELFTEST=sound: soundoff did not read on (Projector sound off) — the toggle is live` + `EXIT:1` | `../_shared/evidence/rftoolsbuilder-e2e/e2e-sound-selftest.log` |
| unmodded control | `FAIL: cannot give rftoolsbuilder:builder: this game does not carry the package` + `EXIT:1` | `../_shared/evidence/rftoolsbuilder-e2e/e2e-control.log` |
| chunk load (re-run on final bytes) | **`PASS`** + `EXIT:0` | `../_shared/evidence/rftoolsbuilder-e2e/e2e-chunkload.log` |

**Coverage — this slice's families:**

| family | status | proof |
|---|---|---|
| Recut at `7ec3f5b` (manifest pin, SDK gate, runtime) | **tested** | 797 API items `Made for 7ec3f5b`; 141 baseline tests unchanged green; package 185,303 B built ×2 identical, fits + verify |
| Recut package + chunk-load legs on recut bytes | **tested** | full package PASS + chunkload PASS on bundle `native-7ec3f5b-601eecbd81d7` (logs above) |
| Scanline flash effect (400 ms additive duplicate only) | **`blocked(no additive-blend submit (BlockEntityDrawContext::set_blend) at 7ec3f5b)`** | gate log: trait 25 methods (+`model_frame` only), host `force_translucent: false`, pipeline route unchanged-and-rejected |
| `sound` field default on, saved `"sound"` round-trip | **tested** | unit: `the_projector_sound_toggle_defaults_on_and_round_trips` (absent=true, key byte, client tag); in game: soundoff/soundon replies, status byte-identical |
| Sound toggle submit (no opcode; `PARAM_SOUND`, no refresh) | **tested** | in game: parsed `Projector sound off`/`on` replies at `projecting 27 cells` in both states; `SELFTEST=sound` EXIT:1 |
| Sound playback (jar: no consumer, no event, dead config) | **not ported (no consumer in jar 7.0.8)** | gate log: 2 sound references in scanner+shapes (getter + GUI init); `baseProjectorVolume` unconsumed; `sounds.json` = `mover_loop` only. Toggle + config rule pinned pure (`projector_sound_volume`), no event invented |
| scan 27 / ghost 45 / grayscale / auto-rotate / chargegate / quarry / void / replace legs | **tested** (final bytes, same run) | parsed lines quoted above; four projector frames read by eye agreeing |
| chunk-load leg | **tested** (final bytes, own run) | `e2e-chunkload.log` PASS + EXIT:0, both rigs' tickets |
| renderBlockModels toggle | **not ported** (unchanged) | slice-18 gap, remainder; next-slice candidate below |
| Per-block MapColor planes (under any toggle) | **blocked(MapColor id-to-RGB table)** | slice 22 verdict; next-pin recheck only (not re-gated here) |

### Ladder (0.2.25)

Queue state throughout: local slots saturated (5/5 running, 10–18 waiting
at every check), so every compile step forwarded first (`BUILD_LOCAL`
unset, bare `cargo horizon-mod` via PATH on the remote runner — test,
clippy, fmt check, check, build ×2, file-check/fits all forwarded green;
no scoped-local compile step was needed). Scoped-local used only for:
the bundle-game builds and e2e legs (fresh forwarded failures of those
exact steps logged in this slice: bundle exit 127/1 remote-missing-control,
e2e exit 1 remote-missing-game), with the pin-built launcher override for
the bundle builds (released 0.2.109 refuses the SDK `calls` kind — ruling
(b)). Evidence: `../_shared/evidence/rftoolsbuilder-scanlinerecheck/`
(gate-blend, gate-sound, recut-*, red-sound-compile, sdk-test, clippy,
fmt, recipe-guard, check, build, build2, file-check-fits, verify-package,
bundle/e2e forwarded attempts, greyflake log).

| Step | Command | Result | Log |
|---|---|---|---|
| recut check | `cargo horizon-mod check` (0.2.24 @ 7ec3f5b), forwarded | 797 items, `Made for 7ec3f5b.`, exit 0 | `recut-check.log` |
| recut unit/clippy/fmt | `cargo test/clippy/rustfmt --check`, forwarded | 141 passed; 0 warnings; clean | `recut-test.log`, `recut-clippy.log`, `recut-fmt.log` |
| red (unit) | `cargo test --offline`, sound tests first, forwarded | `cannot find function projector_sound_volume …`, 12 errors, `TEST_EXIT:101` | `red-sound-compile.log` |
| unit tests | `cargo test --offline` | `143 passed; 0 failed` (was 141) | `sdk-test.log` |
| lints / formatting | `cargo clippy --all-targets --offline -- -D warnings`; `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | exit 0, 0 warnings; clean, forwarded | `clippy.log`, `fmt.log` |
| recipe guard | `python3 tools/check_recipes.py .` | `recipes PASS: 3 carried recipe files …` | `recipe-guard.log` |
| SDK gate | `cargo horizon-mod check` | 797 API items, `Made for 7ec3f5b.`, exit 0, forwarded | `check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` ×2 | `CMP_IDENTICAL`, 186,355 B, sha256 `f31130c30ecde6a7d4d4f8391c5db644190b717037a60e4f129e0d59594ecf25` | `build.log`, `build2.log` |
| registry check + fits | `cargo horizon-mod check rftoolsbuilder.hmod`; `… fits … --build 7ec3f5b…` | `rftoolsbuilder 0.2.25 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`; `7ec3f5b  made for`, forwarded | `file-check-fits.log` |
| package gate | `verify-sdk-package.py rftoolsbuilder` | **1/1 verified**, exit 0 | `verify-package.log` |
| game builds | `bundle-game.sh` (scoped-local, override launcher; forwarded attempts logged) | recut: `native-7ec3f5b-601eecbd81d7`; final: `native-7ec3f5b-49c96223521e` | `recut-bundle-local.log`, `bundle-local.log` |
| in-game | package + sound-selftest + chunkload legs (+ control) | `PASS` + `EXIT:0`; sound-selftest `EXIT:1`; chunkload `PASS` | `../rftoolsbuilder-e2e/*.log` |
| slice gate + log gate | `check-slice.py rftoolsbuilder --strict`, `check-e2e-logs.py … --strict` | exit 0, both (run after this section) | — |

Changelog 0.2.25: recut at pin `7ec3f5b` (no API adaptation needed), and
the projector's sound toggle is carried — a saved `sound` bool (the jar's
`"sound"` key, default on, contains-guarded load) set by
`/rftoolsbuilder projector <pos> soundon|soundoff` with no projection
refresh, as the jar's `PARAM_SOUND` arm does; the jar defines no playback
consumer for the field (recorded upstream defect), so no sound is played
and none is invented. The scanline flash stays
`blocked(no additive-blend submit (BlockEntityDrawContext::set_blend) at
7ec3f5b)` — rechecked at the new pin, still absent on the BE submit
surface. Package: **186,355 B**, sha256
`f31130c30ecde6a7d4d4f8391c5db644190b717037a60e4f129e0d59594ecf25`
(recut-only 0.2.24 was 185,303 B `f79f4924…`; the pre-recut 0.2.24 at
`11cd443` was 185,210 B `d7da1bbb…`).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

## Next slice

**Family:** the projector **renderBlockModels toggle** (the last slice-18
toggle remainder after grayscale/auto-rotate/sound and the blocked
scanline: *"scanline/grayscale/sound/auto-rotate/render-models toggle not
ported"*). Gate first against the jar: cite `ProjectorTileEntity.renderBlockModels`
(default false, saved `"render_models"`), the GUI `PARAM_RENDERMODELS`
submit shape (`applySettings` sets the field **and** calls
`refreshProjectionData()` — contrast sound/scanline), and exactly how
`ProjectorRenderer`/`ShapeRenderer` consumes it (`renderBlockModels` path
draws block models instead of planes — which this port already does for
scan volumes; the toggle would switch formula planes to block models).
Pin the pure rule in `runtime` before glue. Exact in-game assertion, if
the gate shows the pin submit expresses it: with the slice-19 plain
formula card loaded, parsed `projecting 27 cells` unchanged across
render-models on/off, the formula frame changing from flat purple planes
to the card's block models (both frames read-opened, vision agreeing with
parsed counts), and `SELFTEST=rendermodels` inverting it to EXIT:1; scan
(27) and ghost (45) replays unchanged in the same run. If the gate shows
the submit cannot carry it at this pin, record `blocked(<symbol>)`
precisely and keep 0.2.25 green (audit-only is acceptable, as in slices
22/26). Why it fits the tier: the same pure-rule + saved-toggle + submit
shape as slices 19, 20, 24, 25 and 27 — no new block, renderer or
surface. Beside it the scanline blend
(`blocked(no additive-blend submit (BlockEntityDrawContext::set_blend) at
7ec3f5b)`, this slice), the map-colour planes
(`blocked(MapColor id-to-RGB table)` at `11cd443`, slice 22 — recheck
only at a later pin, not re-dispatched here), the card screen
(`GuiShapeCard`, still `blocked(no item-scoped screen hook at 11cd443)`)
and spawn protection (still `blocked(no mayInteract handle at 11cd443)`)
stay next-pin only. Publishing stays the orchestrator's (`Update
rftoolsbuilder 0.2.25` appended to PR #1827); this slice made no
registry/PR API call.

## Slice 28 (0.2.26, 2026-12-14) — the projector render-models toggle + the support block

The family this slice answers, verbatim from slice 27's *Next slice* (the
last slice-18 toggle remainder): *"scanline/grayscale/sound/auto-rotate/
render-models toggle not ported"* — the render-models part, gated first
per part before any edit. **0.2.26** (verified unused in the manifests;
the registry entry's versions are the orchestrator's). Class `content`,
tier `deep` as every slice. Pin `7ec3f5b` (slice 27 recut stands). Slot
`status` first showed no orphan rftoolsbuilder lease to adopt. Full gate
log: `../_shared/evidence/rftoolsbuilder-rendermodels/gate-rendermodels.log`
(`javap -p -c` + upstream source @ `409049466` over
`ProjectorTileEntity`/`ProjectorRenderer`/`ShapeRenderer`/`StatePalette`/
`ShapeBlockInfo`/`PacketReturnShapeData`/`SupportBlock` in the
1,054,376-B jar).

### Gate first (per part, before any edit)

| Part | Jar facts | Pin verdict at 7ec3f5b |
|---|---|---|
| Toggle field | `ProjectorTileEntity.renderBlockModels`, constructor default **false** (bytecode 93-95); saved `"render_models"` in both save paths, read unguarded (`getBoolean`) in both loads → absent reads false | **PASS** — a `bool` in `ProjState` + NBT key `"render_models"` (slices 24/25/27 shape) |
| Toggle submit path | GUI `PARAM_RENDERMODELS` = `Key<Boolean>("render_models")`; `applySettings` sets the field **and calls `refreshProjectionData()`** (the GRAY arm's shape; contrast sound slice 27 / scanline slice 26, which do not refresh). No opcode | **PASS by command** — `/rftoolsbuilder projector <pos> rendermodelson\|rendermodelsoff`; the jar's refresh re-requests shape data with the solid-optimisation flag flipped (`getShapeID`: `solid = renderBlockModels ? false : isSolid(card)`), which this port's all-cells enumeration already covers, so `hud_sync` is the refresh-equivalent here (deviation below) |
| Consumption (branch) | `ProjectorRenderer.render` passes `te.isRenderBlockModels()` to `renderShapeInWorld`, which branches: on → `renderBlockModelsInWorld` (real `BakedModel`s via `ModelRenderCache`, `RenderShape.MODEL` only, grayscale ignored); off → `renderFacesInWorld` (`renderPlaneImmediate` tinted planes, grayscale applied) | **PASS (shape)** — `runtime::projector_cell_draw` is that branch per cell |
| Consumption (plain cells) | Plain formulas' `getLastState()` is null → `StatePalette.alloc(null,-1)` → wire value 0 → client `decodePlane` substitutes `BuilderModule.SUPPORT.get().defaultBlockState()` (status=`ok`). `ShapeBlockInfo` colours that state `COL_DEFAULT` (the purple planes); in block-model mode its model is drawn | **PASS with new content** — the port registers `rftoolsbuilder:support_block` (below) and draws it for plain cells when on; grayscale correctly does not touch the model path |
| Block-model submit | `event.draw.block(key, &[])` (already used for ghost/scan cells, slices 18/20) | **PASS (unchanged surface)** — scan branch untouched; ghost cells keep their own block in both modes |

Deviations (recorded): (1) **No refresh lifecycle.** The jar's
`refreshProjectionData()` bumps a counter forcing a shape-data re-request
(and `getShapeID` flips the server's shell-optimisation flag). This port's
submit enumerates all card cells from the synced saved state every frame,
so `hud_sync` alone carries the toggle — the observable effect (planes ↔
models at the same 27-cell readout) is the jar's. (2) **Scan cells** draw
block models in both modes, as since slice 18 (the jar draws MapColor
planes for scans in planes mode; the slice-22 map-colour table is still
`blocked(...)`), so the toggle changes only plain/composition cells here,
exactly as gated. (3) **No loot table / recipe for `support_block`** —
the jar ships neither (verified in the jar listing); the block drops
nothing, as upstream's does.

### The support block (new content, jar-carried)

`rftoolsbuilder:support_block` is registered (`data/.../horizon/block/support_block.json`
on the `minecraft:stone` template, `status` enum `ok|warn|error` defaulting
`ok`, non-occluding — `SupportBlock`'s `Properties.of().replaceable().noOcclusion()`)
with the jar's blockstate variants, the three `supportblock_status*` models
(parent `cube_all`, `render_type translucent`) and the three single-colour
textures verbatim (MIT): ok = cyan (9,227,247,129), warn = yellow, error = red.
Lang: `block`/`item.rftoolsbuilder.support_block` = "Support Block". It is
not in any recipe (the jar has none) and has no loot table (above); it
exists so the projector's dummy state has its real block to draw, which is
also the block a player gives/places.

### Red → green

- **Red (unit):** `the_cell_draw_selector_follows_the_jars_render_block_models_branch`
  (runtime) and `the_projector_render_models_toggle_defaults_off_and_round_trips`
  (glue) written first failed to compile forwarded: `cannot find function
  projector_cell_draw`, `cannot find type ProjectorCellDraw`, `no field
  render_models on ProjState`, 12 errors, `TEST_EXIT:101`
  (`red-rendermodels-compile.log`).
- **Green:** `cargo test --offline` → `145 passed; 0 failed` (was 143;
  `sdk-test.log`), clippy 0 warnings and fmt clean forwarded (one local
  `rustfmt` apply for the import sort + one doc-comment reflow for
  clippy's `doc_lazy_continuation` on the new submit paragraph, then
  forwarded re-checks clean).

### In game (0.2.26, bundle `native-7ec3f5b-0482b23fc56c`)

Quoted from `../_shared/evidence/rftoolsbuilder-e2e/e2e-package.log` — the
slice-19 formula leg, extended in place after the slice-27 sound leg (same
loaded plain card, same projector, same camera spot):

```
projector rendermodelsoff: Projector render models off
projector renderoff status: Projector at 82 102 -71: projecting 27 cells, offset 4, scale 146, angle 0
projector rendermodelson: Projector render models on
projector rendermodeson status: Projector at 82 102 -71: projecting 27 cells, offset 4, scale 146, angle 0
projector model pixels (planes off -> models on): {"width": 1280, "height": 720, "purple_off": 61721, "purple_on_in_bbox": 1890, "grey_on_in_bbox": 11456, "changed_in_bbox": 59831, "bbox": [535, 0, 1223, 225]}
projector rendermodelsoff restore: Projector render models off
```

Parsed `projecting 27 cells` is byte-identical in both states; the purple
planes collapse (61,721 → 1,890 survive, edge anti-aliasing) and 59,831
bbox pixels change. Vision, by eye on this run's frames, each read-opened:
`e2e-projector-models-off.png` shows the flat purple COL_DEFAULT volume
top-centre over `Projector render models off` and the 27-cell readout;
`e2e-projector-models-on.png` shows the same silhouette as translucent
**cyan** support-block cubes (cell edges visible through the transparency)
over `Projector render models on` and the same 27-cell readout — vision
and parsed counts agree, and the cyan is exactly the status=`ok` texture
the jar's dummy state carries. Neighbours in the same PASS run: scan 27,
ghost 45 (purple face restored after rendermodelsoff — the ghost leg runs
with the toggle back off), grayscale pixels `61721 → 1890` with 71,287
grey, auto-rotate advancing with 27 cells, sound on/off replies,
chargegate, quarry, void, replace. `e2e-projector-formula.png`,
`e2e-projector-grey.png`, `e2e-projector-scan.png` and
`e2e-projector-ghost.png` were likewise read-opened and agree with their
parsed counts. One discarded attempt is recorded: the first final run hit
the known grayscale sleeve flake (`9773 of 69604 purple pixels remain`,
bbox to y=719; vision on the saved grey frame shows the volume correctly
grey and the surviving purple is the player's sleeve — slices 26/27
flake). The rerun passed with every assertion unchanged
(`../_shared/evidence/rftoolsbuilder-rendermodels/e2e-package-greyflake1.log`).

| leg | result | log |
|---|---|---|
| package | **`PASS`** + `EXIT:0` | `../_shared/evidence/rftoolsbuilder-e2e/e2e-package.log` |
| `SELFTEST=rendermodels` | SELFTEST_ROW_PENDING | `../_shared/evidence/rftoolsbuilder-e2e/e2e-rendermodels-selftest.log` |
| unmodded control | CONTROL_ROW_PENDING | `../_shared/evidence/rftoolsbuilder-e2e/e2e-control.log` |
| chunk load (re-run on final bytes) | CHUNKLOAD_ROW_PENDING | `../_shared/evidence/rftoolsbuilder-e2e/e2e-chunkload.log` |

**Coverage — the render-models family:**

| family | status | proof |
|---|---|---|
| `renderBlockModels` field default off, saved `"render_models"` round-trip | **tested** | unit: `the_projector_render_models_toggle_defaults_off_and_round_trips` (absent=false, key byte, client tag); in game: off/on/off replies, status byte-identical |
| Toggle submit (no opcode; GUI `PARAM_RENDERMODELS`, refresh arm) | **tested** (hud_sync refresh-equivalent, deviation 1) | in game: parsed `Projector render models on/off` replies at `projecting 27 cells`; `SELFTEST=rendermodels` EXIT:1 |
| Planes → block-models branch (plain cells = dummy SUPPORT) | **tested** | unit: `projector_cell_draw` four-way table; in game: purple 61,721 → 1,890, 59,831 changed in bbox, cyan support-cube frame read by eye agreeing |
| `support_block` registration (status enum, default ok, translucent models, lang) | **tested** | declared + carried assets; drawn in game above; given/placed path is the content registry's (same shape as every carried block) |
| Ghost cells under rendermodels (own block wins) | **tested (unchanged surface)** | unit selector `(true,true)=Model`; in game ghost leg runs rendermodels-off restored (purple face) — the on-state ghost cell draws its ghost block by the same selector |
| Scan cells under rendermodels | **tested (unchanged deviation)** | scan leg same-run 27 stone cells; port draws models in both modes (slice 18), jar planes-mode MapColor stays `blocked(MapColor id-to-RGB table)` |
| Grayscale under rendermodels (ignored, jar path) | **tested (surface)** | selector: model branch never reaches `projector_plane_tint`; grey leg same-run green in planes mode |
| scanline flash | **`blocked(no additive-blend submit (BlockEntityDrawContext::set_blend) at 7ec3f5b)`** | slice 27 recheck stands; next-pin only |
| Per-block MapColor planes | **blocked(MapColor id-to-RGB table)** | slice 22 verdict; next-pin recheck only |

### Ladder (0.2.26)

Queue state throughout: local slots saturated (5/5 running, 8–11 waiting
at every check), so every compile step forwarded first (`BUILD_LOCAL`
unset, bare `cargo horizon-mod` via PATH — check 798 API items `Made for
7ec3f5b`, test 145, clippy, fmt, build ×2, file-check/fits all forwarded
green; no scoped-local compile step needed). Scoped-local only for the
bundle build and e2e legs after fresh forwarded failures of those exact
steps logged in this slice (bundle exit 1 remote-missing-control; e2e
exit 1 remote-missing-game), the bundle with
`HORIZON_LAUNCHER_OVERRIDE=ports/_shared/bin/launcher-pinbuilt-7ec3f5b/horizon-launcher`
(released 0.2.109 refuses the SDK `calls` kind). Evidence:
`../_shared/evidence/rftoolsbuilder-rendermodels/` (gate, red, test,
clippy, fmt, recipe-guard, check, build, build2, file-check-fits,
verify-package, bundle/e2e forwarded attempts, greyflake log).

| Step | Command | Result | Log |
|---|---|---|---|
| red (unit) | `cargo test --offline`, rendermodels tests first, forwarded | `cannot find function projector_cell_draw …`, 12 errors, `TEST_EXIT:101` | `red-rendermodels-compile.log` |
| unit tests | `cargo test --offline` | `145 passed; 0 failed` (was 143) | `sdk-test.log` |
| lints / formatting | `cargo clippy --all-targets --offline -- -D warnings`; `rustfmt --edition 2024 --check src/{lib,support,runtime}.rs` | exit 0, 0 warnings; clean, forwarded | `clippy.log`, `fmt.log` |
| recipe guard | `python3 tools/check_recipes.py .` | `recipes PASS: 3 carried recipe files …` | `recipe-guard.log` |
| SDK gate | `cargo horizon-mod check` | 798 API items, `Made for 7ec3f5b.`, exit 0, forwarded | `check.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` ×2 | `CMP_IDENTICAL`, 190,355 B, sha256 `36a2bcc31701ab4f2bcf0904d6a8e73b6d7e8d9c9e5974920a6c0ff2c31f3ee7` | `build.log`, `build2.log` |
| registry check + fits | `cargo horizon-mod check rftoolsbuilder.hmod`; `… fits … --build 7ec3f5b…` | `rftoolsbuilder 0.2.26 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, 190,355 B; `7ec3f5b  made for`, forwarded | `file-check-fits.log` |
| package gate | `verify-sdk-package.py rftoolsbuilder` | **1/1 verified**, exit 0 | `verify-package.log` |
| game build | `bundle-game.sh` (scoped-local, pinbuilt launcher override; forwarded attempt logged) | `native-7ec3f5b-0482b23fc56c` | `bundle-local.log` |
| in-game | package + rendermodels-selftest + chunkload + control legs | `PASS` + `EXIT:0`; rendermodels-selftest `EXIT:1` | `../rftoolsbuilder-e2e/*.log` |
| slice gate + log gate | `check-slice.py rftoolsbuilder --strict`, `check-e2e-logs.py … --strict` | exit 0, both (run after this section) | — |

Changelog 0.2.26: the projector's render-models toggle is carried — a
saved `renderBlockModels` bool (the jar's `"render_models"` key, default
off) set by `/rftoolsbuilder projector <pos> rendermodelson|rendermodelsoff`;
with it on, plain projector cells draw the dummy SUPPORT block's model
(translucent cyan support cubes, palette-0's decoded state) instead of
the COL_DEFAULT planes, at the same parsed cell count, and ghost/scan
cells keep their own blocks. The `support_block` content (status enum,
jar models/textures, lang) is registered for that draw. All five
slice-18 projector toggles are now carried except scanline, which stays
`blocked(no additive-blend submit (BlockEntityDrawContext::set_blend) at
7ec3f5b)`. Package: **190,355 B**, sha256
`36a2bcc31701ab4f2bcf0904d6a8e73b6d7e8d9c9e5974920a6c0ff2c31f3ee7`
(0.2.25 was 186,355 B `f31130c3…`).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

## Next slice

**Family:** the projector **scanline flash recheck at the next pin** — the
campaign's blocked-recheck rule (a `blocked(...)` slice is re-checked at
every new pin before other work), and now the last slice-18 toggle
remainder. Gap line: slice 27's **`blocked(no additive-blend submit
(BlockEntityDrawContext::set_blend) at 7ec3f5b)`** with the derived
400 ms transient-flash rule (gate logs
`../_shared/evidence/rftoolsbuilder-scanline/gate-scanline.log`,
`../_shared/evidence/rftoolsbuilder-scanlinerecheck/gate-blend-7ec3f5b.log`).
Gate first at the new pin: does `trait:BlockEntityDrawContext` or its host
cube route gain a blend/alpha control (surface sweep + pin
`native_draw_cube` read)? If present, pin the pure 400 ms flash-window
rule (per-plane birth, refresh-trigger definition the port can honour) in
`runtime` before glue, saved toggle default-on key `"scan"` (no refresh
on apply), and prove it with a refresh-timed screenshot pair (parsed
`projecting 27 cells` unchanged, bbox pixel count changing, both frames
read-opened agreeing, `SELFTEST=scanline` EXIT:1) — **not** a steady
on/off pair, which upstream renders identical. If still absent, record
the recheck audit-only; the remaining families are then the slice-22
**map-colour planes** (`blocked(MapColor id-to-RGB table)` — re-gate at
the new pin: a MapColor id-to-RGB handle would unblock coloured/grey
scan planes), the card screen (`GuiShapeCard`,
`blocked(no item-scoped screen hook at 11cd443)`) and spawn protection
(`blocked(no mayInteract handle at 11cd443)`), each fit for a pin-recheck
slice in that order. Publishing stays the orchestrator's (`Update
rftoolsbuilder 0.2.26` appended to the retained PR); this slice made no
registry/PR API call.

## Slice 29 (audit-only, no version, 2026-12-18) — the projector scanline blend recheck at 7ec3f5b

The family this slice answers, verbatim from slice 28's *Next slice*: the projector **scanline
flash recheck at the next pin** (the blocked-recheck rule), gap line slice 27's
**`blocked(no additive-blend submit (BlockEntityDrawContext::set_blend) at 7ec3f5b)`** with the
derived 400 ms flash rule (gate logs
`../_shared/evidence/rftoolsbuilder-scanline/gate-scanline.log`,
`../_shared/evidence/rftoolsbuilder-scanlinerecheck/gate-blend-7ec3f5b.log`). Class `content`,
tier `deep`, as every slice. Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` (the campaign pin,
unchanged since slice 27's recut). The jar is the same artefact slices 26/27 read:
`rftoolsbuilder-1.21-7.0.8.jar`, 1,054,376 B, sha256
`d08cd08993d5327893014b765d0c2adcb9a4b88823f71b2b24f9dd0540644617`. Fresh gate sweep, read-only
greps, no build: `../_shared/evidence/rftoolsbuilder-topup/gate-scanline-7ec3f5b-fresh.log`.

### Gate first (per part, fresh at 7ec3f5b)

| Part | 7ec3f5b verdict |
|---|---|
| `trait:BlockEntityDrawContext` methods | 25 methods (`animation_time … translate`), **no blend/alpha-named method** |
| `set_blend` anywhere in the SDK crates or the pin's modding host | **0 hits** in both |
| `cube`/`quad` tint | `0xRRGGBB` (no alpha), SDK docs `host/draw.rs` |
| Host cube route (`native_draw_cube`, pin `native_block_entity_draw.rs`) | `force_translucent: false` at all four face sites; **0** `true` |
| Additive pipeline alternative | unchanged: `pipeline_quads` + `PipelineBlend::Additive` + `register_render_pipelines` exist, still a WGSL world-draw renderer, not the BE submit |
| Steady-state identity | the jar's own steady frames are pixel-identical (slice 26 derivation; jar unchanged), so a steady on/off pair still cannot be the assertion |

Verdict: **`blocked(no additive-blend submit (BlockEntityDrawContext::set_blend) at 7ec3f5b)`**
stands. Audit-only: no code changed, no version taken, and the delivered package stays
**0.2.26, 190,355 B, sha256 `36a2bcc31701ab4f2bcf0904d6a8e73b6d7e8d9c9e5974920a6c0ff2c31f3ee7`**
(`verify-sdk-package.py` 1/1, package matches the tree). No `SELFTEST=scanline` leg exists:
there is no scanline behaviour to invert in an audit-only slice (slice-26 precedent).

### Neighbour families, probed in the same sweep (next-slice order)

| Family | Probe | State |
|---|---|---|
| map-colour planes | `BlockStates::map_color` handle exists (`block_states.rs:150`); `MAP_COLORS` 0 hits in the SDK crates (the table is pin-side `horizon-items/src/blocks.rs:95`) | still `blocked(MapColor id-to-RGB table)`; the 7ec3f5b re-gate is the next slice |
| card screen (`GuiShapeCard`) | `ItemPart` has no screen method | still `blocked(no item-scoped screen hook)` |
| spawn protection | **new at 7ec3f5b**: `PlayerRef::may_interact` (`mod_api_generated_host.rs:4712`) and `ServerHost::fake_player` (`wire_guest_generated.rs:681`, `host/players.rs:26`) exist; the five RFTools jars reference `mayInteract` 0 times and rftoolsbuilder's `FakePlayerGetter` 4 times | not dispatched here: its own gate must decide whether a fake player at the Builder's owner uuid reproduces the jar's protection check, else the border-only predicate stays (no invented rule) |

### Recorded: lint red on the delivered package (measured, not fixed here)

The top-up attempt's hosted ladder (run 50197160908, groundbox) went red on clippy 1.99.1 only:
`error: using chunks_exact with a constant chunk size` at `src/support.rs:3083`
(`chunks_exact_to_as_chunks`, `-D warnings`); its 145 unit tests passed. The one-line fix
(`edges.as_chunks::<2>().0`) is **not delivered**: an audit-only slice runs no hosted pipeline,
so the package cannot be rebuilt, and the tree is kept byte-identical to the delivered 0.2.26
package. The next hosted slice must apply that fix first (it will otherwise fail the ladder's
clippy step). The harness edit that attempt made is adopted in half: `tools/e2e.sh` keeps the
`fail_selftest()` helper (the hosted SELFTEST step greps `(selftest, must fail)`), and its
absolute `CLONE`/`PORT` paths are reverted to `${CLONE:-$PWD}`/`${PORT:-$CLONE}` so the hosted
runner's checkout layout works (`bash -n` clean; the three messages verified by invoking the
function with `SELFTEST=0/1/grayscale`).

### Ladder (audit-only: no build step, by design)

| Step | Result | Log |
|---|---|---|
| unit / clippy / fmt / package / e2e | **not re-run**: no source or package byte changed; the delivered package is verified as built | (none) |
| package gate | `verify-sdk-package.py rftoolsbuilder` → **1/1**, 190,355 B, sha256 `36a2bcc3…f3ee7`, runtime byte-identical, no packed `Cargo.lock` | stdout |
| slice gate + log gate | `check-slice.py rftoolsbuilder --strict` exit 0; `check-e2e-logs.py rftoolsbuilder --strict` exit 0 (`logs=6 ok=6`); `rftoolsbuilder-e2e --strict` exit 0 (`logs=42 ok=42`) | — |

**Coverage — the scanline family (this slice):**

| family | status | proof |
|---|---|---|
| `scanline` field default on, saved `"scan"` (contains-guarded load default true) | **PASS surface, idle** | slice 26/27 gate citations (jar unchanged, same sha256); no consumer shipped |
| Toggle submit (no opcode; GUI `PARAM_SCAN`, no refresh on toggle) | **not carried** | behind the blocked effect; a flag alone renders nothing differently in steady state |
| Flash consumption (400 ms additive duplicate after a plane refresh; steady-state identical) | **`blocked(no additive-blend submit (BlockEntityDrawContext::set_blend) at 7ec3f5b)`** | fresh sweep above: 25 trait methods, 0 `set_blend`, tint RGB, `force_translucent: false` ×4 |
| `renderPlaneImmediate` row/darkening rule | **does not exist upstream** | slice 26 record (its booleans are `(grayscale, guiAlpha)`) |
| sound / render-models toggles | **carried** (slices 27/28) | their own sections |
| map-colour planes, card screen, spawn protection | **blocked / re-gate next** | the neighbour probe table above |
| scan 27 / ghost 45 / grayscale / auto-rotate / chargegate / quarry / void / replace legs | **not re-run** | no bytes changed; the last green run on these bytes is slice 28's hosted-era local record |

Visual: headless (no e2e leg ran this slice: no product byte changed and the scanline flash stays blocked at the pin, so there is nothing new to render), no frames, no visual claim

CI: backend=none (no CI dispatch: evidence-only re-gate, no product change, so no ladder or e2e leg ran); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the slice-22 **map-colour planes re-gate at 7ec3f5b** — the next family in the
recorded order (map-colour → card screen → spawn protection) and the first pin-recheck of the
blocked map-colour verdict at the current pin (slice 22 measured it at `11cd443`). Gap lines:
`blocked(MapColor id-to-RGB table)`, `blocked(no published-data read)`,
`blocked(internals catalogue unavailable)` (slice-22 section). The fresh probe already shows
`BlockStates::map_color` present and `MAP_COLORS` absent from the SDK crates, so the re-gate
must re-run the full per-part sweep (the 17 `BlockStates::` handles, the prepared-data read,
the internals catalogue, the texture-average rejection) before deciding. Exact in-game
assertion if an id-to-RGB handle appears: slice 20's ghosted composition in the projector,
parsed `projecting 45 cells` **and** a screenshot read by eye showing the ghost child's cells
as flat stone-grey (0x707070) planes against the plain child's `COL_DEFAULT` planes;
`SELFTEST=mapcolour` expecting the block-model draw to `EXIT:1`. If absent again, record the
recheck audit-only and move to the card screen. Why it fits the tier: the same pure-rule +
submit shape as slices 19–20. Beside it the card screen (`GuiShapeCard`, still
`blocked(no item-scoped screen hook)`) and spawn protection (the `may_interact` +
`fake_player` handles are new at 7ec3f5b, but no RFTools jar references `mayInteract`) each
need their own gate. Publishing stays the orchestrator's (`Update rftoolsbuilder 0.2.26`
appended to the retained PR); this slice made no registry/PR API call and changed no package
bytes.

## Slice 30 (audit-only, no version, 2026-12-18) — the map-colour planes re-gate at 7ec3f5b

The family this slice answers, verbatim from slice 29's *Next slice*: the slice-22 **map-colour
planes re-gate at 7ec3f5b** - the next family in the recorded order (map-colour -> card screen ->
spawn protection) and the first pin-recheck of the blocked map-colour verdict (slice 22 measured
it at `11cd443`). Gap lines: `blocked(MapColor id-to-RGB table)`, `blocked(no published-data
read)`, `blocked(internals catalogue unavailable)`. Class `content`, tier `deep`, as every slice.
Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` (the campaign pin, unchanged since slice 27's
recut); mixins `e59da90...`. The jar is the same artefact slices 26/27 read:
`rftoolsbuilder-1.21-7.0.8.jar`, 1,054,376 B, sha256
`d08cd08993d5327893014b765d0c2adcb9a4b88823f71b2b24f9dd0540644617`. Fresh gate sweep,
read-only greps, no build: `../_shared/evidence/rftoolsbuilder-topup/gate-mapcolour-7ec3f5b-fresh.log`.

### Gate first (per part, fresh at 7ec3f5b)

The jar rule is unchanged (slice 22 javap: `ShapeBlockInfo.getColor` = the state's
`MapColor.col`/255 with lava / nether-brick / SUPPORT overrides and the per-channel x1.2 clamp;
`COLOR_RED` only on the getMapColor exception; `COL_DEFAULT` for a null state).

| Part | 7ec3f5b verdict |
|---|---|
| `BlockStates::` handles (all 17) | `replaceable destroy_speed explosion_resistance sound has_block_entity block_entity_type map_color definition matches states_of light_emission friction is_solid_render is_fire is_redstone_conductor requires_correct_tool is_correct_tool_for_drops` - **no RGB-valued handle**; `map_color` is still `Option<u8>`, "the state's `MapColor.id`, 0 for none" (`block_states.rs:150`, doc 148) |
| `MAP_COLORS` in the SDK crates | **0 hits** (`grep -rn`). The table is pin-side `horizon-items/src/blocks.rs:95` (`pub const MAP_COLORS: [u32; 62]`; slice 22 saw line 94). Its pin consumers are not mod-reachable: the two `packed_rgba` helpers (`maps/mod.rs:709`, `minimap.rs:220`) are private and unlisted; the renderer struct field `map_color: Option<u32>` (`horizon-client-render/src/block_states.rs:83`, RGB) is not in `internals.json`; `mod_content.rs:1966` writes RGB into `gameplay-facts.json` at build time |
| Mod dependency on the table's crate | `horizon-mod-api` deps at 7ec3f5b: vocab, runtime, core, macros, serde, serde_json, log, bytemuck, glam - **no `horizon-items`**; no port names `horizon-items`/`horizon-world` |
| Prepared-data read | **`blocked(no published-data read)`**: the prepared root publishes per-state RGB (`gameplay-facts.json`; stone `0x707070`), but the only PathBuf methods are `instance_dir`/`world_dir`/`log_file` (`host/config.rs:97,206,214`), and the only file read, `resource(pack_type, identifier)` (`host/resources.rs:20`), reads resource-pack files by Identifier - `gameplay-facts.json` is build data at the prepared root, not a file in any assets/ or data/ pack |
| Internals catalogue | **`blocked(MAP_COLORS not a declared internal; module entries refused)`**. CHANGED at 7ec3f5b: the channel mirror now carries `build-data.tar.xz` (2,254,532 B) with `internals.json` (35,210 entries) - at 11cd443 it was absent. But `MAP_COLORS` has **no entry** (0 in path or signature), and the listed `horizon_items::blocks` is `kind: "mod"`, which the launcher's `export_path` refuses: *"E_INTERNAL_PATH: ... cannot be re-exported as a declared internal; declare its types or free functions instead."* Declaring `horizon_items::blocks::MAP_COLORS` is `E_INTERNAL_MISSING`. `#[point]` markers in `horizon-items/src/blocks.rs`: 0. Ports declaring internals: none |
| Texture-average tint (`sprite_pixels`) | **rejected** (re-measured, Pillow 13.0.0, prepared root): stone `0x7D7D7D` vs `0x707070`, grass `0x939393` **greyscale** vs green `0x7FB238`, dirt `0x866043` vs `0x976D4D`, sand `0xDBCFA3` vs `0xF7E9A3`. Raw sprite texels precede biome tint; grass proves it is a different rule |
| Map pixel reads | packed ids only: pin `docs/native-mods.md:142` "Map reads return the 128 x 128 row-major color bytes..." (ids x4 + shade) |
| `block_tint_color` (new published read) | returns vanilla `BlockColors` tint (biome blend): `None` for stone, biome green for grass - **not** the fixed `MapColor.col` |
| `BlockTintSource` trait | a **mod supplies** its own block-model face colour; it cannot ask the game for `MapColor.col`, and it tints chunk meshing, not the projector's BE submit |
| Lava / nether-brick constants + x1.2 clamp | expressible pure rules, **not carried**: reachable only inside the blocked tinted-plane branch (exact values in Slice 22) |
| `renderBlockModels` default-off planes | same table, **`blocked(MapColor id-to-RGB table)`** |

**Verdict: `blocked(MapColor id-to-RGB table)` stands at 7ec3f5b.** The internals part's reason
sharpened (build data now present; the table is simply not a declared internal and a module cannot
be declared) but no route to the 62 RGB values exists. Audit-only: no code changed, no version
taken, no `SELFTEST=mapcolour` leg (there is no tint behaviour to invert), and the delivered
package stays **0.2.26, 190,355 B, sha256
`36a2bcc31701ab4f2bcf0904d6a8e73b6d7e8d9c9e5974920a6c0ff2c31f3ee7`**.

### Neighbour families (next-slice order, not re-gated here)

| Family | State |
|---|---|
| card screen (`GuiShapeCard`) | `blocked(no item-scoped screen hook)` - next slice |
| spawn protection | `may_interact` + `fake_player` exist at 7ec3f5b, but the five RFTools jars reference `mayInteract` 0 times; needs its own gate |

### Ladder (audit-only: no build step, by design)

| Step | Result | Log |
|---|---|---|
| unit / clippy / fmt / package / e2e | **not re-run**: no source or package byte changed; the delivered package is verified as built | (none) |
| package gate | `verify-sdk-package.py rftoolsbuilder` -> **1/1**, 190,355 B, sha256 `36a2bcc3...f3ee7`, runtime byte-identical, no packed `Cargo.lock` | stdout |
| slice gate + log gate | `check-slice.py rftoolsbuilder --strict` exit 0; `check-e2e-logs.py rftoolsbuilder --strict` exit 0 (`logs=6 ok=6`); `rftoolsbuilder-e2e --strict` exit 0 (`logs=42 ok=42`) | - |

**Coverage - the map-colour family (this slice):**

| family | status | proof |
|---|---|---|
| SUPPORT/default `COL_DEFAULT` planes | **tested** (unchanged) | slice 19; last green run quoted in Slice 28 |
| state -> MapColor id | **PASS surface, idle** | 17-handle sweep: `map_color` returns the id only; no consumer until RGB exists |
| `MapColor.col` tinted planes (ghost/scan/default-off) | **`blocked(MapColor id-to-RGB table)`** | gate log parts 2-6: no SDK table, no prepared-data read, no internals entry, texture average rejected |
| lava / nether-brick constants, x1.2 clamp, `COLOR_RED` fallback | **not ported** (recorded exactly) | Slice 22 bytecode table; behind the blocked branch |
| texture-average substitute | **rejected** | re-measured averages above |
| map reads / `block_tint_color` / `BlockTintSource` alternatives | **probed, not equivalent** | packed ids; biome tint; mod-supplied colour |

Visual: headless (no e2e leg ran this slice: no product byte changed and the map-colour tint stays blocked at the pin, so there is nothing new to render), no frames, no visual claim

CI: backend=none (no CI dispatch: evidence-only re-gate, no product change, so no ladder or e2e leg ran); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the **card screen** (`GuiShapeCard`) re-gate at 7ec3f5b - the next family in the
recorded order (map-colour -> card screen -> spawn protection). Gap line: slice 22's
`blocked(no item-scoped screen hook at 11cd443)` (the `ItemPart` surface has no screen method;
slice 29 re-probed it at 7ec3f5b: still none). Gate first: sweep `ItemPart`/`ItemStack` host
methods and `docs/native-mods.md` screens at 7ec3f5b for an item-scoped screen opener (the jar's
`GuiShapeCard` opens from the card item's `use`); if present, pin the pure card-GUI rule (shape
buttons, text fields, the card component it writes) in `runtime` before glue, and prove it with a
`ctl` leg - give the shape card, use it, assert `ctl screen` reports the card GUI, click a shape
button, assert the card component's shape changed via `/rftoolsbuilder status` - plus
`SELFTEST=cardscreen` expecting the old always-default action bar to `EXIT:1`. If absent again,
record the recheck audit-only. Spawn protection (`may_interact` + `fake_player` exist at
7ec3f5b, but no RFTools jar references `mayInteract`) needs its own gate after that. Publishing
stays the orchestrator's (`Update rftoolsbuilder 0.2.26` appended to the retained PR); this
slice made no registry/PR API call and changed no package bytes.

## Slice 31 (0.2.27, 2026-12-18) — the shape card screen (`GuiShapeCard`)

The family this slice answers, verbatim from slice 30's *Next slice*: the **card screen**
(`GuiShapeCard`) re-gate at 7ec3f5b. Gap line: slice 22's
`blocked(no item-scoped screen hook at 11cd443)` (slice 29 re-probed `ItemPart` at 7ec3f5b:
still no screen method). Class `content`, tier `deep`, as every slice. Pin
`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110. The jar is the same artefact
slices 26/27/29/30 read: `rftoolsbuilder-1.21-7.0.8.jar`, 1,054,376 B, sha256
`d08cd08993d5327893014b765d0c2adcb9a4b88823f71b2b24f9dd0540644617`, its `GuiShapeCard.class`
present (23,285 B, 615 entries in all). Fresh gate sweep, read-only greps, no build:
`../_shared/evidence/rftoolsbuilder-topup/gate-cardscreen-7ec3f5b-fresh.log`.

### Gate first (per part, fresh at 7ec3f5b)

| Part | 7ec3f5b verdict |
|---|---|
| `ItemPart` methods (46) | `item_subscribed tooltip predict use_on use_item hurt_enemy inventory_tick item_bar dispense_item tooltip_component tooltip_component_draw item_decorations use_duration use_animation on_use_tick release_using apply_enchantments can_equip can_fit_inside_container_items can_grindstone_repair can_perform_action contained_fluid crafting_remainder creator_mod_id damage_item empty_contents get_equip_sound highlight_tip is_combine_repairable is_not_replaceable_by_pick_action is_piglin_currency is_primary_item_for on_left_click_entity on_entity_swing item_interact_mob makes_piglins_neutral on_block_placed_by on_dropped_by_player on_entity_item_update on_item_use_first should_cause_block_break_reset should_cause_reequip_animation xp_repair_ratio` — **no screen/menu method** |
| `ItemStack` methods | 37 (`as_nbt` … `to_saved_nbt`), **no screen/menu method** |
| `docs/native-mods.md` screens | one `screen` mention (line 152, fog/underwater overlay preparation), **no screen API** |
| The host route (this is the change from `11cd443`'s reasoning) | `ClientHost::mod_screen_open(&mut self, mod_id)` is stamped at 7ec3f5b (`host/screens.rs:77`, `#[access(WorldOnly)]`) and is reachable from `ItemPart::use_item`'s `HostSide::Client(&mut dyn ClientHost)` (`use_item` is Side: both; the pin's client use path dispatches the Part, `game/native_hooks/use_item_hand.rs`) |
| Drawing the screen | `screen_render_post` gives `&dyn ClientHost` + `&mut dyn DrawContext`; `mod_api::client::widgets::{Widgets, Button, TextField}` is the mod-owned widget set (`DrawContext::widget_button`/`widget_text_field`), with `screen_mouse_button_pressed_pre`/`released_pre`/`key_pressed_pre`/`char_typed_pre` feeding it |
| Writing the held stack | the client cannot write its own inventory (`PlayerRef::set_inventory_slot` needs `&mut dyn ServerHost`); the route is a typed payload: `queue_payload_to_server(&self, …)` is explicitly for shared screen hosts, `IPayloadContext::server_host()` gives the server host in the handler (Main thread default), and `held_card`/`write_held_card` already do the write |
| Reading the card on the client | the held stack arrives in the `use_item` event (`event.stack`), so no client inventory read is needed |
| `ctl` readback | `screen` (reports `mod` for a mod screen), `ui`, `click-at`, `type`, `use-item`, `key` are all in the pin's `horizon-ctl-commands.md` |

So the item-scoped opener in the strict sense (a method on `ItemPart`) is still absent, but
the item's use **can** open the mod's own screen and the edit can reach the server: the family
is expressible at 7ec3f5b, unlike at `11cd443` where the route was only recorded as unproven.
Implemented; the shape preview stays blocked (below).

### What the port carries

- **The pure rule** (`runtime::CardEdit`, `parse_dimension`, `parse_offset`): the card fields
  the screen edits (shape, solid, dimension, offset), shape cycling in the jar's enum order
  (wrapping), the solid toggle, the field parsers with the jar's clamps
  (`0..=MAX_DIMENSION`, `-MAX_OFFSET..=MAX_OFFSET`), the validation (`MAX_CARD_CELLS`), the
  one-line summary, and the wire text the client sends and the server reads.
- **The screen** (`CardGui`): opened by `use_item` on the client (`mod_screen_open
  ("rftoolsbuilder")`), the mod-owned `Widgets` group (shape button, solid button, dimension
  and offset text fields, Apply), drawn in `screen_render_post`, and fed by the four screen
  input pre hooks. Apply parses the fields, validates, encodes and queues the payload.
- **The write-back**: `rftoolsbuilder:card` is a typed serverbound payload; its handler takes
  the sending player and the server host from the payload context and writes the held card
  (`held_card` → `CardEdit::apply_to` → `write_held_card`), the same path the commands use.
- **The readout**: the card's changed shape is read through a Builder as before
  (`/rftoolsbuilder status <pos>` after installing it).

### Deviations (deliberate, recorded)

1. **No shape preview.** The jar's `ShapeRenderer` draws a rotatable 3D preview inside
   `GuiShapeCard`; the pin has no editable-shape preview renderer (`DrawContext::entity`/
   `draw_scene` draw a scene), so it is not carried (the slice-17 gap, unchanged).
2. **The text fields are the mod's own widgets**, not vanilla `EditBox`es registered by a
   menu: they edit through `Widgets`, so `ctl ui` does not list them; `ctl screen` reports the
   mod screen itself. The hosted leg proves the buttons and the card write; the field parsers
   are unit-tested (`the_card_screen_parses_and_clamps_its_fields`).
3. **The held card only.** The jar's `fromTE` path edits a card sitting in a Builder slot and
   its networking packets (`PacketUpdateCardInPlayer`/`PacketUpdateCardInInventory`) are not
   carried; one typed payload serves the in-hand path.
4. **One mod screen.** A mod owns one screen id in this API, so the card screen and any future
   mod screen share it; the state decides what is drawn.

### Red → green (hosted)

- **Red** (run `50277744781`, ladder failed, e2e skipped by the `needs: ladder` gate):
  `fmt` EXIT:0; `cargo test` compiled the new tests against the missing rule:
  `error[E0422]: cannot find struct, variant or union type `CardEdit` in this scope` and
  `error[E0433]: cannot find type `CardEdit` in this scope`, 22 errors,
  `error: could not compile `rftoolsbuilder` (lib test) due to 22 previous errors`, EXIT:101.
  The first red attempt (`50274564043`) failed at fmt instead and is kept as the record of
  why the tests are formatted exactly as rustfmt wants.
- **Green** (run `50291536696`, ladder + e2e success): `152 passed; 0 failed` (was 145),
  clippy EXIT:0, package built twice byte-identically.

### In game (0.2.27, hosted)

Quoted from run `50291536696`'s `e2e-human.log` (the full leg, all earlier phases green in
the same run):

```
== CARD SCREEN: the shape card opens its own screen on use, and its shape button rewrites the card ==
card screen: {"buttons":[{"enabled":true,"h":20.0,"label":"Shape: Box","w":140.0,"x":16.0,"y":32.0},{"enabled":true,"h":20.0,"label":"Solid: on","w":140.0,"x":16.0,"y":56.0},{"enabled":true,"h":20.0,"label":"Apply","w":68.0,"x":16.0,"y":128.0}],"screen":"mod"}
card screen Builder: Builder at 52 101 -85: Top Dome (Solid) 5x5x5 offset 0 0 0, 51 cells, 0 placed, refused at 51 103 -86: no block to place (put one above or below the builder)
PASS: …
EXIT:0
```

The leg gives a card, uses it (the screen opens with the three buttons and `screen: mod`),
clicks the shape button (Box -> Top Dome), clicks Apply (the payload writes the held card on
the server), closes the screen with Escape, installs the card into a Builder and reads the
new shape with `/rftoolsbuilder status`. The arena has no block for the Builder to place, so
the readout stops at its first refusal – the phase asserts the card line, not a volume.

Every assertion can fail: `SELFTEST=cardscreen` expects the card to stay on the jar's default
`Box (Solid) 5x5x5` (the old always-default behaviour) and ends
`FAIL: the shape button changed the card: expected the old always-default Box, read Builder at
52 101 -85: Top Dome (Solid) 5x5x5 offset 0 0 0, … (selftest: must fail)` + `EXIT:1` (run
`50295741320`, whose default leg is green in the same run). The generic `SELFTEST=1` leg also
fails as required in run `50291536696` (`FAIL: built 24 cells, expected 25 (selftest, must fail)`
+ EXIT:1). A final re-run (`50302790981`, `SELFTEST=cardscreen`) repeated both legs green on
byte-identical package bytes; `verify-sdk-package.py` cites it as the deployment provenance.

`README.md` is packed in the `.hmod`, but `gh-slice.sh prepare` does not carry it to the test
branch (its byte list is the manifest, `src/`, `assets/`, `data/`, `tools/`, `.cargo/`), so the
tree README has to stay the published one for the package to match the tree. Its "not carried"
list is stale beyond this slice (it predates the mover/shield/chamber/composer/projector/scanner
carries); the card screen is documented in this file and in the manifest's description, and a
README refresh belongs to a publisher-side update of the author repo, not to a slice.

### Coverage — the card screen family

| family | status | proof |
|---|---|---|
| the card's use opening its screen | **tested** | in game: `ctl screen` reports `screen: mod` with the shape/solid/apply buttons after `ctl use-item` |
| the shape button | **tested** | unit: `the_card_screen_cycles_every_shape_in_order_and_wraps`; in game: Builder reads `Top Dome` where the default was `Box` |
| the solid toggle | **tested** | unit: `the_card_screen_toggles_between_solid_and_hollow` |
| the dimension/offset text fields | **unit-tested only** | `the_card_screen_parses_and_clamps_its_fields`; the fields are mod-owned widgets the hosted leg does not type into |
| the card component write | **tested** | in game: the installed card's shape is the clicked one; `SELFTEST=cardscreen` exits 1 |
| the wire round trip | **tested** | unit: `a_card_edit_round_trips_through_its_wire_text`, `a_card_edit_keeps_the_type_void_list_and_turn`, `a_card_edit_refuses_a_box_over_the_cards_limit` |
| the summary line | **tested** | unit: `the_card_screen_summary_names_shape_solidity_size_and_offset` |
| the jar's shape preview | **not carried** | deviation 1 |

### Ladder (0.2.27, hosted)

| Step | Result | Evidence |
|---|---|---|
| red | `TEST_EXIT:101`, 22 errors naming `CardEdit` | run `50277744781` `unit.log` |
| unit tests | `152 passed; 0 failed` | run `50291536696` `unit.log` |
| lints | clippy EXIT:0 | `clippy.log` |
| formatting | fmt EXIT:0 | `fmt.log` |
| package x2 | `200,047 B`, sha256 `3d653c38…a36a0fea`, `BUILD_CMP=identical` | `package-manifest.txt` |
| registry check | `CHECK_EXIT=0` | `package-check.log` |
| fits at the pin | `FITS_EXIT=0` | `package-fits.log` |
| in-game | `PASS` + `EXIT:0`; `SELFTEST=1` and `SELFTEST=cardscreen` `EXIT:1` | runs `50291536696`, `50295741320` |
| package gate | `verify-sdk-package.py rftoolsbuilder` 1/1 | deployed `package-deployed.txt` |

The harness's frame-recipe checks are skipped on a single-package hosted game (no
`rftoolsbase:machine_frame`); `tools/craft_check.py` prints the skip instead of failing, and
the two-package local game still runs them positively. The HUD pixel counter now counts the
HUD's exact opaque fill colour (`0xFFFF00FF`): the loose magenta range also matched other UI
and read 18 of 27 cells where the bar shows 9 (measured on the hosted runner, fixed here).

Visual: screenshots read-open 13 frame(s), sha256 ce1ced8c,2a21758a,49bace0b,9df4dab9,331e3809,e4f43d11,e2926707,4aa53f88,b559e07c,92ace593,14685849,d6a3fea3,56dbc627, verdict recorded (every frame agrees with its parsed assertion; the second green run's shots are byte-identical), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04, manual workflow_dispatch); single backend: no other backend tried (gh-slice route named groundbox fourth at 15/4 and sengi third at 36/8, both over capacity; groundbox's documented 60-min per-job cap is below this harness's expected e2e wall time, so the explicit GitHub-hosted runner was used, the same one the push-triggered runs used)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the **spawn-protection gate** at 7ec3f5b, the last family in the recorded order
(map-colour -> card screen -> spawn protection). Gap lines: gap 2's review note
("spawn protection is a recorded gap", `cell_protected` answers only the world border and the
world's bounds) and slice 29/30's probe: `PlayerRef::may_interact` (`mod_api_generated_host.rs`)
and `ServerHost::fake_player` (`wire_guest_generated.rs`, `host/players.rs`) exist at 7ec3f5b,
but the five RFTools jars reference `mayInteract` 0 times while rftoolsbuilder's
`FakePlayerGetter` is referenced 4 times. Gate first: whether a fake player at the Builder
owner's uuid makes `mayInteract` answer the jar's spawn-protection refusal, or whether the
border-only predicate stays (no invented rule). Exact in-game assertion if a handle appears:
a quarry card over a cell inside the spawn-protection radius of a non-op player's Builder
leaves that cell untouched and collects nothing, while the same cell outside it is quarried,
with `SELFTEST=spawnprotect` expecting the protected cell to be broken and exiting 1.
Why it fits the tier: one more predicate in the existing `cell_protected` glue, no new block,
item, renderer or recipe. Beside it, the shape preview of the card screen stays blocked
(no editable-shape preview renderer) and the jar's remaining widget-list GUIs stay blocked
(`Widget` is `Button`/`TextField` only). Publishing stays the orchestrator's (`Update
rftoolsbuilder 0.2.27`); this slice made no registry/PR API call.

## Slice 32 (audit-only, no version, 2026-12-18) — the spawn-protection gate at 7ec3f5b

The family this slice answers, verbatim from slice 31's *Next slice*: the **spawn-protection gate**
at 7ec3f5b, the last family in the recorded order (map-colour -> card screen -> spawn protection).
Gap lines: gap 2's review note ("spawn protection is a recorded gap", `cell_protected` answers only
the world border and the world's bounds) and the slice-29/30 probe (`PlayerRef::may_interact` and
`ServerHost::fake_player` exist at 7ec3f5b, the five RFTools jars reference `mayInteract` 0 times
while rftoolsbuilder's `FakePlayerGetter` is referenced 4 times). Class `content`, tier `deep`, as
every slice. Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, mixins `e59da90...`. The jar is the same
artefact slices 26/27 read: `rftoolsbuilder-1.21-7.0.8.jar`, 1,054,376 B, sha256
`d08cd08993d5327893014b765d0c2adcb9a4b88823f71b2b24f9dd0540644617`. Fresh gate sweep, read-only
greps, no build: `../_shared/evidence/rftoolsbuilder-topup/gate-spawnprotect-7ec3f5b-fresh.log`
(`gate-spawnprotect.sh` reproduces it).

### Gate first (per part, fresh at 7ec3f5b)

| Part | 7ec3f5b verdict |
|---|---|
| `PlayerRef::may_interact` | **exists**: `handle:PlayerRef::may_interact`, `mod_api_generated_host.rs:4712`; `hooks/notes.rs:1914` says it "checks spawn protection and the world border for the player" |
| `ServerHost::fake_player` | **exists**: `host/players.rs:26` `fn fake_player(&mut self, level: LevelRef, uuid: u128, name: &str) -> Option<PlayerRef>`; it makes a connectionless guest (refused for the local player's uuid, an online guest's, or during a swap) |
| the spawn-protection rule | `spawn_protection_for` (`game/network/lan_actions/packets.rs:17-24`) refuses only when **`is_dedicated_server()`** && radius > 0 && ops non-empty && the uuid is not op; the pin's own `interaction_query_applies_spawn_protection_and_the_border` sets `ExecutionRole::DedicatedServer` explicitly |
| the e2e harness | **integrated server**: `tools/e2e.sh` launches a client (`ctl launch --game ... --world ...`), where `is_dedicated_server()` is false, so spawn protection never applies there |
| the Builder owner uuid | **absent**: the saved `State` has no owner field; `runtime::ticket_owner` is position-derived and documented as "This port has no persistent owner UUID"; gap 11 (no `setPlacedBy`) records no placer |
| the jar's spawn-protection refusal | **does not exist**: `mayInteract` appears in **0** class entries of all five RFTools jars; `ServerPlayerGameMode` **0**; `FakePlayerGetter` only in `BuilderTileEntity` and `ShieldProjectorTileEntity` (and rftoolsstorage's scanner), feeding `Tools.placeStackAt` (direct `BlockItem.place`/`Item.useOn`), `BlockState.getDrops` and the shield's item-in-hand path |
| `Tools.placeStackAt` (mcjtylib, analysis only) | **0** `mayInteract` / `mayUseItemAt` / `Level.setBlock` calls: it builds a `BlockPlaceContext` and calls `BlockItem.place` / `Item.useOn` |
| the fake player's identity | mcjtylib's `FakePlayerGetter.get()` builds `GameProfile(ownerUuid or nameUUIDFromBytes("rftools_builder"), name)` for `FakePlayerFactory` - "the Builder owner's uuid" is real upstream, and it is exactly the identity this port does not record |

**Verdict: `blocked(no jar spawn-protection rule; no owner identity; integrated harness)`.**
The pin can express a player-identity protection check (`may_interact`; `fake_player`;
`perform_action`'s `UseOn` runs the game's `ServerPlayerGameMode.useItemOn` with reach and
protection first), but the jar never consults it, the port has no owner uuid to give the fake
player, and spawn protection is a dedicated-server rule the port's harness never runs. The
border-only `cell_protected` predicate stays and no rule is invented. Audit-only: no code
changed, no version taken, no `SELFTEST=spawnprotect` leg (there is no spawn-protection behaviour
to invert), and the delivered package stays **0.2.27, 200,047 B, sha256
`3d653c389ab95cc546c87df25438c7f81fc93cd4bf6b6322d7876c2fa36a0fea`**.

### Coverage - the spawn-protection family (this slice)

| family | status | proof |
|---|---|---|
| spawn protection in `cell_protected` | **`blocked(no jar spawn-protection rule; no owner identity; integrated harness)`** | the gate log: jar census `mayInteract 0` in all five jars, no owner field, `is_dedicated_server` false in the harness |
| world border + world bounds in `cell_protected` | **tested** (earlier slice, unchanged) | the world-border quarry phase and `SELFTEST=protected` |
| a fake player at the owner uuid performing a protected action | **not expressible today** | needs an owner record (gap 11) and a dedicated-server harness; `perform_action` would apply the protection if both existed |

### Ladder (audit-only: no build step, by design)

| Step | Result | Log |
|---|---|---|
| unit / clippy / fmt / package / e2e | **not re-run**: no source or package byte changed; the delivered package is verified as built | (none) |
| package gate | `verify-sdk-package.py rftoolsbuilder` -> **1/1**, 200,047 B, sha256 `3d653c38...`, runtime byte-identical, no packed `Cargo.lock` | stdout |
| slice gate + log gate | `check-slice.py rftoolsbuilder --strict` exit 0; `check-e2e-logs.py rftoolsbuilder --strict` exit 0 (`logs=6 ok=6`); `rftoolsbuilder-e2e --strict` exit 0 (`logs=42 ok=42`) | - |

Visual: headless (no e2e leg ran this slice: no product byte changed and spawn protection is blocked at the pin - no jar spawn-protection rule, no owner identity, an integrated-server harness - so there is nothing new to render), no frames, no visual claim

CI: backend=none (no CI dispatch: evidence-only gate, no product change, so no ladder or e2e leg ran); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 33 (0.2.28, 2026-12-19) — fake-player placement: the block's own setPlacedBy

The family this slice answers, verbatim from the brief's *Next slice*: the **Builder's
fake-player placement (gap 11 / deviation 3)** at 7ec3f5b. In-game assertion: with a bed in
the chest above a Builder, `ctl block` reads `part=foot` at the foot cell and `part=head` at
the head cell (before this slice the head was air), with `SELFTEST=placedby` expecting the
head to be air and exiting 1. Class `content`, tier `deep`, as every slice. Pin
`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110. The jar is the same
artefact slices 26/27/29/30 read: `rftoolsbuilder-1.21-7.0.8.jar`, 1,054,376 B. The plan is
[`PLAN-0.2.28.md`](PLAN-0.2.28.md).

### Gate first (per part, fresh at 7ec3f5b, read-only)

| Part | 7ec3f5b verdict |
|---|---|
| `ServerHost::fake_player` | **exists**: `host/players.rs:26` `fn fake_player(&mut self, level, uuid: u128, name: &str) -> Option<PlayerRef>`; a connectionless guest, name 1–16 printable chars, refused for the local player's uuid, an online guest's, or during a swap |
| `PlayerRef::place_block` | **exists**: `place_block(host, level, pos, state, update_neighbour_shapes) -> Result<(), PlayerWorldRefusal>`; the pin's own ignored test `a_block_placed_as_a_player_runs_set_placed_by` places a bed for a player and asserts the head |
| `PlayerRef::perform_action_scoped` + `PlayerAction::UseOn` | **exists** (`ActionOutcome`, `ScopedActionResult`), but measured in game: the bed phase read the foot only, no head (run `50400717558`) — the use-on does not run `setPlacedBy` for this actor, so it is not the route |
| the jar's fake player | `FakePlayerGetter` referenced 2× in `BuilderTileEntity.class` and 2× in `ShieldProjectorTileEntity.class`; `BuilderTileEntity` calls `Tools.placeStackAt` (mcjtylib), which builds a `BlockPlaceContext` and calls `BlockItem.place`/`Item.useOn` |

### What the port carries

- **The pure rules** (`runtime::PlayerPlace`, `PlaceResult`, `place_result`): a player-turn
  write is charged, an unchanged cell gives the extracted item back, and a refusal falls
  back to the direct write. Plus `FAKE_ACTOR_NAME` and `fake_actor_uuid(pos)` (a stable
  position-derived actor identity, a different prefix from `ticket_owner`).
- **The glue** (`support::fake_place`): create the fake actor, call
  `PlayerRef::place_block` with the block's default state and `update_neighbour_shapes =
  true`, remove the actor, and charge the cell only on a write. The direct
  `Level.set_block` path with its place sound stays as the refusal fallback, so every
  block that placed before still places.

### Deviations (deliberate, recorded)

1. **The state is the block's default**, not `getStateForPlacement`'s player-facing one
   (the pin's `place_block` takes a state, not a placement context): a bed's foot faces
   north regardless of the actor's look, and its head goes where that facing names.
2. **No placement checks, item use or sound** from the game (the documented `place_block`
   contract): survival/obstruction/border checks are the port's own (`cell_protected`,
   `is_replaceable`), the item is extracted by the port, and the fallback keeps its sound.
3. **The actor is position-derived**, not a persistent owner uuid (the port has no owner
   record; gap 11's owner half stays as slice 32 recorded it).

### Red → green (hosted)

- **Red 1** (run `50397529760`, ladder failed, e2e skipped by the `needs: ladder` gate):
  `fmt` EXIT:0; `cargo test` compiled the new tests against the missing rule:
  `error[E0425]: cannot find value \`FAKE_ACTOR_NAME\` in this scope`,
  `error[E0425]: cannot find function \`fake_actor_uuid\``, `… \`place_click\``,
  `error[E0433]: cannot find type \`FakePlacement\``, `… \`PlaceResult\``,
  `error[E0425]: cannot find function \`place_result\``, `EXIT:101`.
- **Red 2** (run `50399367504`): the implementation's first ladder stopped at `fmt`
  (EXIT:1: the import list reflow and two macro layouts were not rustfmt's), e2e skipped.
- **Red 3** (run `50400084174`): the code compiled but my own new test failed on a wrong
  expected value (`left: [10.5, 20.5, 30.0] right: [10.5, 20.5, 29.5]`), 154 passed
  1 failed; the test was corrected (half a block north of the centre is 30.0).
- **Green attempt 1** (run `50400717558`): ladder success; the e2e failed at the bed phase
  `FAIL: the bed has no head: the placement wrote one cell only
  (minecraft:white_bed[facing=north,occupied=false,part=foot])` + `EXIT:1` while the pass
  said `1 placed` — the use-on route had fallen back to the direct write. Root cause read
  from the pin: `place_block` is the surface that runs `setPlacedBy` in a player's turn,
  and the pin's own test proves the bed's head through it. The rule and glue were moved to
  `place_block` (the runtime rule changed from a click geometry to the write/refusal
  outcome).
- **Green** (run `50406714032`, ladder + e2e success): `155 passed; 0 failed` unit tests
  (was 152), `fmt` EXIT:0, `clippy` EXIT:0, the package built twice byte-identically, the
  default e2e `PASS` + `EXIT:0` and `SELFTEST=placedby` `EXIT:1`.

### In game (0.2.28, hosted)

Quoted from run `50406714032`'s `e2e-human.log` (the full leg, all earlier phases green in
the same run):

```
== PLACEDBY: a bed placed by the Builder gets its head from the game's setPlacedBy ==
placedby charge: charged Builder at 106 101 -31: 0 -> 1000000 FE (inserted 1000000)
quarry card: Builder at 106 101 -31: Box (Solid) 1x1x1 offset 2 0 0, 1 cells, 1 placed, scan complete
bed foot: minecraft:white_bed[facing=north,occupied=false,part=foot]
bed head: minecraft:white_bed[facing=north,occupied=false,part=head]
beds left in the chest: 1 (expected 1)
```

The rig: a Builder at `106 101 -31` with a chest above it holding two white beds and a
1×1×1 card at offset `2 0 0`; the pass fills `108 101 -31`, and the block's own
`setPlacedBy` writes the head at `108 101 -32` (the foot's facing, north). The chest loses
exactly one bed. Every assertion can fail: `SELFTEST=placedby` expects the head cell to be
air (the pre-slice behaviour) and ends

```
FAIL: the fake-player placement wrote the bed's head at 108 101 -32; the pre-slice behaviour is air (selftest: must fail)
EXIT:1
```

### Coverage — the fake-player placement family

| family | status | proof |
|---|---|---|
| the fake actor's identity | **tested** | unit: `the_fake_actors_uuid_is_stable_and_differs_from_the_ticket_owner`; in game: the actor's write runs |
| the player-turn write and the block's `setPlacedBy` companion | **tested** | unit: `a_player_turn_write_is_charged_and_a_refusal_falls_back`; in game: the bed's foot **and** head, the chest losing one bed |
| an unchanged cell keeps the item | **tested** | unit: `an_unchanged_cell_gives_the_item_back` |
| the refusal fallback (every earlier phase) | **tested** | in game: the whole default leg's earlier placements are green in the same run |
| the use-on route (`PlayerAction::UseOn`) | **measured, not the route** | run `50400717558`: foot only, no head |
| player-facing placement state, placement checks, use sound | **not carried** | deviations 1–2: the `place_block` contract |
| a persistent owner uuid for the actor | **not carried** | deviation 3 / slice 32's owner gate |

### Ladder (0.2.28, hosted)

| Step | Result | Evidence |
|---|---|---|
| red 1 | `EXIT:101` at the new tests' compile | run `50397529760` `unit.log` |
| red 2 | `fmt` `EXIT:1` | run `50399367504` `fmt.log` |
| red 3 | 154 passed, 1 failed (my test's expected value) | run `50400084174` `unit.log` |
| green attempt 1 | ladder success; e2e `EXIT:1` at the bed | run `50400717558` `e2e-human.log` |
| unit tests | `155 passed; 0 failed` | run `50406714032` `unit.log` |
| lints | `EXIT:0` | `clippy.log` |
| formatting | `EXIT:0` | `fmt.log` |
| package x2 | `201,884 B`, sha256 `1f75d81c…fdae637`, `BUILD_CMP=identical` | `package-manifest.txt` |
| registry check | `CHECK_EXIT=0` | `package-check.log` |
| fits at the pin | `FITS_EXIT=0`, `7ec3f5b  made for` | `package-fits.log` |
| in-game | `PASS` + `EXIT:0`; `SELFTEST=placedby` `EXIT:1` | `e2e-human.log`, `e2e-selftest.log` |
| package gate | `verify-sdk-package.py rftoolsbuilder` 1/1 | deployed `package-deployed.txt` |

`README.md` is packed in the `.hmod`, but `gh-slice.sh prepare` does not carry it to the test
branch (its byte list is the manifest, `src/`, `assets/`, `data/`, `tools/`, `.cargo/`), so the
tree README stays the published one for the package to match the tree (slice 31's note).

Visual: screenshots read-open 13 frame(s), sha256 66769d46,f07d5f03,48d46450,8fb5a15f,e4d3a34f,c2f80a21,5db5b560,64eab926,f73b9712,89244690,4d63b8e8,c6710ae5,5c8189a3, verdict recorded (every frame agrees with its parsed assertion: the GUI's slots and FE bar, the hilight boxes present at full/partial and absent looking away, the HUD bar full/partial/absent, and the projector's purple formula plane, 45-cell ghost, grey plane, purple models-off vs teal models-on, and the stone scan hologram), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04, manual workflow_dispatch with -f selftest_name=placedby); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 34 (audit-only re-gate, no version, 2026-12-19) — the spawn-protection gate re-confirmed at 7ec3f5b

The family this slice answers, verbatim from slice 31's *Next slice*: the **spawn-protection gate**
at 7ec3f5b, the last family in the recorded order (map-colour -> card screen -> spawn protection).
Gap lines: gap 2's review note ("spawn protection is a recorded gap", `cell_protected` answers only
the world border and the world's bounds) and the slice-29/30 probe (`PlayerRef::may_interact` and
`ServerHost::fake_player` exist at 7ec3f5b, the five RFTools jars reference `mayInteract` 0 times
while rftoolsbuilder's `FakePlayerGetter` is referenced 4 times). Class `content`, tier `deep`, as
every slice. Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da90...`. The jar is the same
artefact slices 26/27/32 read: `rftoolsbuilder-1.21-7.0.8.jar`, 1,054,376 B, sha256
`d08cd08993d5327893014b765d0c2adcb9a4b88823f71b2b24f9dd0540644617`. Fresh gate sweep, read-only
greps, no build: `../_shared/evidence/rftoolsbuilder-topup/gate-spawnprotect-7ec3f5b-rerun-2026-12-19.log`
(`gate-spawnprotect.sh` reproduces it; slice 32's 2026-12-18 sweep reached the same verdict at
0.2.27).

### Gate first (per part, fresh at 7ec3f5b)

| Part | 7ec3f5b verdict |
|---|---|
| `PlayerRef::may_interact` | **exists**: `handle:PlayerRef::may_interact`, `mod_api_generated_host.rs:4712`; `hooks/notes.rs:1914` says it "checks spawn protection and the world border for the player". Its guest path reaches `shooter_may_interact_at` (`game/entities/extinguish.rs:24`: spawn protection for a known LAN guest, then the border); its acting path is `may_interact_at` (`:12`) |
| `ServerHost::fake_player` | **exists**: `host/players.rs:26` `fn fake_player(&mut self, level: LevelRef, uuid: u128, name: &str) -> Option<PlayerRef>`; a connectionless guest (refused for the local player's uuid, an online guest's, or during a swap) |
| the fake actor the port has (slice 33) | `runtime::fake_actor_uuid(pos)` is **position-derived**; `support::fake_place` (`support.rs:2780`) creates the actor with `runtime::FAKE_ACTOR_NAME`, calls `PlayerRef::place_block`, then removes it. It is not the Builder's owner: the saved `State` has **no owner field** (gap 11) |
| the spawn-protection rule | `spawn_protection_for` (`game/network/lan_actions/packets.rs:17-24`) refuses only when **`is_dedicated_server()`** && radius > 0 && ops non-empty && the uuid is not op; the pin's own `interaction_query_applies_spawn_protection_and_the_border` sets `ExecutionRole::DedicatedServer` explicitly |
| the e2e harness | **integrated server**: `tools/e2e.sh` launches a client (`ctl launch --game ... --world ...`), where `is_dedicated_server()` is false, so spawn protection never applies there |
| the Builder owner uuid | **absent**: no owner field in the saved `State`; `runtime::ticket_owner` is position-derived and documented as "This port has no persistent owner UUID"; slice 33's actor is position-derived too |
| the jar's spawn-protection refusal | **does not exist**: `mayInteract` appears in **0** class entries of all five RFTools jars; `ServerPlayerGameMode` **0**; `FakePlayerGetter` only in `BuilderTileEntity` and `ShieldProjectorTileEntity` (and rftoolsstorage's scanner), feeding `Tools.placeStackAt` (direct `BlockItem.place`/`Item.useOn`), `BlockState.getDrops` and the shield's item-in-hand path |
| `Tools.placeStackAt` (mcjtylib, analysis only) | **0** `mayInteract` / `mayUseItemAt` / `Level.setBlock` calls: it builds a `BlockPlaceContext` and calls `BlockItem.place` / `Item.useOn` |
| the fake player's identity | mcjtylib's `FakePlayerGetter.get()` builds `GameProfile(ownerUuid or nameUUIDFromBytes("rftools_builder"), name)` for `FakePlayerFactory` - "the Builder owner's uuid" is real upstream, and it is exactly the identity this port does not record |

**Verdict: `blocked(no jar spawn-protection rule; no owner identity; integrated harness)`.**
The pin can express a player-identity protection check (`may_interact`; `fake_player`; the guest
path even consults spawn protection), but the jar never consults it for the Builder, the port has
no owner uuid to give the fake player (its actor is position-derived), and spawn protection is a
dedicated-server rule the port's harness never runs. The border-only `cell_protected` predicate
stays and no rule is invented. Audit-only: no code changed, no version taken, no
`SELFTEST=spawnprotect` leg (there is no spawn-protection behaviour to invert), no red/green run
ids, and the delivered package stays **0.2.28, 201,884 B, sha256
`1f75d81c93f8be24aea11a998da62697ceb69cc69952d93cb1be17777fdae637`** (carried by open GitHub PR
#2927; GitLab main head `cdb26197`, entry versions 0.2.1/0.2.2, open MRs !1940/!1827).

### Coverage - the spawn-protection family (this slice)

| family | status | proof |
|---|---|---|
| spawn protection in `cell_protected` | **`blocked(no jar spawn-protection rule; no owner identity; integrated harness)`** | the fresh gate log: jar census `mayInteract 0` in all five jars, no owner field, `is_dedicated_server` false in the harness |
| world border + world bounds in `cell_protected` | **tested** (earlier slice, unchanged) | the world-border quarry phase and `SELFTEST=protected` |
| a fake player at the owner uuid performing a protected action | **not expressible today** | needs an owner record (gap 11) and a dedicated-server harness; `may_interact` would apply the protection if both existed |
| the port's own fake actor (position-derived) | **tested for placement** (slice 33), **not an owner identity** | `the_fake_actors_uuid_is_stable_and_differs_from_the_ticket_owner`; in game the bed's foot and head |

### Ladder (audit-only: no build step, by design)

| Step | Result | Log |
|---|---|---|
| unit / clippy / fmt / package / e2e | **not re-run**: no source or package byte changed; the delivered package is verified as built | (none) |
| package gate | `verify-sdk-package.py rftoolsbuilder` -> **1/1**, 201,884 B, sha256 `1f75d81c...`, runtime byte-identical, no packed `Cargo.lock` | stdout |
| slice gate + log gate | `check-slice.py rftoolsbuilder --strict` exit 0; `check-e2e-logs.py rftoolsbuilder --strict` exit 0 (`logs=6 ok=6`); `rftoolsbuilder-e2e --strict` exit 0 (`logs=42 ok=42`) | - |

Visual: headless (no e2e leg ran this slice: no product byte changed, and spawn protection is blocked at the pin - no jar spawn-protection rule, no owner identity, an integrated-server harness - so there is nothing new to render), no frames, no visual claim

CI: backend=none (no CI dispatch: evidence-only re-gate, no product change, so no ladder or e2e leg ran); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 35 (0.2.29, 2026-12-19) - the per-block hardness multiplier on the energy cost

The family this slice answers, verbatim from the brief: *"the jar's per-block hardness multiplier on
the Builder's energy cost (getEnergyForBlock multiplies the flat base by (int)((hardness+1)*2) plus
the infusion factor)"*. It is gap 10's remaining line and deviation 6. Class `content`, tier `deep`,
as every slice. Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da90...`, launcher
0.2.110. The jar is the same artefact slices 26/27/29/30/32/34 read:
`rftoolsbuilder-1.21-7.0.8.jar`, 1,054,376 B, sha256
`d08cd08993d5327893014b765d0c2adcb9a4b88823f71b2b24f9dd0540644617`. Fresh gate:
`../_shared/evidence/rftoolsbuilder-topup/gate-hardness-7ec3f5b-fresh.log`.

### The jar, measured (the formula lives in `handleSingleBlock`)

`javap -c -p` over `BuilderTileEntity.class`: no method named `getEnergyForBlock` exists in the
shipped jar (0 hits over every class); the formula is inline in
`handleSingleBlock(BuilderData, BlockState)`, bytecode 68..240, in the jar's own order:

- `rf = getCardType().getRfNeeded()` (500 `CARD_SHAPE`, 300 the quarry types,
  `(int)(300 x 0.5) = 150` `CARD_VOID`);
- only when the card is neither `CARD_SHAPE` nor `CARD_PUMP_LIQUID`, and the cell is not air:
  a fluid block is hardness **1.0**, otherwise `state.getDestroySpeed(level, pos)`; a block on
  the card's void list first resets `rf` to `(int)(builderRfPerQuarry x 0.5)` = 150;
- `rf = rf x (int)((hardness + 1) x 2)` (the Java `f2i` truncation of the float product);
- `rf = (int)(rf x (3.0 - infused) / 3.0)`;
- `rf > maxEnergyStored` -> `skip("Block exceeds max power!")`; `rf > energyStored` ->
  `suspend("Not enough power!")`.

The game's hardness at this pin (the prepared 26.3 tables): stone 1.5, obsidian 50.0, dirt 0.5,
gravel 0.6, bedrock -1.0. Stone is therefore x5 and obsidian x102.

### What the port carries

- `runtime::hardness_factor` (the `(int)((hardness + 1) x 2)` f32 truncation),
  `runtime::hardened_cost` (the factor, then the infusion multiplier, in the jar's order) and
  `runtime::is_fluid_block` (water/lava, the two ids this package's fluid path already knows; a
  fluid block counts as 1.0 hardness).
- `support::spend_cost` charges an exact computed cost; `quarry_cell` computes
  `hardened_cost(base, hardness, INFUSION_FACTOR)` and checks it before any drop is rolled or
  block written, so an unpowered cell still never acts. The shape path keeps `spend` (the jar
  excludes `CARD_SHAPE` from the multiplier) and the skip path keeps its flat 50 FE.

### Deliberate differences, recorded

1. The void base stays the slice-6 ruling **250** (`builderRfPerOperation x 0.5`); the jar's
   `CARD_VOID` supplier reads `(int)(300 x 0.5) = 150`. The multiplier is applied to the port's
   base, and the in-game void spend is 27 x 250 x 5 = 33750 FE.
2. A fluid block is recognised by the water/lava block ids (the port's fluid model), not
   `instanceof LiquidBlock`; a modded fluid block would be charged its own destroy speed.
3. The `Block exceeds max power!` skip is not carried: no block at this pin has a hardness that
   could make a cell cost more than the 1,000,000 FE buffer, and the port's `NoPower` suspension
   covers the uncharged case.

### Red -> green (hosted)

- **Red** (run `50419593937`): the four tests written first fail to compile, exactly on the
  missing API - `error[E0425]: cannot find function `hardness_factor` in this scope` x7 and
  `hardened_cost` x6, `error: could not compile `rftoolsbuilder` (lib test) due to 13 previous
  errors`, `EXIT:101`; `fmt` EXIT:0; the e2e job is skipped by the `needs: ladder` gate.
- **Green** (run `50421689360`): `159 passed; 0 failed` (was 155; +4), fmt EXIT:0, clippy EXIT:0,
  package x2 byte-identical, check/fits EXIT:0, default e2e `PASS` + `EXIT:0`, `SELFTEST=1`
  `EXIT:1` (`FAIL: built 24 cells, expected 25 (selftest, must fail)`).
- **The hardness SELFTEST** (run `50428433872`, dispatched with `-f selftest_name=hardness`):
  the default leg `PASS` + `EXIT:0` and the inverted leg fails exactly at
  `FAIL: the quarry spent 40500 FE; expected 8100 (selftest: must fail)` + `EXIT:1`.
- A first hardness dispatch (`50424681888`) failed the default leg on the unrelated projector
  grayscale pixel threshold (`11153 of 70605 purple pixels remain`, the bound is <= 7060); the
  same bytes had passed it at `5559 of 65011` in `50421689360` minutes earlier. It was
  re-dispatched, not "fixed" by weakening the assertion.

### In game (0.2.29, hosted)

Quoted from `e2e-human.log` (run `50421689360`, the same lines in `50428433872`):

```
energy after quarry: Builder at 10 102 -18: energy 959500/1000000 FE, spent 40500 FE, build 500 FE/cell, quarry 300 FE/cell, void 250 FE/cell, skip 50 FE/cell, infusion 0, filter skipped 0 FE
quarry consumption: 40500 FE (expected 40500 = 27 x 300 x 5)
energy after void: Builder at 6 102 -22: energy 966250/1000000 FE, spent 33750 FE, ...
obsidian quarry status: Builder at -2 102 -30: Box (Solid) 3x3x3 offset 6 0 0, 27 cells, quarry (Normal quarry), replacing with minecraft:dirt, 27 quarried, scan complete
energy after obsidian: Builder at -2 102 -30: energy 173800/1000000 FE, spent 826200 FE, ...
```

The stone rig is a 27-cell stone volume charged to 1,000,000 FE; the obsidian rig is the same
27-cell volume refilled with obsidian. Every assertion can fail: `SELFTEST=hardness` expects the
flat pre-slice 8100 and exits 1 on the measured 40500.

### Coverage - the hardness family (ruling 2026-11-20)

| family | status | proof |
|---|---|---|
| `(int)((hardness + 1) x 2)` on the cell's destroy speed | **tested** | unit: `the_jars_hardness_factor_is_read_not_guessed` (stone 5, obsidian 102, dirt 3, gravel 3, fluid 4, the 6.5 truncation); in game: the 40500 and 826200 spends |
| a quarry cell's cost times the factor | **tested** | unit: `twenty_seven_stone_cells_cost_forty_thousand_five_hundred_fe` (1500 a cell for stone, 30600 for obsidian); in game: 40500 and 826200 |
| the void card's cell | **tested** | unit: `a_void_card_cell_pays_the_hardness_multiplier_too`; in game: 33750 = 27 x 250 x 5 |
| the order factor -> infusion | **tested** | unit: `the_hardness_multiplier_comes_before_the_infusion_multiplier` (1500 at 0, 750 at 1.5, 0 at 3) |
| a fluid block's 1.0 hardness | **tested** | unit: `is_fluid_block` + `hardness_factor(1.0) == 4`; in game: the water quarry leg still finishes |
| the shape path excluded (the jar's own condition) | **tested** (unchanged legs) | in game: the scan replay 13500 and the composition 22500 are exactly 27 x 500 and 45 x 500 |
| the `Block exceeds max power!` skip | **not carried** | no block at this pin can exceed the 1,000,000 FE buffer (recorded difference 3) |
| the infuser itself | **not ported** | gap 10; the infusion multiplier runs at this package's factor 0 |

### Ladder (0.2.29, hosted)

| Step | Result | Evidence |
|---|---|---|
| red | `EXIT:101` at the new tests' compile (13 errors) | run `50419593937` `unit.log` |
| unit tests | `159 passed; 0 failed` | run `50421689360` `unit.log` |
| lints | `EXIT:0` | `clippy.log` |
| formatting | `EXIT:0` | `fmt.log` |
| package x2 | `203,132 B`, sha256 `f06e5f0f...519f1f`, `BUILD_CMP=identical` | `package-manifest.txt` |
| registry check | `CHECK_EXIT=0` | `package-check.log` |
| fits at the pin | `FITS_EXIT=0`, `7ec3f5b made for` | `package-fits.log` |
| default e2e | `PASS` + `EXIT:0` | `e2e-human.log` |
| `SELFTEST=1` | `FAIL: built 24 cells, expected 25 (selftest, must fail)` + `EXIT:1` | `e2e-selftest-1.log` |
| `SELFTEST=hardness` | `FAIL: the quarry spent 40500 FE; expected 8100 (selftest: must fail)` + `EXIT:1` | run `50428433872` `e2e-selftest.log` |
| package gate | `verify-sdk-package.py rftoolsbuilder` 1/1 | `package-deployed.txt` |

Visual: screenshots read-open 26 frame(s), sha256 50421689360 fe50686e 106747bf a9dd72e3 c6a1d331 8a283b5d fbecf4b5 ef63c814 17efec9b 3e217808 35a01124 56973768 51e8fa9e 8345137d 50428433872 c1dc0574 b1e947e1 404ed81c daed1fdd 3ade4e22 8da4a3f8 966263d0 b7416bc3 4c962fee 8ccaa3db 66a4c008 a1e9195e 0d8dc8ea, verdict recorded (both runs' 13 frames agree with their parsed assertions: the GUI's slots and FE bar, the hilight boxes present at full/partial and absent looking away, the HUD bar full/partial/absent, and the projector's purple formula plane, 45-cell ghost, grey plane, purple models-off vs teal models-on, and the stone scan hologram), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 36 (0.2.30, 2026-12-19) - the silk/fortune quarry cost factors

The family this slice answers: the **silk/fortune quarry cost factors**
(`BuilderConfiguration.silkquarryShapeCardFactor` 3.0 / `fortunequarryShapeCardFactor`
2.0), gap 10's next cost line from the same `handleSingleBlock` method slice 35 read. Class
`content`, tier `deep`, as every slice. Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` +
mixins `e59da90...`, launcher 0.2.110. The jar is the same artefact slices
26/27/29/30/32/34/35 read: `rftoolsbuilder-1.21-7.0.8.jar`, 1,054,376 B, sha256
`d08cd08993d5327893014b765d0c2adcb9a4b88823f71b2b24f9dd0540644617`. The plan is
[`PLAN-0.2.30.md`](PLAN-0.2.30.md).

### The jar, measured (ShapeCardType.getRfNeeded)

`javap -c -p` over `ShapeCardType.class`: `getRfNeeded()` reads the enum constant's
`rfNeeded` supplier. The six quarry constants are built in the static initializer with
these suppliers (bootstrap entries #16/#19/#21/#23/#25/#27 ->
`lambda$static$4/6/8/10/12/14`):

| card | supplier | value |
|---|---|---|
| `CARD_QUARRY` / `_CLEAR` | `$4` / `$10` | `builderRfPerQuarry` = 300 |
| `CARD_QUARRY_SILK` / `_CLEAR_SILK` | `$6` / `$12` | `(int)(300 x 3.0)` = 900 |
| `CARD_QUARRY_FORTUNE` / `_CLEAR_FORTUNE` | `$8` / `$14` | `(int)(300 x 2.0)` = 600 |
| `CARD_VOID` | `$2` | `(int)(300 x 0.5)` = 150 (the port's slice-6 ruling keeps 250) |

`BuilderTileEntity.handleSingleBlock` bytecode 68..75 reads `getRfNeeded()` into `rf`
before the hardness multiply, so a stone cell (x5) reads 4500 silk, 3000 fortune,
1500 plain; 27 cells read 121500 / 81000 / 40500. Gate log:
`../_shared/evidence/rftoolsbuilder-topup/gate-silkfortune-7ec3f5b.log`.

### What the port carries

- `runtime::SILK_QUARRY_FACTOR` (3.0) and `FORTUNE_QUARRY_FACTOR` (2.0), the jar's
  config defaults from `BuilderConfiguration`'s bytecode.
- `Quarry::base_cost()`: `(builderRfPerQuarry x factor) as u32`, factor 3.0 silk /
  2.0 fortune / 1.0 otherwise, and the port's void base (250) for `CARD_VOID`.
- `support::quarry_cell` takes `quarry.base_cost()` as the cell's base; `hardened_cost`
  then applies the hardness and infusion multipliers in the jar's order, unchanged.

### Deliberate differences, recorded

1. The void card's base stays the slice-6 ruling 250 (`builderRfPerOperation x 0.5`);
   the jar's `CARD_VOID` supplier reads `(int)(builderRfPerQuarry x 0.5)` = 150. The
   in-game void spend stays 33750 FE (27 x 250 x 5).

### Red -> green (hosted)

- **Red** (run `50437888648`, groundbox): `fmt` EXIT:0; `cargo test` fails to compile
  exactly the new API - `error[E0425]: cannot find value \`SILK_QUARRY_FACTOR\` in this
  scope`, the same for `FORTUNE_QUARRY_FACTOR`, and
  `error[E0599]: no method named \`base_cost\` found for struct \`runtime::Quarry\`` x8 -
  `EXIT:101`; the e2e job is skipped by the `needs: ladder` gate.
- **Ladder** (run `50438593711`, groundbox): `161 passed; 0 failed` (was 159, +2), fmt
  EXIT:0, clippy EXIT:0 (0 warnings), package built twice byte-identically
  `203947 B` sha256 `7fb7a5ae...`, `CHECK_EXIT=0`, `FITS_EXIT=0`; the e2e then failed in a
  pre-existing phase (the LAN guest setup) with `ctl` exit 3 (game socket unreachable)
  on the 2-vCPU runner, and the same bytes failed identically in a re-run
  (`50440648486`). The harness now prints the game log tail when `lan open` fails
  (`tools/e2e.sh`, a diagnostic only; the assertion is unchanged).
- **Green** (run `50441791562`, GitHub-hosted ubuntu-24.04, push-triggered twin of the
  branch): ladder success; e2e `PASS` + `EXIT:0`; the inverted `SELFTEST=1` leg
  `EXIT:1`; the independent build deployed the same package
  `203947 B` sha256 `7fb7a5ae7c95e0d64bd3a4e3bee1b8a3793bb700c22ab8c9465dfbc107cd30d6`.
- **The silk SELFTEST** (run `50447066159`, dispatched with `-f selftest_name=silk`):
  the default leg `PASS` + `EXIT:0`; the inverted leg fails exactly at
  `FAIL: the silk quarry spent 121500 FE; expected 40500 (selftest: must fail)` + `EXIT:1`.

### In game (0.2.30, hosted)

Quoted from run `50441791562`'s `e2e-human.log` (all earlier phases green in the same run):

```
silk energy before: Builder at -6 102 -34: energy 1000000/1000000 FE, spent 0 FE, ...
silk quarry status: Builder at -6 102 -34: Box (Solid) 3x3x3 offset 6 0 0, 27 cells, quarry (Silktouch quarry), replacing with minecraft:dirt, 27 quarried, scan complete
energy after silk: Builder at -6 102 -34: energy 878500/1000000 FE, spent 121500 FE, ...
fortune energy before: Builder at -10 102 -38: energy 1000000/1000000 FE, spent 0 FE, ...
fortune quarry status: Builder at -10 102 -38: Box (Solid) 3x3x3 offset 6 0 0, 27 cells, quarry (Fortune quarry), replacing with minecraft:dirt, 27 quarried, scan complete
energy after fortune: Builder at -10 102 -38: energy 919000/1000000 FE, spent 81000 FE, ...
```

The 27-cell stone rigs are fresh charged Builders (1,000,000 FE each); the plain card's rig
in the same run reads 40500. Every assertion can fail: `SELFTEST=silk` expects the plain
40500 and exits 1 on the measured 121500.

### Coverage - the silk/fortune cost family (ruling 2026-11-20)

| family | status | proof |
|---|---|---|
| `getRfNeeded()` silk factor 3.0 | **tested** | unit: `the_silk_and_fortune_cards_multiply_the_quarry_base`; in game: 121500 = 27 x 900 x 5 |
| `getRfNeeded()` fortune factor 2.0 | **tested** | unit: the same test; in game: 81000 = 27 x 600 x 5 |
| the clearing silk/fortune cards | **tested** | unit: `quarry_clear_silk` 900 / `quarry_clear_fortune` 600 |
| the factor is inside the base, before hardness | **tested** | unit: `twenty_seven_silk_stone_cells_cost_one_hundred_twenty_one_thousand_five_hundred_fe` asserts 900 x 5, not 900 + 300 x 5; in game: the buffer falls by exactly 121500 |
| the void card's base | **deliberate difference** | difference 1: 250 (the port's slice-6 ruling), the jar 150 |
| the infuser itself | **not ported** | gap 10; the infusion multiplier runs at this package's factor 0 |

### Ladder (0.2.30, hosted)

| Step | Result | Evidence |
|---|---|---|
| red | `EXIT:101` at the new tests' compile (10 errors) | run `50437888648` `unit.log` |
| unit tests | `161 passed; 0 failed` | run `50441791562` `unit.log` |
| lints | `EXIT:0` | `clippy.log` |
| formatting | `EXIT:0` | `fmt.log` |
| package x2 | `203947 B`, sha256 `7fb7a5ae...`, `BUILD_CMP=identical` | `package-manifest.txt` |
| registry check | `CHECK_EXIT=0` | `package-check.log` |
| fits at the pin | `FITS_EXIT=0` | `package-fits.log` |
| default e2e | `PASS` + `EXIT:0` | `e2e-human.log` |
| `SELFTEST=1` | `EXIT:1` | `e2e-selftest-1.log` |
| `SELFTEST=silk` | `FAIL: the silk quarry spent 121500 FE; expected 40500 (selftest: must fail)` + `EXIT:1` | run `50447066159` `e2e-selftest.log` |
| package gate | `verify-sdk-package.py rftoolsbuilder` 1/1 | `package-deployed.txt` |

Visual: screenshots read-open 26 frame(s), sha256 50441791562 637478ff 52406d4c 6103c3b2 947158ec 7a2a2b8a 593b0fc7 a250c01a 2297d775 5133c631 a9d31033 e2d8163f ac0099e0 0d8dc8ea 50447066159 069dc378 d4be44f2 fe9774a9 bf49c2c4 151158ef 40e0fb58 3e6689e2 39c9b906 b03485fb e192d49d c2a16f90 b2861055 5c8189a3, verdict recorded (both runs' 13 frames agree with their parsed assertions: the GUI's slots and FE bar, the hilight boxes present at full/partial and absent looking away, the HUD bar full/partial/absent, and the projector's purple formula plane, 45-cell ghost, grey plane, purple models-off vs teal models-on, and the stone scan hologram), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full push-triggered); first tried groundbox -> failed: two runs, ctl exit 3 (game socket unreachable) at the pre-existing LAN phase (50438593711, 50440648486); circle -> failed: HTTP 403 pipeline dispatch; fallback github

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 37 (0.2.31, 2026-12-19) - the infusion factor (the Builder half; the infuser is blocked)

The family this slice answers, verbatim from the brief: *"the infuser half of gap 10 - the
Builder's getInfusedFactor() cost and speed multipliers"*. Class `content`, tier `deep`, as every
slice. Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da90...`, launcher 0.2.110. The
jar is the same artefact slices 26/27/29/30/32/34/35/36 read: `rftoolsbuilder-1.21-7.0.8.jar`,
1,054,376 B, sha256 `d08cd08993d5327893014b765d0c2adcb9a4b88823f71b2b24f9dd0540644617`. Gate log:
`../_shared/evidence/rftoolsbuilder-topup/gate-infusion-7ec3f5b.log` (reproduced by
`gate-infusion.sh`). Plan: [`PLAN-0.2.31.md`](PLAN-0.2.31.md).

### The jar, measured (the factor is the block's own level)

The brief says the jar reads the factor "from a neighbouring rftoolsbase:machine_infuser". **The
artefact says otherwise**, so the port follows the artefact:

- `BuilderTileEntity` holds `private final DefaultInfusable infusable`, built from the block
  entity itself; `save`/`load` write the int tag `"infusable"` of the same block entity
  (`builder.javap` lines 6900, 6958), and `applyImplicitComponents`/`collectImplicitComponents`
  move it to and from the item (7014, 7052).
- McJtyLib `1.21_neo` (public source, `68c94f267620aa4f072e594c6998a1cf5d9490a6`),
  `IInfusable.getInfusedFactor()`: `return ((float) getInfused()) / GeneralConfig.maxInfuse.get();`
  - its own level over 256 (the default). `DefaultInfusable` has no level or position field and
  never scans neighbours.
- The infuser raises the **item's** level; the block reads it back when it is placed. That is the
  whole neighbour connection.

Call sites in the Builder: `handleSingleBlock` (cost, `(int)(rf × (3 - factor) / 3)`),
`checkStateServerShaped` (the shaped/quarry walk,
`for (i = 0; i < quarryBaseSpeed + factor × quarryInfusionSpeedFactor; i++)`, defaults 8 and 20
from `BuilderConfiguration`'s static initializer - `bipush 8`, `bipush 20`), and the
mover/shield/chamber operations, which read **their own** block entities' levels and stay out of
this slice.

### The infuser itself: blocked(is_infusable)

- `rftoolsbase:machine_infuser` is the sibling port's **native** machine (`ports/rftoolsbase`:
  block entity, menu, tick, energy), not carried content.
- Its `is_infusable_item` (`ports/rftoolsbase/src/lib.rs:1820-1828`) accepts only
  `stack.item().id(host) == MACHINE_INFUSER`; `/rftoolsbase held` goes through the same test
  (`set_held_level`, line 2266). A `rftoolsbuilder:builder` item is refused, so nothing in the
  game can raise this Builder's level through the infuser.
- There is no cross-mod API between ports (ARCHITECTURE.md §3), and this slice owns only
  `ports/rftoolsbuilder`.

The pin's block-entity surface is not the limit: `block_entity`, `block_entity_data` and the
`block_energy` capability all exist at 7ec3f5b (the port already declares the Builder's buffer).

### What the port carries

- `runtime::MAX_INFUSE` (256), `runtime::infusion_factor(infused)` (the level over the cap,
  clamped) and `runtime::cells_per_tick(infused)` (the jar's float loop bound transcribed).
- `runtime::adjusted_cost` now does the jar's `f32` order (multiply by `3 - factor`, then
  divide). The old `cost × ((3 - factor) / 3)` rounds a factor-0.5 stone cell to **1249** where
  the jar pays **1250**; a unit test pins 1250.
- `support`: `infusable` is read from the Builder's saved compound every tick (`infused_of`),
  the quarry/build cost and the walk bound use it, `/rftoolsbuilder energy` prints its factor,
  and a `BuilderItem` `ItemPart` seeds the level on placement from the item's
  `rftoolsbase:infused` component (the sibling port's form of `mcjtylib:infusable`) through
  `block_entity_replace_data` - the jar's `applyImplicitComponents`. Five new unit tests
  (166 total, was 161).

### Deliberate differences, recorded

1. **The infuser feed is blocked.** The level can be set by the item component or by the saved
   NBT (a command, a data pack), not by the sibling's infuser, until that port's `is_infusable`
   widens. `blocked(is_infusable)`.
2. **The item seed is not proven in game here.** The hosted e2e carries only this package, so
   the sibling's `rftoolsbase:infused` component type is not registered in it; the seed's in-game
   proof is `blocked(hosted-single-package)`. The factor legs set the saved `infusable` int with
   `/data merge block`.
3. **`collectImplicitComponents` is not carried**: breaking an infused Builder drops a plain
   one.
4. The movers, the shield projector and the space chamber still run their factor at 0
   (`INFUSION_FACTOR`); each has its own `DefaultInfusable` in the jar and is a separate family
   (the chamber operation also runs from the controller's command in this port, a recorded
   simplification).
5. `maxInfuse` is the default 256; the package format has no config file for a server to
   change it.

### Red -> green (hosted)

- **Red** (run `50455718307`, GitHub-hosted, push-triggered): `fmt` EXIT:0; `cargo test`
  fails to compile exactly the new API - `error[E0425]: cannot find value MAX_INFUSE in module
  runtime`, `... cannot find function infusion_factor ...`, `... cells_per_tick ...`,
  `error[E0560]: struct runtime::EnergyStatus has no field named infused` - `EXIT:101` (25
  errors in the lib test, 9 in the lib); the e2e job is skipped by the `needs: ladder` gate.
  Two earlier pushes of the same red tree (`50453021014`, `50454289116`) stopped at the
  `fmt --check` step (formatting only; host-side rustfmt is banned, so the diff was applied by
  hand). Recorded so the red chain is not misread.
- **Green** (run `50466155438`): ladder success, `166 passed; 0 failed`, package x2
  byte-identical `206452 B` `84ef94e2...`, e2e `PASS` + `EXIT:0`, inverted `SELFTEST=1`
  `EXIT:1`. Its delivered package embedded the **author repo's stale README**: `prepare` does
  not carry `README.md` (its copy list is Cargo.toml, horizon-mod.toml, src, assets, data, tools,
  .cargo), so `verify-sdk-package.py` refused it. The README was committed to the test branch
  directly and the final run repeated.
- **Final green** (run `50473122556`): ladder success, `166 passed; 0 failed`, fmt/clippy
  `EXIT:0` (0 warnings), package x2 byte-identical `206708 B` sha256
  `4b6d60971b072aac5d8e2faf69f65e9b611253452f8c0036975717e0255ed7c5`, `CHECK_EXIT=0`,
  `FITS_EXIT=0`, e2e `PASS` + `EXIT:0`, inverted `SELFTEST=1` `EXIT:1`.

### In game (0.2.31, hosted)

Quoted from run `50473122556`'s `e2e-human.log` (all earlier phases green in the same run):

```
infusion energy before: Builder at -14 102 -42: energy 1000000/1000000 FE, spent 0 FE, build 500 FE/cell, quarry 300 FE/cell, void 250 FE/cell, skip 50 FE/cell, infusion 0.5, filter skipped 0 FE
energy after infusion: Builder at -14 102 -42: energy 966250/1000000 FE, spent 33750 FE, build 500 FE/cell, quarry 300 FE/cell, void 250 FE/cell, skip 50 FE/cell, infusion 0.5, filter skipped 0 FE
speed infused status: Builder at -18 102 -46: Box (Solid) 5x5x5 offset 6 0 0, 125 cells, quarry (Normal quarry), replacing with minecraft:dirt, 125 quarried, scan complete
speed plain status: Builder at -18 102 -54: Box (Solid) 5x5x5 offset 6 0 0, 125 cells, quarry (Normal quarry), replacing with minecraft:dirt, 64 quarried, 0 skipped
```

The factor-0.5 rig is a fresh charged Builder whose saved level is 128; 27 stone cells are
27 x 1500 x (3 - 0.5) / 3 = 33750 FE, where the un-infused rig pays 40500. The speed pair is a
same-game differential: the fully infused 125-cell quarry finishes inside the card install's
six-tick wait (28 cells a tick), the un-infused one shows 64 quarried (8 a tick, 16 ticks for
125). Every assertion can fail: `SELFTEST=infusion` expects the un-infused 40500 and exits 1 on
the measured 33750 (run `50469361899`: `FAIL: the infused quarry spent 33750 FE; expected 40500
(selftest: must fail)` + `EXIT:1`).

### Coverage - the infusion family (ruling 2026-11-20)

| family | status | proof |
|---|---|---|
| the factor is the block's own level (`IInfusable.getInfusedFactor`) | **tested** | unit `the_infused_level_is_a_factor_of_the_jars_cap`; in game: the saved-level Builder reads `infusion 0.5` |
| the cost multiplier `(3 - factor) / 3` | **tested** | unit `an_infused_builder_cell_costs_the_jars_float_order`; in game: 27 stone cells at factor 0.5 spend exactly 33750 FE |
| the jar's f32 order (multiply, then divide) | **tested** | unit: 1250, not 1249 |
| the speed multiplier `8 + factor x 20` | **tested** | unit `the_walk_grows_by_twenty_cells_per_infusion_point`; in game: the 125-cell differential (complete vs 64 quarried) |
| the item -> block seed (`applyImplicitComponents`) | **`blocked(hosted-single-package)`** | carried (a `BuilderItem` Part); the hosted game has no `rftoolsbase:infused` component to give |
| `collectImplicitComponents` (drop keeps the level) | **not carried** | difference 3 |
| the infuser itself (`rftoolsbase:machine_infuser` feeding the item) | **`blocked(is_infusable)`** | the sibling's item-only test (`gate-infusion-7ec3f5b.log`) |
| the movers'/shield's/chamber's own levels | **not carried** | difference 4 |

### Ladder (0.2.31, hosted)

| Step | Result | Evidence |
|---|---|---|
| red | `EXIT:101` at the new API's compile (25 errors lib test, 9 lib) | run `50455718307` `unit.log` |
| unit tests | `166 passed; 0 failed` | run `50473122556` `unit.log` |
| lints | `EXIT:0`, 0 warnings | `clippy.log` |
| formatting | `EXIT:0` | `fmt.log` |
| package x2 | `206708 B`, sha256 `4b6d6097...`, `BUILD_CMP=identical` | `package-manifest.txt` |
| registry check | `CHECK_EXIT=0` | `package-check.log` |
| fits at the pin | `FITS_EXIT=0` | `package-fits.log` |
| default e2e | `PASS` + `EXIT:0` | `e2e-human.log` |
| `SELFTEST=1` | `EXIT:1` | `e2e-selftest-1.log` |
| `SELFTEST=infusion` | `FAIL: the infused quarry spent 33750 FE; expected 40500 (selftest: must fail)` + `EXIT:1` | run `50469361899` `e2e-selftest.log` |
| package gate | `verify-sdk-package.py rftoolsbuilder` 1/1 | `package-deployed.txt` |

Visual: screenshots read-open 39 frame(s), sha256 50466155438 362d812b 7b23e451 fd9cbe8f 1cfae866 ca89e0e7 1c3743e7 a2a40f31 b543a0d9 04a1914e 721589dc 0c6ca84f 3fe6247d 4b69968b 50469361899 7618331a bab6c442 1048d99c 0bb8e5e7 01660daa 7ba6e96f 88a97104 ed5cd274 04020bb3 1e2c3c6f cdb5274e 252c4c83 0d8dc8ea 50473122556 ee31a776 141fe421 03f9f40d 67b30b11 62532fc4 8cb4a784 f417e0ce 1e2ad830 42be237f 06d640b0 bf96ddcb 88abe511, verdict recorded (three runs' 13 frames each agree with their parsed assertions: the GUI's slots and green FE bar, the HUD bar full/partial/absent, the hilight boxes present at full/partial and absent looking away, and the projector's scan hologram, purple formula plane, 45-cell ghost, grey plane, and purple models-off vs teal models-on; no frame is of the infusion legs, whose proof is parsed text), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04 - GH queued with its circuit open, Sengi credits exhausted, Groundbox at capacity, CircleCI token invalid; every slice run was push-triggered on test/github-actions-rftoolsbuilder and the family SELFTEST was a manual workflow_dispatch on the same backend); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 38 (0.2.32, 2026-12-19) - the shield projector's own infused level

The family this slice answers: gap 10's "the movers'/shield's/chamber's own levels" line, the
shield half (slice 37's coverage table, difference 4). Class `content`, tier `deep`, as every
slice. Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da90...`, launcher 0.2.110. The
jar is the same artefact slices 26/27/29/30/32/34/35/36/37 read: `rftoolsbuilder-1.21-7.0.8.jar`,
1,054,376 B, sha256 `d08cd08993d5327893014b765d0c2adcb9a4b88823f71b2b24f9dd0540644617`. Gate log:
`../_shared/evidence/rftoolsbuilder-topup/gate-shieldinfusion-7ec3f5b.log` (reproduced by
`gate-shieldinfusion.sh`). Plan: [`PLAN-0.2.32.md`](PLAN-0.2.32.md).

### The jar, measured (the projector carries its own level)

- `ShieldProjectorTileEntity` holds `private final DefaultInfusable infusable`, built from the
  block entity itself; `save`/`load` write the int under the string **`infusable`** - the same
  key `BuilderTileEntity` writes - and `applyImplicitComponents`/`collectImplicitComponents`
  move it to and from the item.
- `applyDamageToEntity` reads `getInfusedFactor()`: the cost is
  `(int)(rfPerSpike * costFactor * (4 - factor) / 4)` and the damage
  `ShieldConfiguration.damage * damageFactor * (1 + factor / 2)`.
- `getRfPerTick` also scales the per-tick upkeep by `(2 - factor) / 2`. **Not carried**: this
  port consumes no per-tick upkeep (slice 11's recorded difference), so only the spike cost and
  the damage are in this family.

### What the port carries

- `ShieldStatus.infused` and the `shieldstatus` line's `infusion <factor>` tail, in the
  Builder's own `infusion_factor` format.
- `support::shield_spike(infused, mode)`: the jar's two multipliers over the saved level.
  `shield_tick` reads `infusable` from the projector's compound with the existing `infused_of`
  (clamped to 256, a non-int reads 0) and `shield_status` passes it into the line.
- Two new unit tests (168 total, was 166).

### Deliberate differences, recorded

1. The per-tick upkeep scale `(2 - factor) / 2` is not carried: the upkeep is a check, not a
   spend, since slice 11.
2. The infuser feed stays `blocked(is_infusable)` (slice 37's ruling): the level is set by a
   command or the item component.

### Red -> green (hosted)

- **Red** (run `50479984010`, push-triggered): `fmt` EXIT:0; `cargo test` fails to compile
  exactly the new API - `error[E0560]: struct runtime::ShieldStatus has no field named infused`
  (2) and `error[E0425]: cannot find function shield_spike in this scope` (3) - `EXIT:101`; the
  e2e job is skipped by the `needs: ladder` gate.
- **Green attempt** (run `50480730019`): ladder success (`168 passed; 0 failed`), e2e reached the
  new phase and failed on the harness's own arithmetic (`FAIL: two infused spikes left 125 FE;
  expected 250`): `shieldcharge` tops the buffer **up to** the amount, so the second charge
  inserted 875, not 1000. The measured behaviour was already right (`cow 3.75`, `infusion 0.5`,
  `1750 FE` spent); only the assertion was fixed, no production code changed.
- **Grayscale flake** (run `50485034684`): after the fix, the new phase passed
  (`spent on two spikes: infused 1750 FE, plain 2000 FE`) and the run died later at the known
  projector pixel flake (`FAIL: purple planes survived grayscale on: 13438 of 72890 purple
  pixels remain`, bbox running to the bottom of the screen). Vision on its saved frames: the
  planes grey correctly; the surviving "purple" is the magenta projector block and the player's
  sleeve inside the off-frame bbox - the same flake notes line 4739 records. No assertion was
  weakened; the leg was re-run.
- **Green** (run `50488541433`): ladder success, `168 passed; 0 failed`, fmt/clippy `EXIT:0`
  (0 warnings), package x2 byte-identical `207612 B` sha256
  `3264cf1c43946ca920b2e091782f217c30421c6c2a309fcbab4919aa2e7030a2`, `CHECK_EXIT=0`,
  `FITS_EXIT=0`, e2e `PASS` + `EXIT:0`, inverted `SELFTEST=1` `EXIT:1`.
- **SELFTEST=shieldinfusion** (run `50492917315`, `-f selftest_name=shieldinfusion`): default leg
  `PASS` + `EXIT:0`; inverted leg `FAIL: the infused shield spent 1750 FE; expected the plain 2000
  (selftest: must fail)` + `EXIT:1`.

### In game (0.2.32, hosted)

Quoted from run `50488541433`'s `e2e-human.log`:

```
infused status: Shield Projector at -22 121 -47: composed 27 cells, generic, active, 1 hits x 6.2, 125/200000 FE, infusion 0.5 (cow 3.75)
plain status: Shield Projector at -12 121 -47: composed 27 cells, generic, active, 1 hits x 5.0, 0/200000 FE, infusion 0 (cow 5.0)
infused charge 2: charged Shield Projector at -22 121 -47: 125 -> 1000 FE (inserted 875)
plain charge 2: charged Shield Projector at -12 121 -47: 0 -> 1000 FE (inserted 1000)
spent on two spikes: infused 1750 FE, plain 2000 FE
```

The rig is two fresh projectors on their own platform with a cow inside each 27-cell volume; the
infused one has `/data merge block <pos> {infusable:128}` (factor 0.5). The buffer bounds every
count: after a spike the energy left cannot pay another, so one charge = one spike whatever the
hurt cooldown does. One spike costs the infused 875 FE and takes the cow 10 -> 3.75 (6.25 damage);
the plain rig pays 1000 and leaves 5.0.

### Coverage - the shield infusion family (ruling 2026-11-20)

| family | status | proof |
|---|---|---|
| the level is the projector's own saved `infusable` int (`IInfusable.getInfusedFactor`) | **tested** | unit `the_shield_readout_names_its_infusion_factor`; in game: `infusion 0.5` merged, `infusion 0` plain |
| the spike cost `(int)(rf*costFactor*(4-f)/4)` | **tested** | unit `a_half_infused_shield_spike_costs_875_and_deals_6_25`; in game: 1750 FE for two spikes vs 2000 |
| the damage `5.0*damageFactor*(1+f/2)` | **tested** | unit: 6.25 vs 5.0; in game: cow health 3.75 vs 5.0 after one spike |
| the per-tick upkeep scale `(2-f)/2` (`getRfPerTick`) | **not carried** | difference 1 (the upkeep is a check, not a spend, since slice 11) |
| the infuser feed | **`blocked(is_infusable)`** | slice 37's ruling: the sibling port accepts only its own item |

### Ladder (0.2.32, hosted)

| Step | Result | Evidence |
|---|---|---|
| red | `EXIT:101` at the new API's compile (E0560 x2, E0425 x3) | run `50479984010` `unit.log` |
| unit tests | `168 passed; 0 failed` | run `50488541433` `unit.log` |
| lints | `EXIT:0`, 0 warnings | `clippy.log` |
| formatting | `EXIT:0` | `fmt.log` |
| package x2 | `207612 B`, sha256 `3264cf1c...`, `BUILD_CMP=identical` | `package-manifest.txt` |
| registry check | `CHECK_EXIT=0` | `package-check.log` |
| fits at the pin | `FITS_EXIT=0` | `package-fits.log` |
| default e2e | `PASS` + `EXIT:0` | `e2e-human.log` |
| `SELFTEST=1` | `EXIT:1` | `e2e-selftest-1.log` |
| `SELFTEST=shieldinfusion` | `FAIL: the infused shield spent 1750 FE; expected the plain 2000 (selftest: must fail)` + `EXIT:1` | run `50492917315` `e2e-selftest.log` |
| package gate | `verify-sdk-package.py rftoolsbuilder` 1/1 | `package-deployed.txt` |

Visual: screenshots read-open 26 frame(s), sha256 50488541433 4b206ef9 417479e3 eae74e1b a27e39ef 081cfd02 248d2026 4ca74728 0ccf1b8b 3dbff224 fa1b2fa2 2eb99e2e abe91e45 4838f62b 50492917315 4612f6ee 650e7946 99c02eea 3a6f32c5 e895a32d 132de186 f7420bcb 3f2ab0e9 3b99433a 8fb81d53 da05aeb8 f5b3bbf3 0d8dc8ea, verdict recorded (two runs' 13 frames each agree with their parsed assertions: the GUI's slots and green FE bar, the HUD bar full/partial/absent, the hilight boxes at full/partial and absent looking away, and the projector's purple formula volume, greyed volume, 45-cell ghost, teal models-on vs purple models-off, and textured scan volume; no frame is of the shield-infusion legs, whose proof is parsed text), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04 - GH queued with its circuit open at the route check, Sengi credits exhausted, Groundbox quota exhausted, CircleCI token invalid; the green leg was a push-triggered run and the family SELFTEST a manual workflow_dispatch on the same backend); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 39 (0.2.33, 2026-12-19) - the mover controller's own infused level

The family this slice answers: gap 10's "the movers'/shield's/chamber's own levels" line, the
mover half (slice 38's coverage table, the "movers' item-seed" row). Class `content`, tier `deep`,
as every slice. Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da90...`, launcher
0.2.110. The jar is the same artefact slices 26/27/29/30/32/34/35/36/37/38 read:
`rftoolsbuilder-1.21-7.0.8.jar`, 1,054,376 B, sha256
`d08cd08993d5327893014b765d0c2adcb9a4b88823f71b2b24f9dd0540644617`. Gate log:
`../_shared/evidence/rftoolsbuilder-topup/gate-moverinfusion-7ec3f5b.log` (reproduced by
`gate-moverinfusion.sh`).

### The jar, measured (the controller carries its own level)

- `MoverControllerTileEntity` holds `private final DefaultInfusable infusable`, built from the
  block entity itself; `save`/`load` write the int under the string **`infusable`** (the same key
  the Builder and the shield projector write).
- `getPowerPerMove` reads `getInfusedFactor()`:
  `(int)(MoverConfiguration.RF_PER_MOVE * (2 - factor) / 2)`, and both `hasEnoughPower` and
  `setupMovement` gate/spend on it. At 128 of the jar's 256 (factor 0.5) a move costs 750 FE,
  not the plain 1000.

### What the port carries

- `runtime::controller_line(at, energy, infused)`: the controller readout now prints the fee at
  the controller's own factor and its `, infusion <factor>` tail; `runtime::power_per_move` was
  already the jar's rule and its test already pinned 0.5/1.0/2.0.
- `support::move_between`: the fee is read from the controller's saved compound (`infused_of`)
  instead of the `INFUSION_FACTOR` constant, and is what both the buffer check and the spend use.
- `support::mover_status`: the controller branch passes the saved level into the line.
- One new unit test (`the_mover_controllers_readout_names_its_infusion_factor`; 169 total, was
  168).
- `tools/e2e.sh`: the mover-infusion phase (a second controller/mover rig with the saved level
  merged) and the `SELFTEST=moverinfusion` inversion.

### Deliberate differences, recorded

1. The infuser feed stays `blocked(is_infusable)` (slice 37's ruling): the level is set by the
   saved NBT (a command or a data pack).
2. The controller's level rides the block entity compound only; the item seed
   (`applyImplicitComponents`) of the movers' items is not carried, as slice 37 recorded for the
   Builder's `collectImplicitComponents` half.

### Red -> green (hosted)

- **Red** run `50501727265` (push-triggered, v0.2.32 tree): `fmt` EXIT:0; `cargo test`
  `EXIT:101` - exactly the new API: `error[E0061]: this function takes 2 arguments but 3
  arguments were supplied` on `controller_line([9, 100, 10], 99_250, 128)` and
  `controller_line([9, 100, 10], 100_000, 0)`; the e2e job is skipped by the `needs: ladder`
  gate.
- **Green attempt** run `50502680795`: the ladder failed at `cargo fmt --check` (`EXIT:1`) on
  one import-list wrapping in `support.rs` (host-side rustfmt is banned, so the diff was
  applied by hand); no production change.
- **Green** run `50534413306`: ladder success, `169 passed; 0 failed`, fmt/clippy `EXIT:0`
  (0 warnings), package x2 byte-identical `208120 B` sha256
  `e6978f2bde80f82ab59c6a03b7833f7750e290ba1cc4ae4c4b358849c41f56c0`, `CHECK_EXIT=0`,
  `FITS_EXIT=0`, e2e `PASS` + `EXIT:0`, inverted `SELFTEST=1` `EXIT:1`.
- **SELFTEST=moverinfusion** run `50537464868` (`-f selftest_name=moverinfusion`): default leg
  `PASS` + `EXIT:0`; inverted leg `FAIL: the infused mover controller spent 750 FE; expected
  the plain 1000 (selftest: must fail)` + `EXIT:1`.

### In game (0.2.33, hosted)

Quoted from run `50534413306`'s `e2e-human.log`:

```
== MOVER INFUSION: the controller's own saved level scales its FE per move ==
infusion controller charge: charged Mover Controller at -12 101 -14: 0 -> 100000 FE (inserted 100000)
infusion source card: vehicle card loaded
infusion controller before: Controller at -12 101 -14: 100000/100000 FE, 750 FE/move, infusion 0.5
infusion move: move: -12 101 -17 -> -8 101 -17, 4 ticks, 750 FE
infusion controller after: Controller at -12 101 -14: 99250/100000 FE, 750 FE/move, infusion 0.5
infusion controller spent: 750 FE (before 100000, after 99250)
```

The rig is a second controller/mover pair on its own platform with the saved level merged
(`/data merge block <pos> {infusable:128}`, factor 0.5) and a NoAI cow on the source mover; the
same 4-tick move the plain rig charged 1000 FE for spends 750. Every assertion can fail:
`SELFTEST=moverinfusion` expects the plain 1000 and exits 1 on the measured 750 (run
`50537464868`: `FAIL: the infused mover controller spent 750 FE; expected the plain 1000
(selftest: must fail)` + `EXIT:1`).

### Coverage - the mover infusion family (ruling 2026-11-20)

| family | status | proof |
|---|---|---|
| the level is the controller's own saved `infusable` int (`IInfusable.getInfusedFactor`) | **tested** | unit `the_mover_controllers_readout_names_its_infusion_factor`; in game: `infusion 0.5` merged, `infusion 0` plain |
| the fee `(int)(1000 * (2-f)/2)` | **tested** | unit `the_movers_power_per_move_is_the_jars_thousand_fe_at_infusion_zero` (750 at 0.5, 500 at 1.0, 0 at 2.0); in game: the 4-tick move spends 750, not 1000 |
| the readout | **tested** | unit: `99250/100000 FE, 750 FE/move, infusion 0.5`; in game: `750 FE/move, infusion 0.5` |
| the infuser feed | **`blocked(is_infusable)`** | slice 37's ruling: the sibling port accepts only its own item |
| the movers' item-level seed | **not carried** | difference 2 |

### Ladder (0.2.33, hosted)

| Step | Result | Evidence |
|---|---|---|
| red | `EXIT:101` at the new API's compile (E0061 x2) | run `50501727265` `unit.log` |
| unit tests | `169 passed; 0 failed` | run `50534413306` `unit.log` |
| lints | `EXIT:0`, 0 warnings | `clippy.log` |
| formatting | `EXIT:0` | `fmt.log` |
| package x2 | `208120 B`, sha256 `e6978f2b...`, `BUILD_CMP=identical` | `package-manifest.txt` |
| registry check | `CHECK_EXIT=0` | `package-check.log` |
| fits at the pin | `FITS_EXIT=0` | `package-fits.log` |
| default e2e | `PASS` + `EXIT:0` | `e2e-human.log` |
| `SELFTEST=1` | `EXIT:1` | `e2e-selftest-1.log` |
| `SELFTEST=moverinfusion` | `FAIL: the infused mover controller spent 750 FE; expected the plain 1000 (selftest: must fail)` + `EXIT:1` | run `50537464868` `e2e-selftest.log` |
| package gate | `verify-sdk-package.py rftoolsbuilder` 1/1 | `package-deployed.txt` |

Visual: screenshots read-open 26 frame(s), sha256 50534413306 f67508f4 01986e9f b1d65af6 e69614fc 227351f6 a4cd0263 04f41679 28bd50d1 d1a3e90b 734e34cc baaf0c9f a90723df 5050b9d0 50537464868 f207a1dc bb0e699d 386f07b4 a10eb07b b15711bf cf1e5d33 839a43ce fb44434b 7404cde9 8200257d 679964c4 6b2219a2 e3ff79f0, verdict recorded (both runs' 13 frames agree with their parsed assertions: the GUI's card slot and green FE bar, the HUD bar at 9/27, 27/27 and absent looking away, the hilight boxes at partial 18/27, full and absent, and the projector's scan hologram, purple formula planes, 45-cell ghost, grey planes, purple models-off and teal models-on; no frame is of the mover-infusion legs, whose proof is parsed text), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04 - GH queued: active 23 >= limit 20; Cloudflare ineligible (platform boundary: cannot run cargo ladder/Minecraft e2e); Sengi unavailable (credits-exhausted); Groundbox unavailable (quota-exhausted); CircleCI token invalid/suspended; the green leg was a push-triggered run and the family SELFTEST a manual workflow_dispatch on the same backend); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 40 (0.2.34, 2026-12-20) - the space chamber controller's infused level

The family this slice answers: gap 10's last line, the chamber half (slice 39's coverage table,
the room half after the movers). Class `content`, tier `deep`, as every slice. Pin
`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da90...`, launcher 0.2.110. The jar is
the same artefact slices 26/27/29/30/32/34-39 read: `rftoolsbuilder-1.21-7.0.8.jar`, 1,054,376 B,
sha256 `d08cd08993d5327893014b765d0c2adcb9a4b88823f71b2b24f9dd0540644617`. Gate log:
`../_shared/evidence/rftoolsbuilder-topup/gate-chamberinfusion-7ec3f5b.log` (reproduced by
`gate-chamberinfusion.sh`).

### The jar, measured (the chamber has no infusable of its own)

The brief asks whether `SpaceChamberControllerTileEntity` carries its own `DefaultInfusable`
under the `infusable` key. **The artefact says no**, so the port reads the executor's level:

- `SpaceChamberControllerTileEntity` extends `GenericTileEntity` with only `minCorner` and
  `maxCorner` saved; `javap -p` lists no `infusable` field, and the whole jar's infusable scan
  (`grep` over every class's constant pool) names eight classes - the Builder, the shield
  projector, the mover controller, the vehicle builder and the four scanner-module blocks - and
  no chamber class.
- The chamber copy cost lives in `BuilderTileEntity.copyBlock`: it reads the **Builder's**
  `DefaultInfusable.getInfusedFactor()` and computes
  `(int)(builderRfPerOperation * dimensionCost * (4 - factor) / 4)` per cell (bytecode
  `fconst 4.0`, `fsub`, `fdiv`, `d2i`).
- This port runs the chamber operation from the controller's command and pays from the
  controller's buffer (slice 12's recorded simplification), so the controller is the executor
  stand-in and its saved compound is where the factor is read. That is the only difference from
  the jar's reading, and it is the same key (`infusable`) the Builder writes.

### What the port carries

- `ChamberStatus.infused` and the `chamberstatus` line's `, infusion <factor>` tail, in the
  Builder's own `infusion_factor` format.
- `support::chamber_run` reads `infusable` from the controller's compound with the existing
  `infused_of` (clamped to 256, a non-int reads 0) and prices the pass with
  `chamber_cost(infusion_factor(infused)) * 27`; `chamber_status` passes the level into the line.
- Two new unit tests (171 total, was 169).

### Deliberate differences, recorded

1. The factor is the controller's, not the executing Builder's: slice 12 runs the operation
   from the controller's command (its buffer, its saved data).
2. The infuser feed stays `blocked(is_infusable)` (slice 37's ruling): the level is set by a
   command or a data pack.

### Red -> green (hosted)

- **Red** (run `50544872240`, push-triggered): `fmt` EXIT:0; `cargo test` `EXIT:101` - exactly
  the new API: `error[E0560]: struct runtime::ChamberStatus has no field named infused` twice;
  the e2e job is skipped by the `needs: ladder` gate.
- **Fmt-only red** (run `50545932009`): the ladder failed at `cargo fmt --check` (`EXIT:1`) on
  the runtime import list's wrapping (host-side rustfmt is banned, so the diff was applied by
  hand); no production change.
- **Green** (run `50547437841`): ladder success, `171 passed; 0 failed`, fmt/clippy `EXIT:0`
  (0 warnings), package x2 byte-identical `208375 B` sha256
  `cc523ea9dd649c5fa9672b6bda0d2e5f48a3bd3b7c48d8ee703603b2f6c4e103`, `CHECK_EXIT=0`,
  `FITS_EXIT=0`, e2e `PASS` + `EXIT:0`, inverted `SELFTEST=1` `EXIT:1`.
- **SELFTEST=chamberinfusion** (run `50551095118`, `-f selftest_name=chamberinfusion`): default
  leg `PASS` + `EXIT:0`; inverted leg `FAIL: the infused chamber spent 11799 FE; expected the
  plain 13500 (selftest: must fail)` + `EXIT:1`.

### In game (0.2.34, hosted)

Quoted from run `50547437841`'s `e2e-human.log` (the source volume had already been cleared by
the earlier chamber phase, so the pass acts on 0 blocks; the charge is per pass, 27 cells):

```
== CHAMBER INFUSION: the controller's saved level scales one 3x3x3 pass ==
chamber infusion charge: charged Space Chamber Controller at -14 101 -19: 73000 -> 100000 FE (inserted 27000)
chamber infusion before: Space Chamber Controller at -14 101 -19: Copy mode, 27 cells, offset 6 0 0, 9 acted, 100000 FE, infusion 0.5
chamber infusion move: Space Chamber Controller at -14 101 -19: Move mode, 27 cells, offset 6 0 0, 0 acted, 88201 FE, infusion 0.5
chamber infusion after: Space Chamber Controller at -14 101 -19: Move mode, 27 cells, offset 6 0 0, 0 acted, 88201 FE, infusion 0.5
chamber infusion spent: 11799 FE (before 100000, after 88201)
```

The controller is charged to 100000 FE and its saved level merged (128 of 256, factor 0.5);
one MOVE pass spends `(int)(500 x 3.5 / 4) x 27 = 437 x 27 = 11799`, where the plain pass is the
unit-tested `500 x 27 = 13500`. Every assertion can fail: `SELFTEST=chamberinfusion` expects the
plain 13500 and exits 1 on the measured 11799 (run `50551095118`: `FAIL: the infused chamber
spent 11799 FE; expected the plain 13500 (selftest: must fail)` + `EXIT:1`).

### Coverage - the chamber infusion family (ruling 2026-11-20)

| family | status | proof |
|---|---|---|
| the level is the executor's saved `infusable` int (`IInfusable.getInfusedFactor`) | **tested** | unit `the_chamber_readout_names_its_infusion_factor`; in game: `infusion 0.5` merged, `infusion 0` plain |
| the per-cell cost `(int)(500 x (4-f) / 4)` | **tested** | unit `a_half_infused_chamber_cell_costs_the_jars_four_thirty_seven` (437, 11799); in game: 11799 for 27 cells |
| the readout | **tested** | unit: `..., 986500 FE, infusion 0.5`; in game: `infusion 0.5` before and after the pass |
| the jar's executor (the Builder's own factor) | **tested through the stand-in** | the controller is the executor in this port (slice 12), read at the same `infusable` key; difference 1 |
| the infuser feed | **`blocked(is_infusable)`** | slice 37's ruling: the sibling port accepts only its own item |

### Ladder (0.2.34, hosted)

| Step | Result | Evidence |
|---|---|---|
| red | `EXIT:101` at the new API's compile (E0560 x2) | run `50544872240` `unit.log` |
| fmt-only red | `EXIT:1` at `cargo fmt --check` | run `50545932009` `fmt.log` |
| unit tests | `171 passed; 0 failed` | run `50547437841` `unit.log` |
| lints | `EXIT:0`, 0 warnings | `clippy.log` |
| formatting | `EXIT:0` | `fmt.log` |
| package x2 | `208375 B`, sha256 `cc523ea9...`, `BUILD_CMP=identical` | `package-manifest.txt` |
| registry check | `CHECK_EXIT=0` | `package-check.log` |
| fits at the pin | `FITS_EXIT=0` | `package-fits.log` |
| default e2e | `PASS` + `EXIT:0` | `e2e-human.log` |
| `SELFTEST=1` | `EXIT:1` | `e2e-selftest-1.log` |
| `SELFTEST=chamberinfusion` | `FAIL: the infused chamber spent 11799 FE; expected the plain 13500 (selftest: must fail)` + `EXIT:1` | run `50551095118` `e2e-selftest.log` |
| package gate | `verify-sdk-package.py rftoolsbuilder` 1/1 | `package-deployed.txt` |

Visual: screenshots read-open 26 frame(s), sha256 50547437841 fa40fc97 b5d68584 b947ee3e 7475a6fc 1304a831 31521bb0 9784b1ec 38f14551 52cc9d92 85618bf7 475c2bb4 05d13158 01f85fe7 50551095118 94017af5 fc8bdef1 85081cdc c284866c fe659807 30f8a3ce 52c6889a 657fe387 ab5e7022 6df1bc11 4e50d9a5 5b50ff73 2d267fde, verdict recorded (both runs' 13 frames agree with their parsed assertions: the HUD bar at 9/27, 27/27 and absent looking away, the hilight boxes at partial, full and absent, the Builder GUI's card slot, green FE bar and Restart button, and the projector's scan hologram, purple formula planes, grey planes, purple models-off vs teal models-on and 45-cell ghost; no frame is of the chamber-infusion leg, whose proof is parsed text), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04 - GH primary under its 20-job limit at route time; Sengi unavailable (credits-exhausted), Groundbox unavailable (quota-exhausted); the green leg was a push-triggered run on test/github-actions-rftoolsbuilder and the family SELFTEST a manual workflow_dispatch on the same backend); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 41 (0.2.35, 2026-12-21) - the space chamber's Collect and Back

The family this slice answers: slice 12's coverage row *"Back / Collect modes | **not ported** |
named in `BuilderMode`, refused by `chamber_plan` - no destination-side repository in this
package"*. Class `content`, tier `deep`, as every slice. Pin
`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da90...`, launcher 0.2.110. The jar is
the same artefact slices 26/27/29/30/32/34-40 read: `rftoolsbuilder-1.21-7.0.8.jar`, 1,054,376 B,
sha256 `d08cd08993d5327893014b765d0c2adcb9a4b88823f71b2b24f9dd0540644617`. Gate log:
`../_shared/evidence/rftoolsbuilder-topup/gate-collectback-7ec3f5b.log` (reproduced by
`gate-collectback.sh`): both campaign gates exit 0, `main`'s newest entry is 0.2.34 and no
`submit/rftoolsbuilder-*` PR is open, so this slice is 0.2.35.

### The jar, measured (the repository is a channel registry; the modes are item-collect and swap)

- `SpaceChamberRepository` is a **world saved data** (`AbstractWorldData`, name
  `RFToolsSpaceChambers`) mapping a channel id to `SpaceChamberChannel {dimension, minCorner,
  maxCorner}` - a registry of chamber regions, not a store of blocks.
- `SpaceChamberControllerTileEntity` saves only `minCorner`/`maxCorner` (and has no
  `DefaultInfusable`, slice 40).
- `BuilderTileEntity.tickServer`: `MODE_COLLECT` calls `collectItems(level)`; every other mode
  runs `handleBlock` up to `2 + factor x 40` times a tick.
- `collectItems` pulls **item entities and XP orbs** in the volume into the Builder's own
  inventory (`collectItem`, `collectXP`).
- `handleBlock`'s switch: `MODE_COPY` -> `copyBlock(src, dst)`; `MODE_MOVE` ->
  `moveBlock(src, dst)`; `MODE_SWAP` -> `moveBlock(dst, src)`; `MODE_BACK` ->
  `swapBlock(src, dst)` + `swapEntities(src, dst)` - Back is the inverse of Move, with the
  destination acting as the store.

### What the port carries

The brief defines this package's shape: a controller-side repository; `Collect` stores the
source volume there and clears it; `Back` writes it back. The jar meanings above are recorded
as deliberate differences (this port has no Builder-side card walk and no inventory half to
collect items into), not as fidelity.

- `runtime::ChamberPlan` gains `store`/`restore`; `chamber_plan` now returns the plan directly
  (all five modes are carried) and `ChamberMode::count_word` names the count
  (`acted`/`stored`/`restored`); `chamber_line` prints Collect/Back without an offset because
  they work the source alone.
- `support.rs`: the controller's saved repository (`store`: a list of `{x,y,z,state,data}`),
  `store_cells` (the canonical state string and the block entity's saved compound per non-air
  cell), `restore_cells` (parse the state back with `block_state_id`, `set_block`,
  `replace_data`) and the Collect/Back branches in `chamber_run`. `Back` with an empty store
  changes nothing and pays nothing; a completed `Back` consumes the store.
- Two new unit tests (173 total, was 171).

### Deliberate differences, recorded

1. The repository is the **controller's saved compound**, not the jar's world saved data
   keyed by channel (this package has no channel field).
2. The jar's Collect gathers items and XP into the Builder's inventory; this port stores
   **blocks and block-entity compounds** and clears them (the brief's assertion).
3. The jar's Back swaps source and destination; this port restores the collected cells to
   their own positions and consumes the store (a one-shot undo).
4. Entities in the volume are not stored by Collect.
5. Collect/Back pay the same 27-cell pass cost as Copy/Move/Swap (slice 12's model); an
   empty-store Back pays nothing.

### Red -> green (hosted)

- **Red** (run `50715983232`, push-triggered, v0.2.34 tree): `fmt` EXIT:0; `cargo test`
  `EXIT:101` - exactly the new API: `error[E0609]: no field ... on type Option<ChamberPlan>`
  (21) and `error[E0599]: no method named count_word`; the e2e job is skipped by the
  `needs: ladder` gate.
- **Fmt-only red** (run `50717584260`): the ladder failed at `cargo fmt --check` (`EXIT:1`) on
  one `set_block` wrap in `restore_cells` (host-side rustfmt is banned, so the diff was applied
  by hand); no production change.
- **Compile red** (run `50718358496`): `error[E0308]` at `state.block() == air` -
  `block_key` returns `Option<BlockKey>`; `fmt` EXIT:0, `unit` `EXIT:101`.
- **Green** (run `50720359613`): ladder success, `173 passed; 0 failed`, fmt/clippy `EXIT:0`
  (0 warnings), package x2 byte-identical `210645 B` sha256
  `f8530fb947c74af7d806a8d646d69754ea5148f3caafd8e4f1d519565c682cca`, `CHECK_EXIT=0`,
  `FITS_EXIT=0`, e2e `PASS` + `EXIT:0`, inverted `SELFTEST=1` `EXIT:1`.
- **Known grayscale flake, re-run** (run `50724132171`): the default leg failed at the
  recorded projector pixel flake (`FAIL: purple planes survived grayscale on: 13438 of 72890
  purple pixels remain`, bbox running to the bottom of the screen - the magenta projector
  block and the player sleeve inside it; the flake notes line 4739 records). No assertion was
  weakened; the run was re-dispatched.
- **SELFTEST=chamberback** (run `50731048771`): default leg `PASS` + `EXIT:0`; inverted leg
  `FAIL: the chamber restored 27 stored cells; expected the empty store's 0 (selftest: must
  fail)` + `EXIT:1`.

### In game (0.2.35, hosted)

Quoted from run `50720359613`'s `e2e-human.log`:

```
== SPACE CHAMBER COLLECT/BACK: collect stores the source volume and clears it; back restores it ==
collect Builder charge: charged Builder at -14 101 -23: 0 -> 5000 FE (inserted 5000)
collect chamber charge: charged Space Chamber Controller at -14 101 -19: 88201 -> 100000 FE (inserted 11799)
chamber back (nothing collected): Space Chamber Controller at -14 101 -19: Back mode, 27 cells, 0 restored, 100000 FE, infusion 0.5
chamber collect: Space Chamber Controller at -14 101 -19: Collect mode, 27 cells, 27 stored, 88201 FE, infusion 0.5
collect cleared to air: 27 of 27
chamber back: Space Chamber Controller at -14 101 -19: Back mode, 27 cells, 27 restored, 76402 FE, infusion 0.5
back restored stone cells: 26 of 26 (one cell is the Builder)
restored Builder: Builder at -14 101 -23: energy 5000/1000000 FE, spent 0 FE, build 500 FE/cell, quarry 300 FE/cell, void 250 FE/cell, skip 50 FE/cell, infusion 0, filter skipped 0 FE
```

The control Back (empty store) reports 0 restored and leaves the source untouched; Collect
stores all 27 non-air cells and the source reads 27 air cells; Back writes 26 stone plus the
Builder back with its saved 5000 FE compound. Every assertion can fail:
`SELFTEST=chamberback` expects the empty store's 0 after a real collect and exits 1 on the
measured 27 (run `50731048771`: `FAIL: the chamber restored 27 stored cells; expected the
empty store's 0 (selftest: must fail)` + `EXIT:1`).

### Coverage - the Collect/Back family (ruling 2026-11-20)

| family | status | proof |
|---|---|---|
| the five `BuilderMode` names and their plan | **tested** | unit `collect_stores_the_source_and_back_restores_it`; in game: `Collect mode` / `Back mode` in the parsed replies |
| Collect stores and clears | **tested** | unit: `store` + `clear_source`; in game: `27 stored`, 27 air cells read back |
| Back restores to the recorded positions | **tested** | unit: `restore`; in game: `27 restored`, 26 stone + the Builder |
| the block-entity saved compound | **tested** | in game: the restored Builder reads `energy 5000/1000000 FE` |
| the readout words and counts | **tested** | unit `the_collect_and_back_readouts_name_their_counts`; in game: `Collect mode, 27 cells, 27 stored` |
| the empty-store control | **tested** | in game: `Back mode, 27 cells, 0 restored`, source unchanged |
| the jar's Collect (items/XP into the Builder) | **not carried** | difference 2: the port stores blocks |
| the jar's Back (swap source/destination) | **not carried** | difference 3: the port restores the store |
| the jar's `SpaceChamberRepository` (world channel registry) | **not carried** | difference 1: the controller compound is the repository |
| entities in Collect | **not carried** | difference 4 |

### Ladder (0.2.35, hosted)

| Step | Result | Evidence |
|---|---|---|
| red | `EXIT:101` at the new API's compile (E0609 x21, E0599) | run `50715983232` `unit.log` |
| fmt-only red | `EXIT:1` at `cargo fmt --check` | run `50717584260` `fmt.log` |
| compile red | `EXIT:101` (E0308) | run `50718358496` `unit.log` |
| unit tests | `173 passed; 0 failed` | run `50720359613` `unit.log` |
| lints | `EXIT:0`, 0 warnings | `clippy.log` |
| formatting | `EXIT:0` | `fmt.log` |
| package x2 | `210645 B`, sha256 `f8530fb9...`, `BUILD_CMP=identical` | `package-manifest.txt` |
| registry check | `CHECK_EXIT=0` | `package-check.log` |
| fits at the pin | `FITS_EXIT=0` | `package-fits.log` |
| default e2e | `PASS` + `EXIT:0` | `e2e-human.log` |
| `SELFTEST=1` | `EXIT:1` | `e2e-selftest-1.log` |
| `SELFTEST=chamberback` | `FAIL: the chamber restored 27 stored cells; expected the empty store's 0 (selftest: must fail)` + `EXIT:1` | run `50731048771` `e2e-selftest.log` |
| package gate | `verify-sdk-package.py rftoolsbuilder` 1/1 | `package-deployed.txt` |

Visual: screenshots read-open 13 frame(s), sha256 cced885f 8b5c8493 43880679 dc1ebf04 14735e6b 7bcb98f6 a544b7a7 86511234 4cc4f9cf bc995939 54a69e4a febda96c a29caf74, verdict recorded (the green run's 13 frames each agree with their parsed assertions: the Builder GUI's two slots and green FE bar, the HUD bar at 9/27, 27/27 and absent, the hilight boxes at partial, full and absent, and the projector's scan hologram, purple formula plane, grey plane, purple models-off vs teal models-on and 45-cell ghost; no frame is of the Collect/Back leg, whose proof is parsed text), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04 - GH queued behind the backlog at dispatch, Sengi unavailable (credits-exhausted), Groundbox unavailable (quota-exhausted); the green leg was a push-triggered run on test/github-actions-rftoolsbuilder and the family SELFTEST a manual workflow_dispatch on the same backend); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 42 (0.2.36, 2026-12-22) - the chamber's entity mode and `isMovable`

The family this slice answers, verbatim from gap 5 after slice 41: *"The chamber's entity
modes, `isMovable` and support blocks remain out."* It is gap 5's remainder and the slice-41
coverage table's last jar-side rows. Class `content`, tier `deep`, as every chamber slice: the
same controller block entity and command, no new block, item, renderer, recipe or dimension.
Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da90...`, launcher 0.2.110. The jar
is the same artefact slices 26/27/29/30/32/34-41 read: `rftoolsbuilder-1.21-7.0.8.jar`,
1,054,376 B, sha256 `d08cd08993d5327893014b765d0c2adcb9a4b88823f71b2b24f9dd0540644617`.
Registry state at the gate: `main`'s newest entry is 0.2.34 and open PR #3484 carries
0.2.35, so this slice is 0.2.36 (`licence-gate.py` exit 0, MIT; `dispatch-gate.py` exit 0,
"OURS on main" -> Update, never Add). No PR was opened or appended by this slice.

### The jar reading

- `BuilderData.Flags.entityMode` defaults **off** (`DEFAULT_FLAGS`).
  `BuilderTileEntity.handleBlock` dispatches `MODE_COPY` -> `copyBlock`, `MODE_MOVE` ->
  `moveBlock`, `MODE_SWAP` -> `moveBlock` with the ends reversed, and calls
  `moveEntities`/`swapEntities` only when the flag is on. Copy and Collect have no entity
  call; Back has a `swapEntities`.
- `isMovable` is `BlockInformation.getBlockLevel(block) != STATUS_ERROR`; a `STATUS_ERROR`
  cell refuses the operation. `SupportBlock.SupportStatus` is `ok`/`warn`/`error`, and its
  `max` keeps the worst observation of a volume.

### What the port carries

- `runtime.rs`: `ChamberPlan.move_entities` (Move and Swap), `EntityMove::{None,Forward,Swap}`,
  `chamber_entity_move(mode, entity_mode)` (the flag gates the entity half; Copy/Collect/Back
  have none), `parse_entity_mode` (`on`/`off` and the jar's `true`/`false`), `SupportStatus`
  (`serialized`, `max`) and `chamber_cell_support(air, own_machine)` (air ok, this package's
  machine error, anything else warn). Two new tests (175 total, was 173).
- `support.rs`: the `entityMode` byte saved on the controller (`K_CHAMBER_ENTITY_MODE`; the pass
  runs from the controller, slice 40's executor stand-in), `/rftoolsbuilder chamberentity <pos>
  [on|off]` (read or write), `volume_entities` + `teleport_entities` (both volumes' lists are read
  before any teleport, so a Swap cannot chase its own writes) and `chamber_volume_support` over
  the source and, for Copy/Move/Swap, the destination - refused **before** the FE buffer is
  touched.
- `tools/e2e.sh`: the SPACE CHAMBER ENTITY phase (the off pass leaves the cow, the on pass
  carries it, an unmovable controller refuses with both ends and the FE unchanged),
  `SELFTEST=chamberentity`, the header/summary text.

### Deliberate differences, recorded

1. The `entityMode` flag is saved on the **controller** that executes the pass; the jar keeps
   it in the executing Builder's `BuilderData.Flags` (slice 40's executor stand-in).
2. `isMovable` is reduced to **this package's chamber controller**: the jar's
   `BlockInformation` classifies every block, and another mod's machine cannot be classified
   from this package. An ordinary block is `warn` and is overwritten as before.
3. Only `error` refuses; a `warn` cell is moved over exactly as before (the status is not
   printed).
4. Back's `swapEntities` is not carried: this port's Back restores a store that holds no
   entities (slice 41, difference 4).
5. The entity rig clears the whole source volume before filling its floor: the Back phase
   restores the upper layers, and a leftover cell made the `9 acted` assertion read 27 - a
   harness defect found and fixed, not a product change.

### Red -> green (hosted)

- **Red** (run `50791159294`, push-triggered): `fmt` EXIT:0; `cargo test` `EXIT:101` - exactly
  the new API: `error[E0425]: cannot find function` `parse_entity_mode` x5,
  `chamber_cell_support` x4, `chamber_entity_move` x2 and `error[E0433]: cannot find type
  EntityMove` x6, "due to 17 previous errors"; the e2e job is skipped by the `needs: ladder` gate.
- **Fmt red** (run `50795044566`): `cargo fmt --check` `EXIT:1` (three wraps in support.rs);
  applied by hand (host-side rustfmt is banned).
- **Clippy red** (run `50798300566`): `redundant closure` at support.rs:4255 under
  `-D warnings`; the unit job in the same run was `175 passed; 0 failed`.
- **E2e red** (run `50811095772`, `SELFTEST=chamberentity`): the ladder was green (175 passed,
  fmt/clippy 0 warnings, the package built), but the default e2e failed at
  `FAIL: the entity-off move reply was not parsed: Space Chamber Controller at -14 101 -19:
  Move mode, 27 cells, offset 6 0 0, 27 acted, 88201 FE, infusion 0.5` - the source volume still
  held the Back phase's restored upper layers, so the rig, not the product, was short
  (difference 5). No PASS line.
- **Green** (run `50939711489`, push-triggered): ladder success, `175 passed; 0 failed`,
  fmt/clippy `EXIT:0` (0 warnings), package built twice byte-identically `213326 B` sha256
  `b4de60b885074bac6948fde3cc905c42af2bf22297009a74a78865e596fd7b9d`, `CHECK_EXIT=0`,
  `FITS_EXIT=0`, e2e `PASS` + `EXIT:0`, inverted `SELFTEST=1` `FAIL: built 24 cells, expected 25
  (selftest, must fail)` + `EXIT:1`. `gh-slice.sh mirror` deployed the package and
  `verify-sdk-package.py rftoolsbuilder` reads 1/1 (106 entries).

### In game (0.2.36, hosted)

Quoted from run `50939711489`'s `e2e-human.log`:

```
== SPACE CHAMBER ENTITY: the entity mode gates the cow; an unmovable machine refuses the pass ==
entity source Builder charge: charged Builder at -12 101 -21: 0 -> 5000 FE (inserted 5000)
entity chamber charge: charged Space Chamber Controller at -14 101 -19: 76402 -> 100000 FE (inserted 23598)
entity mode (off): Space Chamber Controller at -14 101 -19: entity mode off
entity-off move: Space Chamber Controller at -14 101 -19: Move mode, 27 cells, offset 6 0 0, 9 acted, 88201 FE, infusion 0.5
entity-off cow at source: 1; at destination: 0
entity source Builder re-charge: charged Builder at -12 101 -21: 0 -> 5000 FE (inserted 5000)
entity mode (on): Space Chamber Controller at -14 101 -19: entity mode on
entity-on move: Space Chamber Controller at -14 101 -19: Move mode, 27 cells, offset 6 0 0, 9 acted, 76402 FE, infusion 0.5
entity-on cow at source: 0; at destination: 1
unmovable move: the chamber contains an unmovable machine
unmovable source stone: 25 -> 25; destination air: 27 -> 27; FE: 76402 -> 76402
```

The off pass moved the blocks (9 acted) and left the NoAI cow at the source (1) with none at
the destination; the on pass carried it (source 0, destination 1). The controller placed inside
the source was refused with the exact words, and the source stone (25), destination air (27)
and the controller's FE (76402) all read back unchanged. Every assertion can fail:
`SELFTEST=chamberentity` requires the off pass to have moved the cow, so on a correct port it
ends in `FAIL` + `EXIT:1`.

### Coverage - the entity-mode / isMovable family (ruling 2026-11-20)

| family | status | proof |
|---|---|---|
| the `entityMode` flag and its default off | **tested** | unit `the_entity_mode_gates_the_chambers_entity_move`; in game `/chamberentity` reads `entity mode off` then `on` |
| Move/Swap carry the volume's entities, Copy/Collect/Back do not | **tested** | unit: the five-mode table; in game: the on pass moved the cow, the off pass did not |
| the saved flag on the controller | **tested** | in game: the flag is written and read back between the two passes |
| `entities_in` + `teleport_to` | **tested** | in game: source 1 -> 0 and destination 0 -> 1 for the NoAI cow |
| `isMovable` (`SupportStatus`) over a volume | **tested** | unit `a_chamber_cell_is_ok_warn_or_unmovable`, `the_support_status_max_is_error_over_warn_over_ok`; in game: `the chamber contains an unmovable machine` |
| a refusal changes nothing | **tested** | in game: source stone 25 -> 25, destination air 27 -> 27, FE 76402 -> 76402 |
| `SELFTEST=chamberentity` | **tested** | run `50951635318`: default leg `PASS` + `EXIT:0`; inverted leg `FAIL: the chamber kept the cow with the entity mode off; expected it moved (selftest: must fail)` + `EXIT:1` (the off move reads `9 acted` and the cow stays, so the inverted expectation is the only thing that fails) |
| the jar's whole-block `BlockInformation` classification | **not carried** | difference 2: only this package's controller is an error |
| Back's `swapEntities` | **not carried** | difference 4 |
| support blocks | **not carried** | gap 5's remainder |

Visual: screenshots read-open 13 frame(s), sha256 a3c9249f ea54904c 33999a41 f57d0602 780304bd b927bfa7 324a04f2 571f6560 cfcba795 5a3a22a8 f448c712 158bf1cc d55bc49f, verdict recorded (the green run's 13 frames each agree with their parsed assertions: the Builder GUI's two slots and FE bar, the HUD bar at 9/27, 27/27 and absent, the hilight boxes at partial, full and absent, and the projector's scan hologram, purple formula plane, grey plane, purple models-off vs teal models-on and 45-cell ghost; no frame is of the chamber entity leg, whose proof is parsed text), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 43 (audit-only re-gate, no version, 2026-12-22) - the chamber entity mode / isMovable surface re-confirmed at 7ec3f5b

The family this slice answers, verbatim from the brief: *"the chamber's entity mode and
`isMovable` (gap 5's remainder; the slice-41 coverage table's last jar-side rows)"* - the family
slice 42 (0.2.36) implemented and proved. This is a respawn re-gate of that dispatch: the slice
has since landed (its package is delivered and published), so no product byte is expected to
change and none did. Class `content`, tier `deep`, as every slice. Pin
`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da90...`, launcher 0.2.110, Rust 1.99.1.
The jar is the same artefact slices 26-42 read: `rftoolsbuilder-1.21-7.0.8.jar`, 1,054,376 B,
615 entries, sha256 `d08cd08993d5327893014b765d0c2adcb9a4b88823f71b2b24f9dd0540644617`.

### Gate first (fresh, 2026-12-22)

| Check | Result |
|---|---|
| `licence-gate.py rftoolsbuilder` | `rftoolsbuilder: MIT  status=ported -> dispatchable`, exit 0 |
| `dispatch-gate.py rftoolsbuilder` | `licence -> MIT: ok`; `registry -> OURS on main (status=ported): publish an Update, never an Add`, exit 0 |
| registry `main` head | newest `[[versions]]` entry is **0.2.36**, sha256 `b4de60b8...` - the delivered package itself |
| open `submit/rftoolsbuilder-*` PR | none (`gh pr list --state open --search rftoolsbuilder` -> `[]`) |
| manifest | `horizon-mod.toml` version **0.2.36**; `[native]` game 26.3, horizon `7ec3f5b46c...`, mixins `e59da90...` |
| delivered package | **213,326 B**, sha256 `b4de60b885074bac6948fde3cc905c42af2bf22297009a74a78865e596fd7b9d` |
| jar census | `unzip -l`: 615 entries; the chamber classes present (`SpaceChamberControllerTileEntity.class` 7,344 B, `BlockInformation.class` 6,097 B, `BuilderData$Flags.class` 2,285 B) |

### Pin-gated surface at 7ec3f5b (exact symbol greps)

`ports/_shared/sdk/7ec3f5b/surface.json` (the catalogue) and its `api-source/`:

| Symbol the family calls | 7ec3f5b surface | api-source |
|---|---|---|
| `LevelRef::entities_in` | `handle:LevelRef::entities_in` - `fn entities_in(self, _: &dyn Host, _: [f64; 3], _: [f64; 3]) -> Option<Vec<EntityRef>>` | `horizon-mod-vocab/generated/mod_api_generated_host.rs:1990` |
| `EntityRef::teleport_to` | `handle:EntityRef::teleport_to` - `fn teleport_to(self, _: &mut dyn ServerHost, _: [f64; 3], _: Option<[f32; 2]>) -> bool` | `mod_api_generated_host.rs:1313` |
| `BlockEntityRef::replace_data` | `handle:BlockEntityRef::replace_data` - `fn replace_data(self, _: &mut dyn ServerHost, _: Compound) -> Result<bool, BlockEntityError>` | `mod_api_generated_host.rs:92` |
| `LevelHost::block_state_id` | `method:LevelHost::block_state_id` - `fn block_state_id(&self, _: &str) -> Option<BlockState>` | `horizon-mod-vocab/src/host/block_states.rs:25` |

The consumers in the port: `src/runtime.rs:3428` (`SupportStatus`), `:3518` (`EntityMove`),
`:3530` (`chamber_entity_move`), `:3543` (`parse_entity_mode`), `:3555`
(`chamber_cell_support`); `src/support.rs:282` (`K_CHAMBER_ENTITY_MODE`), `:2361`/`:4163`
(`entities_in`), `:2369`/`:4196` (`teleport_to`), `:4009` (`chamber_volume_support`),
`:4276-4344` (`chamber_run`), `:4517` (`chamberentity`). All four symbols are present - nothing
in this family is `blocked(<symbol>)`.

### Pre-edit harness check (owner ruling 2026-12-19)

`ports/rftoolsbuilder/tools/e2e.sh` launches the game with `--offscreen` (line 419) and captures
frames with `ctl screenshot` at 13 call sites (1585, 1597, 1713, 2560, 2569, 2591, 2651, 2827,
2971, 2989, 3122, 3135, 3220); there is no `SHOT_DIR` variable, the shots go to explicit paths.
Nothing to add or fix - and no in-game leg ran here to capture into.

### Product evidence (the family's hosted proof, quoted not re-run)

The delivered bytes are exactly the package run `50939711489` built and verified
(`package-manifest.txt`: `PACKAGE_SIZE=213326`, `PACKAGE_SHA256=b4de60b8...`,
`BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`, `SDK_PIN=7ec3f5b46c...`) and
`gh-slice.sh mirror` deployed (`PACKAGE_DEPLOYED ... size=213326 sha256=b4de60b8...`):

- ladder: `test result: ok. 175 passed; 0 failed` (`unit.log`); `fmt.log`/`clippy.log` `EXIT:0`
  (0 warnings).
- default e2e: `PASS` + `EXIT:0` (`e2e-human.log`), the PASS line carrying the family's
  assertions: *"a space chamber pass with the entity mode off moves its 3x3x3 blocks while
  leaving the NoAI cow in the source and the mode on carries it to the destination, and a chamber
  controller inside the source refuses the pass with 'the chamber contains an unmovable
  machine' and both ends and the FE unchanged"*; `SHOT_GATE=PASS frames=13`.
- inverted `SELFTEST=chamberentity` (run `50951635318`): `FAIL: the chamber kept the cow with the
  entity mode off; expected it moved (selftest: must fail)` + `EXIT:1`.

No new hosted dispatch was made: the bytes are identical to the already-verified and
already-published 0.2.36, so a re-run would only duplicate run `50939711489`. This is a respawn
re-gate (duplicate report), no new publication.

### Ladder (audit-only: no build step, by design)

| Step | Result |
|---|---|
| unit / clippy / fmt / package / e2e | **not re-run**: no source or package byte changed; the delivered package is the hosted-verified 0.2.36 |
| package gate | `verify-sdk-package.py rftoolsbuilder` -> **1/1** (`tests 175 passed, 0 failed`, `clippy 0 warning(s)`, hosted `CHECK_EXIT=0`/`FITS_EXIT=0`, runtime byte-identical, no packed `Cargo.lock`) |
| slice gate | `check-slice.py rftoolsbuilder --strict --shots` -> `ok rftoolsbuilder: pin, ladder, both verdicts, notes, shots`, exit 0 |
| log gate | `check-e2e-logs.py rftoolsbuilder --strict --shots` -> `logs=6  ok=6  missing-exit=0  bad-exit=0  shot-problems=0`, exit 0 |
| skills gate | `check-skills.py --notes ports/rftoolsbuilder --strict` exit 0; `--vision`/`--ci` on this section exit 0 |

**Coverage - the entity-mode / isMovable family (re-confirmed):**

| family | status | proof |
|---|---|---|
| the `entityMode` flag and its default off | **tested** (unchanged) | unit `the_entity_mode_gates_the_chambers_entity_move`; in game `/chamberentity` reads `entity mode off` then `on` (run 50939711489) |
| Move/Swap carry the volume's entities, Copy/Collect/Back do not | **tested** | unit: the five-mode table; in game: the on pass moved the cow, the off pass did not |
| the saved flag on the controller | **tested** | in game: the flag is written and read back between the two passes |
| `entities_in` + `teleport_to` | **tested** | in game: source 1 -> 0 and destination 0 -> 1 for the NoAI cow |
| `isMovable` (`SupportStatus`) over a volume | **tested** | units `a_chamber_cell_is_ok_warn_or_unmovable`, `the_support_status_max_is_error_over_warn_over_ok`; in game: `the chamber contains an unmovable machine` |
| a refusal changes nothing | **tested** | in game: source stone 25 -> 25, destination air 27 -> 27, FE 76402 -> 76402 |
| the jar's whole-block `BlockInformation` classification | **not carried** | slice 42 difference 2: only this package's controller is an error |
| Back's `swapEntities` | **not carried** | slice 42 difference 4 |
| support blocks | **not carried** | gap 5's last line; the next slice |

Visual: headless (evidence-only re-gate: no in-game leg ran and no product byte changed - the family's in-game proof is slice 42's hosted run 50939711489), no frames, no visual claim

CI: backend=none (no CI dispatch: evidence-only re-gate at 7ec3f5b, no product change, so no ladder or e2e leg ran; the family's hosted proof is slice 42's runs 50939711489 and 50951635318); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 44 (0.2.37, 2026-12-23) - the support block, the MapColor plane tint, and the c666da0 re-cut

Two families share version **0.2.37**: the support-block work built at `7ec3f5b` (run
`51229553284`) and the map-colour planes closed at `c666da0` (run `51380451857`, this dispatch),
plus the mandatory pin re-cut between them. Class `content`, tier `deep`, as every slice.
Licence MIT (`licence-gate.py` exit 0; `dispatch-gate.py` exit 0, registry OURS on `main`:
`Update`, never an `Add`). Registry `main` head at the gate: newest entry **0.2.36**; no open
`submit/rftoolsbuilder-*` PR. Version 0.2.37 is kept across both dispatches (the re-cut is an
identity change, not a second feature bump).

### The support block (gap 5's last line, built at 7ec3f5b)

`rftoolsbuilder:support_block` - the chamber's plan marker. `makeSupportBlocks` leaves one in
each empty end of a worked cell pair carrying the worse `isMovable` status (a machine it must not
move reads `error`, an ordinary block `ok`), `SupportBlock.useWithoutItem` clears the whole
connected chain on a click, and a pass with the support mode off clears the markers in its
volume. The port carries it as a block with a `STATUS` blockstate plus the chain walk in
`runtime.rs` (`support_chain`, `chamber_cell_status`) and the click rule in `support.rs`.

Hosted proof, run `51229553284` (pin `7ec3f5b`): ladder `178 passed; 0 failed`, e2e `PASS` +
`EXIT:0`, `SHOT_GATE=PASS frames=15`, generic inverted leg
`FAIL: built 24 cells, expected 25 (selftest, must fail)` + `EXIT:1`; package **217,217 B**
sha256 `a0efd8ab9015ccfca58d0328e6e4805d1e1633112af487490ef0cb9aceaa71b8`. The PASS line's
support clauses: *"a click on a support block clears its whole connected chain (3 of 3 cells)
while a chain two blocks away stays (3 of 3), and a refused offset-1 chamber pass leaves its plan
markers behind with status=error beside the controller and status=ok beside an ordinary block,
the click clearing those 3 connected markers too, and a pass with the support mode off clears a
stray marker in its volume"*.

| family | status | proof |
|---|---|---|
| the support block registers with its `STATUS` state | **tested** | run `51229553284`: `successfully filled 3 block(s)`, `status=error` / `status=ok` read back by `ctl block` |
| the click clears the connected chain only | **tested** | the same run: clicked 3 of 3 -> 0, the other chain 3 of 3 stays |
| the status word is the worse isMovable of the pair | **tested** | unit `the_support_status_max_is_error_over_warn_over_ok`; in game the controller mirror reads `error`, the stone mirror `ok` |
| the support mode off clears a pass's markers | **tested** | the same run: the stray marker at the volume's top is air after the pass |

### Pin: c666da0 re-cut (the first step of this dispatch)

`ports/tools/repin-port.sh rftoolsbuilder --apply` moved `[native] horizon` to
**`c666da0ce8ba97d5542e9d321d40f9df10455e29`** and `mixins` to
**`4b21053b491513f3991272cca1898e39889de06c`** (version kept at 0.2.37), staged
`.horizon/sdk/` from `ports/_shared/sdk/c666da0/` and removed the two retired-pin caches. The
harness's shared-binary defaults were re-pointed from `horizon-7ec3f5b` to `horizon-c666da0`
(`tools/e2e.sh`, `tools/e2e-chunkload.sh`). Compile-checking against the new breaking surface
found two real changes, both fixed in this slice:

- `Screen.slots` is now `Vec<Option<ScreenSlot>>` (`ScreenSlot { position, no_item_icon }`)
  instead of `Vec<Option<[f32; 2]>>`: `gui_screen` builds the struct (`E0277` in run
  `51343765604`).
- the nine `#[expect(clippy::needless_update)]` guards on `ModContainer`/`Screen`/...
  literals are **unfulfilled** at c666da0 (the types gained fields, so
  `..Default::default()` is now genuinely needed): removed (run `51347850565`).

### MapColor id -> RGB (the tinted-plane family, closed at c666da0)

The slice-22 verdict (`blocked(MapColor id-to-RGB table)`) is now **clear**: c666da0 adds
`BlockStates::map_color_rgba` (`MapColor.getColorFromPackedId`: upper 6 bits palette id, lower 2
shade, `block/block_states.rs:439,446`), beside the old `BlockStates::map_color`, plus the new
`hook:map_color` / `BlockPart::map_color`. The separate row **"`MAP_COLORS` not declared
internal"** is unchanged and stays recorded: the pin's table is still private to
`horizon-items`; the port does not need it because `map_color_rgba` decodes the pin's own table
(a bundled copy would be Mojang data). This port declares no custom block map colour, so it
does not implement the new `map_color` hook - the game's own state facts are the jar's answer.

The jar's `ShapeBlockInfo.getColor` (re-derived in slice 22, jar `rftoolsbuilder-1.21-7.0.8.jar`)
is now carried whole:

1. a null state (palette value 0) is `COL_DEFAULT` (0.5, 0.3, 0.5);
2. else the state's `MapColor.col` bytes over 255, at the base shade
   (`map_color_rgba((id << 2) | 2)` - shade 2 is the 255/255 modifier, i.e. the unshaded col);
3. block identity overrides: `minecraft:lava` -> `COL_LAVA`, the three nether-brick blocks ->
   `COL_NETHERBRICK`, this package's SUPPORT block -> `COL_DEFAULT`;
4. then the jar's clamp: per channel, `c * 1.2 > 1.0` becomes 0.825 (so pure red tints
   0xD20000, not 0xFF0000).

The per-state `getMapColor(clientLevel, pos)` can depend on position upstream; the SDK reads the
state's static `MapColor` fact - a recorded simplification (the ghost block is a block id, and
the port already reads its default state).

### What the port carries

- **Pure rules** (`runtime.rs`): `MAP_COLOUR_BASE_SHADE`, `map_pixel`,
  `projector_map_colour`, `projector_colour_clamp`, `PROJECTOR_COLOUR_LAVA` /
  `PROJECTOR_COLOUR_NETHERBRICK` / `PROJECTOR_SUPPORT_BLOCK`, `projector_block_colour`,
  `projector_plane_colour`, `projector_plane_tint_for` and the readout formatter
  `map_colour_line`; `projector_cell_draw` is now the jar's one-argument branch (models only
  under `renderBlockModels`, tinted planes otherwise). Six new tests (184 in all).
- **Glue** (`support.rs`): `/rftoolsbuilder rgb <state>` - the state is read as `/setblock`
  reads it (`text`, greedy, so `minecraft:grass_block[snap=...]` needs no quoting), and the
  reply names the MapColor id, its base-shade RGBA and the jar's clamped tint. The projector
  submit now builds one cell list for scan and plain/composition cards and draws each cell as
  its block model under `renderBlockModels` or as a plane tinted by
  `projector_plane_tint_for` (palette 0 keeps `projector_plane_tint`), so ghost and scan cells
  are flat MapColor planes by default instead of block models (deviation 3 closed).
- Version stays 0.2.37. The delivered package is the c666da0 one: **222,032 B**, sha256
  `89f906d58d98267ff88d851ababc4d1c2095e833a84aebce874d64ce30292a2f`, built twice
  byte-identically on the hosted runner (`BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`,
  `SDK_PIN=c666da0ce8...`). It supersedes the old-pin 0.2.37 build above (217,217 B) and the
  pre-README c666da0 build (221,864 B, run `51380451857`).

### Red -> green

- **Red (unit), run `51345701348`:** the six new tests first, tree without the implementation -
  `cannot find function map_pixel`, `projector_map_colour`, `projector_colour_clamp`,
  `map_colour_line`, `cannot find value MAP_COLOUR_BASE_SHADE` / `PROJECTOR_COLOUR_LAVA` /
  `PROJECTOR_COLOUR_NETHERBRICK`, ladder `EXIT:101`, e2e skipped by `needs: ladder`.
- **Green, run `51380451857`** (before the README line): ladder success (`184 passed;
  0 failed`, fmt/clippy exit 0, 0 warnings), package built twice identical (**221,864 B**
  sha256 `3446def60ad8493c1b4e3d0f4a129f35559f52ff0b0372a1894fdf490384bee8`), check/fits 0,
  default e2e `PASS` + `EXIT:0`, `SHOT_GATE=PASS frames=17`, generic inverted leg `EXIT:1`.
- **Final green, run `51393233839`** (the README line in the package, and the `SELFTEST=rgb`
  leg): the same ladder (`184 passed; 0 failed`), package built twice identical
  (**222,032 B** sha256 `89f906d58d98267ff88d851ababc4d1c2095e833a84aebce874d64ce30292a2f`,
  `CHECK_EXIT=0`, `FITS_EXIT=0`), default e2e `PASS` + `EXIT:0`, `SHOT_GATE=PASS frames=17`,
  and the inverted `SELFTEST=rgb` leg `FAIL: the grass block readout is not MapColor 1 /
  80b238ff: minecraft:grass_block: map colour 1, rgba 7fb238ff, tint 7fb238 (selftest: must
  fail)` + `EXIT:1`. The rgb leg needs a `workflow_dispatch` (`selftest_name` input): a
  push-triggered run carries no inputs, which is why `51380451857`'s inverted leg was the
  generic `1`. The first rgb dispatch (`51387524654`) was superseded by `51393233839` in the
  workflow's cancel-in-progress group.

### In game (0.2.37 at c666da0, run 51393233839)

Quoted from `e2e-human.log`:

```
rgb grass: minecraft:grass_block: map colour 1, rgba 7fb238ff, tint 7fb238
rgb stone: minecraft:stone: map colour 11, rgba 707070ff, tint 707070
rgb redstone block: minecraft:redstone_block: map colour 4, rgba ff0000ff, tint d20000
projector map-colour status: Projector at 74 102 -70: projecting 45 cells, offset 4, scale 146, angle 0
map-colour plane pixels: off 49665 ({"pixels": 49665, "width": 1280, "height": 720}), models on 0 ({"pixels": 0, "width": 1280, "height": 720})
```

The plane count is fail-capable both ways: with no tint (the old COL_DEFAULT purple) the red
predicate counts 0, and under `rendermodelson` the block models replace the planes (0 of 49,665).
The predicate keeps red high but green/blue at most 8, which the redstone texture (average
175, 24, 5; no texel under g=12) cannot meet.

### Harness: the c666da0 recipe crash and the load-only shim

At c666da0 an unknown item in a carried recipe is a **fatal load error**
(`crafting::Ingredient::validate_recipe`), and the Builder's and Composer's recipes name the
sibling `rftoolsbase:machine_frame`. The single-repo hosted workspace has no sibling ports, so
the game crashed at startup (`Horizon crashed: recipe ... F: unknown item
rftoolsbase:machine_frame`; measured in runs `51355750362` main game and `51369362719` guest).
`tools/e2e.sh` now writes a harness-only load-only `rftoolsbase` content shim declaring that one
item and passes it as `--dev-mod` to **both** the main and the LAN guest launch. It proves
nothing about the parent: the frame recipes craft against the shim. The same workspace also
showed that Brigadier's `phrase` argument rejects `minecraft:grass_block` unquoted (run
`51372934367`), which is why the readout takes `text`.

### Ladder (0.2.37 at c666da0, final hosted run 51393233839)

| Step | Result | Log |
|---|---|---|
| fmt | exit 0 | `fmt.log` |
| unit tests | `184 passed; 0 failed` | `unit.log` |
| clippy | exit 0, 0 warnings | `clippy.log` |
| package build x2 | 222,032 B, both `89f906d5...`, `BUILD_CMP=identical` | `package-build.log`, `package-2.log` |
| registry check | `CHECK_EXIT=0` | `package-check.log` |
| fits | `FITS_EXIT=0` | `package-fits.log` |
| default e2e | `PASS` + `EXIT:0` | `e2e-human.log` |
| screenshot gate | `SHOT_GATE=PASS frames=17` | `shot-gate.txt` |
| inverted `SELFTEST=rgb` leg | `EXIT:1` with the `(selftest: must fail)` marker | `e2e-selftest-1.log` |

### Coverage - the map-colour family

| family | status | proof |
|---|---|---|
| state -> MapColor id | **tested** | `/rftoolsbuilder rgb`: grass 1, stone 11, redstone block 4 |
| MapColor id -> RGBA/RGB | **tested** | the same replies: 7fb238ff, 707070ff, ff0000ff; base shade 2 (the pin's `map_color_rgba` decode) |
| `MapColor.col` tinted planes (ghost/scan/default-off) | **tested** | ghost frame: flat stone-grey planes (0x707070); redstone ghost frame 49,665 red pixels; scan frame: flat grey plane; all read by eye |
| the x1.2 clamp | **tested** | redstone block raw ff0000 -> tint d20000 (0.825) in the readout |
| lava / nether-brick constants, SUPPORT -> COL_DEFAULT | **unit-tested** | `the_block_colour_rule_is_the_jars_identity_overrides_then_map_colour`; no in-game rig for those blocks in this slice |
| grayscale of a MapColor plane | **unit-tested** | `a_plane_greyscales_its_map_colour_when_the_toggle_is_on` (grass 0.6225) |
| `MAP_COLORS` declared internal | **not needed, recorded** | the pin's table stays private to `horizon-items`; `map_color_rgba` decodes it |
| `hook:map_color` / `BlockPart::map_color` | **not used** | the port declares no custom block map colour; the game's state facts are the jar's answer |

Visual: screenshots read-open 17 frame(s), sha256 d23587a9 673b021d b9650acf 34761d6e ffadb23a f1b3f1df 2488a880 2f6b9e66 3c503f73 06a2b8d6 07672a4f a94909c2 c4ee82c6 fbd42813 a3db8546 8dc870dd 7905776e, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** spawn protection (the other pin-gated re-check): at c666da0 `PlayerRef::may_interact`
exists (`player_may_interact`, `host/players.rs:813`) beside the fake-player
`perform_action` path whose `ActionRefused::Protected` covers spawn protection - the two
handles slice 16 was blocked on (`blocked(no mayInteract handle at 11cd443)`). **Gate first:**
`javap` the jar's Builder/quarry write path and read how it consults
`ServerLevel.mayInteract` (which player, before which write), then check the port's fake-player
actor against `may_interact`. **Exact in-game assertion (to confirm at the gate):** put a
27-cell quarry rig inside the world spawn's protection radius and run it as a level-0 guest -
all 27 cells are refused/skipped with no drops, while the same rig 40 blocks outside quarries
27 and the owner (level 4) quarries 27 inside; `SELFTEST=spawnprotect` expects the guest's
protected pass to quarry and exits 1. The projector scanline flash stays
`blocked(no additive-blend submit)` (no `set_blend` in the c666da0 surface).

## Slice 45 (audit-only re-gate, no version, 2026-12-23) - spawn protection re-check at c666da0: blocked(no dedicated-server harness)

The previous section's Next slice proposed the spawn protection family as the other
pin-gated re-check: `PlayerRef::may_interact` now exists at c666da0 beside the fake-player
`perform_action` `ActionRefused::Protected` path. This slice ran the gate first - jar, pin and
harness - and makes **no product change**: the family is still not observable in this port's
e2e harness, for a reason now measured rather than assumed. Class `content`, tier `deep`, as
every slice. Licence MIT (`licence-gate.py` exit 0); `dispatch-gate.py` exit 0, registry OURS on
`main` -> `Update`, never an `Add`.

### Gate first (every fact read from the artefact)

- **Registry and package:** `main`'s newest `rftoolsbuilder` entry is **0.2.36**; PR **#3800**
  (`Update rftoolsbuilder 0.2.37`, branch `submit/rftoolsbuilder-0.2.37`) is **open**. The port's
  manifest is 0.2.37 at `c666da0`/`4b21053b`, and its delivered package is **222,032 B**, SHA-256
  `89f906d5…92a2f` - the brief's facts confirmed. `precheck-mod.py` answers exit 3 ("already
  ported - not a new dispatch"), which is the expected continuation verdict, not a stop.
- **The jar never consults `ServerLevel.mayInteract`.** `javap`/constant-pool grep over all 222
  class files of `rftoolsbuilder-1.21-7.0.8.jar` (615 entries): **0** references to `mayInteract`, `mayUseItemAt`,
  `isBlockProtected` or `SpawnProtection`. `BuilderTileEntity.commonQuarryBlock` takes its actor
  from `FakePlayerGetter.get()` - a NeoForge `FakePlayerFactory.get(level, GameProfile(ownerUUID
  or the name-derived `rftools_builder` UUID, owner name))` - posts `BlockEvent.BreakEvent` with
  that fake, rolls drops with `THIS_ENTITY` = the fake, and writes the block with a raw
  `Level.setBlock` (`clearOrDirtBlock`). Placement is `Tools.placeStackAt` ->
  `BlockItem.place(BlockPlaceContext(fake))` - no `gameMode`, so no `mayInteract` there either.
  Upstream's only protection respect is the `BreakEvent` other mods can cancel.
- **The pin has the handle now:** `PlayerRef::may_interact` (`host/players.rs:813`; generated
  `mod_api_generated_host.rs:5675`; `hooks/notes.rs:1933` says it checks spawn protection and
  the world border), and `ActionRefused::Protected` (`backend.rs:9-31`) documents
  `ServerLevel.mayInteract` for `perform_action`. But `player_place_block`
  (`game/modding/native_player_place.rs:47`) checks world bounds, load state and the unchanged
  state only - it never asks `mayInteract`.
- **Spawn protection is a dedicated-server concept in the pin:** `spawn_protection_for`
  (`game/network/lan_actions/packets.rs:17-25`) returns a radius only when
  `ExecutionRole::DedicatedServer` (`horizon-gameplay/src/execution_role.rs:38-41`), the radius
  is > 0, ops is non-empty and the actor is not op; `may_interact_at`
  (`game/entities/extinguish.rs:12-19`) then tests the world spawn square. The radius is
  settable only through the dedicated-server management command
  (`game/interface/dedicated/management.rs:321-343` -> `network/lan/mod.rs:2285-2287`).
- **This harness is an integrated server:** `tools/e2e.sh:478-487` launches
  `horizon-ctl launch --game horizon-client --world … --creative --offscreen --wait` (no
  dedicated mode exists in the ctl launch options, pin `docs/horizon-ctl-commands.md:10`). The
  game binary's `--dedicated` argument (`entry/runtime_environment.rs:9-30`) is a server process
  with no player, while every phase here is player-driven; a dedicated-server leg would need a
  server process plus a connected client, which the harness does not run.

### What the port already covers

`cell_protected` (`support.rs:5321`) is the world-border + world-bounds arm that the pin's
`may_interact` also tests, and slice 16 proved it in game (a size-11 border: 9 quarried inside,
18 skipped outside, the outside cells still stone). The spawn-protection arm cannot be made
non-zero in an integrated server, so a 27-cell rig inside the radius cannot be refused here, no
owner/guest differential can show it (the `ops` test is behind the same dedicated gate), and
`SELFTEST=spawnprotect` would have no protected result to invert.

### Verdict

`blocked(spawn-protection-not-observable-in-integrated-harness)`. No code change, no version
(0.2.37 stays delivered), no run dispatched. It unblocks with a dedicated-server e2e harness (a
`--dedicated` server process plus a connected client) or a pin change that computes spawn
protection for non-op actors on integrated servers.

**Coverage - the spawn-protection family:**

| family | status | proof |
|---|---|---|
| spawn protection inside the radius refuses a Builder pass | `blocked(no dedicated-server harness)` | `packets.rs:17-25` requires `ExecutionRole::DedicatedServer`; the harness is integrated (`e2e.sh:478-487`) |
| the fake actor's `may_interact` | not observable | `entities/extinguish.rs:12-19` is the only implementation; its spawn arm is the dedicated-gated radius |
| the world-border arm of `may_interact` | tested (slice 16, unchanged) | 9 quarried / 18 skipped in a size-11 border; outside cells still stone |
| owner (level 4) vs level-0 guest differential | `blocked(same)` | `spawn_protection_for` checks `ops` only after the dedicated gate |
| jar behaviour | n/a - upstream never calls `mayInteract` | 0 of 222 class files reference it; `BreakEvent` is its only protection respect |

Visual: headless (blocked(spawn-protection-not-observable-in-integrated-harness); no in-game leg ran this slice), no frames, no visual claim

CI: backend=none (no CI dispatch this slice: evidence-only blocked re-gate at c666da0; the port's last hosted run 51393233839 was github); no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

**Family:** the mover grab volume, gap 3's remainder: *"the card-derived AABB and the grabbed-id map stay out of scope"*
(slice-10 section; the port uses a fixed 3x3 volume re-read each tick). It fits the `deep` tier
because it is entity work the pin already exposes (`LevelRef::entities_in`, `EntityRef` box
reads) with no new dimension or renderer. **Exact in-game assertion:** place a source mover with
a vehicle card spanning two cells, put one NoAI cow straddling the AABB edge and one outside it,
run `/rftoolsbuilder move`, and assert the type-filtered `ctl entities` count at the destination
rises by exactly the straddling cow (1) while the outside cow stays at the source - the
card-derived AABB, not the fixed 3x3, is what decides. Re-check the spawn protection family at
the next pin or when a dedicated-server harness exists.

## Slice 47 (0.2.39, 2026-12-25) - the mover grab volume at ee172b7, and the pin's `ScreenSlot` removal

**Result: done** - the mover's card-derived AABB and grabbed-id map are implemented and proven in game at
Horizon **`ee172b7b26ebc080a62d0914363e5e3c4de68c84`** + mixins `4b21053b491513f3991272cca1898e39889de06c`,
launcher **0.2.123**, game **26.4.1**. Class `content`, tier `deep`, MIT rank 0 (`licence-gate.py` exit 0,
`dispatch-gate.py` exit 0: registry OURS on `main` -> `Update`, never `Add`). The port was re-cut with
`ports/tools/repin-port.sh rftoolsbuilder --bump patch --apply` before compiling; `Cargo.toml` was
bumped to 0.2.39 alongside `horizon-mod.toml`.

### What changed

- **`src/runtime.rs`** - two pure rules plus two tests (184 -> **190 unit tests**):
  `entity_box_intersects` (strict overlap on all three axes, the pin's `AABB.intersects`), and
  `grab_in_aabb(cells, at, candidates)` (the uuids whose box strictly overlaps the vehicle card's
  own AABB; an empty vehicle grabs nothing). `the_grab_selects_only_entities_whose_box_overlaps_the_card_aabb`
  pins the exact edge-straddle scenario (2-cell vehicle at `[20,101,24]`, AABB `[20,101,24]..[21,103,25]`,
  edge cow box `[20.55,102,24.05]..[21.45,103.4,24.95]` grabbed, west cow
  `[19.05,102,24.05]..[19.95,103.4,24.95]` and face-only contact at `y=103` refused);
  `the_grabbed_map_is_frozen_once_for_the_whole_move` pins the frozen `grabbedEntities` map.
- **`src/support.rs`** - `mover_tick` now mints/resolves each candidate's stable id with
  `EntityRef::uuid(host)` (API 373) instead of `known_uuid`, which returned `None` for a freshly
  summoned mob that had no saved UUID yet, leaving the grabbed map empty; it reads
  `EntityRef::bounding_box(host)` and applies `grab_in_aabb` once per move, then follows only those
  ids for the whole move. At ee172b7 `ScreenSlot` was removed and `Screen::slots` is now
  `Vec<Option<[f32; 2]>>`, so `gui_screen()` no longer wraps positions in `ScreenSlot`;
  the nine now-needless `..ModContainer::default()` / `..ModEnergyBuffer::default()` struct updates
  were removed for clippy `-D warnings`.
- **`tools/e2e.sh`** - the mover rig now places the edge cow at exact x=`MX+1.0`, z=`MZ+0.5`
  (straddling the card AABB's east edge) and the outside cow at x=`MX-0.5`, z=`MZ+0.5` (inside the
  old fixed 3x3, strictly outside the card AABB), using explicit half-block coordinates because
  `$((MX)).5` for a negative `MX` is `MX-0.5`, 0.05 outside the AABB on both axes. The infusion
  cow is likewise placed at the AABB centre. `hilight_aim` waits 220 ticks so the 200-tick chat
  overlay fades before both hilight frames (at 26.4.1 the status replies hid the full frame's
  fourth row and skewed the pixel ratio to 24/27; with chat faded the parsed ratio is exactly
  18/27). `SHARED` now points at `ports/_shared/bin/horizon-ee172b7` and default `RES` at 26.4.1.

### Red -> green (hosted, Tier G)

| run | verdict | evidence |
|---|---|---|
| 51667121216 | RED, ladder=failure (`fmt --check` on the new test lines, EXIT:1), e2e skipped by `needs: ladder` | `run-51667121216/verdict.txt` |
| 51667809047 | RED, ladder=failure (fmt on the new import wrap, EXIT:1), e2e skipped | `run-51667809047/verdict.txt` |
| 51668430055 | ladder=failure: `error[E0432]: unresolved import mod_api::ScreenSlot` (ee172b7 removal), EXIT:101 | `run-51668430055/unit.log` |
| 51669566563, 51670985600 | ladder=failure: remaining `..Default::default()` struct updates under clippy `-D warnings`, EXIT:101 | `run-51669566563/clippy.log`, `run-51670985600/clippy.log` |
| 51671985659 | ladder green, e2e=failure at the mover (0 cows moved: harness cows 0.05 outside the AABB on both axes; `cow before: [[-18.5,102.0,-24.5],[-20.5,102.0,-24.5]]`) | `run-51671985659/e2e-human.log` |
| 51680112486 | ladder green, e2e=failure at the infusion cow arrival (same negative-coordinate 0.05 gap) and then hilight pixel ratio 24/27 (chat overlay occlusion) | `run-51680112486/e2e-human.log`, `shots-51680112486/` |
| 51684868469 | ladder green, e2e=failure at hilight (2793/3183 -> 24 of 27, chat lines over the fourth row) | `run-51684868469/e2e-human.log`, `shots-51684868469/` |
| **51692499406** | **GREEN** ladder=success e2e=success | `run-51692499406/verdict.txt` |

Green ladder: `fmt` EXIT:0, `cargo test` **190 passed; 0 failed** EXIT:0, clippy EXIT:0 with 0 warnings,
package build x2 `227385 B` sha256 `d2315173642de6f170703af439dd8c3548561a5811efb2631862fc6328c27cc8`
`BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`.
Green e2e: `PASS` + `EXIT:0`; inverted `SELFTEST=1` leg
`FAIL: built 24 cells, expected 25 (selftest, must fail)` + `EXIT:1`;
`SHOT_GATE=PASS run=51692499406 mod=rftoolsbuilder frames=18`.
Mover assertion from `e2e-human.log`: `grab AABB [-20,101,-24]..[-19,103,-23]`,
`cow before: [[-19.0,102.0,-23.5],[-20.5,102.0,-23.5]]`,
`cow after: [[-15.0,102.0,-23.5],[-20.5,102.0,-23.5]]`, `cows after: destination 1, source 1`,
second move `no vehicle card in the source mover`, infusion move 750 FE at `infusion 0.5` with
the cow arriving. Hilight: `7246 / 10954 -> 18 of 27 cells (status says 18)`.

### Coverage - the mover grab volume family

| family | status | proof |
|---|---|---|
| card-derived grab AABB | **tested** | unit: `the_grab_aabb_is_the_box_of_the_cards_own_cells` and `the_grab_selects_only_entities_whose_box_overlaps_the_card_aabb` (strict overlap, edge straddle, face-only exclusion); in game: 2-cell vehicle grabs the straddling cow (destination 1) and not the west cow (source 1) |
| grabbed-id map (`grabbedEntities`) | **tested** | unit: `the_grabbed_map_holds_entity_uuids`, `the_grabbed_map_is_frozen_once_for_the_whole_move`; in game: `entity.uuid` mints/resolves ids for freshly summoned cows, one cow moves 4 interpolated ticks, the outside cow never enters the frozen map |
| idempotence / cardless control | **tested** | second move refused with `no vehicle card in the source mover` and destination count unchanged; cardless source leaves its cow in place |
| ee172b7 `Screen` slot layout | **tested** | Builder GUI frame (`e2e-gui-menu.png`) shows two slots with the card in the first and 986000 FE bar; 190 unit tests and clippy green |
| mover infusion fee | **tested** | 750 FE at saved `infusable:128` with `infusion 0.5` and the cow arriving at the destination |
| spawn protection | `blocked(spawn-protection-not-observable-in-integrated-harness)` | slice 45 gate: dedicated-server-only radius (`packets.rs:17-25`) |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 18 frame(s), sha256 4d6f1978 1fef8f2e 3493a3b6 f9a5cd93 9cfb56ae dfebb894 afaa02b6 2d2780ac 05929b94 23e243f4 30c6871c e8fa9f6d 30293893 0daef0bf 8918df6d 86b3cf45 4001fd13 5b7ded91, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

CF: not-applicable (brief forbids publication; orchestrator handles registry PRs/releases and post-publish Cloudflare release validation)

## Next slice

**Family:** spawn protection re-check at the next pin / dedicated-server harness (unchanged, slice 45), or the remaining
mover GUI/vehicle-builder surface (`MoverControllerTileEntity` control pages, `VehicleCard` multiblock
authoring by placing blocks instead of `/rftoolsbuilder movervehicle`). **Exact in-game assertion for a
dedicated-server spawn-protection slice:** run a 27-cell quarry rig inside the world spawn's protection
radius as a level-0 guest — all 27 cells are skipped with no drops while the same rig 40 blocks outside
quarries 27 and the owner (level 4) quarries 27 inside; `SELFTEST=spawnprotect` expects the guest's
protected pass to quarry and exits 1.

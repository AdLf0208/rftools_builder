# Carried content — RFTools Builder

The jar is `ports/_shared/licence-cache/rftoolsbuilder-1.21-7.0.8.jar` (1,054,376 B,
MIT). Every file below was compared with the jar: sizes and SHA-256 are in
`ports/_shared/evidence/rftoolsbuilder/carry-diff.txt`.

## Blocks

| id | template | why |
|---|---|---|
| `rftoolsbuilder:builder` | `minecraft:stonecutter` | the jar's blockstate is the four-way horizontal `facing`; `stonecutter` carries exactly that state (the sibling `rftoolsbase:machine_infuser` uses the same template). Properties from McJty's `defaultProperties()`: hardness 2.0, blast resistance 2.0, correct tool required, metal (`minecraft:iron_block`) sounds, full-cube outline and collision. |
| `rftoolsbuilder:mover` | `minecraft:stonecutter` | the mover marker (source and destination), same properties; the jar's blockstate has a single model with no `facing`. Its block entity holds one vehicle-card slot and the move's data slots. |
| `rftoolsbuilder:mover_controller` | `minecraft:stonecutter` | the controller with the jar's 100,000 FE / 1,000 FE-per-tick buffer; the jar's blockstate has the six `facing` variants. |
| `rftoolsbuilder:shield_projector` | `minecraft:stonecutter` | the shield projector: the jar's 200,000 FE / 5,000 FE-per-tick buffer, a saved-data compound and a tick; its blockstate has no `facing`. |
| `rftoolsbuilder:shield_block` | `minecraft:stonecutter` | the shielding block written into a composed volume; its block entity holds the projector link (`ShieldingTileEntity`). |
| `rftoolsbuilder:shield_template_block` | `minecraft:stonecutter` | one of the jar's four template colours, carried as content only — this port's volume is composed by command, not by scanning templates. |
| `rftoolsbuilder:space_chamber_controller` | `minecraft:stonecutter` | the jar's `SpaceChamberControllerBlock`: its six `facing` variants, `machinespacechambercontroller.png` and its loot table are carried; the block entity holds the 1,000,000 FE buffer, the last mode and the projection. |

`assets/rftoolsbuilder/blockstates/builder.json` is the jar's own file, byte for
byte (367 B, `51e6e01c…aaf8f6b54`): `facing=east` is the model turned 90°,
north 0°, south 180°, west 270°. The model is the jar's
(`models/block/builder.json`, 415 B) — a vanilla `cube` whose north face is
`rftoolsbuilder:block/machinebuilder` and whose other faces are the RFToolsBase
machine casing.

## Items

| id | template | notes |
|---|---|---|
| `rftoolsbuilder:shape_card_def` | `minecraft:paper` | `max_stack_size: 1`, as upstream's `stacksTo(1)`; its shape lives in the `rftoolsbuilder:shape_card` component. |

The quarry (0.2.3), the void card (0.2.4), quarry chunk loading (0.2.5), the FE
buffer (0.2.6), the filter (0.2.7) and the pump/liquid cards (0.2.9) add **no content**: the jar has nine shape-card items and this port carries one, so the
card *type* (`ShapeCardType`) rides the same component as the shape (`type`,
`voiding`, `tagMatching`), the replacement block is the Builder's own saved data, and
the force-load ticket is registered in Rust (`register_ticket_controller`). No texture,
model, lang line or recipe is added for either card type or for chunk loading.

**Slice 10 (0.2.10)** carries the movers' two blockstates (`mover.json`,
`mover_controller.json`), four block models and two item models, the jar's
`machinemover.png` (777 B) and `machinemovercontroller.png` (6,746 B), the two
loot tables (with the un-carried `mcjtylib:*` / `rftoolsbuilder:mover_data`
`copy_components` dropped, as for the Builder), two block/item declarations and
two creative-tab/lang entries. The jar's other mover control/status/vehicle
blocks stay out of scope; no new recipe is added.

**Slice 11 (0.2.11)** carries three shield blockstates (`shield_projector.json`,
`shield_block.json`, `shield_template_block.json`), three block models and three
item models/definitions, the jar's `machineshieldprojector.png` (570 B) and
`shieldtemplate.png` (382 B), three loot tables (with the un-carried
`mcjtylib:*` / `rftoolsbuilder:shield_*_data` `copy_components` dropped, as for
the Builder), three block declarations and three creative-tab/lang entries. The
jar's other three template colours, its baked shield model/loader, GUI, sounds
and shield recipes stay out of scope; no new recipe is added.

**Slice 12 (0.2.12)** carries the space chamber controller's blockstate, block
model and item model/definition, the jar's `machinespacechambercontroller.png`
(397 B, `e57f03b6…d50`), its loot table (with the un-carried `mcjtylib:*` /
`rftoolsbuilder:mover_data` `copy_components` dropped as for the Builder), one
block declaration, one creative-tab entry and two lang lines. No new recipe is
added. The chamber's operation is Rust-only (`runtime.rs` + the controller's
block-entity Part); no other chamber block from the jar is carried.

## Textures

| file | source | size | SHA-256 |
|---|---|---:|---|
| `textures/block/machinebuilder.png` | the jar | 857 B | `cb3671ca…3d70be5` |
| `textures/item/shapecarditem.png` | the jar | 194 B | `fda63a33…11bb57` |
| `textures/block/base/machinebottom.png` | RFToolsBase 1.21-6.0.11 (MIT, same author) | 471 B | `bb8ecd76…9d7272e7` |
| `textures/block/base/machineside.png` | RFToolsBase 1.21-6.0.11 | 549 B | `19f7bcb4…96690272d` |
| `textures/block/base/machinetop.png` | RFToolsBase 1.21-6.0.11 | 475 B | `6b07d177…473336460` |
| `textures/block/machineshieldprojector.png` | the jar | 570 B | carried verbatim in 0.2.11 |
| `textures/block/shieldtemplate.png` | the jar | 382 B | carried verbatim in 0.2.11 |

The three casing textures travel with this port, as they do with
`rftoolsbase`, `rftoolsstorage` and `rftoolsutility`, so the Builder renders
without RFToolsBase installed.

## Data

- `data/rftoolsbuilder/horizon/block/builder.json` — the block declaration
  (`stonecutter` template, `item: true`).
- `data/rftoolsbuilder/horizon/item/shape_card_def.json` — the card's item
  declaration.
- `data/rftoolsbuilder/horizon/creative_tab/rftoolsbuilder.json` — the tab, with
  the eight ids this package carries (Builder, card, two movers, three shields).
- `data/rftoolsbuilder/loot_table/blocks/builder.json` — the jar's table with
  `copy_name`; the `copy_components` entry for `mcjtylib:*` and
  `rftoolsbuilder:builder_data` is dropped (those components are not carried;
  the card slot spills on a break like any container).
- `data/rftoolsbuilder/recipe/builder.json`,
  `data/rftoolsbuilder/recipe/shape_card_def.json` — the jar's two recipes with
  their patterns and results unchanged; their **ingredients are rewritten to the
  26.3 dialect** (bare ids and `#tag` strings instead of the 1.21.1
  `{"item": …}` / `{"tag": …}` objects, which 26.3 refuses — see `notes.md`,
  *Carry defect fixed*). The Builder's needs `rftoolsbase:machine_frame`, a
  sibling port (recorded as a dependency, and proven in game on a game carrying
  both packages).
- `data/c/tags/item/ender_pearls.json`, `data/c/tags/item/ingots/iron.json` —
  the two `c:` tags the recipes name.
- `data/minecraft/tags/block/mineable/pickaxe.json`,
  `data/minecraft/tags/block/needs_iron_tool.json` — the Builder is a pickaxe
  block that wants an iron one, as upstream's `requiresCorrectToolForDrops`.

## Not carried (the slice boundary)

The other blockstates (composer, projector, scanner, the mover's four controls +
status, the space chamber and its controller, the remaining shield parts, the
other three shield template colours, support block, vehicle builder), their
models and textures, the loot tables and recipes for those, the 42 advancements,
the GUI textures, the sounds, and the Patchouli guide — see the "jar families
not carried" table in `carry-diff.txt` and the gaps in `notes.md`. The shield's
baked model, four-colour template GUI and filter blockstate bits are the
client/GUI half of the shield family and are recorded as deviations in the
slice-11 section of `notes.md`.

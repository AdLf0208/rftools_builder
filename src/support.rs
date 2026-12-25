//! The game glue of the Builder: its block entity, the card slot, the card's
//! item Part, the tick that places cells, and the readout commands.
//!
//! The rules — the nine shape formulas, the solid/hollow cells, the clamps, the
//! walk and the readout text — live in [`crate::runtime`], which has no
//! `mod_api` types. This module only reads the game, calls the runtime and
//! writes the result back.
//!
//! A Builder's state is its block entity's saved compound (`cursor`, `placed`,
//! `skipped`, `done`, `refusal`) and its card is the container's one slot, so
//! both survive a relaunch and a broken Builder drops its card with the block.

use std::sync::{Mutex, OnceLock};

use mod_api::client::widgets::{Button, Outcome, TextField, WidgetId, Widgets};
use mod_api::{
    self, BlockEntityEvent, BlockEntityPart, BlockEntityRef, BlockEntitySubmitEvent,
    BlockEntityTickEvent, BlockEntityTicksEvent, BlockEntityUpdateTagEvent, BlockKey, BlockPart,
    BlockState, BlockUpdateFlags, Capability, ClientHost, Command, CommandArgumentValue,
    CommandSource, Component, Compound, CrosshairTarget, CubeFace, ENERGY, EntityUuid, Flow,
    GuiLayer, GuiLayerDrawEvent, GuiLayerPlacement, Hand, Host, HostBlockStates, HostSide,
    HostTransaction, IPayloadContext, ITEMS, Identifier, InteractionResult, ItemPart, ItemResource,
    ItemStack, LevelRef, LevelSide, MenuButtonEvent, ModContainer, ModEnergyBuffer, ModFluidTanks,
    OnBlockPlacedByEvent, PayloadBytes, PayloadId, PlayerContainerOpenEvent, PlayerRef,
    PlayerWorldRefusal, RegisterCommandsEvent, RegisterGuiLayersEvent, Registrar,
    RegistrationContext, RenderLevelStage, RenderLevelStageEvent, ResourceHandler,
    RightClickBlockEvent, RunModCommandEvent, Screen, ScreenCharTypedPreEvent, ScreenClickEvent,
    ScreenDrawEvent, ScreenEvent, ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent,
    ScreenMouseButtonReleasedPreEvent, ScreenRenderPostEvent, ServerHost, SoundSource, Tag, Text,
    TicketController, TicketOwner, UseItemEvent, UseOnEvent, UseWithoutItemEvent, WorldDepth,
    WorldLine,
};

use crate::runtime::{
    self, BUILDER_CELLS, CHARGE_DENIED, COMPOSER_TABS, Card, CardKind, CellCharge, CellFacts,
    ChamberMode, ChamberStatus, ComposerInput, DONT_REMOVE_ME, ENERGY_CAPACITY, ENERGY_MAX_INSERT,
    EnergyStatus, FLUID_TANK_CAPACITY, FORTUNE_LEVEL, Filter, FilterMode, FluidFacts, FluidStatus,
    FluidStep, FluidWait, GUI_BUTTON_RESTART, GUI_ENERGY_RECT, GUI_HEIGHT, GUI_INVENTORY_X,
    GUI_INVENTORY_Y, GUI_RESTART_RECT, GUI_WIDTH, GuiState, LEVEL_GAMEMASTERS, LOOKUPS_PER_TICK,
    MOV_SLOT_COUNT, MOV_SLOT_DELIVERED, MOV_SLOT_DEST, MOV_SLOT_DONE, MOV_SLOT_FLAGS,
    MOV_SLOT_TOTAL, MOVER_CONTROLLER_MAX_RF, MOVER_CONTROLLER_RECEIVE, MOVER_GRABBED,
    MOVER_HAS_CARD, MOVER_MOVING, MoverStatus, PROJECTOR_DEFAULT_OFFSET_INT,
    PROJECTOR_DEFAULT_SCALE_INT, Progress, ProjectorCellDraw, ProjectorStatus, QUARRY_REPLACE,
    QUARRY_TOOL, Quarry, QuarryStep, REPLACE_DENIED, Refusal, RefusalReason,
    SCANNER_SURFACE_PER_TICK, SHIELD_MAX_RF, SHIELD_MAX_SIZE, SHIELD_RECEIVE_PER_TICK, Scan, Shape,
    ShapeOperation, ShieldMode, Status, SupportStatus, Voiding, adjusted_cost, arrival_flags,
    arrived, cell_cost, chamber_cost, chamber_line, chamber_plan, charge_permitted,
    composer_children, composer_line, controller_line, energy_line, filter_match, filter_skip_cost,
    fluid_cost, fluid_line, fluid_step, grab_aabb, grab_in_aabb, grabbed_ids, gui_button_at,
    gui_energy_data, gui_restart, gui_slot_positions, infusion_factor, mover_available, mover_line,
    parse_vehicle_cells, power_per_move, projector_angle_tick, projector_cell_draw, projector_line,
    projector_plane_cells, projector_plane_tint, projector_scale_of_int, projector_step,
    replace_permitted, scanner_clamp_dimension, scanner_clamp_offset, scanner_line,
    scanner_progress, set_grabbed, set_vehicle, shield_line, shield_powered, shield_rf_per_tick,
    shield_spike_damage, shield_spike_rf, shield_volume, source_to_dest, step_delta, tank_after,
    total_ticks, transfer_vehicle, vehicle_cells,
};

/// The compound key type, taken from `Tag::String`'s own payload: the API does not re-export the
/// UTF-16 key type and a path dependency on `horizon-core` is refused by the launcher's build
/// (it stages only the API crate), so the same conversion a mod's NBT string uses is written here.
macro_rules! key {
    ($name:expr) => {{
        let mod_api::Tag::String(key) = mod_api::Tag::String(($name).into()) else {
            unreachable!("a string tag always holds a compound key");
        };
        key
    }};
}

/// The block this slice implements, exactly as the content declares it.
const BLOCK: &str = runtime::BUILDER;
/// The block-entity type this mod declares for that block.
const BE_TYPE: &str = "rftoolsbuilder:builder_block_entity";
/// The Builder's menu type (`GuiBuilder`'s container): the block's use and
/// `/rftoolsbuilder gui` open it against the block entity.
const MENU: &str = "rftoolsbuilder:builder";
/// The one shape card this slice carries.
const CARD_ITEM: &str = runtime::SHAPE_CARD;
/// The item component that carries a card's shape (`component_types`).
pub(crate) const COMPONENT: &str = runtime::COMPONENT;
/// The card slot of the Builder's container (`BuilderTileEntity.SLOT_TAB`).
const SLOT_CARD: usize = 0;
/// The Builder's filter slot (`BuilderTileEntity.SLOT_FILTER`). The jar carries a separate
/// filter-module item here; this port's filter rides the card's component (recorded deviation),
/// but the slot is declared so the container has the jar's two slots.
const SLOT_FILTER: usize = 1;
/// The container's slot count: the card and the filter slot.
const CARD_SLOTS: usize = SLOT_FILTER + 1;

// --- card component keys (upstream's `ShapeCardData` field names) ----------
/// `ShapeCardData.shape`: the jar's shape enum name.
const K_SHAPE: &str = "shape";
/// `ShapeCardData.solid`: solid or hollow.
const K_SOLID: &str = "solid";
/// `ShapeCardDimensions.dimension`: the box the shape is fitted to.
const K_DIMENSION: &str = "dimension";
/// `ShapeCardDimensions.offset`: where the shape's centre sits.
const K_OFFSET: &str = "offset";
/// `ShapeModifierData.rotation`: the turn.
const K_ROTATION: &str = "rotation";
/// `ShapeModifierData.flipY`: the mirror.
const K_FLIP_Y: &str = "flipY";
/// `ShapeCardDimensions.mode`: the corner-selection step.
const K_MODE: &str = "mode";
/// `ShapeCardDimensions.selected`: the Builder the card is being authored for.
const K_SELECTED: &str = "selected";
/// The dimension id that goes with `selected`.
const K_SELECTED_DIMENSION: &str = "selectedDimension";
/// `ShapeCardDimensions.corner1`: the first corner picked.
const K_CORNER1: &str = "corner1";
/// The card's type (`ShapeCardType`): the jar reads it from the item id, and this port
/// carries one card item, so it rides the component. No upstream data field exists for it.
const K_TYPE: &str = "type";
/// `ShapeCardData.tagMatching`: expand the void list through each material's block tag.
const K_TAG_MATCHING: &str = "tagMatching";
/// `ShapeCardData.voiding`: the material keys the card's quarry collects nothing for.
const K_VOIDING: &str = "voiding";
/// The filter's configured value (a block id or a `#tag`) — `/rftoolsbuilder filter`.
const K_FILTER_VALUE: &str = "filterValue";
/// The filter's mode (`blacklist`): `allow` or `deny`.
const K_FILTER_MODE: &str = "filterMode";
/// `ShapeCardData.children`: a composition card's child cards (0.2.13).
const K_CHILDREN: &str = "children";
/// The operation a composition child applies (`ShapeOperation`).
const K_OP: &str = "op";
/// A composition child's ghost material (`ShapeCardData.ghostBlock`, the
/// jar's codec field name): the block id its planes wear.
const K_GHOST: &str = "ghostBlock";
/// A scan card's saved volume (`ShapeHandler`/`ProjectorOperation`, 0.2.13).
const K_VOLUME: &str = "volume";

/// The game's block-entity tank save: `fluids` is a list of `{Fluid, Amount}`
/// compounds, one per declared tank (`NativeFluidTank` read/writer at this pin).
const K_FLUIDS: &str = "fluids";
const K_FLUID_ID: &str = "Fluid";
const K_FLUID_AMOUNT: &str = "Amount";
const EMPTY_FLUID: &str = "minecraft:empty";

// --- block-entity keys -----------------------------------------------------
/// The walking cursor; absent while there is no pass to resume.
const K_CURSOR: &str = "cursor";
/// Cells a block was placed into.
const K_PLACED: &str = "placed";
/// Shape cells looked at that needed nothing.
const K_SKIPPED: &str = "skipped";
/// The pass finished.
const K_DONE: &str = "done";
/// Why the scan stopped (`RefusalReason` as a byte).
const K_REFUSAL: &str = "refusal";
/// Where it stopped.
const K_REFUSAL_POS: &str = "refusalPos";
/// The card the current pass belongs to (its shape, size, offset and turn):
/// a different card starts a new pass.
const K_CARD: &str = "card";
/// The pass's cell count, cached when the pass starts so a repeated readout costs nothing.
const K_CELLS: &str = "cells";
/// Whether the shape holds more cells than the cached count.
const K_CELLS_MORE: &str = "cellsMore";
// --- the HUD's client update tag (gap 13) -----------------------------------
// `block_entity_update_tag` copies these from the saved compound into the
// client's copy of the Builder, so `gui_layer_draw` can paint the same numbers
// `/rftoolsbuilder status` reads. They are sent again with `send_block_updated`
// whenever the pass makes progress (a menu's data slots would need an open
// screen, which this package has no GUI for).
const K_HUD_CELLS: &str = "hudCells";
const K_HUD_PLACED: &str = "hudPlaced";
const K_HUD_SKIPPED: &str = "hudSkipped";
const K_HUD_DONE: &str = "hudDone";
/// The installed card's item id, in the block entity's saved data. The card lives here (not only in
/// the container slot): a click-time slot write did not reach the next command's read at this pin,
/// so the saved data is the one place every path agrees on.
const K_CARD_ITEM: &str = "cardItem";
/// The installed card's data (its shape, size, offset, turn and corner selection).
const K_CARD_DATA: &str = "cardData";
/// The item id the Builder last mirrored into its container slot: a slot holding anything else was
/// changed from outside and wins.
const K_CARD_SHOWN: &str = "cardShown";
/// `BuilderConfiguration.quarryReplace`: what this Builder's quarry leaves behind, as a block
/// id. The jar keeps it in a server config; the port keeps it per Builder (deviation,
/// `notes.md`), defaulting to the jar's own value.
const K_REPLACE: &str = "quarryReplace";
/// Quarry cells whose block was removed without its drops being collected.
const K_VOIDED: &str = "voided";
/// The chunk `[x, z]` a Builder currently force-loads with its ticket (the jar's
/// `forcedChunk` field), so the ticket can be released when the pass ends.
const K_FORCED_CHUNK: &str = "forcedChunk";
/// The Builder's FE, as the jar's `GenericEnergyStorage` writes it: an int `energy` in the
/// block entity's saved compound, which the `ModEnergyBuffer` capability also reads.
const K_ENERGY: &str = "energy";
/// FE this Builder's passes have spent, so `/rftoolsbuilder energy` can report exact consumption.
const K_ENERGY_SPENT: &str = "energySpent";
/// FE spent specifically on filtered-out cells (`builderRfPerSkipped`).
const K_FILTER_SPENT: &str = "filterSpent";
/// The Builder's own infused level, `DefaultInfusable`'s saved int: seeded from the placed
/// item's `rftoolsbase:infused` component (the sibling port's form of `mcjtylib:infusable`)
/// and read by the cost and speed multipliers.
const K_INFUSED: &str = "infusable";

/// The card's refusal codes in the saved compound.
const REFUSAL_NONE: i8 = 0;
/// `RefusalReason::NoMaterial`.
const REFUSAL_NO_MATERIAL: i8 = 1;
/// `RefusalReason::OutOfWorld`.
const REFUSAL_OUT_OF_WORLD: i8 = 2;
/// `RefusalReason::Protected`.
const REFUSAL_PROTECTED: i8 = 3;
/// `RefusalReason::NoRoom`.
const REFUSAL_NO_ROOM: i8 = 4;
/// `RefusalReason::Unloaded`.
const REFUSAL_UNLOADED: i8 = 5;
/// `RefusalReason::NoPower`.
const REFUSAL_NO_POWER: i8 = 6;
const REFUSAL_NO_LIQUID: i8 = 7;

/// The block key the hooks compare the loaded block against. A `BlockKey` only
/// names itself through a host, so it is asked for once, at registration.
static BLOCK_KEY: OnceLock<BlockKey> = OnceLock::new();

fn block_key() -> BlockKey {
    *BLOCK_KEY
        .get()
        .expect("registration runs before every hook")
}

/// The ticket controller the Builder force-loads quarry chunks with, registered
/// once at startup (`RegisterTicketControllersEvent`) and `Copy`, so a `OnceLock`
/// holds it for every later tick (the jar's `ModSetup.ticketController`).
static TICKET_CONTROLLER: OnceLock<TicketController> = OnceLock::new();

fn ticket_controller() -> TicketController {
    *TICKET_CONTROLLER
        .get()
        .expect("registration runs before every hook")
}

/// The mover marker block (`modules/mover/MoverTileEntity`).
const MOVER: &str = "rftoolsbuilder:mover";
/// The mover controller block (`MoverControllerTileEntity`).
const MOVER_CONTROLLER: &str = "rftoolsbuilder:mover_controller";
const MOVER_BE_TYPE: &str = "rftoolsbuilder:mover_block_entity";
const CONTROLLER_BE_TYPE: &str = "rftoolsbuilder:mover_controller_block_entity";

static MOVER_KEY: OnceLock<BlockKey> = OnceLock::new();
static CONTROLLER_KEY: OnceLock<BlockKey> = OnceLock::new();

fn mover_key() -> BlockKey {
    *MOVER_KEY
        .get()
        .expect("registration runs before every hook")
}

fn controller_key() -> BlockKey {
    *CONTROLLER_KEY
        .get()
        .expect("registration runs before every hook")
}

// --- the space chamber (slice 12) -----------------------------------------
/// The controller block (`SpaceChamberControllerBlock`).
const CHAMBER_CONTROLLER: &str = "rftoolsbuilder:space_chamber_controller";
const CHAMBER_BE_TYPE: &str = "rftoolsbuilder:space_chamber_controller_block_entity";
/// The last operation's saved fields on the controller (the jar's channel's
/// min/max corners, reduced to the mode and the projection for this package).
const K_CHAMBER_MODE: &str = "mode";
const K_CHAMBER_OFFSET_X: &str = "offsetX";
const K_CHAMBER_OFFSET_Y: &str = "offsetY";
const K_CHAMBER_OFFSET_Z: &str = "offsetZ";
const K_CHAMBER_CELLS: &str = "cells";
const K_CHAMBER_ACTED: &str = "acted";
/// The controller's collected-cells repository (slice 41): a list of compounds,
/// one per stored cell - `x`, `y`, `z`, the canonical block state string and,
/// for a machine, its saved compound under `data`. The jar keeps its channel
/// registry in world saved data (`SpaceChamberRepository`); this package keeps
/// the collected cells on the controller that collected them.
const K_CHAMBER_STORE: &str = "store";
const K_STORE_X: &str = "x";
const K_STORE_Y: &str = "y";
const K_STORE_Z: &str = "z";
const K_STORE_STATE: &str = "state";
const K_STORE_DATA: &str = "data";
/// The jar's `BuilderData.Flags.entityMode` (default off), saved on the controller
/// that executes the pass (the executor stand-in, slice 40's difference 1).
const K_CHAMBER_ENTITY_MODE: &str = "entityMode";
/// The jar's `BuilderData.Flags.supportMode` (default off), saved on the same
/// controller: with it on a pass leaves support markers, with it off their
/// volume is cleared.
const K_CHAMBER_SUPPORT_MODE: &str = "supportMode";
/// The cube the command copies: a 3×3×3 volume, the jar's card-sized chamber.
const CHAMBER_SIDE: i32 = 3;
const CHAMBER_CELLS: u32 = (CHAMBER_SIDE * CHAMBER_SIDE * CHAMBER_SIDE) as u32;
/// The controller's buffer (the jar's 1,000,000 FE `builderMaxRF`).
const CHAMBER_MAX_RF: u32 = ENERGY_CAPACITY as u32;
const CHAMBER_RECEIVE: u32 = ENERGY_MAX_INSERT as u32;

static CHAMBER_KEY: OnceLock<BlockKey> = OnceLock::new();

fn chamber_key() -> BlockKey {
    *CHAMBER_KEY
        .get()
        .expect("registration runs before every hook")
}

// --- the shields (`modules/shield`) ----------------------------------------
/// The shield projector block (`ShieldProjectorBlock`).
const SHIELD_PROJECTOR: &str = "rftoolsbuilder:shield_projector";
/// The shielding block written into a composed volume (`ShieldingBlock`).
const SHIELD_BLOCK: &str = "rftoolsbuilder:shield_block";
/// The template block that names a shield shape (`ShieldTemplateBlock`).
const SHIELD_TEMPLATE: &str = "rftoolsbuilder:shield_template_block";
const SHIELD_BE_TYPE: &str = "rftoolsbuilder:shield_projector_block_entity";
const SHIELDING_BE_TYPE: &str = "rftoolsbuilder:shield_block_block_entity";

static SHIELD_KEY: OnceLock<BlockKey> = OnceLock::new();

fn shield_key() -> BlockKey {
    *SHIELD_KEY
        .get()
        .expect("registration runs before every hook")
}

/// The projector's menu data slots — the command→tick channel, in memory as
/// the mover's are. Bit 0 is `shieldComposed`, bit 1 the active state.
const SH_SLOT_FLAGS: usize = 0;
const SH_COMPOSED: i32 = 1;
const SH_ACTIVE: i32 = 2;
const SH_SLOT_MODE: usize = 1;
const SH_SLOT_RADIUS: usize = 2;
const SH_SLOT_CENTRE: usize = 3;
const SH_SLOT_CENTRE_X: usize = SH_SLOT_CENTRE;
const SH_SLOT_CENTRE_Y: usize = SH_SLOT_CENTRE + 1;
const SH_SLOT_CENTRE_Z: usize = SH_SLOT_CENTRE + 2;
const SH_SLOT_CELLS: usize = 6;
const SH_SLOT_HITS: usize = 7;
const SH_SLOT_LAST_DAMAGE: usize = 8;
const SH_SLOT_COUNT: usize = 10;

/// A projector's saved FE, clamped to the jar's 200,000 FE buffer. The same
/// `energy` int the capability reads, so a charge through it survives a reload.
fn shield_energy_of(nbt: &Compound) -> u32 {
    match nbt.get(&key!(K_ENERGY)) {
        Some(Tag::Int(value)) => (*value).clamp(0, SHIELD_MAX_RF as i32) as u32,
        _ => 0,
    }
}

fn set_shield_energy(nbt: &mut Compound, amount: u32) {
    nbt.insert(key!(K_ENERGY), Tag::Int(amount.min(SHIELD_MAX_RF) as i32));
}

/// One shield spike at the projector's own saved infused level: the jar's
/// `(int)(rfPerSpike * costFactor * (4 - factor) / 4)` FE and
/// `5.0 * damageFactor * (1 + factor / 2)` damage. At level 128 (factor 0.5)
/// that is 875 FE and 6.25 damage where a plain projector pays 1000 and 5.0.
fn shield_spike(infused: i32, mode: ShieldMode) -> (u32, f32) {
    let factor = runtime::infusion_factor(infused);
    (
        shield_spike_rf(mode, factor, 1.0),
        shield_spike_damage(1.0, factor),
    )
}

// --- the scanner module blocks (slice 18, gap 6) ---------------------------
/// The scanner block (`ScannerBlock`): slots IN 0, OUT 1, FILTER 2, MODIFIER 3.
const SCANNER_BLOCK: &str = "rftoolsbuilder:scanner";
const SCANNER_BE_TYPE: &str = "rftoolsbuilder:scanner_block_entity";
/// The composer block (`ComposerBlock`): OUT 0, tabs 1..=9, ghosts 10..=18.
const COMPOSER_BLOCK: &str = "rftoolsbuilder:composer";
const COMPOSER_BE_TYPE: &str = "rftoolsbuilder:composer_block_entity";
/// The (shape) projector block (`ProjectorBlock`): one card slot 0.
const PROJECTOR_BLOCK: &str = "rftoolsbuilder:projector";
const PROJECTOR_BE_TYPE: &str = "rftoolsbuilder:projector_block_entity";

static SCANNER_KEY: OnceLock<BlockKey> = OnceLock::new();
static COMPOSER_KEY: OnceLock<BlockKey> = OnceLock::new();
static PROJECTOR_KEY: OnceLock<BlockKey> = OnceLock::new();

fn scanner_key() -> BlockKey {
    *SCANNER_KEY
        .get()
        .expect("registration runs before every hook")
}

fn composer_key() -> BlockKey {
    *COMPOSER_KEY
        .get()
        .expect("registration runs before every hook")
}

fn projector_key() -> BlockKey {
    *PROJECTOR_KEY
        .get()
        .expect("registration runs before every hook")
}

/// Scanner slot prefixes in the saved compound (`<prefix>Item` / `<prefix>Data`,
/// the Builder's `cardItem`/`cardData` pattern per slot).
const SCAN_IN: &str = "scanIn";
const SCAN_OUT: &str = "scanOut";
/// Composer slot prefixes: the output card and tabs 1..=9 (`compTab1` .. `compTab9`).
const COMP_OUT: &str = "compOut";
const COMP_TAB: &str = "compTab";
/// The composer's ghost slots 10..=18 (`compGhost1` .. `compGhost9` in the
/// saved compound, each the block id the slot's material item names — the
/// jar's `SLOT_GHOSTS` stacks, carried as ids because the slot is authored
/// by command, as the tab loads are).
const COMP_GHOST: &str = "compGhost";
/// The composer's per-tab modifiers (`ComposerTileEntity.ops`: `mod_op`,
/// `mod_rot`, `mod_flipy` under each tab index).
const K_COMP_OPS: &str = "compOps";
const K_MOD_OP: &str = "mod_op";
const K_MOD_ROT: &str = "mod_rot";
const K_MOD_FLIP_Y: &str = "mod_flipy";
/// The scanner's in-flight state: the box being walked (`scandimx`..`scanoffz`
/// in the jar) and the top-left cursor of the slice walk.
const K_SCAN_DIM: &str = "scanDim";
const K_SCAN_OFFSET: &str = "scanOffset";
const K_SCAN_X: &str = "scanX";
const K_SCAN_DONE: &str = "scanDone";
/// The projector's saved fields (`active`, `projecting`, the three integer
/// readouts and their opcode destinations).
const K_PROJ_ACTIVE: &str = "projActive";
const K_PROJ_PROJECTING: &str = "projProjecting";
const K_PROJ_OFFSET: &str = "projOffset";
const K_PROJ_OFFSET_DEST: &str = "projOffsetDest";
const K_PROJ_SCALE: &str = "projScale";
const K_PROJ_SCALE_DEST: &str = "projScaleDest";
const K_PROJ_ANGLE: &str = "projAngle";
const K_PROJ_ANGLE_DEST: &str = "projAngleDest";
/// The jar's own saved key for the projector's grayscale toggle
/// (`ProjectorTileEntity` saves the field as `"grayscale"`).
const K_PROJ_GRAYSCALE: &str = "grayscale";
/// The jar's own saved key for the projector's auto-rotate toggle
/// (`ProjectorTileEntity` saves the field as `"rot"`).
const K_PROJ_AUTOROTATE: &str = "rot";
/// The jar's own saved key for the projector's sound toggle
/// (`ProjectorTileEntity` saves the field as `"sound"`, GUI `PARAM_SOUND`).
const K_PROJ_SOUND: &str = "sound";
/// The jar's own saved key for the projector's render-models toggle
/// (`ProjectorTileEntity` saves the field as `"render_models"`,
/// GUI `PARAM_RENDERMODELS`).
const K_PROJ_RENDER_MODELS: &str = "render_models";
/// The support block (`SupportBlock`): the dummy state every palette-0
/// projector cell decodes to upstream, drawn as a block model when the
/// projector's render-models toggle is on, and the chamber's plan marker.
const SUPPORT_BLOCK: &str = "rftoolsbuilder:support_block";

static SUPPORT_KEY: OnceLock<BlockKey> = OnceLock::new();

fn support_key() -> BlockKey {
    *SUPPORT_KEY
        .get()
        .expect("registration runs before every hook")
}
/// Cells drawn by one projector submit at most; a scan volume past the cap is
/// drawn truncated (the jar sends planes per cell over the network instead).
const PROJECTOR_MAX_DRAW_CELLS: usize = 8192;

// ---------------------------------------------------------------------------
// Registration
// ---------------------------------------------------------------------------

/// Declare the block-entity type, attach its Part, declare the Builder's card
/// slot and attach the card item's Part.
pub(crate) fn register(registrar: &mut dyn Registrar, _cx: &RegistrationContext) {
    let block = registrar.block_key(BLOCK);
    let _ = BLOCK_KEY.set(block);
    // The jar's `RegisterTicketControllersEvent`: register once and keep the handle for
    // `chunk.set_mod_forced`. The id is `rftoolsbuilder:quarry` (the SDK namespaces it).
    let controller = registrar.register_ticket_controller("quarry", true);
    let _ = TICKET_CONTROLLER.set(controller);
    let kind = registrar
        .block_entity_type(BE_TYPE)
        .blocks(&[BLOCK])
        .build();
    registrar
        .block_entity_part(&kind, Builder)
        .expect("one Part per block-entity type");
    // The card is both put in and taken out by hand, as upstream's card slot
    // is `in().out()`.
    let slots: Vec<usize> = vec![SLOT_CARD, SLOT_FILTER];
    // `..Default::default()` keeps a field a later game build adds from breaking
    // this literal (`cargo horizon-mod check` asks for it).
    let container = ModContainer {
        slots: CARD_SLOTS,
        faces: std::array::from_fn(|_| slots.clone()),
        inputs: slots.clone(),
        outputs: slots,
        // The Builder's menu (`GuiBuilder`): the hand interactions above stay
        // the quick path (the right-click hook cancels them first); the menu
        // itself is asked for with `/rftoolsbuilder gui <pos>`, as
        // `rftoolsstorage` and `bibliocraft` ask for theirs.
        menu: Some(MENU.to_owned()),
    };
    registrar.block_container(&block, container);
    // The jar's `GenericEnergyStorage(1_000_000, 20_000)`: a buffer that takes FE from any
    // side but gives none out (the Builder has no energy output). Its amount lives in the
    // saved compound's `energy` int, so a reload keeps it and the tick reads it there (the
    // capability is deliberately unavailable to a block entity during its own tick).
    let battery = ModEnergyBuffer {
        capacity: ENERGY_CAPACITY,
        max_insert: ENERGY_MAX_INSERT,
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
    };
    registrar.block_energy(&block, battery);
    // The jar pumps fluid into (and places it from) a tank above or below the Builder. This
    // package has no tank block, so the Builder declares one 64-bucket tank as the stand-in;
    // its contents live in the saved compound under `fluids` and the BE tick reads them there.
    let mut tank = ModFluidTanks::default();
    tank.tanks = vec![i32::try_from(FLUID_TANK_CAPACITY).expect("64,000 mB fits an int")];
    tank.faces = std::array::from_fn(|_| vec![0]);
    tank.inputs = vec![0];
    tank.outputs = vec![0];
    registrar.block_fluids(&block, tank);

    // --- the movers --------------------------------------------------------
    // A mover marker holds one vehicle card (the jar's `MoverTileEntity` slot 0)
    // and ticks: each tick applies the interpolated position write to the
    // entities in its grab volume. Its state lives in menu data slots so the
    // controller's `move` command can set a destination from outside its tick.
    let mover_block = registrar.block_key(MOVER);
    let _ = MOVER_KEY.set(mover_block);
    let mover_kind = registrar
        .block_entity_type(MOVER_BE_TYPE)
        .blocks(&[MOVER])
        .build();
    registrar
        .block_entity_part(&mover_kind, Mover)
        .expect("one Part per mover block-entity type");
    let mover_container = ModContainer {
        slots: 1,
        faces: std::array::from_fn(|_| vec![0]),
        inputs: vec![0],
        outputs: vec![0],
        menu: None,
    };
    registrar.block_container(&mover_block, mover_container);

    // The controller stores the jar's 100,000 FE / 1,000 FE-per-tick buffer. It
    // has an extract face as a harness stand-in for spending `rfPerMove` — the
    // jar consumes it directly from its own `GenericEnergyStorage`.
    let controller_block = registrar.block_key(MOVER_CONTROLLER);
    let _ = CONTROLLER_KEY.set(controller_block);
    let controller_kind = registrar
        .block_entity_type(CONTROLLER_BE_TYPE)
        .blocks(&[MOVER_CONTROLLER])
        .build();
    registrar
        .block_entity_part(&controller_kind, MoverController)
        .expect("one Part per controller block-entity type");
    let controller_battery = ModEnergyBuffer {
        capacity: MOVER_CONTROLLER_MAX_RF as i32,
        max_insert: MOVER_CONTROLLER_RECEIVE as i32,
        max_extract: MOVER_CONTROLLER_MAX_RF as i32,
        insert_faces: [true; 6],
        extract_faces: [true; 6],
    };
    registrar.block_energy(&controller_block, controller_battery);

    // --- the shields -------------------------------------------------------
    // The projector holds the jar's 200,000 FE / 5,000 FE-per-tick buffer and
    // ticks: when a composed shield is charged it damages every entity in its
    // volume through `EntityRef::hurt`. The shielding block carries a link back
    // to its projector (the jar's `ShieldingTileEntity`); the template block is
    // content only — this port composes a volume with a command instead of the
    // jar's GUI template scan (a recorded deviation).
    let shield_block = registrar.block_key(SHIELD_PROJECTOR);
    let _ = SHIELD_KEY.set(shield_block);
    let shield_kind = registrar
        .block_entity_type(SHIELD_BE_TYPE)
        .blocks(&[SHIELD_PROJECTOR])
        .build();
    registrar
        .block_entity_part(&shield_kind, ShieldProjector)
        .expect("one Part per shield projector block-entity type");
    let shield_battery = ModEnergyBuffer {
        capacity: SHIELD_MAX_RF as i32,
        max_insert: SHIELD_RECEIVE_PER_TICK as i32,
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
    };
    registrar.block_energy(&shield_block, shield_battery);

    let _shielding_block = registrar.block_key(SHIELD_BLOCK);
    let shielding_kind = registrar
        .block_entity_type(SHIELDING_BE_TYPE)
        .blocks(&[SHIELD_BLOCK])
        .build();
    registrar
        .block_entity_part(&shielding_kind, Shielding)
        .expect("one Part per shielding block-entity type");
    let _ = registrar.block_key(SHIELD_TEMPLATE);

    // --- the space chamber -------------------------------------------------
    // The controller holds the jar's 1,000,000 FE buffer and a saved compound
    // naming the last mode and projection. It has an extract face as a harness
    // stand-in for paying the per-cell RF cost (the jar consumes it directly).
    let chamber_block = registrar.block_key(CHAMBER_CONTROLLER);
    let _ = CHAMBER_KEY.set(chamber_block);
    let chamber_kind = registrar
        .block_entity_type(CHAMBER_BE_TYPE)
        .blocks(&[CHAMBER_CONTROLLER])
        .build();
    registrar
        .block_entity_part(&chamber_kind, ChamberController)
        .expect("one Part per space chamber controller block-entity type");
    let chamber_battery = ModEnergyBuffer {
        capacity: CHAMBER_MAX_RF as i32,
        max_insert: CHAMBER_RECEIVE as i32,
        max_extract: CHAMBER_MAX_RF as i32,
        insert_faces: [true; 6],
        extract_faces: [true; 6],
    };
    registrar.block_energy(&chamber_block, chamber_battery);
    // The support block is the chamber's plan marker: its Part clears the
    // connected chain on a click that reaches the block (`SupportBlock.useWithoutItem`).
    let support_block = registrar.block_key(SUPPORT_BLOCK);
    let _ = SUPPORT_KEY.set(support_block);
    registrar.attach_block_part(support_block, "support", std::sync::Arc::new(SupportPart));

    // --- the scanner module (slice 18) ---------------------------------------
    // The scanner declares the jar's four slots (IN, OUT, FILTER, MODIFIER);
    // the filter and modifier items are not carried (recorded deviations), so
    // slots 2 and 3 stay empty. No energy buffer: in jar 7.0.8 none of the
    // three scanner-module tile entities holds energy storage (the gate
    // record in notes.md).
    let scanner_block = registrar.block_key(SCANNER_BLOCK);
    let _ = SCANNER_KEY.set(scanner_block);
    let scanner_kind = registrar
        .block_entity_type(SCANNER_BE_TYPE)
        .blocks(&[SCANNER_BLOCK])
        .build();
    registrar
        .block_entity_part(&scanner_kind, Scanner)
        .expect("one Part per scanner block-entity type");
    let scanner_container = ModContainer {
        slots: 4,
        faces: std::array::from_fn(|_| vec![0, 1, 2, 3]),
        inputs: vec![0, 1],
        outputs: vec![0, 1],
        menu: None,
    };
    registrar.block_container(&scanner_block, scanner_container);

    // The composer declares the jar's 19 slots: OUT 0, tabs 1..=9, ghosts
    // 10..=18 (the ghost slots hold the block item each names, slice 20).
    let composer_block = registrar.block_key(COMPOSER_BLOCK);
    let _ = COMPOSER_KEY.set(composer_block);
    let composer_kind = registrar
        .block_entity_type(COMPOSER_BE_TYPE)
        .blocks(&[COMPOSER_BLOCK])
        .build();
    registrar
        .block_entity_part(&composer_kind, Composer)
        .expect("one Part per composer block-entity type");
    let composer_container = ModContainer {
        slots: 19,
        faces: std::array::from_fn(|_| (0..19).collect()),
        inputs: (1..19).collect(),
        outputs: vec![0],
        menu: None,
    };
    registrar.block_container(&composer_block, composer_container);

    // The projector declares the jar's one card slot.
    let projector_block = registrar.block_key(PROJECTOR_BLOCK);
    let _ = PROJECTOR_KEY.set(projector_block);
    let projector_kind = registrar
        .block_entity_type(PROJECTOR_BE_TYPE)
        .blocks(&[PROJECTOR_BLOCK])
        .build();
    registrar
        .block_entity_part(&projector_kind, Projector)
        .expect("one Part per projector block-entity type");
    let projector_container = ModContainer {
        slots: 1,
        faces: std::array::from_fn(|_| vec![0]),
        inputs: vec![0],
        outputs: vec![0],
        menu: None,
    };
    registrar.block_container(&projector_block, projector_container);

    let card = registrar.item_key(CARD_ITEM);
    registrar.item_part(card, ShapeCardItem);
    // The Builder's own item Part: a placed Builder is seeded with the item's infused level
    // (`DefaultInfusable.applyImplicitComponents`), the one handoff the infuser's work would use.
    let builder_item = registrar.item_key(BLOCK);
    registrar.item_part(builder_item, BuilderItem);
    // The card screen's edit channel: the client queues it from the screen, the
    // server writes it onto the held card.
    register_card_channel(registrar);
}

/// The support block's Part: the chamber's marker, cleared by hand.
struct SupportPart;

#[mod_api::horizon_part]
impl BlockPart for SupportPart {
    /// `SupportBlock.useWithoutItem`: on the server (main hand only, as the
    /// hook is scoped), clear the whole connected chain and answer as the jar's
    /// `super` does - `PASS`, so the click is not consumed.
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let level = host.level(event.click.dimension.key().id())?;
        let support = support_key();
        let chain = runtime::support_chain(event.click.pos, |pos| {
            level.block(&*host, pos) == Some(support)
        });
        if chain.is_empty() {
            return None;
        }
        let air = host.block_state_id("minecraft:air")?;
        let flags = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS;
        for pos in chain {
            let _ = level.set_block(host, pos, air, flags);
        }
        Some(InteractionResult::Pass)
    }
}

/// The Builder's Part: it ticks, and everything else is per-tick work.
struct Builder;

#[mod_api::horizon_part]
impl BlockPart for Builder {}

#[mod_api::horizon_part]
impl BlockEntityPart for Builder {
    /// The Builder gets a block entity with empty saved data; `Items` is the
    /// container's and the scan state rides the compound.
    fn block_entity(
        &self,
        _level: LevelSide<'_>,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// The Builder ticks on the server (`EntityBlock.getTicker`).
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// What the client gets of the Builder (`BlockEntity.getUpdateTag`): the
    /// pass's progress, so the HUD paints the very numbers the server saved.
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        hud_update_tag(&event.entity.nbt)
    }

    /// One server tick: walk the card's shape and place what fits.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        tick(host, event);
    }

    /// The Builder menu's layout (`GuiBuilder`): the card and filter slots over
    /// the player inventory, as [`gui_screen`] lays them out.
    fn screen(&self, _host: &dyn Host, _event: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(gui_screen())
    }

    /// The menu's title, energy bar and restart button, painted from the
    /// menu's data slot.
    fn screen_draw(&self, _host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        draw_gui(event);
    }

    /// A press on the restart button names the menu button the game sends to
    /// the server; a press anywhere else is none of ours.
    fn screen_click(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenClickEvent<'_>,
    ) -> Option<i32> {
        // A button takes the left button only (`AbstractWidget.isValidClickButton`).
        (!event.right).then(|| gui_button_at(event.at)).flatten()
    }

    /// The restart press, on the server (`clickMenuButton`).
    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        press_gui_restart(host, event);
    }
}

/// The Builder menu's one data slot: the saved FE buffer, in thousands
/// ([`gui_energy_data`]).
fn gui_energy_at(nbt: &Compound) -> i32 {
    match nbt.get(&key!(K_ENERGY)) {
        Some(Tag::Int(value)) => gui_energy_data(u32::try_from(*value).unwrap_or(0)),
        _ => 0,
    }
}

/// The Builder menu's layout: the card and filter slots over the player
/// inventory.
fn gui_screen() -> Screen {
    Screen {
        width: GUI_WIDTH,
        height: GUI_HEIGHT,
        // At ee172b7 `Screen::slots` is `Vec<Option<[f32; 2]>>`: the former
        // `ScreenSlot { position, no_item_icon }` wrapper was retired, and this
        // menu never set `no_item_icon` anyway.
        slots: gui_slot_positions().into_iter().map(Some).collect(),
        inventory_y: GUI_INVENTORY_Y,
        inventory_x: GUI_INVENTORY_X,
        own_labels: true,
        own_background: false,
        ..Screen::default()
    }
}

/// Draws the title, the energy bar and the restart button. The bar is the
/// menu's data slot, refreshed when the menu opens and on a button press.
fn draw_gui(event: &mut ScreenDrawEvent<'_>) {
    let energy = event.data.first().copied().unwrap_or(0).clamp(0, 1_000);
    let [ox, oy] = event.origin;
    let draw = &mut *event.draw;
    draw.text("Builder", [ox + 8.0, oy + 6.0], 0xff40_4040, false);
    let [x, y, w, h] = GUI_ENERGY_RECT;
    draw.fill([ox + x, oy + y, w, h], 0xff60_6060);
    let filled = w * (energy as f32 / 1_000.0);
    if filled > 0.0 {
        draw.fill([ox + x, oy + y, filled, h], 0xff00_a000);
    }
    draw.text(
        &format!("{} FE", energy * 1_000),
        [ox + x + 4.0, oy + y + 1.0],
        0xffff_ffff,
        false,
    );
    let [bx, by, bw, bh] = GUI_RESTART_RECT;
    draw.fill([ox + bx, oy + by, bw, bh], 0xff9a_9a9a);
    let label = "Restart";
    let text_width = draw.text_width(label);
    draw.text(
        label,
        [
            ox + bx + (bw - text_width) / 2.0,
            oy + by + (bh - 8.0) / 2.0,
        ],
        0xff20_2020,
        false,
    );
}

/// The restart press: the pass starts over (the jar's `restartScan` from the
/// GUI's level button), the counters the status readout prints go back to
/// zero and the bar above them is refreshed.
fn press_gui_restart(host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
    if event.context.id != GUI_BUTTON_RESTART {
        return;
    }
    let fields = &mut *event.entity;
    let mut state = State::read(&fields.nbt);
    let restarted = gui_restart(GuiState {
        progress: state.progress,
        done: state.done,
        refusal: state.refusal,
        cursor: state.cursor,
    });
    state.progress = restarted.progress;
    state.done = restarted.done;
    state.refusal = restarted.refusal;
    state.cursor = restarted.cursor;
    state.write(&mut fields.nbt);
    fields.data = vec![gui_energy_at(&fields.nbt)];
    action_bar(host, event.context.player, "Builder: scan restarted");
}

/// A player opened the Builder menu: it gets the buffer's current FE, because
/// the data slots are not saved and a reopened menu would otherwise show the
/// state of the last press.
pub(crate) fn on_player_container_open(
    host: &mut dyn ServerHost,
    event: &mut PlayerContainerOpenEvent<'_>,
) {
    if event.menu != MENU {
        return;
    }
    let Some(pos) = event.pos else {
        return;
    };
    let Some(entity) = entity_at(&*host, pos) else {
        return;
    };
    let data = entity.data(&*host).unwrap_or_default();
    let _ = entity.set_data_slots(host, vec![gui_energy_at(&data)]);
}

/// `/rftoolsbuilder gui <pos>`: open the Builder menu at `pos` for the calling
/// player (`Player.openMenu` against its block entity, as a block's
/// `getMenuProvider` would). The console has no screen to open.
fn write_gui(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    let CommandSource::Player { player, .. } = &event.source else {
        return "only a player can open the Builder GUI".to_owned();
    };
    let player = *player;
    let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
        return "usage: /rftoolsbuilder gui <x> <y> <z>".to_owned();
    };
    let pos = *pos;
    if !is_builder(host, pos) {
        return "not a builder".to_owned();
    }
    let Some(entity) = entity_at(host, pos) else {
        return "not a builder".to_owned();
    };
    match player.open_menu(host, entity) {
        Ok(true) => format!("Builder GUI opened at {} {} {}", pos[0], pos[1], pos[2]),
        _ => "the Builder GUI could not be opened".to_owned(),
    }
}

/// A mover marker: it ticks while a move is in flight and carries one vehicle
/// card slot (`MoverTileEntity`).
struct Mover;

#[mod_api::horizon_part]
impl BlockPart for Mover {}

#[mod_api::horizon_part]
impl BlockEntityPart for Mover {
    fn block_entity(
        &self,
        _level: LevelSide<'_>,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        mover_tick(host, event);
    }
}

/// The mover controller: it holds the FE buffer and receives the `move` command.
struct MoverController;

#[mod_api::horizon_part]
impl BlockPart for MoverController {}

#[mod_api::horizon_part]
impl BlockEntityPart for MoverController {
    fn block_entity(
        &self,
        _level: LevelSide<'_>,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }
}

/// The space chamber controller: it holds the FE buffer and the last
/// operation's mode/projection in its saved compound. The volume operation runs
/// from the command rather than a tick (the jar walks it in the Builder's tick;
/// recorded simplification).
struct ChamberController;

#[mod_api::horizon_part]
impl BlockPart for ChamberController {}

#[mod_api::horizon_part]
impl BlockEntityPart for ChamberController {
    fn block_entity(
        &self,
        _level: LevelSide<'_>,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }
}

/// The shield projector: it ticks a composed shield and holds the FE buffer.
struct ShieldProjector;

#[mod_api::horizon_part]
impl BlockPart for ShieldProjector {}

#[mod_api::horizon_part]
impl BlockEntityPart for ShieldProjector {
    fn block_entity(
        &self,
        _level: LevelSide<'_>,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        shield_tick(host, event);
    }
}

/// A shielding block: its saved compound holds the projector it belongs to
/// (the jar's `ShieldingTileEntity.shieldProjector`). It does not tick; the
/// projector applies the damage from its own tick over the composed volume.
struct Shielding;

#[mod_api::horizon_part]
impl BlockPart for Shielding {}

#[mod_api::horizon_part]
impl BlockEntityPart for Shielding {
    fn block_entity(
        &self,
        _level: LevelSide<'_>,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }
}

/// The scanner: it ticks a scan of the volume its IN card names.
struct Scanner;

#[mod_api::horizon_part]
impl BlockPart for Scanner {}

#[mod_api::horizon_part]
impl BlockEntityPart for Scanner {
    fn block_entity(
        &self,
        _level: LevelSide<'_>,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        scanner_tick(host, event);
    }
}

/// The composer: it ticks the output-card composition from its tabs.
struct Composer;

#[mod_api::horizon_part]
impl BlockPart for Composer {}

#[mod_api::horizon_part]
impl BlockEntityPart for Composer {
    fn block_entity(
        &self,
        _level: LevelSide<'_>,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        composer_tick(host, event);
    }
}

/// The shape projector: it ticks the projecting flag and the gradual opcode
/// steps, and submits the held card to the client (scan block models, or
/// formula planes for a plain/composition card).
struct Projector;

#[mod_api::horizon_part]
impl BlockPart for Projector {}

#[mod_api::horizon_part]
impl BlockEntityPart for Projector {
    fn block_entity(
        &self,
        _level: LevelSide<'_>,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        projector_tick(host, event);
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(projector_update_tag(&event.entity.nbt))
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        projector_submit(host, event);
    }
}

// ---------------------------------------------------------------------------
// The card's component
// ---------------------------------------------------------------------------

/// The `rftoolsbuilder:shape_card` component: a namespaced NBT component whose
/// fields mirror upstream's `ShapeCardData` (`shape`, `solid`, `dimension`,
/// `offset`, `rotation`, `flipY`). A stack without it is the jar's default card.
struct CardTag;

impl Component for CardTag {
    type Value = Tag;

    fn id(&self) -> &str {
        COMPONENT
    }

    /// Only a compound is a card; anything else reads as the default card.
    fn decode(&self, value: &Tag) -> Option<Tag> {
        matches!(value, Tag::Compound(_)).then(|| value.clone())
    }

    fn encode(&self, value: Tag) -> Tag {
        value
    }
}

/// What a card stack carries: the shape and the corner-selection step.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct CardData {
    card: Card,
    selection: Selection,
    /// The filter the jar keeps in the filter module's data component (here on the card).
    filter: Filter,
    /// A composer card's children (`ShapeCardData.children`); empty for every other card.
    children: Vec<runtime::CompositionChild>,
    /// A scan card's saved volume; empty for every other card.
    volume: Vec<runtime::ScanCell>,
}

/// The corner-selection state upstream keeps in `ShapeCardDimensions`
/// (`mode`, `corner1`, `selected`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Selection {
    /// 0 none, 1 the first corner next, 2 the second.
    mode: u8,
    /// The Builder the card was bound to, and its dimension.
    target: Option<(String, [i32; 3])>,
    /// The first corner picked.
    corner1: Option<[i32; 3]>,
}

impl CardData {
    /// The data a stack carries; a stack with no (or a broken) component is the
    /// jar's default card, as `getOrDefault` reads it.
    fn read(stack: &ItemStack) -> Self {
        let Some(Tag::Compound(data)) = stack.get(&CardTag) else {
            return Self::default();
        };
        Self {
            card: card_of(&data),
            selection: selection_of(&data),
            filter: filter_of(&data),
            children: children_of(&data),
            volume: volume_of(&data),
        }
    }

    /// Writes the data into the stack's component patch; whether the stack took
    /// it.
    fn write(&self, stack: &mut ItemStack) -> bool {
        let mut data = Compound::new();
        put_card(&mut data, self.card);
        put_selection(&mut data, &self.selection);
        put_filter(&mut data, &self.filter);
        put_children(&mut data, &self.children);
        put_volume(&mut data, &self.volume);
        stack.set(&CardTag, Tag::Compound(data)).is_ok()
    }
}

/// The card a data compound holds, each field falling back to the jar's
/// default on its own (`ShapeCardData.DEFAULT`).
fn card_of(data: &Compound) -> Card {
    let default = Card::default();
    Card {
        shape: string(data, K_SHAPE)
            .and_then(|name| Shape::parse(&name))
            .unwrap_or(default.shape),
        solid: data
            .get(&key!(K_SOLID))
            .and_then(|tag| match tag {
                Tag::Byte(flag) => Some(*flag != 0),
                _ => None,
            })
            .unwrap_or(default.solid),
        dimension: ints(data, K_DIMENSION).unwrap_or(default.dimension),
        offset: ints(data, K_OFFSET).unwrap_or(default.offset),
        modifier: runtime::Modifier {
            rotation: string(data, K_ROTATION)
                .and_then(|code| runtime::Rotation::parse(&code))
                .unwrap_or(default.modifier.rotation),
            flip_y: data
                .get(&key!(K_FLIP_Y))
                .and_then(|tag| match tag {
                    Tag::Byte(flag) => Some(*flag != 0),
                    _ => None,
                })
                .unwrap_or(default.modifier.flip_y),
        },
        // A card with no type is the jar's `shape_card_def` (`CARD_SHAPE`); a type this
        // slice does not carry (`void`, `pump`, …) reads as a shape card rather than
        // silently growing a behaviour.
        kind: string(data, K_TYPE)
            .and_then(|name| CardKind::parse(&name))
            .unwrap_or(default.kind),
        voiding: match data.get(&key!(K_VOIDING)) {
            Some(Tag::List(values)) => {
                Voiding::from_names(values.iter().filter_map(|tag| match tag {
                    Tag::String(text) => Some(text.to_string_lossy()),
                    _ => None,
                }))
            }
            _ => default.voiding,
        },
        tag_matching: data
            .get(&key!(K_TAG_MATCHING))
            .and_then(|tag| match tag {
                Tag::Byte(flag) => Some(*flag != 0),
                _ => None,
            })
            .unwrap_or(default.tag_matching),
    }
}

/// Writes a card into a data compound.
fn put_card(data: &mut Compound, card: Card) {
    data.insert(key!(K_SHAPE), Tag::String(card.shape.id().into()));
    data.insert(key!(K_SOLID), Tag::Byte(i8::from(card.solid)));
    put_ints(data, K_DIMENSION, card.dimension);
    put_ints(data, K_OFFSET, card.offset);
    data.insert(
        key!(K_ROTATION),
        Tag::String(card.modifier.rotation.id().into()),
    );
    data.insert(key!(K_FLIP_Y), Tag::Byte(i8::from(card.modifier.flip_y)));
    data.insert(key!(K_TYPE), Tag::String(card.kind.suffix().into()));
    data.insert(key!(K_TAG_MATCHING), Tag::Byte(i8::from(card.tag_matching)));
    let voiding: Vec<Tag> = card
        .voiding
        .iter()
        .map(|name| Tag::String(name.into()))
        .collect();
    data.insert(key!(K_VOIDING), Tag::List(voiding));
}

/// The composition children a data compound carries (`ShapeCardData.children`).
/// Each child is a whole card compound plus its `ShapeOperation`, so a child
/// keeps its own shape, dimension, offset and turn.
fn children_of(data: &Compound) -> Vec<runtime::CompositionChild> {
    match data.get(&key!(K_CHILDREN)) {
        Some(Tag::List(values)) => values
            .iter()
            .filter_map(|value| {
                let Tag::Compound(child) = value else {
                    return None;
                };
                Some(runtime::CompositionChild {
                    card: card_of(child),
                    operation: string(child, K_OP)
                        .and_then(|op| runtime::ShapeOperation::parse(&op))
                        .unwrap_or_default(),
                    ghost: string(child, K_GHOST).filter(|ghost| !ghost.is_empty()),
                })
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// Write a composition card's children into its data compound.
fn put_children(data: &mut Compound, children: &[runtime::CompositionChild]) {
    if children.is_empty() {
        return;
    }
    let values: Vec<Tag> = children
        .iter()
        .map(|child| {
            let mut fields = Compound::new();
            put_card(&mut fields, child.card);
            fields.insert(key!(K_OP), Tag::String(child.operation.id().into()));
            if let Some(ghost) = child.ghost.as_ref().filter(|ghost| !ghost.is_empty()) {
                fields.insert(key!(K_GHOST), Tag::String(ghost.as_str().into()));
            }
            Tag::Compound(fields)
        })
        .collect();
    data.insert(key!(K_CHILDREN), Tag::List(values));
}

/// The scan volume a data compound carries, one `x,y,z,block id` string a cell.
fn volume_of(data: &Compound) -> Vec<runtime::ScanCell> {
    match data.get(&key!(K_VOLUME)) {
        Some(Tag::List(values)) => values
            .iter()
            .filter_map(|value| match value {
                Tag::String(text) => runtime::scan_cell_from_key(&text.to_string_lossy()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// Write a scan card's saved volume into its data compound.
fn put_volume(data: &mut Compound, volume: &[runtime::ScanCell]) {
    if volume.is_empty() {
        return;
    }
    let values: Vec<Tag> = volume
        .iter()
        .map(|cell| {
            let key = runtime::scan_cell_key(cell);
            Tag::String(key.as_str().into())
        })
        .collect();
    data.insert(key!(K_VOLUME), Tag::List(values));
}

/// The filter a card's data compound carries: the `blacklist` mode and the single configured
/// value (a block id or a `#tag`). Absent fields are the jar's "no filter in slot 1".
fn filter_of(data: &Compound) -> Filter {
    Filter {
        mode: string(data, K_FILTER_MODE)
            .and_then(|mode| FilterMode::parse(&mode))
            .unwrap_or_default(),
        value: string(data, K_FILTER_VALUE).unwrap_or_default(),
    }
}

/// Write a filter's fields into a card's data compound.
fn put_filter(data: &mut Compound, filter: &Filter) {
    data.insert(
        key!(K_FILTER_VALUE),
        Tag::String(filter.value.as_str().into()),
    );
    data.insert(
        key!(K_FILTER_MODE),
        Tag::String(filter.mode.as_str().into()),
    );
}

/// The card in the Builder's slot, as its saved compound holds it: the item id and the card's own
/// data, which is everything the stack's component carried.
fn saved_card(data: &Compound) -> Option<(String, CardData)> {
    let item = string(data, K_CARD_ITEM)?;
    let Some(Tag::Compound(card)) = data.get(&key!(K_CARD_DATA)) else {
        return None;
    };
    Some((
        item,
        CardData {
            card: card_of(card),
            selection: selection_of(card),
            filter: filter_of(card),
            children: children_of(card),
            volume: volume_of(card),
        },
    ))
}

/// Write the card slot into the saved compound, or empty it with `None`.
fn write_saved_card(data: &mut Compound, card: Option<(&str, &CardData)>) {
    match card {
        Some((item, payload)) => {
            data.insert(key!(K_CARD_ITEM), Tag::String(item.into()));
            let mut fields = Compound::new();
            put_card(&mut fields, payload.card);
            put_selection(&mut fields, &payload.selection);
            put_filter(&mut fields, &payload.filter);
            put_children(&mut fields, &payload.children);
            put_volume(&mut fields, &payload.volume);
            data.insert(key!(K_CARD_DATA), Tag::Compound(fields));
        }
        None => {
            data.remove(&key!(K_CARD_ITEM));
            data.remove(&key!(K_CARD_DATA));
        }
    }
}

/// The stack a saved card makes: the item with the card's data set as its component. `None` when
/// the id is not an item of this world or the stack refuses the component.
fn card_stack(host: &dyn Host, card: &(String, CardData)) -> Option<ItemStack> {
    let key = host.item_key(&Identifier::parse_namespaced(&card.0)?)?;
    let mut stack = ItemStack::of(key);
    card.1.write(&mut stack).then_some(stack)
}

/// The selection a data compound holds.
fn selection_of(data: &Compound) -> Selection {
    let target = match (string(data, K_SELECTED_DIMENSION), ints(data, K_SELECTED)) {
        (Some(dimension), Some(pos)) => Some((dimension, pos)),
        _ => None,
    };
    Selection {
        mode: data
            .get(&key!(K_MODE))
            .and_then(|tag| match tag {
                Tag::Byte(mode) => u8::try_from(*mode).ok(),
                _ => None,
            })
            .unwrap_or(0)
            .min(2),
        target,
        corner1: ints(data, K_CORNER1),
    }
}

/// Writes a selection into a data compound, dropping the keys it does not use
/// (`replace_data`'s job for a block entity; a component compound is ours).
fn put_selection(data: &mut Compound, selection: &Selection) {
    data.insert(
        key!(K_MODE),
        Tag::Byte(i8::try_from(selection.mode).unwrap_or(0)),
    );
    match &selection.target {
        Some((dimension, pos)) => {
            data.insert(
                key!(K_SELECTED_DIMENSION),
                Tag::String(dimension.as_str().into()),
            );
            put_ints(data, K_SELECTED, *pos);
        }
        None => {
            data.remove(&key!(K_SELECTED_DIMENSION));
            data.remove(&key!(K_SELECTED));
        }
    }
    match selection.corner1 {
        Some(pos) => put_ints(data, K_CORNER1, pos),
        None => {
            data.remove(&key!(K_CORNER1));
        }
    }
}

/// A compound's string field.
fn string(data: &Compound, key: &str) -> Option<String> {
    match data.get(&key!(key)) {
        Some(Tag::String(text)) => Some(text.to_string_lossy()),
        _ => None,
    }
}

/// A compound's three-integer field, as upstream's `BlockPos.CODEC` writes it
/// (a list of three ints; an int array is accepted too).
fn ints(data: &Compound, key: &str) -> Option<[i32; 3]> {
    let read = |tag: &Tag| match tag {
        Tag::Int(value) => Some(*value),
        _ => None,
    };
    match data.get(&key!(key)) {
        Some(Tag::List(values)) if values.len() == 3 => {
            Some([read(&values[0])?, read(&values[1])?, read(&values[2])?])
        }
        Some(Tag::IntArray(values)) if values.len() == 3 => Some([values[0], values[1], values[2]]),
        _ => None,
    }
}

/// Writes a three-integer field.
fn put_ints(data: &mut Compound, key: &str, value: [i32; 3]) {
    data.insert(
        key!(key),
        Tag::List(vec![
            Tag::Int(value[0]),
            Tag::Int(value[1]),
            Tag::Int(value[2]),
        ]),
    );
}

/// Reads a two-integer field (a chunk's `[x, z]`).
fn ints2(nbt: &Compound, key: &str) -> Option<[i32; 2]> {
    let as_int = |tag: &Tag| match tag {
        Tag::Int(value) => Some(*value),
        _ => None,
    };
    match nbt.get(&key!(key)) {
        Some(Tag::List(values)) if values.len() == 2 => {
            Some([as_int(&values[0])?, as_int(&values[1])?])
        }
        Some(Tag::IntArray(values)) if values.len() == 2 => Some([values[0], values[1]]),
        _ => None,
    }
}

/// Writes a two-integer field.
fn put_ints2(data: &mut Compound, key: &str, value: [i32; 2]) {
    data.insert(
        key!(key),
        Tag::List(vec![Tag::Int(value[0]), Tag::Int(value[1])]),
    );
}

// ---------------------------------------------------------------------------
// A Builder's saved state
// ---------------------------------------------------------------------------

/// A Builder's scan state, kept in its saved compound.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct State {
    /// The card this pass belongs to; a different one starts a fresh pass.
    card: Option<String>,
    /// Where the walk looks next.
    cursor: Option<[i32; 3]>,
    /// How far the pass has got.
    progress: Progress,
    /// Whether the pass finished.
    done: bool,
    /// Where and why it stopped.
    refusal: Option<Refusal>,
    /// The pass's cell count, cached when the pass started.
    cells: Option<runtime::CellCount>,
    /// The chunk currently held by the Builder's force-load ticket.
    forced_chunk: Option<[i32; 2]>,
    /// FE this Builder's passes have spent, as the jar's `GenericEnergyStorage` consumption
    /// accumulated (the port keeps a lifetime total for the energy readout).
    energy_spent: u64,
    /// FE spent on filtered-out cells, read by `/rftoolsbuilder energy` as `M × 50`.
    filter_skipped: u64,
}

impl State {
    /// The state a saved compound holds.
    fn read(nbt: &Compound) -> Self {
        let number = |key: &str| match nbt.get(&key!(key)) {
            Some(Tag::Long(value)) => u64::try_from(*value).ok(),
            Some(Tag::Int(value)) => u64::try_from(*value).ok(),
            _ => None,
        };
        let refusal = match nbt.get(&key!(K_REFUSAL)) {
            Some(Tag::Byte(code)) if *code == REFUSAL_NO_MATERIAL => {
                Some(RefusalReason::NoMaterial)
            }
            Some(Tag::Byte(code)) if *code == REFUSAL_OUT_OF_WORLD => {
                Some(RefusalReason::OutOfWorld)
            }
            Some(Tag::Byte(code)) if *code == REFUSAL_PROTECTED => Some(RefusalReason::Protected),
            Some(Tag::Byte(code)) if *code == REFUSAL_NO_ROOM => Some(RefusalReason::NoRoom),
            Some(Tag::Byte(code)) if *code == REFUSAL_UNLOADED => Some(RefusalReason::Unloaded),
            Some(Tag::Byte(code)) if *code == REFUSAL_NO_POWER => Some(RefusalReason::NoPower),
            Some(Tag::Byte(code)) if *code == REFUSAL_NO_LIQUID => Some(RefusalReason::NoLiquid),
            _ => None,
        }
        .map(|reason| Refusal {
            at: ints(nbt, K_REFUSAL_POS).unwrap_or([0, 0, 0]),
            reason,
        });
        Self {
            card: string(nbt, K_CARD),
            cursor: ints(nbt, K_CURSOR),
            progress: Progress {
                placed: number(K_PLACED).unwrap_or(0),
                skipped: number(K_SKIPPED).unwrap_or(0),
                voided: number(K_VOIDED).unwrap_or(0),
            },
            done: matches!(nbt.get(&key!(K_DONE)), Some(Tag::Byte(1))),
            refusal,
            cells: number(K_CELLS).map(|cells| runtime::CellCount {
                cells,
                more: matches!(nbt.get(&key!(K_CELLS_MORE)), Some(Tag::Byte(1))),
            }),
            forced_chunk: ints2(nbt, K_FORCED_CHUNK),
            energy_spent: number(K_ENERGY_SPENT).unwrap_or(0),
            filter_skipped: number(K_FILTER_SPENT).unwrap_or(0),
        }
    }

    /// Writes the state into a block entity's compound, dropping the keys it no
    /// longer uses (a key a `merge_data` cannot delete; this writes the whole
    /// compound the block entity keeps).
    fn write(&self, nbt: &mut Compound) {
        match &self.card {
            Some(card) => {
                nbt.insert(key!(K_CARD), Tag::String(card.as_str().into()));
            }
            None => {
                nbt.remove(&key!(K_CARD));
            }
        }
        match self.cursor {
            Some(cursor) => put_ints(nbt, K_CURSOR, cursor),
            None => {
                nbt.remove(&key!(K_CURSOR));
            }
        }
        nbt.insert(
            key!(K_PLACED),
            Tag::Long(i64::try_from(self.progress.placed).unwrap_or(i64::MAX)),
        );
        nbt.insert(
            key!(K_SKIPPED),
            Tag::Long(i64::try_from(self.progress.skipped).unwrap_or(i64::MAX)),
        );
        nbt.insert(
            key!(K_VOIDED),
            Tag::Long(i64::try_from(self.progress.voided).unwrap_or(i64::MAX)),
        );
        nbt.insert(key!(K_DONE), Tag::Byte(i8::from(self.done)));
        match self.cells {
            Some(cells) => {
                nbt.insert(
                    key!(K_CELLS),
                    Tag::Long(i64::try_from(cells.cells).unwrap_or(i64::MAX)),
                );
                nbt.insert(key!(K_CELLS_MORE), Tag::Byte(i8::from(cells.more)));
            }
            None => {
                nbt.remove(&key!(K_CELLS));
                nbt.remove(&key!(K_CELLS_MORE));
            }
        }
        match self.refusal {
            Some(refusal) => {
                let code = match refusal.reason {
                    RefusalReason::NoMaterial => REFUSAL_NO_MATERIAL,
                    RefusalReason::OutOfWorld => REFUSAL_OUT_OF_WORLD,
                    RefusalReason::Protected => REFUSAL_PROTECTED,
                    RefusalReason::NoRoom => REFUSAL_NO_ROOM,
                    RefusalReason::Unloaded => REFUSAL_UNLOADED,
                    RefusalReason::NoPower => REFUSAL_NO_POWER,
                    RefusalReason::NoLiquid => REFUSAL_NO_LIQUID,
                };
                nbt.insert(key!(K_REFUSAL), Tag::Byte(code));
                put_ints(nbt, K_REFUSAL_POS, refusal.at);
            }
            None => {
                nbt.insert(key!(K_REFUSAL), Tag::Byte(REFUSAL_NONE));
                nbt.remove(&key!(K_REFUSAL_POS));
            }
        }
        match self.forced_chunk {
            Some(chunk) => put_ints2(nbt, K_FORCED_CHUNK, chunk),
            None => {
                nbt.remove(&key!(K_FORCED_CHUNK));
            }
        }
        nbt.insert(
            key!(K_ENERGY_SPENT),
            Tag::Long(i64::try_from(self.energy_spent).unwrap_or(i64::MAX)),
        );
        nbt.insert(
            key!(K_FILTER_SPENT),
            Tag::Long(i64::try_from(self.filter_skipped).unwrap_or(i64::MAX)),
        );
    }
}

/// The Builder's saved FE (0 when the compound has none), clamped to the jar's buffer capacity.
fn energy_of(nbt: &Compound) -> u32 {
    match nbt.get(&key!(K_ENERGY)) {
        Some(Tag::Int(value)) => (*value).clamp(0, ENERGY_CAPACITY) as u32,
        _ => 0,
    }
}

/// Write the FE back into the saved compound, the key the capability reads too.
fn set_energy(nbt: &mut Compound, amount: u32) {
    nbt.insert(key!(K_ENERGY), Tag::Int(amount as i32));
}

/// The Builder's own infused level (`DefaultInfusable.getInfused()`), 0 when the compound has
/// none, clamped to the jar's cap.
fn infused_of(nbt: &Compound) -> i32 {
    match nbt.get(&key!(K_INFUSED)) {
        Some(Tag::Int(value)) => (*value).clamp(0, runtime::MAX_INFUSE),
        _ => 0,
    }
}
/// The controller's saved entity-mode flag (the jar's `BuilderData.Flags.entityMode`):
/// absent reads off, the jar's `DEFAULT_FLAGS`.
fn chamber_entity_mode_of(nbt: &Compound) -> bool {
    chamber_flag_of(nbt, K_CHAMBER_ENTITY_MODE)
}

fn chamber_support_mode_of(nbt: &Compound) -> bool {
    chamber_flag_of(nbt, K_CHAMBER_SUPPORT_MODE)
}

/// One saved boolean flag of the controller's compound (the entity and support
/// modes): a byte or an int, absent reads off.
fn chamber_flag_of(nbt: &Compound, saved: &str) -> bool {
    match nbt.get(&key!(saved)) {
        Some(Tag::Byte(flag)) => *flag != 0,
        Some(Tag::Int(flag)) => *flag != 0,
        _ => false,
    }
}

/// What the Builder's fluid tank holds, read from the `fluids` compound the game's
/// tank backend reads: a list of `{Fluid, Amount}` entries, one per declared tank.
fn tank_of(nbt: &Compound) -> (Option<String>, u32) {
    let Some(Tag::List(list)) = nbt.get(&key!(K_FLUIDS)) else {
        return (None, 0);
    };
    let Some(Tag::Compound(entry)) = list.first() else {
        return (None, 0);
    };
    let fluid = match entry.get(&key!(K_FLUID_ID)) {
        Some(Tag::String(id)) if id.to_string_lossy() != EMPTY_FLUID => Some(id.to_string_lossy()),
        _ => None,
    };
    let amount = match entry.get(&key!(K_FLUID_AMOUNT)) {
        Some(Tag::Int(value)) => (*value).clamp(0, FLUID_TANK_CAPACITY as i32) as u32,
        _ => 0,
    };
    (fluid, amount)
}

/// Write the tank back in the game's own shape, so the capability and the BE tick agree.
fn set_tank(nbt: &mut Compound, fluid: Option<&str>, amount: u32) {
    let mut entry = Compound::new();
    entry.insert(
        key!(K_FLUID_ID),
        Tag::String(fluid.unwrap_or(EMPTY_FLUID).into()),
    );
    entry.insert(
        key!(K_FLUID_AMOUNT),
        Tag::Int(amount.min(FLUID_TANK_CAPACITY) as i32),
    );
    nbt.insert(key!(K_FLUIDS), Tag::List(vec![Tag::Compound(entry)]));
}

/// Charge an exact, already-computed cost to this Builder's buffer. Nothing is written and
/// `false` is returned when the buffer cannot pay, so a stalled cell never acts for free
/// (`GenericEnergyStorage`'s `consumeEnergy` after the jar's "Not enough power!" check).
fn spend_cost(nbt: &mut Compound, spent: &mut u64, cost: u32) -> bool {
    let held = energy_of(nbt);
    if held < cost {
        return false;
    }
    set_energy(nbt, held - cost);
    *spent += u64::from(cost);
    true
}

/// Charge one cell's base cost at the Builder's own infusion factor.
fn spend(nbt: &mut Compound, spent: &mut u64, base: u32, factor: f32) -> bool {
    spend_cost(nbt, spent, adjusted_cost(base, factor))
}

/// Charge a filtered-out cell the jar's `builderRfPerSkipped`. Upstream calls
/// `consumeEnergy(min(energyStored, builderRfPerSkipped))` and never suspends on a skip, so this
/// drains what the buffer holds (at most 50 FE) and records it apart from the build/quarry spend.
fn spend_skip(nbt: &mut Compound, spent: &mut u64, filter_skipped: &mut u64) {
    let paid = energy_of(nbt).min(filter_skip_cost());
    if paid == 0 {
        return;
    }
    set_energy(nbt, energy_of(nbt) - paid);
    *spent += u64::from(paid);
    *filter_skipped += u64::from(paid);
}

// ---------------------------------------------------------------------------
// The tick
// ---------------------------------------------------------------------------

/// Bring the Builder's card slot into agreement: fold a container change back into the saved data,
/// then mirror the saved card into the container slot if it holds something else.
///
/// The card is kept in the saved compound because that is the one place a click and a command
/// agree on at this pin: a `set_item_slot` made by the click is visible to the click's own read and
/// invisible to the next `/rftoolsbuilder status`, which reported "no shape card" for an installed
/// card (measured 2026-11-19). `event.entity.items` is the game's container view, so it is refreshed
/// here for the menu, a hopper or `ctl container`.
fn sync_card(
    host: &mut dyn ServerHost,
    event: &mut BlockEntityTickEvent<'_>,
) -> Option<(String, CardData)> {
    let shown = string(&event.entity.nbt, K_CARD_SHOWN);
    let held = event
        .entity
        .items
        .first()
        .and_then(Option::as_ref)
        .map(|stack| (stack.item().id(&*host), CardData::read(stack)));
    let mut saved = saved_card(&event.entity.nbt);
    let mut changed = false;
    // An outside change: the container holds a card other than the one mirrored last tick.
    // It wins, and it is written back: without the write the saved card above
    // re-mirrors into the slot next tick and undoes the change (measured with
    // the GUI's click-slot take-out, slice 17).
    if held.as_ref().map(|(item, _)| item) != shown.as_ref() {
        saved = held.clone();
        write_saved_card(
            &mut event.entity.nbt,
            saved.as_ref().map(|(item, data)| (item.as_str(), data)),
        );
        changed = true;
    }
    let want = saved.as_ref().and_then(|card| card_stack(&*host, card));
    let current = event.entity.items.first().and_then(Option::as_ref).cloned();
    let same = match (&current, &want) {
        (None, None) => true,
        (Some(have), Some(want)) => have == want,
        _ => false,
    };
    if !same {
        match want.clone() {
            Some(stack) => event.entity.items = vec![Some(stack)],
            None => event.entity.items = vec![None],
        }
        // The filter slot (SLOT_FILTER) stays empty in this port — the filter rides the card
        // component — but the container must still expose both of the jar's slots.
        event.entity.items.resize(CARD_SLOTS, None);
        changed = true;
    }
    let shown_now = saved.as_ref().map(|(item, _)| item.clone());
    if string(&event.entity.nbt, K_CARD_SHOWN) != shown_now {
        match shown_now {
            Some(item) => {
                event
                    .entity
                    .nbt
                    .insert(key!(K_CARD_SHOWN), Tag::String(item.as_str().into()));
            }
            None => {
                event.entity.nbt.remove(&key!(K_CARD_SHOWN));
            }
        }
        changed = true;
    }
    if changed {
        *event.reply = mod_api::BlockEntityTickReply::Changed;
    }
    saved
}

/// Apply one chunk-ticket plan. The ticket's owner is the jar's owner UUID,
/// derived from this Builder's position, so two Builders in one chunk release
/// separately (`TicketOwner::Entity` vs `forceChunk(level, uuid, …)`). The
/// `Entity` variant is used rather than `Block` because a source scanner reads
/// a `Block` variant as an API-type change (a known `fits` false positive).
fn apply_ticket_plan(host: &mut dyn ServerHost, builder: [i32; 3], plan: runtime::TicketPlan) {
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let controller = ticket_controller();
    let owner = TicketOwner::Entity(runtime::ticket_owner(builder));
    if let Some(chunk) = plan.release
        && let Some(handle) = level.chunk_ref(host, chunk)
    {
        handle.set_mod_forced(host, controller, owner, false, false);
    }
    if let Some(chunk) = plan.force
        && let Some(handle) = level.chunk_ref(host, chunk)
    {
        // The jar's second `forceChunk` passes `false` (bytecode: two `iconst_0`),
        // so the shipped 7.0.8 jar never actually adds the ticket — an upstream
        // defect. The port adopts the behaviour the config and the unload path
        // mean: force the chunk (`true, false`, no natural spawning).
        handle.set_mod_forced(host, controller, owner, true, false);
    }
}

/// One server tick of a Builder: walk the shape and place a block into each
/// cell that can take one, at the jar's `quarryBaseSpeed` (8) plus its infusion bonus.
///
/// The Builder waits at a cell it has no block for (upstream's `waitMode`, its
/// default), reports `Unchanged` when there was nothing to do, and completes
/// one pass per card (upstream restarts the pass while the machine is enabled;
/// the port does one pass and says so — notes.md).
/// Re-send a Builder's block entity update tag after its progress changed, so
/// the client's copy (and so the HUD painted from it) sees the numbers just
/// written. A menu's data slots would need an open screen, which this package
/// has no GUI for.
fn hud_sync(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let _ = level.send_block_updated(&mut *host, pos);
}

fn tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let pos = event.pos;
    // The card slot lives in the saved data and is mirrored into the container every tick; a
    // container slot holding something other than what the Builder last mirrored was changed from
    // outside (a click that has not been read back yet) and wins.
    let mirrored = sync_card(host, event);
    let card = mirrored.as_ref().map(|(_, payload)| payload.card);
    let filter = mirrored
        .as_ref()
        .map(|(_, payload)| payload.filter.clone())
        .unwrap_or_default();
    let before = State::read(&event.entity.nbt);
    let mut state = before.clone();

    let Some(card) = card else {
        // No card: release any ticket the last pass held, then no scan.
        if before.forced_chunk.is_some() {
            apply_ticket_plan(host, pos, runtime::ticket_release(before.forced_chunk));
            state.forced_chunk = None;
        }
        if before != State::default() {
            state = State::default();
            state.write(&mut event.entity.nbt);
            *event.reply = mod_api::BlockEntityTickReply::Changed;
        }
        return;
    };
    let Ok(card) = card.validate() else {
        // A refused card releases the last pass's ticket (the jar's `chunkUnload`).
        if before.forced_chunk.is_some() {
            apply_ticket_plan(host, pos, runtime::ticket_release(before.forced_chunk));
            state.forced_chunk = None;
        }
        if before != State::default() {
            state = State::default();
            state.write(&mut event.entity.nbt);
            *event.reply = mod_api::BlockEntityTickReply::Changed;
        }
        return;
    };

    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let Some((min_y, height)) = level.height(host) else {
        return;
    };

    // The Builder's replacement block (`BuilderConfiguration.quarryReplace`), defaulted to the
    // jar's own value when the compound does not carry one.
    let replace = string(&event.entity.nbt, K_REPLACE).unwrap_or_else(|| QUARRY_REPLACE.to_owned());

    // A composition or scan card's cells come from the children/volume saved on
    // the installed card, not from a fixed formula. The pure set is computed once
    // a tick and drives the count, the walk's bounds and the membership test, so
    // the same cells are counted, walked and built.
    let extra = match card.shape {
        Shape::Composition => mirrored
            .as_ref()
            .map(|(_, payload)| runtime::composition_cells_at(&payload.children, card.offset)),
        Shape::Scan => mirrored
            .as_ref()
            .map(|(_, payload)| runtime::scan_cells_at(&payload.volume, card.offset)),
        _ => None,
    };
    let contains = |at: [i32; 3]| -> bool {
        match &extra {
            Some(set) => set.contains([at[0] - pos[0], at[1] - pos[1], at[2] - pos[2]]),
            None => card.contains(pos, at),
        }
    };

    // One pass per card (notes.md, deviation 1): a card that is not the one
    // this pass belongs to starts a fresh pass at the top of the low corner,
    // and a finished pass stays finished until the card changes.
    let mut fingerprint = fingerprint(card, &replace);
    // Editing the filter is a new job, like editing the card: the pass restarts so an already
    // finished Builder rebuilds under the new allow/deny rule.
    fingerprint.push_str(&format!("|{}-{}", filter.value, filter.mode.as_str()));
    // Editing the children or the scan volume is a new job too: a finished
    // Builder rebuilds under the new cell set.
    if let Some(set) = &extra {
        fingerprint.push_str(&format!("|{:?}", (set.len(), set.min(), set.max())));
    }
    if state.card.as_deref() != Some(fingerprint.as_str()) {
        // A new card (or a changed replacement) is the jar's `restartScan`, which starts by
        // releasing the chunk the previous pass held.
        if let Some(held) = before.forced_chunk {
            apply_ticket_plan(host, pos, runtime::ticket_release(Some(held)));
        }
        // One bounded count per pass, kept in the block entity: a repeated readout is free, and
        // even the first one never walks a shape whose box holds tens of millions of cells.
        let (cells, more) = match &extra {
            Some(set) => (set.len(), false),
            None => card.count_within(runtime::MAX_PASS_CELLS, runtime::STATUS_CANDIDATES),
        };
        state = State {
            card: Some(fingerprint),
            cells: Some(runtime::CellCount { cells, more }),
            ..State::default()
        };
        state.write(&mut event.entity.nbt);
        *event.reply = mod_api::BlockEntityTickReply::Changed;
    } else if state.done {
        return;
    }
    let mut scan = match &extra {
        Some(set) => {
            let mut scan = match (set.min(), set.max()) {
                (Some(low), Some(high)) => Scan::from_bounds(
                    pos,
                    card,
                    [low[0] + pos[0], low[1] + pos[1], low[2] + pos[2]],
                    [high[0] + pos[0], high[1] + pos[1], high[2] + pos[2]],
                ),
                _ => Scan::from_bounds(pos, card, pos, pos),
            };
            // A saved cursor resumes the pass; a cursor outside the saved
            // volume's bounds restarts it at the top, as `Scan::resume` does.
            // A fresh pass keeps the start cursor `from_bounds` just set.
            if let Some(cursor) = state.cursor {
                scan.cursor = Some(
                    if (0..3)
                        .all(|axis| cursor[axis] >= scan.min[axis] && cursor[axis] < scan.max[axis])
                    {
                        cursor
                    } else {
                        [scan.min[0], scan.max[1] - 1, scan.min[2]]
                    },
                );
            }
            scan
        }
        None => match state.cursor {
            Some(cursor) => Scan::resume(pos, card, Some(cursor)),
            None => Scan::start(pos, card),
        },
    };
    if !scan.clamp_y(min_y, min_y.saturating_add(height)) {
        state.done = true;
        state.cursor = None;
        state.refusal = Some(Refusal {
            at: scan.min,
            reason: RefusalReason::OutOfWorld,
        });
        state.write(&mut event.entity.nbt);
        *event.reply = mod_api::BlockEntityTickReply::Changed;
        return;
    }

    // The Builder's own infused level (`DefaultInfusable`): cost and walk speed both read it.
    let infused = infused_of(&event.entity.nbt);
    let factor = runtime::infusion_factor(infused);
    let mut acted = 0;
    let mut steps = 0;
    while acted < runtime::cells_per_tick(infused) && steps < LOOKUPS_PER_TICK {
        let Some(cursor) = scan.cursor else {
            break;
        };
        steps += 1;
        if cell_protected(host, level, cursor) {
            // The cell belongs to a player who may not be built in (outside the border): it is
            // skipped and no material is taken for it.
            state.progress.skipped += 1;
        } else if !contains(cursor) {
            // Not a cell of the shape: the walk looks past it.
        } else if let CardKind::Quarry(quarry) = card.kind {
            if !level.is_loaded(host, cursor) {
                // The jar's `chunkLoad`: force this cell's chunk, releasing the chunk held
                // before, then wait for it to come in (a fresh chunk loads over the next
                // ticks, so the pass resumes on a later tick).
                let plan = runtime::ticket_step(state.forced_chunk, cursor);
                if plan.release.is_some() || plan.force.is_some() {
                    apply_ticket_plan(host, pos, plan);
                    state.forced_chunk = plan.force;
                }
                state.refusal = Some(Refusal {
                    at: cursor,
                    reason: RefusalReason::Unloaded,
                });
                break;
            }
            match quarry_cell(
                host,
                level,
                pos,
                cursor,
                quarry,
                &card,
                &filter,
                &replace,
                &mut event.entity.nbt,
                &mut state.energy_spent,
                &mut state.filter_skipped,
                factor,
            ) {
                QuarryCell::Skip => state.progress.skipped += 1,
                QuarryCell::Void => {
                    acted += 1;
                    state.progress.placed += 1;
                    state.progress.voided += 1;
                    state.refusal = None;
                }
                QuarryCell::Harvested => {
                    acted += 1;
                    state.progress.placed += 1;
                    state.refusal = None;
                }
                QuarryCell::NoRoom => {
                    state.refusal = Some(Refusal {
                        at: cursor,
                        reason: RefusalReason::NoRoom,
                    });
                    // Stay on this cell: upstream's wait mode, and the block is not broken, so
                    // nothing is lost while the container is full.
                    state.cursor = Some(cursor);
                    state.write(&mut event.entity.nbt);
                    *event.reply = mod_api::BlockEntityTickReply::Changed;
                    return;
                }
                QuarryCell::Unreadable => {
                    state.refusal = Some(Refusal {
                        at: cursor,
                        reason: RefusalReason::Unloaded,
                    });
                    break;
                }
                QuarryCell::NoPower => {
                    // The jar's "Not enough power!" suspend: nothing was broken or collected,
                    // so stay on this cell and wait for FE (a charged rig resumes the pass).
                    state.refusal = Some(Refusal {
                        at: cursor,
                        reason: RefusalReason::NoPower,
                    });
                    state.cursor = Some(cursor);
                    state.write(&mut event.entity.nbt);
                    *event.reply = mod_api::BlockEntityTickReply::Changed;
                    return;
                }
            }
        } else if matches!(card.kind, CardKind::Pump(_) | CardKind::Liquid) {
            if !level.is_loaded(host, cursor) {
                state.refusal = Some(Refusal {
                    at: cursor,
                    reason: RefusalReason::Unloaded,
                });
                break;
            }
            match fluid_cell(
                host,
                level,
                pos,
                cursor,
                card.kind,
                &mut event.entity.nbt,
                &mut state.energy_spent,
            ) {
                FluidCell::Skipped => state.progress.skipped += 1,
                FluidCell::Pumped | FluidCell::Placed => {
                    acted += 1;
                    state.progress.placed += 1;
                    state.refusal = None;
                }
                FluidCell::Wait(wait) => {
                    state.refusal = Some(Refusal {
                        at: cursor,
                        reason: match wait {
                            FluidWait::NoRoom => RefusalReason::NoRoom,
                            FluidWait::NoLiquid => RefusalReason::NoLiquid,
                        },
                    });
                    state.cursor = Some(cursor);
                    state.write(&mut event.entity.nbt);
                    *event.reply = mod_api::BlockEntityTickReply::Changed;
                    return;
                }
                FluidCell::NoPower => {
                    state.refusal = Some(Refusal {
                        at: cursor,
                        reason: RefusalReason::NoPower,
                    });
                    state.cursor = Some(cursor);
                    state.write(&mut event.entity.nbt);
                    *event.reply = mod_api::BlockEntityTickReply::Changed;
                    return;
                }
            }
        } else {
            if !level.is_loaded(host, cursor) {
                // Nothing can be read or written there; look again next tick.
                state.refusal = Some(Refusal {
                    at: cursor,
                    reason: RefusalReason::NoMaterial,
                });
                break;
            }
            // The filter module: upstream tests `filterCache.test(Block.getCloneItemStack(…))`
            // and, when it is false, consumes `builderRfPerSkipped` and calls `skip(data)` — the
            // cell is never built. A block's id is its clone item for the blocks this package
            // carries; a `#tag` value is checked against the host's block tag table.
            let passes = if filter.is_empty() {
                true
            } else {
                match level.block(host, cursor) {
                    Some(block) => {
                        let id = block.id(&*host);
                        filter_match(&filter, &id, |_id, tag| {
                            host.block_in_tag(block, tag).unwrap_or(false)
                        })
                    }
                    None => true,
                }
            };
            if !passes {
                spend_skip(
                    &mut event.entity.nbt,
                    &mut state.energy_spent,
                    &mut state.filter_skipped,
                );
                state.progress.skipped += 1;
                state.refusal = None;
            } else if is_replaceable(host, level, cursor) {
                match place(
                    host,
                    level,
                    pos,
                    cursor,
                    &mut event.entity.nbt,
                    &mut state.energy_spent,
                    factor,
                ) {
                    Placed::Yes => {
                        acted += 1;
                        state.progress.placed += 1;
                        state.refusal = None;
                    }
                    Placed::NoMaterial => {
                        state.refusal = Some(Refusal {
                            at: cursor,
                            reason: RefusalReason::NoMaterial,
                        });
                        // Stay on this cell: upstream's wait mode.
                        state.cursor = Some(cursor);
                        state.write(&mut event.entity.nbt);
                        *event.reply = mod_api::BlockEntityTickReply::Changed;
                        return;
                    }
                    Placed::Rejected => state.progress.skipped += 1,
                    Placed::NoPower => {
                        state.refusal = Some(Refusal {
                            at: cursor,
                            reason: RefusalReason::NoPower,
                        });
                        state.cursor = Some(cursor);
                        state.write(&mut event.entity.nbt);
                        *event.reply = mod_api::BlockEntityTickReply::Changed;
                        return;
                    }
                }
            } else {
                state.progress.skipped += 1;
            }
        }
        if !scan.advance() {
            state.done = true;
            state.cursor = None;
            break;
        }
    }
    if !state.done {
        state.cursor = scan.cursor;
    }
    if state.done && state.forced_chunk.is_some() {
        // The pass no longer needs the chunk: release the ticket so a later rig in the
        // same chunk must force it for itself. This applies the jar's `chunkUnload` when
        // the work finishes (the jar only releases it on restartScan or block removal).
        apply_ticket_plan(
            host,
            pos,
            runtime::ticket_release(state.forced_chunk.take()),
        );
    }
    if state != before {
        state.write(&mut event.entity.nbt);
        *event.reply = mod_api::BlockEntityTickReply::Changed;
        hud_sync(host, pos);
    }
}

// ---------------------------------------------------------------------------
// The movers (0.2.10)
// ---------------------------------------------------------------------------

/// A mover's menu data slots, read from outside its own tick. The slots are
/// the command→tick channel: `/rftoolsbuilder move` writes them, the mover's
/// tick reads and advances them. They are in-memory (not saved), a recorded
/// difference from the jar's saved `MoverData`.
fn mover_data(host: &dyn Host, pos: [i32; 3]) -> Option<Vec<i32>> {
    let level = host.level(host.dimension())?;
    host.block_entity(level, pos)?.data_slots(host)
}

fn write_mover_data(host: &mut dyn ServerHost, pos: [i32; 3], mut slots: Vec<i32>) -> bool {
    slots.resize(MOV_SLOT_COUNT, 0);
    let Some(level) = host.level(host.dimension()) else {
        return false;
    };
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    entity.set_data_slots(host, slots).unwrap_or(false)
}

/// One mover tick. The jar's `EntityMovementLogic.actualMoveServer` writes each
/// grabbed entity's position by the interpolated per-tick delta, then calls
/// `arriveAtDestination` when `gameTime - starttick >= totalTicks`. The grab
/// itself (`grabEntities`) runs once per move, at the source, over the AABB of
/// the vehicle card's own blocks; the ids it found are the map
/// (`grabbedEntities`) every later tick follows, so an entity that walks into
/// the path mid-move is never caught and one that leaves it is still carried.
fn mover_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let at = event.pos;
    let flags = event.entity.data.get(MOV_SLOT_FLAGS).copied().unwrap_or(0);
    if flags & MOVER_MOVING == 0 {
        return;
    }
    // The command channel's layout: a mover that never saw one has no slots to write.
    event.entity.data.resize(MOV_SLOT_COUNT, 0);
    let total = event.entity.data.get(MOV_SLOT_TOTAL).copied().unwrap_or(0) as i64;
    let done = event.entity.data.get(MOV_SLOT_DONE).copied().unwrap_or(0) as i64;
    let dest = [
        event
            .entity
            .data
            .get(MOV_SLOT_DEST)
            .copied()
            .unwrap_or(at[0]),
        event
            .entity
            .data
            .get(MOV_SLOT_DEST + 1)
            .copied()
            .unwrap_or(at[1]),
        event
            .entity
            .data
            .get(MOV_SLOT_DEST + 2)
            .copied()
            .unwrap_or(at[2]),
    ];

    if arrived(done, total) {
        // `MoverTileEntity.arriveAtDestination`: the card (with its vehicle)
        // goes into the destination's slot 0, the source's card, pending move
        // and grabbed map are cleared.
        let mut source_slots = event.entity.data.clone();
        let mut written = mover_data(host, dest).unwrap_or_default();
        written.resize(MOV_SLOT_COUNT, 0);
        let (source_flags, dest_flags) = arrival_flags(flags, written[MOV_SLOT_FLAGS]);
        written[MOV_SLOT_FLAGS] = dest_flags;
        written[MOV_SLOT_DELIVERED] = written[MOV_SLOT_DELIVERED].saturating_add(1);
        transfer_vehicle(&mut source_slots, &mut written);
        set_grabbed(&mut source_slots, &[]);
        write_mover_data(host, dest, written);
        event.entity.data = source_slots;
        event.entity.data[MOV_SLOT_FLAGS] = source_flags;
        event.entity.data[MOV_SLOT_DONE] = total as i32;
        *event.reply = mod_api::BlockEntityTickReply::Changed;
        return;
    }

    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    // The grab: once per move, at the source mover, over the card's AABB. The
    // jar keys its `grabbedEntities` map by numeric entity id; `EntityRef::uuid`
    // (API 373) returns the saved UUID or mints one for an entity that has none
    // yet, which the residency table indexes so `level.entity_by_uuid` resolves
    // it on every later tick. `known_uuid` returned None for freshly summoned
    // mobs, so the whole map was empty and nothing moved.
    if flags & MOVER_GRABBED == 0 {
        let cells = vehicle_cells(&event.entity.data);
        let mut grabbed = Vec::new();
        if let Some((min, max)) = grab_aabb(&cells, at)
            && let Some(entities) = level.entities_in(host, min, max)
        {
            let mut candidates = Vec::new();
            for entity in entities {
                if let (Some(uuid), Some(bounds)) = (entity.uuid(host), entity.bounding_box(host)) {
                    candidates.push((bounds, uuid));
                }
            }
            grabbed = grab_in_aabb(&cells, at, &candidates);
        }
        set_grabbed(&mut event.entity.data, &grabbed);
        event.entity.data[MOV_SLOT_FLAGS] = flags | MOVER_GRABBED;
    }
    let delta = step_delta(at, dest, total);
    for uuid in grabbed_ids(&event.entity.data) {
        let Some(entity) = level.entity_by_uuid(host, EntityUuid(uuid)) else {
            continue;
        };
        if entity.is_alive(host) != Some(true) {
            continue;
        }
        let Some(pos) = entity.position(host) else {
            continue;
        };
        let _ = entity.teleport_to(
            host,
            [pos[0] + delta[0], pos[1] + delta[1], pos[2] + delta[2]],
            None,
        );
    }
    event.entity.data[MOV_SLOT_DONE] = (done + 1) as i32;
    *event.reply = mod_api::BlockEntityTickReply::Changed;
}

/// What one quarry cell did.
enum QuarryCell {
    /// The block must not be broken here (air, the replacement, unbreakable, the Builder's own
    /// box, the `dontremoveme` tag).
    Skip,
    /// The block was removed and its drops collected.
    Harvested,
    /// The block was removed and nothing was collected (the card's void list).
    Void,
    /// The drops do not fit in the container: wait here, break nothing.
    NoRoom,
    /// The cell's block could not be read.
    Unreadable,
    /// The buffer cannot pay for this cell: nothing was broken or collected.
    NoPower,
}

/// One quarry cell: the jar's `commonQuarryBlock`, then its `clearOrDirtBlock`.
///
/// **Upstream defect fixed.** The jar rolls and inserts a block's drops *before*
/// `clearOrDirtBlock` reads the `rftoolsbuilder:dontremoveme` tag, and only then returns
/// without removing the block (`BuilderTileEntity.java:1246` inserts, `:1109-1114` returns
/// on the tag), so a tagged block hands out its drops on every pass while staying in place.
/// The port skips a tagged block before anything is rolled.
#[expect(
    clippy::too_many_arguments,
    reason = "each argument is a distinct game input or output the quarry rule reads; a grouping struct used once would add noise"
)]
fn quarry_cell(
    host: &mut dyn ServerHost,
    level: LevelRef,
    builder: [i32; 3],
    cursor: [i32; 3],
    quarry: Quarry,
    card: &Card,
    filter: &Filter,
    replace: &str,
    nbt: &mut Compound,
    spent: &mut u64,
    filter_skipped: &mut u64,
    factor: f32,
) -> QuarryCell {
    let Some(block_state) = level.block_state(host, cursor) else {
        return QuarryCell::Unreadable;
    };
    let Some(block) = level.block(host, cursor) else {
        return QuarryCell::Unreadable;
    };
    let id = block.id(&*host);
    let near_builder = (0..3).all(|axis| (cursor[axis] - builder[axis]).abs() <= BUILDER_CELLS);
    let facts = CellFacts {
        near_builder,
        air: runtime::is_air_block(&id),
        destroy_speed: host
            .block_states()
            .destroy_speed(block_state)
            .unwrap_or(-1.0),
        is_replacement: id == replace,
        voided: is_voided(&*host, card, block, &id),
        // The same `filter_match` the shaped path proved, applied to the quarry's clone stack
        // (here the block id and, for a `#tag` value, the host's block tag table).
        filter_passes: filter_match(filter, &id, |_id, tag| {
            host.block_in_tag(block, tag).unwrap_or(false)
        }),
        // The tick already skips a protected cell before dispatch; the fact is read here too
        // so `quarry_cell` itself stays inert on one, whatever its caller.
        protected: cell_protected(host, level, cursor),
    };
    let step = runtime::quarry_step(quarry, facts);
    // The tag upstream leaves in place; checked before any drop is rolled (the defect above).
    if host.block_in_tag(block, DONT_REMOVE_ME).unwrap_or(false) {
        return QuarryCell::Skip;
    }
    // Every `Skip` returns here, before any drop is rolled or any block is changed: a skipped
    // cell (the Builder's own box, air, an unbreakable block, the replacement block, a
    // protected cell) is inert, for the void card on this same path as for a quarry. Only a
    // filtered-out cell is charged first: `commonQuarryBlock` consumes
    // `min(energyStored, builderRfPerSkipped)` and calls `skip(data)` — the block stays, no
    // drops are inserted, and the cell is never charged the quarry cost. `spend_skip` drains
    // at most 50 FE without suspending, as upstream.
    match step {
        QuarryStep::Skip(runtime::SkipReason::Filtered) => {
            spend_skip(nbt, spent, filter_skipped);
            return QuarryCell::Skip;
        }
        QuarryStep::Skip(_) => return QuarryCell::Skip,
        QuarryStep::Harvest | QuarryStep::Void => {}
    }
    // `ShapeCardType.getRfNeeded()`: the plain quarry base for the six quarry types, times
    // the card's silk (3.0) or fortune (2.0) factor; the void card keeps the port's slice-6
    // base. `handleSingleBlock` then multiplies by the block's hardness factor
    // (`(int)((hardness + 1) × 2)`; a fluid block is 1.0) and the infusion factor.
    // Check before the drops are inserted so an unpowered cell never hands out an item
    // while its block stays in place.
    let base = quarry.base_cost();
    let hardness = if runtime::is_fluid_block(&id) {
        1.0
    } else {
        facts.destroy_speed
    };
    let cost = runtime::hardened_cost(base, hardness, factor);
    if energy_of(nbt) < cost {
        return QuarryCell::NoPower;
    }
    let mut collected = false;
    if step == QuarryStep::Harvest {
        if !insert_drops(host, level, builder, cursor, quarry) {
            return QuarryCell::NoRoom;
        }
        collected = true;
    }
    let _ = spend_cost(nbt, spent, cost);
    if !clear_or_replace(host, level, cursor, block_state, quarry.clearing, replace) {
        // The write was refused: put the FE back rather than charge for a cell that did not act.
        *spent = spent.saturating_sub(u64::from(cost));
        set_energy(nbt, energy_of(nbt) + cost);
        return QuarryCell::Skip;
    }
    if collected {
        QuarryCell::Harvested
    } else {
        QuarryCell::Void
    }
}

/// What one pump/liquid cell did.
enum FluidCell {
    /// The jar's early skip: no source here, the Builder's own box, or unbreakable.
    Skipped,
    /// A source was removed and a whole bucket went into the Builder's tank.
    Pumped,
    /// A bucket was drained and its fluid block written into the cell.
    Placed,
    /// `waitOrSkip`: no whole bucket in the tank, or no room for one more.
    Wait(FluidWait),
    /// The buffer cannot pay for this cell: nothing moved.
    NoPower,
}

/// One pump/liquid cell: the jar's `pumpBlock` and `placeLiquidBlock`, with the Builder's
/// own tank standing in for the external tank above or below it. The millibucket rule and
/// the early guards are the pure [`fluid_step`]; this function only reads the world and
/// writes the tank, the block and the FE.
fn fluid_cell(
    host: &mut dyn ServerHost,
    level: LevelRef,
    builder: [i32; 3],
    at: [i32; 3],
    kind: CardKind,
    nbt: &mut Compound,
    spent: &mut u64,
) -> FluidCell {
    let (held_fluid, held_amount) = tank_of(nbt);
    // `FluidState.isSource()`: this package's source blocks are the vanilla water and lava
    // source blocks; a flowing fluid's block id is not one of these.
    let source: Option<&'static str> = match level.block(host, at).map(|block| block.id(&*host)) {
        Some(id) if id == "minecraft:water" => Some("minecraft:water"),
        Some(id) if id == "minecraft:lava" => Some("minecraft:lava"),
        _ => None,
    };
    let destroy_speed = level
        .block_state(host, at)
        .and_then(|state| host.block_states().destroy_speed(state))
        .unwrap_or(0.0);
    let facts = FluidFacts {
        near_builder: (0..3).all(|axis| (at[axis] - builder[axis]).abs() <= BUILDER_CELLS),
        source,
        destroy_speed,
        replaceable: is_replaceable(host, level, at),
        tank_fluid: held_fluid.as_deref(),
        tank_amount: held_amount,
    };
    let step = fluid_step(kind, facts);
    match step {
        FluidStep::Skip(_) => return FluidCell::Skipped,
        FluidStep::Wait(wait) => return FluidCell::Wait(wait),
        FluidStep::PumpIn | FluidStep::Place => {}
    }
    if energy_of(nbt) < fluid_cost() {
        return FluidCell::NoPower;
    }
    let (fluid, amount) = tank_after(step, held_fluid.as_deref(), held_amount);
    let written = match step {
        FluidStep::PumpIn => {
            // The pumped fluid's id is the *source* at this cell, not what the tank
            // held before (which is empty on the first bucket).
            let Some(id) = source else {
                return FluidCell::Skipped;
            };
            set_tank(nbt, Some(id), amount);
            // The jar's `FluidTools.pickupFluidBlock` leaves the source cell as air.
            host.block_state_id("minecraft:air")
        }
        FluidStep::Place => {
            // The fluid to write is what the tank held *before* the spend: on the
            // last bucket `tank_after` clears the id because the tank is now empty.
            let Some(id) = held_fluid.as_deref() else {
                return FluidCell::Wait(FluidWait::NoLiquid);
            };
            set_tank(nbt, fluid, amount);
            host.block_state_id(id)
        }
        FluidStep::Skip(_) | FluidStep::Wait(_) => unreachable!("handled above"),
    };
    let Some(state) = written else {
        return FluidCell::Skipped;
    };
    let flags = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS;
    if !level.set_block(host, at, state, flags).unwrap_or(false) {
        // The write was refused: put the tank and the FE back, as the quarry does.
        set_tank(nbt, held_fluid.as_deref(), held_amount);
        return FluidCell::Skipped;
    }
    // `pumpBlock`/`placeLiquidBlock` charge `builderRfPerLiquid` directly: the jar applies no
    // hardness or infusion multiplier there (getInfusedFactor has no call site in them).
    let _ = spend_cost(nbt, spent, fluid_cost());
    if step == FluidStep::PumpIn {
        FluidCell::Pumped
    } else {
        FluidCell::Placed
    }
}

/// Whether the card's void list covers the block at this cell: its material by its own id, or,
/// with the card's `tagMatching` on, a member of that material's block tag
/// (`ShapeCardItem.getVoidedBlocks`).
fn is_voided(host: &dyn Host, card: &Card, block: BlockKey, id: &str) -> bool {
    if let Some(material) = runtime::material_of(id)
        && card.voiding.contains(material)
    {
        return true;
    }
    if !card.tag_matching {
        return false;
    }
    runtime::VOID_MATERIALS.iter().any(|material| {
        card.voiding.contains(material)
            && host
                .block_in_tag(block, runtime::tag_of(material))
                .unwrap_or(false)
    })
}

/// Rolls the block's drops at `at` — silk touch, fortune III or plain, with the jar's super
/// harvesting tool — and puts them into the container above the Builder, else below it.
/// Returns whether they all fit; nothing is taken out of the world here.
fn insert_drops(
    host: &mut dyn ServerHost,
    level: LevelRef,
    builder: [i32; 3],
    at: [i32; 3],
    quarry: Quarry,
) -> bool {
    let tool = quarry_tool(host, quarry);
    let Ok(Some(drops)) = level.block_drops(host, at, tool.as_ref(), None) else {
        return false;
    };
    for stack in &drops {
        let resource = ItemResource::of(stack);
        let mut left = stack.count();
        for offset in [1, -1] {
            if left == 0 {
                break;
            }
            let container = [builder[0], builder[1] + offset, builder[2]];
            if !level.is_loaded(host, container) {
                continue;
            }
            let Some(handler) = level.capability(host, &ITEMS, container, None) else {
                continue;
            };
            let went = host
                .transaction(|host, tx| {
                    Ok::<u32, ()>(handler.insert_any(host, tx, &resource, left))
                })
                .unwrap_or(0);
            left = left.saturating_sub(went);
        }
        if left > 0 {
            return false;
        }
    }
    true
}

/// The stack a quarry harvests with: a netherite pickaxe (`SuperHarvestingTool` is
/// `Tiers.NETHERITE` over `mineable/pickaxe`) carrying silk touch when the card asks for it and
/// fortune III when it asks for that (`getHarvesterTool`).
fn quarry_tool(host: &mut dyn ServerHost, quarry: Quarry) -> Option<ItemStack> {
    let key = host.item_key(&Identifier::parse_namespaced(QUARRY_TOOL)?)?;
    let mut stack = ItemStack::of(key);
    let mut levels = Compound::new();
    if quarry.silk {
        levels.insert(key!("minecraft:silk_touch"), Tag::Int(1));
    }
    if quarry.fortune {
        levels.insert(
            key!("minecraft:fortune"),
            Tag::Int(i32::try_from(FORTUNE_LEVEL).unwrap_or(1)),
        );
    }
    if levels.is_empty() {
        return Some(stack);
    }
    let mut patch = Compound::new();
    patch.insert(key!("minecraft:enchantments"), Tag::Compound(levels));
    stack.set_components(patch).ok()?;
    Some(stack)
}

/// `clearOrDirtBlock`: the block's break sound, then air when the card is clearing or the
/// Builder's replacement block (`Block.UPDATE_CLIENTS`, as upstream writes it — no neighbour
/// update).
fn clear_or_replace(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    state: BlockState,
    clearing: bool,
    replace: &str,
) -> bool {
    if let Some(sound) = host.block_states().sound(state) {
        level.play_sound(
            host,
            sound.break_sound.as_ref(),
            [
                f64::from(pos[0]) + 0.5,
                f64::from(pos[1]) + 0.5,
                f64::from(pos[2]) + 0.5,
            ],
            SoundSource::Blocks,
            sound.volume,
            sound.pitch,
        );
    }
    let id = if clearing { "minecraft:air" } else { replace };
    let Some(block) = host.block_key(id) else {
        return false;
    };
    let Some(target) = host.block_state_default(block) else {
        return false;
    };
    level
        .set_block(host, pos, target, BlockUpdateFlags::CLIENTS)
        .unwrap_or(false)
}

/// What identifies the card a pass belongs to: its shape, solidity, size,
/// offset and turn, plus what changes a quarry's work (its type, its void list and the
/// Builder's replacement block), so re-writing any of them starts a new pass.
fn fingerprint(card: Card, replace: &str) -> String {
    let [dx, dy, dz] = card.dimension;
    let [ox, oy, oz] = card.offset;
    format!(
        "{}-{}-{dx}x{dy}x{dz}-{ox},{oy},{oz}-{}{}-{}-{}-{}-{replace}",
        card.shape.id(),
        card.solid,
        card.modifier.rotation.id(),
        if card.modifier.flip_y { "-flip" } else { "" },
        card.kind.suffix(),
        card.voiding.names(),
        card.tag_matching
    )
}

/// Whether `pos` can take a block: `BlockState.canBeReplaced()` (air, grass,
/// water, snow layers), as the jar's `isEmptyOrReplacable`.
fn is_replaceable(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    level
        .block_state(host, pos)
        .is_some_and(|state| host.block_states().replaceable(state).unwrap_or(false))
}

/// What one placement did.
enum Placed {
    /// A block went in.
    Yes,
    /// Nothing placeable is in reach: the Builder waits here.
    NoMaterial,
    /// A block was in reach but the cell took it not.
    Rejected,
    /// The buffer cannot pay for this cell: no block was taken.
    NoPower,
}

/// Places one block into `at`, taking it from the container above the Builder
/// or, failing that, below it (upstream's `createTakeableItem` order). A shaped cell costs
/// `builderRfPerOperation`, charged only after the block was actually written.
fn place(
    host: &mut dyn ServerHost,
    level: LevelRef,
    builder: [i32; 3],
    at: [i32; 3],
    nbt: &mut Compound,
    spent: &mut u64,
    factor: f32,
) -> Placed {
    let Some(Material {
        handler,
        index,
        resource,
        block,
    }) = find_material(host, level, builder)
    else {
        return Placed::NoMaterial;
    };
    let Some(state) = host.block_state_default(block) else {
        return Placed::Rejected;
    };
    // The jar's `buildBlock` consumes RF after placing; wait before taking a block if the
    // buffer cannot pay, so an unpowered Builder never hands out material for free.
    if energy_of(nbt) < adjusted_cost(cell_cost(CellCharge::Build), factor) {
        return Placed::NoPower;
    }
    let taken = host
        .transaction(|host, tx| Ok::<u32, ()>(handler.extract(host, tx, index, &resource, 1)))
        .unwrap_or(0);
    if taken != 1 {
        return Placed::NoMaterial;
    }
    // A player-turn write first: a block's own `setPlacedBy` (a bed's head, a door's
    // top) runs only in a player's turn, so the Builder asks the game through a fake
    // actor and falls back to the direct write only when the game refuses.
    match fake_place(host, level, builder, at, state) {
        runtime::PlaceResult::Placed => {
            let _ = spend(nbt, spent, cell_cost(CellCharge::Build), factor);
            return Placed::Yes;
        }
        runtime::PlaceResult::Lost => {
            let _ = host.transaction(|host, tx| {
                Ok::<u32, ()>(handler.insert(host, tx, index, &resource, 1))
            });
            return Placed::Rejected;
        }
        runtime::PlaceResult::Fallback => {}
    }
    let flags = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS;
    if !level.set_block(host, at, state, flags).unwrap_or(false) {
        // Put the block back rather than lose it, as upstream's
        // `takeAndReplace` does.
        let _ = host
            .transaction(|host, tx| Ok::<u32, ()>(handler.insert(host, tx, index, &resource, 1)));
        return Placed::Rejected;
    }
    // The fallback path: the fake placement above took nothing, so the default
    // state is written directly and the block's place sound is played here
    // (upstream's fake-player `BlockItem.place` plays it itself).
    if let Some(sound) = host.block_states().sound(state) {
        level.play_sound(
            host,
            sound.place.as_ref(),
            [
                f64::from(at[0]) + 0.5,
                f64::from(at[1]) + 0.5,
                f64::from(at[2]) + 0.5,
            ],
            SoundSource::Blocks,
            sound.volume,
            sound.pitch,
        );
    }
    let _ = spend(nbt, spent, cell_cost(CellCharge::Build), factor);
    Placed::Yes
}

/// One block write in a player's turn through a fake actor (`ServerHost::fake_player` +
/// `PlayerRef::place_block`): the pin's `level.set_block` with a placement's flags, then
/// the block's own `setPlacedBy` with the actor as the placer, so a block whose
/// placement writes a companion cell gets it (a bed's head, a door's top). The state is
/// the block's default; the companion goes where that state's own facing names.
fn fake_place(
    host: &mut dyn ServerHost,
    level: LevelRef,
    builder: [i32; 3],
    at: [i32; 3],
    state: BlockState,
) -> runtime::PlaceResult {
    let uuid = runtime::fake_actor_uuid(builder);
    let Some(fake) = host.fake_player(level, uuid, runtime::FAKE_ACTOR_NAME) else {
        return runtime::PlaceResult::Fallback;
    };
    let answer = match fake.place_block(&mut *host, level, at, state, true) {
        Ok(()) => runtime::PlayerPlace::Written,
        Err(PlayerWorldRefusal::Unchanged) => runtime::PlayerPlace::Unchanged,
        Err(_) => runtime::PlayerPlace::Refused,
    };
    let _ = fake.remove_fake(&mut *host);
    runtime::place_result(answer)
}

/// A block the Builder can place, with the handler it comes from.
struct Material {
    handler: Capability<dyn ResourceHandler<ItemResource>>,
    index: usize,
    resource: ItemResource,
    block: BlockKey,
}

/// The first block item in the container above the Builder, else in the one
/// below it: the jar's `createTakeableItem(Direction.UP)` then `DOWN`.
fn find_material(
    host: &mut dyn ServerHost,
    level: LevelRef,
    builder: [i32; 3],
) -> Option<Material> {
    for offset in [1, -1] {
        let at = [builder[0], builder[1] + offset, builder[2]];
        if !level.is_loaded(host, at) {
            continue;
        }
        let Some(handler) = level.capability(host, &ITEMS, at, None) else {
            continue;
        };
        let size = handler.size(host);
        for index in 0..size {
            let Some(resource) = handler.resource(host, index) else {
                continue;
            };
            let Some(block) = host.item_block(resource.item()) else {
                continue;
            };
            return Some(Material {
                handler,
                index,
                resource,
                block,
            });
        }
    }
    None
}

// ---------------------------------------------------------------------------
// The player's right click on a Builder
// ---------------------------------------------------------------------------

/// Right click: a card in hand goes into the card slot, an empty hand reads the
/// Builder out, and a sneaking empty hand takes the card back. Any other stack
/// is left alone, so a block can still be placed against the Builder.
pub(crate) fn on_right_click_block(
    host: HostSide<'_>,
    event: &mut RightClickBlockEvent<'_>,
) -> Flow {
    let click = event.click;
    if click.hand != Hand::Main {
        return Flow::Continue;
    }
    let HostSide::Server(server) = host else {
        return Flow::Continue;
    };
    if !is_builder(&*server, click.pos) {
        return Flow::Continue;
    }
    let stack = click.stack.cloned();
    let card_held = stack
        .as_ref()
        .is_some_and(|stack| stack.item().id(&*server) == CARD_ITEM);
    if !card_held && stack.is_some() {
        return Flow::Continue;
    }
    if card_held {
        install(server, click.pos, click.player, stack);
    } else {
        let sneaking = server
            .player(click.player)
            .and_then(|player| player.is_secondary_use_active(&*server))
            .unwrap_or(false);
        if sneaking {
            take_card(server, click.pos, click.player);
        } else {
            let line = status_at(&*server, click.pos);
            action_bar(server, click.player, &line);
        }
    }
    *event.cancellation_result = InteractionResult::Success;
    Flow::Cancel
}

/// The block at `pos` is a Builder.
fn is_builder(host: &dyn Host, pos: [i32; 3]) -> bool {
    host.level(host.dimension())
        .and_then(|level| level.block(host, pos))
        == Some(block_key())
}

/// Puts the held card into the Builder's card slot (only into an empty one) and
/// takes it from the player's hand.
fn install(host: &mut dyn ServerHost, pos: [i32; 3], uuid: u128, stack: Option<ItemStack>) {
    let Some(stack) = stack else {
        return;
    };
    let Some(entity) = entity_at(host, pos) else {
        return;
    };
    let mut data = entity.data(&*host).unwrap_or_default();
    // The slot holds one card, as upstream's does; clicking with another swaps them and the old
    // one goes back to the player rather than vanishing.
    if let Some(old) = saved_card(&data) {
        let Some(old_stack) = card_stack(&*host, &old) else {
            return;
        };
        let returned = host
            .player(uuid)
            .is_some_and(|player| player.give_stack(host, old_stack).is_ok());
        if !returned {
            action_bar(
                host,
                uuid,
                "Builder: the card in it could not be given back",
            );
            return;
        }
    }
    let Some(item) = stack.item().id(&*host).into() else {
        return;
    };
    let payload = CardData::read(&stack);
    write_saved_card(&mut data, Some((&item, &payload)));
    // Outside a transaction: a `replace_data` inside one is rolled back with it at this pin
    // (measured on `integratedcrafting`, 2026-11-19), which is why the card is written here and the
    // hand is charged after it.
    if entity.replace_data(host, data).is_err() {
        action_bar(host, uuid, "Builder: the card could not be put in");
        return;
    }
    let _ = entity.set_changed(host);
    take_from_hand(host, uuid, &stack, 1);
    // The container slot follows on the next tick (`sync_card`); the action bar is right now.
    let line = status_at(host, pos);
    action_bar(host, uuid, &line);
}

/// Takes the card out of the Builder into the player's inventory.
fn take_card(host: &mut dyn ServerHost, pos: [i32; 3], uuid: u128) {
    let Some(entity) = entity_at(host, pos) else {
        return;
    };
    let mut data = entity.data(&*host).unwrap_or_default();
    let Some(card) = saved_card(&data) else {
        action_bar(host, uuid, "Builder: no card to take");
        return;
    };
    let Some(stack) = card_stack(&*host, &card) else {
        action_bar(host, uuid, "Builder: the card could not be read");
        return;
    };
    write_saved_card(&mut data, None);
    if entity.replace_data(host, data.clone()).is_err() {
        return;
    }
    let given = match host.player(uuid) {
        Some(player) => player.give_stack(host, stack).is_ok(),
        None => false,
    };
    if !given {
        // The card stays in the Builder rather than vanishing.
        write_saved_card(&mut data, Some((&card.0, &card.1)));
        let _ = entity.replace_data(host, data);
        action_bar(host, uuid, "Builder: the card could not be given back");
        return;
    }
    let _ = entity.set_changed(host);
    // The card is out: the pass it was driving goes with it.
    let mut cleared = Compound::new();
    State::default().write(&mut cleared);
    let _ = entity.merge_data(host, cleared);
    action_bar(host, uuid, "Builder: card taken");
}

/// The client's copy of a Builder's progress: the update tag the HUD reads.
/// No card means no tag, so nothing is drawn for an idle machine.
fn hud_update_tag(nbt: &Compound) -> Option<Compound> {
    let state = State::read(nbt);
    let cells = state.cells?;
    let mut tag = Compound::new();
    tag.insert(
        key!(K_HUD_CELLS),
        Tag::Int(i32::try_from(cells.cells).unwrap_or(i32::MAX)),
    );
    tag.insert(
        key!(K_HUD_PLACED),
        Tag::Int(i32::try_from(state.progress.placed).unwrap_or(i32::MAX)),
    );
    tag.insert(
        key!(K_HUD_SKIPPED),
        Tag::Int(i32::try_from(state.progress.skipped).unwrap_or(i32::MAX)),
    );
    tag.insert(key!(K_HUD_DONE), Tag::Byte(i8::from(state.done)));
    Some(tag)
}

/// One HUD layer, added at client startup (`RegisterGuiLayersEvent`). `AboveAll`
/// puts the progress bar over the hotbar, as the jar's progress HUD does.
pub(crate) fn on_register_gui_layers(event: &mut RegisterGuiLayersEvent<'_>) {
    event.layers.push(GuiLayer {
        id: runtime::HUD_LAYER.to_owned(),
        placement: GuiLayerPlacement::AboveAll,
    });
}

/// Draw the progress bar for the Builder under the crosshair, from the client's
/// own copy of that Builder's saved progress. Upstream's `IHudSupport` shows the
/// machine's readout while you work on it; this package has no GUI, so the same
/// numbers are painted on a stamped HUD layer with `native_fill`/`native_text`.
pub(crate) fn on_gui_layer_draw(host: &dyn ClientHost, event: &mut GuiLayerDrawEvent<'_>) {
    if event.layer != runtime::HUD_LAYER {
        return;
    }
    let Some(CrosshairTarget::Block { pos, .. }) = host.crosshair_target() else {
        return;
    };
    let pos = [pos.x, pos.y, pos.z];
    let Some(player) = host.local_player() else {
        return;
    };
    let Some(level) = player.level(host) else {
        return;
    };
    let Some(entity) = host.block_entity(level, pos) else {
        return;
    };
    let Some(data) = entity.data(host) else {
        return;
    };
    let number = |key: &str| match data.get(&key!(key)) {
        Some(Tag::Int(value)) => Some((*value).max(0) as u64),
        Some(Tag::Long(value)) => u64::try_from(*value).ok(),
        _ => None,
    };
    let Some(cells) = number(K_HUD_CELLS) else {
        return;
    };
    let progress = runtime::HudProgress {
        cells,
        placed: number(K_HUD_PLACED).unwrap_or(0),
        skipped: number(K_HUD_SKIPPED).unwrap_or(0),
        done: matches!(data.get(&key!(K_HUD_DONE)), Some(Tag::Byte(1))),
    };
    let segments = runtime::hud_segments(cells);
    if segments == 0 {
        return;
    }
    let [x, y, w, h] = runtime::HUD_BAR;
    let seg = w / segments as f32;
    for index in 0..segments {
        event.draw.fill(
            [x + index as f32 * seg, y, seg - 1.0, h],
            runtime::hud_colour(index, cells, progress.placed),
        );
    }
    event.draw.text(
        &runtime::hud_line(&progress),
        [x, y - 12.0],
        0xFF_FFFFFF,
        true,
    );
}

/// Submit the in-world hilight boxes for the Builder under the crosshair, at
/// the stage the jar's `BuilderRenderer` draws (after translucent blocks).
/// The boxes are world-space lines with depth disabled, as in
/// `ports/moreoverlays`, so they stay visible through the arena; they come from
/// the same synced progress the HUD and `/status` print, and vanish as soon as
/// no Builder is targeted.
pub(crate) fn on_render_level_stage(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    if event.stage != RenderLevelStage::AfterTranslucentBlocks {
        return;
    }
    let Some(player) = host.local_player() else {
        return;
    };
    let Some(level) = player.level(host) else {
        return;
    };
    // The render-view host has no crosshair, so find the synced Builder near
    // the camera directly: the player stands beside the machine they work on,
    // and the update tag is the same progress the HUD and `/status` print.
    let camera = event.view.camera;
    let cx = camera[0].floor() as i32;
    let cy = camera[1].floor() as i32;
    let cz = camera[2].floor() as i32;
    // Several rigs can be loaded at once; the one the player works on is the
    // nearest to the camera, so pick that rather than the first in scan order.
    let mut target: Option<(f64, [i32; 3], u64, u64)> = None;
    for dx in -4..=4 {
        for dz in -4..=4 {
            for dy in -3..=1 {
                let pos = [cx + dx, cy + dy, cz + dz];
                let Some(entity) = host.block_entity(level, pos) else {
                    continue;
                };
                let Some(data) = entity.data(host) else {
                    continue;
                };
                let number = |key: &str| match data.get(&key!(key)) {
                    Some(Tag::Int(value)) => Some((*value).max(0) as u64),
                    Some(Tag::Long(value)) => u64::try_from(*value).ok(),
                    _ => None,
                };
                if let Some(cells) = number(K_HUD_CELLS).filter(|&n| n > 0) {
                    let distance = (camera[0] - pos[0] as f64).powi(2)
                        + (camera[1] - pos[1] as f64).powi(2)
                        + (camera[2] - pos[2] as f64).powi(2);
                    if target.as_ref().is_none_or(|best| distance < best.0) {
                        target = Some((distance, pos, cells, number(K_HUD_PLACED).unwrap_or(0)));
                    }
                }
            }
        }
    }
    let Some((_, pos, cells, placed)) = target else {
        return;
    };
    let count = runtime::hilight_box_count(cells, placed);
    if count == 0 {
        return;
    }
    let anchor = [pos[0] as f64, pos[1] as f64, pos[2] as f64];
    let mut lines = Vec::with_capacity(count * 4);
    for index in 0..count {
        let edges = runtime::hilight_box_edges(index, anchor);
        for pair in edges.as_chunks::<2>().0 {
            lines.push(WorldLine::new(
                pair[0],
                pair[1],
                runtime::HILIGHT_ARGB,
                2.0,
                WorldDepth::ThroughWalls,
            ));
        }
    }
    // A refused batch changes nothing; every coordinate here is finite and the
    // count is bounded, so this cannot overflow the view's line capacity.
    let _ = event.draw.lines(&lines);
}

/// The mod block entity at `pos`, when one stands there.
fn entity_at(host: &dyn Host, pos: [i32; 3]) -> Option<BlockEntityRef> {
    let level = host.level(host.dimension())?;
    host.block_entity(level, pos)
}

/// Answers in the acting player's action bar.
fn action_bar(host: &mut dyn ServerHost, uuid: u128, line: &str) {
    if let Some(player) = host.player(uuid) {
        let _ = player.action_bar(host, Text::literal(line));
    }
}

/// Takes `taken` items off the acting player's held stack.
fn take_from_hand(host: &mut dyn ServerHost, uuid: u128, held: &ItemStack, taken: u32) {
    let Some(player) = host.player(uuid) else {
        return;
    };
    let Some(slot) = player.selected_slot(host) else {
        return;
    };
    let remainder = if held.count() > taken {
        let mut rest = held.clone();
        let _ = rest.set_count(held.count() - taken);
        Some(rest)
    } else {
        None
    };
    let _ = player.set_inventory_slot(host, u32::try_from(slot).unwrap_or(u32::MAX), remainder);
}

// ---------------------------------------------------------------------------
// The card's item Part: authoring a shape by its two corners
// ---------------------------------------------------------------------------

/// The card item's Part: sneak-right-click a Builder, then click two corners,
/// as upstream's `ShapeCardItem.useOn` does.
struct ShapeCardItem;

#[mod_api::horizon_part]
impl ItemPart for ShapeCardItem {
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(server) = host else {
            // The server answers; the client's own answer would only swing.
            return None;
        };
        authorize(server, event).then_some(InteractionResult::Success)
    }

    /// A card in hand used in the air (or on a block that let the click through)
    /// opens the card screen on the client; the server has no screen.
    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        on_card_use_item(host, event)
    }
}

/// The Builder block's item Part: its placed block keeps the item's infused level.
struct BuilderItem;

#[mod_api::horizon_part]
impl ItemPart for BuilderItem {
    /// A placed Builder is seeded with the item's infused level
    /// (`DefaultInfusable.applyImplicitComponents` → `DefaultInfusable.load`), so an item
    /// infused by an infuser (or a command) keeps its cost and speed factor in the block.
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        let level = infused_level(event.stack);
        if level == 0 {
            return;
        }
        let Some(level_ref) = host.level(host.dimension()) else {
            return;
        };
        let Some(entity) = host.block_entity(level_ref, event.pos) else {
            return;
        };
        let Some(mut data) = entity.data(&*host) else {
            return;
        };
        data.insert(key!(K_INFUSED), Tag::Int(level));
        let _ = entity.replace_data(&mut *host, data);
    }
}

/// The `rftoolsbase:infused` component (the sibling port's form of `mcjtylib:infusable`), 0
/// when the stack has none, clamped to the jar's cap.
fn infused_level(stack: &ItemStack) -> i32 {
    match stack
        .components()
        .and_then(|patch| patch.as_nbt().get(&"rftoolsbase:infused".into()))
    {
        Some(Tag::Int(level)) => (*level).clamp(0, runtime::MAX_INFUSE),
        _ => 0,
    }
}

/// The corner-selection step of a card's right click on a block. Returns
/// whether the click was used.
fn authorize(host: &mut dyn ServerHost, event: &UseOnEvent<'_>) -> bool {
    if event.hand != Hand::Main {
        return false;
    }
    let Some(player) = host.player(event.player) else {
        return false;
    };
    let Some(level) = host.level(host.dimension()) else {
        return false;
    };
    let dimension = level.dimension_id().to_owned();
    let Some(mut data) = held_card(host, &player) else {
        return false;
    };
    let pos = event.pos;
    let mut message = None;
    match data.selection.mode {
        0 => {
            let sneaking = player.is_secondary_use_active(&*host).unwrap_or(false);
            if sneaking && is_builder(&*host, pos) {
                data.selection.mode = 1;
                data.selection.target = Some((dimension, pos));
                data.selection.corner1 = None;
                message = Some("Now select the first corner");
            } else if sneaking {
                message = Some("You can only do this on a builder!");
            } else {
                // A plain click on a block is the card's own use: used, silent,
                // as upstream's `return InteractionResult.SUCCESS`.
                return true;
            }
        }
        1 | 2 => match selection_guard(&data.selection, &dimension, pos) {
            Guard::NoBuilder => message = Some("There is no Builder selected!"),
            Guard::OtherDimension => message = Some("The Builder is in another dimension!"),
            Guard::Cleared => {
                data.selection = Selection::default();
                message = Some("Cleared area selection mode!");
            }
            Guard::Ok => {
                if data.selection.mode == 1 {
                    data.selection.corner1 = Some(pos);
                    data.selection.mode = 2;
                    message = Some("Now select the second corner");
                } else if let Some(corner1) = data.selection.corner1 {
                    if let Some((_, builder)) = data.selection.target {
                        data.card = from_corners(corner1, pos, builder);
                        data.selection = Selection::default();
                        message = Some("New settings copied to the shape card!");
                    } else {
                        data.selection = Selection::default();
                        message = Some("Cleared area selection mode!");
                    }
                }
            }
        },
        _ => {}
    }
    let written = write_held_card(host, &player, &data);
    if let Some(message) = message
        && written
    {
        action_bar(host, event.player, message);
    }
    true
}

/// What the corner-selection guards say about a click.
enum Guard {
    /// The card is bound to a Builder and this click picks a corner.
    Ok,
    /// The card names no Builder.
    NoBuilder,
    /// The Builder is in another dimension.
    OtherDimension,
    /// The click was the bound Builder itself: the selection is dropped.
    Cleared,
}

/// The two guards upstream asks before a corner is taken.
fn selection_guard(selection: &Selection, dimension: &str, pos: [i32; 3]) -> Guard {
    let Some((target_dimension, builder)) = &selection.target else {
        return Guard::NoBuilder;
    };
    if target_dimension != dimension {
        return Guard::OtherDimension;
    }
    if *builder == pos {
        return Guard::Cleared;
    }
    Guard::Ok
}

/// The card a two-corner click produces: the box the corners span, centred
/// between them and offset from the Builder, solid
/// (`ShapeCardItem.useOn`'s arithmetic).
fn from_corners(corner1: [i32; 3], corner2: [i32; 3], builder: [i32; 3]) -> Card {
    let mut dimension = [0; 3];
    let mut offset = [0; 3];
    for axis in 0..3 {
        // `(int) Math.ceil((c1 + pos) / 2.0f)`
        let centre = (f32::from(i16::try_from(corner1[axis] + corner2[axis]).unwrap_or(0)) / 2.0)
            .ceil() as i32;
        dimension[axis] = (corner1[axis] - corner2[axis]).abs() + 1;
        offset[axis] = centre - builder[axis];
    }
    Card {
        shape: Shape::Box,
        solid: true,
        dimension,
        offset,
        modifier: runtime::Modifier::default(),
        ..Card::default()
    }
}

/// The card the acting player holds, if the held stack is a card.
fn held_card(host: &dyn ServerHost, player: &PlayerRef) -> Option<CardData> {
    let slot = player.selected_slot(host)?;
    let held = player
        .inventory_slots(host)?
        .into_iter()
        .find(|(at, _)| *at == u32::try_from(slot).unwrap_or(u32::MAX))?
        .1;
    if held.item().id(host) != CARD_ITEM {
        return None;
    }
    Some(CardData::read(&held))
}

/// Writes the card back into the acting player's held slot.
fn write_held_card(host: &mut dyn ServerHost, player: &PlayerRef, data: &CardData) -> bool {
    let Some(slot) = player.selected_slot(host) else {
        return false;
    };
    let slot = u32::try_from(slot).unwrap_or(u32::MAX);
    let Some(held) = player
        .inventory_slots(host)
        .and_then(|slots| slots.into_iter().find(|(at, _)| *at == slot))
        .map(|(_, stack)| stack)
    else {
        return false;
    };
    let mut held = held;
    if !data.write(&mut held) {
        return false;
    }
    player.set_inventory_slot(host, slot, Some(held)).is_ok()
}

// ---------------------------------------------------------------------------
// The readout commands
// ---------------------------------------------------------------------------

/// `/rftoolsbuilder status|shape|offset|reset` (`register_commands`).
pub(crate) fn on_register_commands(event: &mut RegisterCommandsEvent<'_>) {
    event
        .commands
        .push(Command::new("rftoolsbuilder status <pos:block_pos>"));
    event
        .commands
        .push(Command::new("rftoolsbuilder forced <pos:block_pos>"));
    // The Builder's fluid tank: the pump/liquid cards' exact millibuckets, read back in game.
    event
        .commands
        .push(Command::new("rftoolsbuilder fluid <pos:block_pos>"));

    // The energy readout and the charger (a harness addition, as `/status` is: with no GUI
    // and no cable in this package, a player otherwise cannot fill the buffer).
    // Administrative, at gamemaster level like `/replace` below: `charge` conjures FE
    // into any Builder, so neither usage is offered to a level-0 player at all, and
    // the handlers refuse again server-side.
    event.commands.push(
        Command::op("rftoolsbuilder energy <pos:block_pos>", LEVEL_GAMEMASTERS)
            .denied_message(CHARGE_DENIED),
    );
    event.commands.push(
        Command::op(
            "rftoolsbuilder charge <pos:block_pos> <amount:integer>",
            LEVEL_GAMEMASTERS,
        )
        .denied_message(CHARGE_DENIED),
    );
    // The Builder menu (`GuiBuilder`): opening it is the player's own surface,
    // so only a player source can run it (`write_gui` refuses the console).
    event
        .commands
        .push(Command::new("rftoolsbuilder gui <pos:block_pos>"));
    event.commands.push(Command::new(
        "rftoolsbuilder shape <shape:word> <dx:integer> <dy:integer> <dz:integer>",
    ));
    event.commands.push(Command::new(
        "rftoolsbuilder shape <shape:word> <dx:integer> <dy:integer> <dz:integer> <solid:word>",
    ));
    event.commands.push(Command::new(
        "rftoolsbuilder offset <x:integer> <y:integer> <z:integer>",
    ));
    event.commands.push(Command::new("rftoolsbuilder reset"));
    event
        .commands
        .push(Command::new("rftoolsbuilder type <type:word>"));
    // The composer and the scanner. A composition card is authored from child
    // cards; a scan card stores a world volume relative to the position scanned.
    event
        .commands
        .push(Command::new("rftoolsbuilder compose clear"));
    event.commands.push(Command::new(
        "rftoolsbuilder compose <shape:word> <dx:integer> <dy:integer> <dz:integer> \
         <ox:integer> <oy:integer> <oz:integer> [op:word]",
    ));
    event.commands.push(Command::new(
        "rftoolsbuilder scan <pos:block_pos> <dx:integer> <dy:integer> <dz:integer>",
    ));
    event
        .commands
        .push(Command::new("rftoolsbuilder void <material:word>"));
    event
        .commands
        .push(Command::new("rftoolsbuilder tagmatching <mode:word>"));
    event.commands.push(Command::new(
        "rftoolsbuilder filter <value:resource:minecraft:block> <mode:word>",
    ));
    // The resource argument cannot spell "none" (it must name a block), so clearing the filter
    // is its own usage. `word` is not usable for a value: brigadier's word parser rejects `:`.
    event
        .commands
        .push(Command::new("rftoolsbuilder filter none"));
    event.commands.push(
        Command::op(
            "rftoolsbuilder replace <pos:block_pos> <block:resource:minecraft:block>",
            LEVEL_GAMEMASTERS,
        )
        .denied_message(REPLACE_DENIED),
    );

    // The movers. The jar selects nodes/vehicles by name in a GUI; this package
    // names them by block position (a recorded simplification).
    event.commands.push(Command::new(
        "rftoolsbuilder move <controller:block_pos> <source:block_pos> <dest:block_pos>",
    ));
    event.commands.push(Command::new(
        "rftoolsbuilder movercard <pos:block_pos> <mode:word>",
    ));
    // The vehicle the card carries (the jar's VehicleBuilder GUI stores it):
    // cell offsets relative to the mover, in triples.
    event.commands.push(Command::new(
        "rftoolsbuilder movervehicle <pos:block_pos> <cells:text>",
    ));
    event
        .commands
        .push(Command::new("rftoolsbuilder moverstatus <pos:block_pos>"));
    // The three FE chargers conjure into a remote buffer at caller-chosen
    // coordinates, like `/charge` above: administrative, at gamemaster level,
    // and refused again in their handlers.
    event.commands.push(
        Command::op(
            "rftoolsbuilder movercharge <pos:block_pos> <amount:integer>",
            LEVEL_GAMEMASTERS,
        )
        .denied_message(CHARGE_DENIED),
    );

    // The shields. The jar composes a volume by scanning template blocks in a
    // GUI; this package writes the centre and radius from a command.
    event.commands.push(Command::new(
        "rftoolsbuilder shield <pos:block_pos> <action:word> <center:block_pos> <radius:integer>",
    ));
    event.commands.push(Command::new(
        "rftoolsbuilder shieldmode <pos:block_pos> <mode:word>",
    ));
    event.commands.push(
        Command::op(
            "rftoolsbuilder shieldcharge <pos:block_pos> <amount:integer>",
            LEVEL_GAMEMASTERS,
        )
        .denied_message(CHARGE_DENIED),
    );
    event
        .commands
        .push(Command::new("rftoolsbuilder shieldstatus <pos:block_pos>"));

    // The space chamber. The jar selects the source/destination nodes in a GUI;
    // this package names them as block positions (a recorded simplification).
    event.commands.push(Command::new(
        "rftoolsbuilder chamber <controller:block_pos> <source:block_pos> <dest:block_pos> <mode:word>",
    ));
    event.commands.push(
        Command::op(
            "rftoolsbuilder chambercharge <pos:block_pos> <amount:integer>",
            LEVEL_GAMEMASTERS,
        )
        .denied_message(CHARGE_DENIED),
    );
    event
        .commands
        .push(Command::new("rftoolsbuilder chamberstatus <pos:block_pos>"));
    // The chamber's entity mode (the jar's Builder flag `entityMode`, default off):
    // the pass runs from the controller, so the flag is saved there.
    event.commands.push(Command::new(
        "rftoolsbuilder chamberentity <pos:block_pos> [mode:word]",
    ));
    // The chamber's support mode (the jar's Builder flag `supportMode`, default
    // off): the pass runs from the controller, so the flag is saved there.
    event.commands.push(Command::new(
        "rftoolsbuilder chambersupport <pos:block_pos> [mode:word]",
    ));

    // The scanner module (slice 18). The jar loads its slots by hand and its
    // GUI buttons; this package names the slot operations by command, as the
    // mover/chamber selections are named (recorded simplification).
    event.commands.push(Command::new(
        "rftoolsbuilder scanner <pos:block_pos> <mode:word>",
    ));
    event
        .commands
        .push(Command::new("rftoolsbuilder scannerstatus <pos:block_pos>"));
    event.commands.push(Command::new(
        "rftoolsbuilder composer <pos:block_pos> <mode:word> [slot:integer]",
    ));
    event.commands.push(Command::new(
        "rftoolsbuilder composerop <pos:block_pos> <slot:integer> <op:word> <rot:word> <flip:word>",
    ));
    // The ghost slots (`SLOT_GHOSTS`): a block resource names the material,
    // as `replace` does (`word` rejects `:`); `none` clears the slot.
    event.commands.push(Command::new(
        "rftoolsbuilder composerghost <pos:block_pos> <slot:integer> <block:resource:minecraft:block>",
    ));
    event.commands.push(Command::new(
        "rftoolsbuilder composerghost <pos:block_pos> <slot:integer> none",
    ));
    event.commands.push(Command::new(
        "rftoolsbuilder composerstatus <pos:block_pos>",
    ));
    event.commands.push(Command::new(
        "rftoolsbuilder projector <pos:block_pos> <mode:word>",
    ));
    event.commands.push(Command::new(
        "rftoolsbuilder projectoradjust <pos:block_pos> <what:word> <value:integer>",
    ));
    event.commands.push(Command::new(
        "rftoolsbuilder projectorstatus <pos:block_pos>",
    ));
    // The MapColor readout: a block state's map colour id, its decoded RGBA
    // and the jar's clamped plane tint. `text` (greedy) keeps the state's
    // colons and properties parseable without quoting.
    event
        .commands
        .push(Command::new("rftoolsbuilder rgb <state:text>"));
}

/// The permission level of a command's source: a player's level, or `None` for
/// the console (which has no player). The administrative commands (`replace`,
/// `charge`, `energy`, `movercharge`, `shieldcharge`, `chambercharge`) gate on
/// it in their handlers as well as at registration.
fn source_permission(host: &dyn ServerHost, event: &RunModCommandEvent<'_>) -> Option<u8> {
    match &event.source {
        CommandSource::Player { player, .. } => player.permission_level(host),
        _ => None,
    }
}

/// Their bodies (`run_mod_command`).
pub(crate) fn on_run_mod_command(
    host: &mut dyn ServerHost,
    event: &mut RunModCommandEvent<'_>,
) -> Flow {
    let literals: Vec<&str> = event.command.literals.iter().map(String::as_str).collect();
    let [root, sub, ..] = literals.as_slice() else {
        return Flow::Continue;
    };
    if *root != "rftoolsbuilder" {
        return Flow::Continue;
    }
    match *sub {
        "status" => {
            let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
                feedback(host, "usage: /rftoolsbuilder status <x> <y> <z>");
                return Flow::Cancel;
            };
            let pos = *pos;
            if !is_builder(host, pos) {
                // A generic refusal: naming the block there would turn a Builder readout into a
                // probe for whatever a player points it at (review 1276-rftoolsbuilder).
                feedback(host, "not a builder");
                return Flow::Cancel;
            }
            let line = status_at(host, pos);
            feedback(host, &line);
            Flow::Cancel
        }
        "forced" => {
            let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
                feedback(host, "usage: /rftoolsbuilder forced <x> <y> <z>");
                return Flow::Cancel;
            };
            let line = forced_at(host, *pos);
            feedback(host, &line);
            Flow::Cancel
        }
        "fluid" => {
            let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
                feedback(host, "usage: /rftoolsbuilder fluid <x> <y> <z>");
                return Flow::Cancel;
            };
            let line = fluid_at(host, *pos);
            feedback(host, &line);
            Flow::Cancel
        }
        "energy" => {
            if !charge_permitted(source_permission(host, event)) {
                feedback(host, CHARGE_DENIED);
                return Flow::Cancel;
            }
            let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
                feedback(host, "usage: /rftoolsbuilder energy <x> <y> <z>");
                return Flow::Cancel;
            };
            let line = energy_at(host, *pos);
            feedback(host, &line);
            Flow::Cancel
        }
        "charge" => {
            if !charge_permitted(source_permission(host, event)) {
                feedback(host, CHARGE_DENIED);
                return Flow::Cancel;
            }
            let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
                feedback(host, "usage: /rftoolsbuilder charge <x> <y> <z> <amount>");
                return Flow::Cancel;
            };
            let Some(CommandArgumentValue::Integer(amount)) = event.command.argument("amount")
            else {
                feedback(host, "usage: /rftoolsbuilder charge <x> <y> <z> <amount>");
                return Flow::Cancel;
            };
            let line = charge_block(host, *pos, *amount);
            feedback(host, &line);
            Flow::Cancel
        }
        "gui" => {
            let line = write_gui(host, event);
            feedback(host, &line);
            Flow::Cancel
        }
        "shape" => {
            let line = write_shape(host, event);
            feedback(host, &line);
            Flow::Cancel
        }
        "compose" => {
            let line = write_compose(host, event);
            feedback(host, &line);
            Flow::Cancel
        }
        "scan" => {
            let line = scan_volume(host, event);
            feedback(host, &line);
            Flow::Cancel
        }
        "offset" => {
            let line = write_offset(host, event);
            feedback(host, &line);
            Flow::Cancel
        }
        "reset" => {
            let line = with_held_card(host, |data| {
                *data = CardData::default();
                "Card reset to the jar's default: Box (Solid) 5x5x5 offset 0 0 0".to_owned()
            });
            feedback(
                host,
                &line.unwrap_or_else(|| "Hold a shape card in your main hand".into()),
            );
            Flow::Cancel
        }
        "type" => {
            let line = write_type(host, event);
            feedback(host, &line);
            Flow::Cancel
        }
        "void" => {
            let line = write_void(host, event);
            feedback(host, &line);
            Flow::Cancel
        }
        "tagmatching" => {
            let line = write_tag_matching(host, event);
            feedback(host, &line);
            Flow::Cancel
        }
        "filter" => {
            let line = write_filter(host, event);
            feedback(host, &line);
            Flow::Cancel
        }
        "replace" => {
            let line = write_replace(host, event);
            feedback(host, &line);
            Flow::Cancel
        }
        "move" => {
            let line = move_between(host, event);
            feedback(host, &line);
            Flow::Cancel
        }
        "movercard" => {
            let line = mover_card(host, event);
            feedback(host, &line);
            Flow::Cancel
        }
        "movervehicle" => {
            let line = mover_vehicle(host, event);
            feedback(host, &line);
            Flow::Cancel
        }
        "moverstatus" => {
            let line = mover_status(host, event);
            feedback(host, &line);
            Flow::Cancel
        }
        "movercharge" => {
            if !charge_permitted(source_permission(host, event)) {
                feedback(host, CHARGE_DENIED);
                return Flow::Cancel;
            }
            let line = mover_charge(host, event);
            feedback(host, &line);
            Flow::Cancel
        }
        "shield" => {
            let line = shield_compose(host, event);
            feedback(host, &line);
            Flow::Cancel
        }
        "shieldmode" => {
            let line = shield_mode(host, event);
            feedback(host, &line);
            Flow::Cancel
        }
        "shieldcharge" => {
            if !charge_permitted(source_permission(host, event)) {
                feedback(host, CHARGE_DENIED);
                return Flow::Cancel;
            }
            let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
                feedback(
                    host,
                    "usage: /rftoolsbuilder shieldcharge <x> <y> <z> <amount>",
                );
                return Flow::Cancel;
            };
            let Some(CommandArgumentValue::Integer(amount)) = event.command.argument("amount")
            else {
                feedback(
                    host,
                    "usage: /rftoolsbuilder shieldcharge <x> <y> <z> <amount>",
                );
                return Flow::Cancel;
            };
            let line = shield_charge(host, *pos, *amount);
            feedback(host, &line);
            Flow::Cancel
        }
        "shieldstatus" => {
            let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
                feedback(host, "usage: /rftoolsbuilder shieldstatus <x> <y> <z>");
                return Flow::Cancel;
            };
            let line = shield_status(host, *pos);
            feedback(host, &line);
            Flow::Cancel
        }
        "chamber" => {
            let line = chamber_run(host, event);
            feedback(host, &line);
            Flow::Cancel
        }
        "chambercharge" => {
            if !charge_permitted(source_permission(host, event)) {
                feedback(host, CHARGE_DENIED);
                return Flow::Cancel;
            }
            let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
                feedback(
                    host,
                    "usage: /rftoolsbuilder chambercharge <x> <y> <z> <amount>",
                );
                return Flow::Cancel;
            };
            let Some(CommandArgumentValue::Integer(amount)) = event.command.argument("amount")
            else {
                feedback(
                    host,
                    "usage: /rftoolsbuilder chambercharge <x> <y> <z> <amount>",
                );
                return Flow::Cancel;
            };
            let line = chamber_charge(host, *pos, *amount);
            feedback(host, &line);
            Flow::Cancel
        }
        "chamberstatus" => {
            let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
                feedback(host, "usage: /rftoolsbuilder chamberstatus <x> <y> <z>");
                return Flow::Cancel;
            };
            let line = chamber_status(host, *pos);
            feedback(host, &line);
            Flow::Cancel
        }
        "chamberentity" => {
            let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
                feedback(
                    host,
                    "usage: /rftoolsbuilder chamberentity <x> <y> <z> [on|off]",
                );
                return Flow::Cancel;
            };
            let line = chamber_flag_command(host, *pos, event, ENTITY_MODE_FLAG);
            feedback(host, &line);
            Flow::Cancel
        }
        "chambersupport" => {
            let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
                feedback(
                    host,
                    "usage: /rftoolsbuilder chambersupport <x> <y> <z> [on|off]",
                );
                return Flow::Cancel;
            };
            let line = chamber_flag_command(host, *pos, event, SUPPORT_MODE_FLAG);
            feedback(host, &line);
            Flow::Cancel
        }
        "scanner" => {
            let line = scanner_command(host, event);
            feedback(host, &line);
            Flow::Cancel
        }
        "scannerstatus" => {
            let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
                feedback(host, "usage: /rftoolsbuilder scannerstatus <x> <y> <z>");
                return Flow::Cancel;
            };
            let line = scanner_status(host, *pos);
            feedback(host, &line);
            Flow::Cancel
        }
        "composer" => {
            let line = composer_command(host, event);
            feedback(host, &line);
            Flow::Cancel
        }
        "composerop" => {
            let line = composer_op(host, event);
            feedback(host, &line);
            Flow::Cancel
        }
        "composerstatus" => {
            let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
                feedback(host, "usage: /rftoolsbuilder composerstatus <x> <y> <z>");
                return Flow::Cancel;
            };
            let line = composer_status(host, *pos);
            feedback(host, &line);
            Flow::Cancel
        }
        "composerghost" => {
            let line = composer_ghost(host, event);
            feedback(host, &line);
            Flow::Cancel
        }
        "projector" => {
            let line = projector_command(host, event);
            feedback(host, &line);
            Flow::Cancel
        }
        "projectoradjust" => {
            let line = projector_adjust(host, event);
            feedback(host, &line);
            Flow::Cancel
        }
        "projectorstatus" => {
            let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
                feedback(host, "usage: /rftoolsbuilder projectorstatus <x> <y> <z>");
                return Flow::Cancel;
            };
            let line = projector_status(host, *pos);
            feedback(host, &line);
            Flow::Cancel
        }
        "rgb" => {
            let line = rgb_command(host, event);
            feedback(host, &line);
            Flow::Cancel
        }
        _ => Flow::Continue,
    }
}

/// Whether the block at `pos` is one of ours, by its registered block key.
fn is_of(host: &dyn Host, pos: [i32; 3], key: BlockKey) -> bool {
    host.level(host.dimension())
        .and_then(|level| level.block(host, pos))
        == Some(key)
}

fn is_mover(host: &dyn Host, pos: [i32; 3]) -> bool {
    is_of(host, pos, mover_key())
}

fn is_controller(host: &dyn Host, pos: [i32; 3]) -> bool {
    is_of(host, pos, controller_key())
}

fn is_chamber_controller(host: &dyn Host, pos: [i32; 3]) -> bool {
    is_of(host, pos, chamber_key())
}

/// The jar's `isMovable` status for one cell: this package's chamber controller
/// is `error` (a chamber must not move its own controller) and anything else is
/// `ok`, the jar's default classification.
fn chamber_support(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> SupportStatus {
    runtime::chamber_cell_support(level.block(host, pos) == Some(chamber_key()))
}

/// The worst `isMovable` status over one 3x3x3 volume.
fn chamber_volume_support(host: &dyn Host, level: LevelRef, base: [i32; 3]) -> SupportStatus {
    let mut worst = SupportStatus::Ok;
    for dx in 0..CHAMBER_SIDE {
        for dy in 0..CHAMBER_SIDE {
            for dz in 0..CHAMBER_SIDE {
                let pos = [base[0] + dx, base[1] + dy, base[2] + dz];
                worst = SupportStatus::max(worst, chamber_support(host, level, pos));
            }
        }
    }
    worst
}

/// Whether a chamber cell holds nothing for the pass: air, or a support marker
/// (the jar's `isEmpty` counts the support block as empty).
fn chamber_cell_empty(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    let block = level.block(host, pos);
    block == host.block_key("minecraft:air") || block == Some(support_key())
}

/// The marker a pass leaves for one cell pair (`makeSupportBlocks`): the empty
/// end and the worse `isMovable` status. Copy's markers are always `ok` - the
/// jar computes the status only outside Copy.
fn chamber_marker(
    host: &dyn Host,
    level: LevelRef,
    src: [i32; 3],
    dst: [i32; 3],
    mode: ChamberMode,
) -> Option<([i32; 3], SupportStatus)> {
    let (src_empty, dst_empty) = (
        chamber_cell_empty(host, level, src),
        chamber_cell_empty(host, level, dst),
    );
    let (src_status, dst_status) = if mode == ChamberMode::Copy {
        (SupportStatus::Ok, SupportStatus::Ok)
    } else {
        (
            chamber_support(host, level, src),
            chamber_support(host, level, dst),
        )
    };
    let marker = runtime::chamber_support_marker(src_empty, dst_empty, src_status, dst_status)?;
    let pos = match marker.end {
        runtime::MarkerEnd::Source => src,
        runtime::MarkerEnd::Destination => dst,
    };
    Some((pos, marker.status))
}

/// Place a pass's support markers: every decision is read from the world before
/// any marker is written, so one marker never changes another's status, and a
/// marker goes only into an air cell (the jar's `isEmptyBlock` guard).
fn place_support_markers(
    host: &mut dyn ServerHost,
    level: LevelRef,
    source: [i32; 3],
    offset: [i32; 3],
    mode: ChamberMode,
) {
    let mut planned: Vec<([i32; 3], SupportStatus)> = Vec::new();
    for dx in 0..CHAMBER_SIDE {
        for dy in 0..CHAMBER_SIDE {
            for dz in 0..CHAMBER_SIDE {
                let src = [source[0] + dx, source[1] + dy, source[2] + dz];
                if let Some(marker) =
                    chamber_marker(&*host, level, src, source_to_dest(src, offset), mode)
                {
                    planned.push(marker);
                }
            }
        }
    }
    let flags = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS;
    let air = host.block_key("minecraft:air");
    for (pos, status) in planned {
        if level.block(&*host, pos) != air {
            continue;
        }
        let name = format!("{}[status={}]", SUPPORT_BLOCK, status.serialized());
        let Some(state) = host.block_state_id(&name) else {
            continue;
        };
        let _ = level.set_block(host, pos, state, flags);
    }
}

/// Clear support markers from one 3x3x3 volume (the jar's `clearSupportBlocks`).
fn clear_support_volume(host: &mut dyn ServerHost, level: LevelRef, base: [i32; 3]) {
    let support = support_key();
    let Some(air) = host.block_state_id("minecraft:air") else {
        return;
    };
    let flags = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS;
    for dx in 0..CHAMBER_SIDE {
        for dy in 0..CHAMBER_SIDE {
            for dz in 0..CHAMBER_SIDE {
                let pos = [base[0] + dx, base[1] + dy, base[2] + dz];
                if level.block(&*host, pos) == Some(support) {
                    let _ = level.set_block(host, pos, air, flags);
                }
            }
        }
    }
}

/// Both ends of one chamber cell, read before either is written (Swap).
struct ChamberCell {
    src: [i32; 3],
    dst: [i32; 3],
    src_state: Option<BlockState>,
    dst_state: Option<BlockState>,
    src_data: Option<Compound>,
    dst_data: Option<Compound>,
}

/// One cell the controller collected: where it was, the canonical block state
/// string `/setblock` parses back, and a machine's saved compound.
struct StoredCell {
    pos: [i32; 3],
    state: String,
    data: Option<Compound>,
}

/// Read the controller's collected-cells repository; an empty list when it has
/// none, and a malformed entry is skipped rather than guessed.
fn read_chamber_store(nbt: &Compound) -> Vec<StoredCell> {
    let Some(Tag::List(entries)) = nbt.get(&key!(K_CHAMBER_STORE)) else {
        return Vec::new();
    };
    entries
        .iter()
        .filter_map(|entry| {
            let Tag::Compound(entry) = entry else {
                return None;
            };
            let number = |key: &str| match entry.get(&key!(key)) {
                Some(Tag::Int(value)) => Some(*value),
                _ => None,
            };
            let state = match entry.get(&key!(K_STORE_STATE)) {
                Some(Tag::String(text)) => text.to_string_lossy(),
                _ => return None,
            };
            let data = match entry.get(&key!(K_STORE_DATA)) {
                Some(Tag::Compound(data)) => Some(data.clone()),
                _ => None,
            };
            Some(StoredCell {
                pos: [number(K_STORE_X)?, number(K_STORE_Y)?, number(K_STORE_Z)?],
                state,
                data,
            })
        })
        .collect()
}

/// Write the repository into the controller's saved compound (or remove it for
/// an empty store, which is what a completed Back leaves).
fn write_chamber_store(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [i32; 3],
    cells: &[StoredCell],
) {
    let Some(entity) = host.block_entity(level, at) else {
        return;
    };
    let mut data = entity.data(host).unwrap_or_default();
    if cells.is_empty() {
        data.remove(&key!(K_CHAMBER_STORE));
    } else {
        let entries = cells
            .iter()
            .map(|cell| {
                let mut entry = Compound::new();
                entry.insert(key!(K_STORE_X), Tag::Int(cell.pos[0]));
                entry.insert(key!(K_STORE_Y), Tag::Int(cell.pos[1]));
                entry.insert(key!(K_STORE_Z), Tag::Int(cell.pos[2]));
                entry.insert(key!(K_STORE_STATE), Tag::String(cell.state.as_str().into()));
                if let Some(saved) = &cell.data {
                    entry.insert(key!(K_STORE_DATA), Tag::Compound(saved.clone()));
                }
                Tag::Compound(entry)
            })
            .collect();
        data.insert(key!(K_CHAMBER_STORE), Tag::List(entries));
    }
    let _ = entity.replace_data(host, data);
}

/// Every non-air cell of the source volume, in the pass's own walk order.
fn store_cells(host: &mut dyn ServerHost, level: LevelRef, source: [i32; 3]) -> Vec<StoredCell> {
    let air = host.block_key("minecraft:air");
    let mut stored = Vec::new();
    for dx in 0..CHAMBER_SIDE {
        for dy in 0..CHAMBER_SIDE {
            for dz in 0..CHAMBER_SIDE {
                let pos = [source[0] + dx, source[1] + dy, source[2] + dz];
                let Some(state) = level.block_state(host, pos) else {
                    continue;
                };
                if Some(state.block()) == air {
                    continue;
                }
                let Some(name) = host.block_state_string(state) else {
                    continue;
                };
                let data = host.block_entity(level, pos).and_then(|e| e.data(host));
                stored.push(StoredCell {
                    pos,
                    state: name,
                    data,
                });
            }
        }
    }
    stored
}

/// Write stored cells back: the parsed state first, then the machine's compound.
fn restore_cells(
    host: &mut dyn ServerHost,
    level: LevelRef,
    stored: Vec<StoredCell>,
    flags: BlockUpdateFlags,
) -> u32 {
    let mut restored = 0;
    for cell in stored {
        let Some(state) = host.block_state_id(&cell.state) else {
            continue;
        };
        if level
            .set_block(host, cell.pos, state, flags)
            .unwrap_or(false)
        {
            if let (Some(data), Some(entity)) = (cell.data, host.block_entity(level, cell.pos)) {
                let _ = entity.replace_data(host, data);
            }
            restored += 1;
        }
    }
    restored
}

/// The entities standing in one chamber volume with their positions, read before
/// any is moved.
fn volume_entities(
    host: &mut dyn ServerHost,
    level: LevelRef,
    base: [i32; 3],
) -> Vec<(mod_api::EntityRef, [f64; 3])> {
    let min = [base[0] as f64, base[1] as f64, base[2] as f64];
    let max = [
        (base[0] + CHAMBER_SIDE) as f64,
        (base[1] + CHAMBER_SIDE) as f64,
        (base[2] + CHAMBER_SIDE) as f64,
    ];
    let mut found = Vec::new();
    for entity in level.entities_in(host, min, max).unwrap_or_default() {
        if let Some(pos) = entity.position(host) {
            found.push((entity, pos));
        }
    }
    found
}

/// Teleport entities by the chamber's offset; returns how many moved.
fn teleport_entities(
    host: &mut dyn ServerHost,
    entities: &[(mod_api::EntityRef, [f64; 3])],
    offset: [i32; 3],
) -> u32 {
    let mut moved = 0;
    for &(entity, pos) in entities {
        let target = [
            pos[0] + f64::from(offset[0]),
            pos[1] + f64::from(offset[1]),
            pos[2] + f64::from(offset[2]),
        ];
        if entity.teleport_to(host, target, None) {
            moved += 1;
        }
    }
    moved
}

/// The space chamber's volume operation. The jar walks the card's box in the
/// Builder's tick; this package applies a 3×3×3 pass from the controller's
/// command (a recorded simplification). Every cell's block **state** and its
/// block entity's **saved compound** are copied — `BlockEntityRef::data` →
/// `replace_data`, the gate proved at this pin — and Move/Swap carry the
/// entities in the volume with `entities_in` + `teleport_to`. Collect stores
/// the volume in the controller's saved repository and clears it; Back writes
/// that repository back into its recorded positions.
fn chamber_run(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    let Some(CommandArgumentValue::BlockPos(controller)) = event.command.argument("controller")
    else {
        return "usage: /rftoolsbuilder chamber <controller> <source> <dest> <mode>".to_owned();
    };
    let Some(CommandArgumentValue::BlockPos(source)) = event.command.argument("source") else {
        return "usage: /rftoolsbuilder chamber <controller> <source> <dest> <mode>".to_owned();
    };
    let Some(CommandArgumentValue::BlockPos(dest)) = event.command.argument("dest") else {
        return "usage: /rftoolsbuilder chamber <controller> <source> <dest> <mode>".to_owned();
    };
    let Some(CommandArgumentValue::String(word)) = event.command.argument("mode") else {
        return "usage: /rftoolsbuilder chamber <controller> <source> <dest> <mode>".to_owned();
    };
    let (controller, source, dest) = (*controller, *source, *dest);
    let Some(mode) = ChamberMode::parse(word) else {
        return "usage: /rftoolsbuilder chamber <controller> <source> <dest> \
                copy|move|swap|back|collect"
            .to_owned();
    };
    let plan = chamber_plan(mode);
    if !is_chamber_controller(host, controller) {
        return "not a space chamber controller".to_owned();
    }
    let Some(level) = host.level(host.dimension()) else {
        return "no level for the space chamber".to_owned();
    };
    let offset = [
        dest[0] - source[0],
        dest[1] - source[1],
        dest[2] - source[2],
    ];
    // The jar's `copyBlock` reads the executing machine's `DefaultInfusable`; this
    // port runs the operation from the controller's command and pays its buffer
    // (slice 12's recorded simplification), so the controller's saved `infusable`
    // int is the executor stand-in the factor is read from.
    let saved = host
        .block_entity(level, controller)
        .and_then(|entity| entity.data(host));
    let infused = saved.as_ref().map_or(0, infused_of);
    let cost = chamber_cost(infusion_factor(infused)).saturating_mul(CHAMBER_CELLS);
    let held = saved.as_ref().map_or(0, energy_of);
    let entity_mode = saved.as_ref().is_some_and(chamber_entity_mode_of);
    // Back restores what Collect stored: with an empty repository it changes
    // nothing and pays nothing (the control run asserts both).
    if plan.restore
        && saved
            .as_ref()
            .is_none_or(|data| read_chamber_store(data).is_empty())
    {
        let energy = saved.as_ref().map_or(0, energy_of);
        write_chamber_status(host, level, controller, mode, offset, 0, energy);
        return chamber_line(&ChamberStatus {
            at: controller,
            mode,
            cells: CHAMBER_CELLS,
            offset,
            energy,
            acted: 0,
            infused,
        });
    }
    // The jar's support mode (`BuilderData.Flags.supportMode`, default off): on,
    // a pass leaves a marker in each empty end it plans to fill or empty, with the
    // worse `isMovable` status of the pair (`makeSupportBlocks`, before the
    // operation, so a refused pass leaves its plan visible); off, the markers in
    // the volumes it works are cleared (`clearSupportBlocks`, which the jar runs
    // at the flag change and this package at the next pass).
    let support_mode = saved.as_ref().is_some_and(chamber_support_mode_of);
    if matches!(
        mode,
        ChamberMode::Copy | ChamberMode::Move | ChamberMode::Swap
    ) {
        if support_mode {
            place_support_markers(host, level, source, offset, mode);
        } else {
            clear_support_volume(host, level, source);
            clear_support_volume(host, level, dest);
        }
    }
    // `isMovable`: a cell holding this package's chamber controller is the jar's
    // STATUS_ERROR, and the volumes are scanned before the buffer is touched, so a
    // refusal changes nothing (the jar checks a cell before it pays for it).
    let mut support = chamber_volume_support(host, level, source);
    if matches!(
        mode,
        ChamberMode::Copy | ChamberMode::Move | ChamberMode::Swap
    ) {
        support = support.max(chamber_volume_support(host, level, dest));
    }
    if support == SupportStatus::Error {
        return "the chamber contains an unmovable machine".to_owned();
    }
    if held < cost {
        return format!("space chamber needs {cost} FE, has {held} FE");
    }
    let spent = host
        .transaction(|host, tx| -> Result<u32, ()> {
            let Some(buffer) = level.capability(&mut *host, &ENERGY, controller, None) else {
                return Ok(0);
            };
            Ok(buffer.extract(&mut *host, tx, cost))
        })
        .unwrap_or(0);
    if spent < cost {
        return format!("space chamber needs {cost} FE, extracted {spent} FE");
    }

    let flags = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS;
    let air = host.block_state_id("minecraft:air");
    let air_block = host.block_key("minecraft:air");
    let cells: Vec<([i32; 3], [i32; 3])> = (0..CHAMBER_SIDE)
        .flat_map(|dx| {
            (0..CHAMBER_SIDE).flat_map(move |dy| {
                (0..CHAMBER_SIDE).map(move |dz| {
                    let src = [source[0] + dx, source[1] + dy, source[2] + dz];
                    (src, source_to_dest(src, offset))
                })
            })
        })
        .collect();
    let acted = if plan.store {
        // Collect: keep every non-air source cell, then clear the volume. The
        // store lives in the controller's saved compound, so it survives a reload.
        let stored = store_cells(host, level, source);
        write_chamber_store(host, level, controller, &stored);
        if let Some(state) = air {
            for cell in &stored {
                let _ = level.set_block(host, cell.pos, state, flags);
            }
        }
        stored.len() as u32
    } else if plan.restore {
        // Back: write the repository into its own recorded positions, once.
        let stored = saved.as_ref().map(read_chamber_store).unwrap_or_default();
        let restored = restore_cells(host, level, stored, flags);
        write_chamber_store(host, level, controller, &[]);
        restored
    } else {
        // The jar's entity call precedes its block write and runs only under the
        // saved entity mode. Both volumes' entities are read before any is moved,
        // so a swap cannot chase its own teleports (the jar reads both lists first).
        let entity_move = runtime::chamber_entity_move(mode, entity_mode);
        if entity_move != runtime::EntityMove::None {
            let source_entities = volume_entities(host, level, source);
            let dest_entities = if entity_move == runtime::EntityMove::Swap {
                volume_entities(host, level, dest)
            } else {
                Vec::new()
            };
            teleport_entities(host, &source_entities, offset);
            teleport_entities(host, &dest_entities, [-offset[0], -offset[1], -offset[2]]);
        }
        // Read both ends before writing either, so Swap cannot observe its own writes.
        let snapshot: Vec<ChamberCell> = cells
            .iter()
            .map(|&(src, dst)| ChamberCell {
                src,
                dst,
                src_state: level.block_state(host, src),
                dst_state: level.block_state(host, dst),
                src_data: host.block_entity(level, src).and_then(|e| e.data(host)),
                dst_data: host.block_entity(level, dst).and_then(|e| e.data(host)),
            })
            .collect();
        let mut acted = 0u32;
        for cell in snapshot {
            // The jar's `copyBlock` returns at an empty source cell; only the cells
            // that hold a block are copied (a 3×3 floor is nine acted cells). A
            // support marker is empty to the pass (`isEmpty` counts it as such).
            let src_block = level.block(host, cell.src);
            if !plan.swap && (src_block == air_block || src_block == Some(support_key())) {
                continue;
            }
            if let Some(state) = cell.src_state
                && level
                    .set_block(host, cell.dst, state, flags)
                    .unwrap_or(false)
            {
                if let (Some(data), Some(entity)) =
                    (cell.src_data, host.block_entity(level, cell.dst))
                {
                    let _ = entity.replace_data(host, data);
                }
                acted += 1;
            }
            if plan.swap {
                if let Some(state) = cell.dst_state
                    && level
                        .set_block(host, cell.src, state, flags)
                        .unwrap_or(false)
                    && let (Some(data), Some(entity)) =
                        (cell.dst_data, host.block_entity(level, cell.src))
                {
                    let _ = entity.replace_data(host, data);
                }
            } else if plan.clear_source
                && let Some(state) = air
            {
                let _ = level.set_block(host, cell.src, state, flags);
            }
        }
        acted
    };
    let energy = host
        .block_entity(level, controller)
        .and_then(|entity| entity.data(host))
        .map_or(0, |saved| energy_of(&saved));
    write_chamber_status(host, level, controller, mode, offset, acted, energy);
    chamber_line(&ChamberStatus {
        at: controller,
        mode,
        cells: CHAMBER_CELLS,
        offset,
        energy,
        acted,
        infused,
    })
}

/// Charge the chamber controller through its ENERGY capability (the harness
/// stand-in for a cable; the jar consumes from its own buffer).
fn chamber_charge(host: &mut dyn ServerHost, pos: [i32; 3], amount: i32) -> String {
    if !is_chamber_controller(host, pos) {
        return "not a space chamber controller".to_owned();
    }
    let Some(level) = host.level(host.dimension()) else {
        return "no level for the space chamber controller".to_owned();
    };
    let before = host
        .block_entity(level, pos)
        .and_then(|entity| entity.data(host))
        .map_or(0, |saved| energy_of(&saved));
    let wanted = u32::try_from(amount.max(0))
        .unwrap_or(u32::MAX)
        .saturating_sub(before);
    let mut inserted = 0u32;
    for _ in 0..=CHAMBER_MAX_RF / CHAMBER_RECEIVE {
        if inserted >= wanted {
            break;
        }
        let took = host
            .transaction(|host, tx| -> Result<u32, ()> {
                let Some(buffer) = level.capability(&mut *host, &ENERGY, pos, None) else {
                    return Ok(0);
                };
                Ok(buffer.insert(&mut *host, tx, wanted - inserted))
            })
            .unwrap_or(0);
        if took == 0 {
            break;
        }
        inserted += took;
    }
    let after = host
        .block_entity(level, pos)
        .and_then(|entity| entity.data(host))
        .map_or(0, |saved| energy_of(&saved));
    format!(
        "charged Space Chamber Controller at {} {} {}: {} -> {} FE (inserted {})",
        pos[0], pos[1], pos[2], before, after, inserted
    )
}

/// The controller's saved last-operation fields.
fn write_chamber_status(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [i32; 3],
    mode: ChamberMode,
    offset: [i32; 3],
    acted: u32,
    energy: u32,
) {
    let Some(entity) = host.block_entity(level, at) else {
        return;
    };
    let mut data = entity.data(host).unwrap_or_default();
    data.insert(key!(K_CHAMBER_MODE), Tag::String(mode.name().into()));
    data.insert(key!(K_CHAMBER_OFFSET_X), Tag::Int(offset[0]));
    data.insert(key!(K_CHAMBER_OFFSET_Y), Tag::Int(offset[1]));
    data.insert(key!(K_CHAMBER_OFFSET_Z), Tag::Int(offset[2]));
    data.insert(key!(K_CHAMBER_CELLS), Tag::Int(CHAMBER_CELLS as i32));
    data.insert(key!(K_CHAMBER_ACTED), Tag::Int(acted as i32));
    data.insert(key!(K_ENERGY), Tag::Int(energy.min(CHAMBER_MAX_RF) as i32));
    let _ = entity.replace_data(host, data);
}

fn chamber_status(host: &mut dyn ServerHost, at: [i32; 3]) -> String {
    if !is_chamber_controller(host, at) {
        return "not a space chamber controller".to_owned();
    }
    let Some(level) = host.level(host.dimension()) else {
        return "no level for the space chamber controller".to_owned();
    };
    let Some(saved) = host
        .block_entity(level, at)
        .and_then(|entity| entity.data(host))
    else {
        return "the controller has no saved data".to_owned();
    };
    let number = |key: &str| -> i32 {
        match saved.get(&key!(key)) {
            Some(Tag::Int(value)) => *value,
            _ => 0,
        }
    };
    let mode = match saved.get(&key!(K_CHAMBER_MODE)) {
        Some(Tag::String(text)) => ChamberMode::parse(&text.to_string_lossy()),
        _ => None,
    };
    chamber_line(&ChamberStatus {
        at,
        mode: mode.unwrap_or(ChamberMode::Copy),
        cells: number(K_CHAMBER_CELLS) as u32,
        offset: [
            number(K_CHAMBER_OFFSET_X),
            number(K_CHAMBER_OFFSET_Y),
            number(K_CHAMBER_OFFSET_Z),
        ],
        energy: energy_of(&saved),
        acted: number(K_CHAMBER_ACTED) as u32,
        infused: infused_of(&saved),
    })
}

/// One boolean flag the chamber pass reads from the controller's compound: the
/// word its reply prints, its saved key, the parser of its word and its usage.
#[derive(Clone, Copy)]
struct ChamberFlag {
    label: &'static str,
    saved: &'static str,
    parse: fn(&str) -> Option<bool>,
    usage: &'static str,
}

/// The jar's `BuilderData.Flags.entityMode` (default off).
const ENTITY_MODE_FLAG: ChamberFlag = ChamberFlag {
    label: "entity mode",
    saved: K_CHAMBER_ENTITY_MODE,
    parse: runtime::parse_entity_mode,
    usage: "usage: /rftoolsbuilder chamberentity <x> <y> <z> [on|off]",
};

/// The jar's `BuilderData.Flags.supportMode` (default off).
const SUPPORT_MODE_FLAG: ChamberFlag = ChamberFlag {
    label: "support mode",
    saved: K_CHAMBER_SUPPORT_MODE,
    parse: runtime::parse_support_mode,
    usage: "usage: /rftoolsbuilder chambersupport <x> <y> <z> [on|off]",
};

/// `/rftoolsbuilder chamberentity|chambersupport <pos> [on|off]`: read or write
/// one flag the chamber pass consults. The jar keeps both in the executing
/// Builder's `BuilderData.Flags`; this port runs the pass from the controller and
/// saves them there (slice 40's executor stand-in).
fn chamber_flag_command(
    host: &mut dyn ServerHost,
    pos: [i32; 3],
    event: &RunModCommandEvent<'_>,
    flag: ChamberFlag,
) -> String {
    if !is_chamber_controller(host, pos) {
        return "not a space chamber controller".to_owned();
    }
    let Some(level) = host.level(host.dimension()) else {
        return "no level for the space chamber controller".to_owned();
    };
    let Some(entity) = host.block_entity(level, pos) else {
        return "the controller has no saved data".to_owned();
    };
    let mut data = entity.data(host).unwrap_or_default();
    let current = chamber_flag_of(&data, flag.saved);
    let mut wanted = None;
    if let Some(CommandArgumentValue::String(word)) = event.command.argument("mode") {
        let Some(value) = (flag.parse)(word) else {
            return flag.usage.to_owned();
        };
        wanted = Some(value);
    }
    let value = wanted.unwrap_or(current);
    if let Some(value) = wanted {
        if value {
            data.insert(key!(flag.saved), Tag::Byte(1));
        } else {
            data.remove(&key!(flag.saved));
        }
        let _ = entity.replace_data(host, data);
    }
    format!(
        "Space Chamber Controller at {} {} {}: {} {}",
        pos[0],
        pos[1],
        pos[2],
        flag.label,
        if value { "on" } else { "off" }
    )
}

/// The controller's `CMD_MOVE` body: check the FE per move, that the source
/// holds a vehicle card and that the destination is available, then queue the
/// destination on the source mover.
fn move_between(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    let Some(CommandArgumentValue::BlockPos(controller)) = event.command.argument("controller")
    else {
        return "usage: /rftoolsbuilder move <controller> <source> <dest>".to_owned();
    };
    let Some(CommandArgumentValue::BlockPos(source)) = event.command.argument("source") else {
        return "usage: /rftoolsbuilder move <controller> <source> <dest>".to_owned();
    };
    let Some(CommandArgumentValue::BlockPos(dest)) = event.command.argument("dest") else {
        return "usage: /rftoolsbuilder move <controller> <source> <dest>".to_owned();
    };
    let (controller, source, dest) = (*controller, *source, *dest);
    if !is_controller(host, controller) {
        return "not a mover controller".to_owned();
    }
    if !is_mover(host, source) || !is_mover(host, dest) {
        return "not a mover".to_owned();
    }
    let Some(level) = host.level(host.dimension()) else {
        return "no level for the mover".to_owned();
    };
    let saved = host
        .block_entity(level, controller)
        .and_then(|entity| entity.data(host));
    let stored = saved.as_ref().map_or(0, energy_of);
    // MoverControllerTileEntity reads its OWN DefaultInfusable (the saved int
    // `infusable`) in getPowerPerMove: (int)(RF_PER_MOVE * (2 - factor) / 2).
    let infused = saved.as_ref().map_or(0, infused_of);
    let fee = power_per_move(infusion_factor(infused));
    if stored < fee {
        return format!("mover needs {fee} FE, has {stored} FE");
    }
    let source_flags = mover_data(host, source)
        .and_then(|slots| slots.get(MOV_SLOT_FLAGS).copied())
        .unwrap_or(0);
    if source_flags & MOVER_MOVING != 0 {
        return "the source mover is already moving".to_owned();
    }
    if source_flags & MOVER_HAS_CARD == 0 {
        return "no vehicle card in the source mover".to_owned();
    }
    let dest_flags = mover_data(host, dest)
        .and_then(|slots| slots.get(MOV_SLOT_FLAGS).copied())
        .unwrap_or(0);
    if !mover_available(dest_flags) {
        return "the destination mover is not available".to_owned();
    }
    let total = total_ticks(source, dest);
    let spent = host
        .transaction(|host, tx| -> Result<u32, ()> {
            let Some(buffer) = level.capability(&mut *host, &ENERGY, controller, None) else {
                return Ok(0);
            };
            Ok(buffer.extract(&mut *host, tx, fee))
        })
        .unwrap_or(0);
    if spent < fee {
        return format!("mover needs {fee} FE, extracted {spent} FE");
    }
    // The card keeps what it carries (its vehicle) across the move; the grabbed
    // map starts empty and is filled by the mover's first moving tick.
    let mut slots = mover_data(host, source).unwrap_or_default();
    slots.resize(MOV_SLOT_COUNT, 0);
    set_grabbed(&mut slots, &[]);
    slots[MOV_SLOT_FLAGS] = MOVER_HAS_CARD | MOVER_MOVING;
    slots[MOV_SLOT_TOTAL] = total as i32;
    slots[MOV_SLOT_DONE] = 0;
    slots[MOV_SLOT_DEST] = dest[0];
    slots[MOV_SLOT_DEST + 1] = dest[1];
    slots[MOV_SLOT_DEST + 2] = dest[2];
    write_mover_data(host, source, slots);
    format!(
        "move: {} {} {} -> {} {} {}, {total} ticks, {fee} FE",
        source[0], source[1], source[2], dest[0], dest[1], dest[2]
    )
}

/// Load or clear the one vehicle card a mover holds (`MoverTileEntity` slot 0).
fn mover_card(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
        return "usage: /rftoolsbuilder movercard <pos> <load|none>".to_owned();
    };
    let Some(CommandArgumentValue::String(mode)) = event.command.argument("mode") else {
        return "usage: /rftoolsbuilder movercard <pos> <load|none>".to_owned();
    };
    if !is_mover(host, *pos) {
        return "not a mover".to_owned();
    }
    let mut slots = mover_data(host, *pos).unwrap_or_default();
    slots.resize(MOV_SLOT_COUNT, 0);
    let answer = match mode.as_str() {
        "load" => {
            slots[MOV_SLOT_FLAGS] |= MOVER_HAS_CARD;
            "vehicle card loaded"
        }
        "none" => {
            slots[MOV_SLOT_FLAGS] &= !MOVER_HAS_CARD;
            // The card carries its vehicle: no card, no vehicle.
            set_vehicle(&mut slots, &[]);
            "vehicle card cleared"
        }
        _ => return "usage: /rftoolsbuilder movercard <pos> <load|none>".to_owned(),
    };
    write_mover_data(host, *pos, slots);
    answer.to_owned()
}

/// Author the vehicle a mover's card carries (`VehicleBuilder` +
/// `VehicleCard.storeVehicleInCard`): the cells are offsets from the mover, in
/// triples, and the grab AABB is their box. A card with no cells grabs nothing
/// (the jar's `VehicleData.DEFAULT` is an empty list, whose inverted AABB
/// intersects no entity).
fn mover_vehicle(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
        return "usage: /rftoolsbuilder movervehicle <pos> <dx dy dz ...>".to_owned();
    };
    let Some(CommandArgumentValue::String(cells)) = event.command.argument("cells") else {
        return "usage: /rftoolsbuilder movervehicle <pos> <dx dy dz ...>".to_owned();
    };
    if !is_mover(host, *pos) {
        return "not a mover".to_owned();
    }
    let mut slots = mover_data(host, *pos).unwrap_or_default();
    slots.resize(MOV_SLOT_COUNT, 0);
    if slots[MOV_SLOT_FLAGS] & MOVER_HAS_CARD == 0 {
        return "no vehicle card in the mover".to_owned();
    }
    match parse_vehicle_cells(cells) {
        Ok(vehicle) => {
            set_vehicle(&mut slots, &vehicle);
            write_mover_data(host, *pos, slots);
            format!("vehicle set: {} cell(s)", vehicle.len())
        }
        Err(error) => error,
    }
}

/// The byte-stable mover readout, driven by the game's own saved slots.
fn mover_status(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
        return "usage: /rftoolsbuilder moverstatus <pos>".to_owned();
    };
    if is_controller(host, *pos) {
        let saved = host
            .level(host.dimension())
            .and_then(|level| host.block_entity(level, *pos))
            .and_then(|entity| entity.data(host));
        let energy = saved.as_ref().map_or(0, energy_of);
        let infused = saved.as_ref().map_or(0, infused_of);
        return controller_line(*pos, energy, infused);
    }
    if !is_mover(host, *pos) {
        return "not a mover".to_owned();
    }
    let slots = mover_data(host, *pos).unwrap_or_default();
    let get = |index: usize| slots.get(index).copied().unwrap_or(0);
    mover_line(&MoverStatus {
        at: *pos,
        flags: get(MOV_SLOT_FLAGS),
        total: get(MOV_SLOT_TOTAL) as i64,
        done: get(MOV_SLOT_DONE) as i64,
        dest: [
            get(MOV_SLOT_DEST),
            get(MOV_SLOT_DEST + 1),
            get(MOV_SLOT_DEST + 2),
        ],
        delivered: get(MOV_SLOT_DELIVERED),
        energy: 0,
        vehicle: vehicle_cells(&slots).len(),
        grabbed: grabbed_ids(&slots).len(),
    })
}

/// The controller's cable stand-in, specular to the Builder's `charge`.
fn mover_charge(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
        return "usage: /rftoolsbuilder movercharge <pos> <amount>".to_owned();
    };
    let Some(CommandArgumentValue::Integer(amount)) = event.command.argument("amount") else {
        return "usage: /rftoolsbuilder movercharge <pos> <amount>".to_owned();
    };
    if !is_controller(host, *pos) {
        return "not a mover controller".to_owned();
    }
    let Some(level) = host.level(host.dimension()) else {
        return "no level for the mover controller".to_owned();
    };
    let stored = |host: &dyn Host| {
        host.block_entity(level, *pos)
            .and_then(|entity| entity.data(host))
            .map_or(0, |saved| energy_of(&saved))
    };
    let before = stored(&*host);
    let wanted = u32::try_from((*amount).max(0))
        .unwrap_or(u32::MAX)
        .saturating_sub(before);
    let mut inserted = 0u32;
    // One insert is capped at `max_insert` (1000 FE here), so the loop must be
    // sized by the wanted amount, not the Builder's 20,000-FE cadence.
    for _ in 0..=MOVER_CONTROLLER_MAX_RF / MOVER_CONTROLLER_RECEIVE {
        if inserted >= wanted {
            break;
        }
        let took = host
            .transaction(|host, tx| -> Result<u32, ()> {
                let Some(buffer) = level.capability(&mut *host, &ENERGY, *pos, None) else {
                    return Ok(0);
                };
                Ok(buffer.insert(&mut *host, tx, wanted - inserted))
            })
            .unwrap_or(0);
        if took == 0 {
            break;
        }
        inserted += took;
    }
    format!(
        "charged Mover Controller at {} {} {}: {} -> {} FE (inserted {})",
        pos[0],
        pos[1],
        pos[2],
        before,
        stored(&*host),
        inserted
    )
}

/// `/rftoolsbuilder type <type>`: the card's `ShapeCardType` (the jar's item id picks it, and
/// this port carries one card item, so the type rides the card).
fn write_type(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    let Some(CommandArgumentValue::String(name)) = event.command.argument("type") else {
        return "usage: /rftoolsbuilder type <shape|quarry|quarry_silk|quarry_fortune|quarry_clear|quarry_clear_silk|quarry_clear_fortune|void|pump|pump_clear|liquid>".to_owned();
    };
    let Some(kind) = CardKind::parse(name) else {
        return format!(
            "unknown card type '{name}'; try one of: shape, {}",
            Quarry::ALL
                .iter()
                .map(|quarry| quarry.suffix())
                .collect::<Vec<_>>()
                .join(", ")
        );
    };
    with_held_card(host, |data| {
        data.card.kind = kind;
        match kind {
            CardKind::Shape => "Card type set to shape (places blocks)".to_owned(),
            CardKind::Quarry(quarry) => format!(
                "Card type set to {} ({}{})",
                quarry.suffix(),
                quarry.description(),
                if quarry.clearing { ", clearing" } else { "" }
            ),
            CardKind::Pump(pump) => format!(
                "Card type set to {} ({}{})",
                pump.suffix(),
                pump.description(),
                if pump.clearing { ", clearing" } else { "" }
            ),
            CardKind::Liquid => "Card type set to liquid (Place liquids)".to_owned(),
        }
    })
    .unwrap_or_else(|| "Hold a shape card in your main hand".to_owned())
}

/// `/rftoolsbuilder void <material>`: add a material to the card's void list (`none` clears
/// it, `all` adds every material the jar knows).
fn write_void(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    let Some(CommandArgumentValue::String(material)) = event.command.argument("material") else {
        return "usage: /rftoolsbuilder void <stone|cobble|dirt|sand|gravel|netherrack|endstone|none|all>".to_owned();
    };
    let material = material.trim().to_ascii_lowercase();
    if material == "none" {
        return with_held_card(host, |data| {
            data.card.voiding = Voiding::empty();
            "Card void list cleared".to_owned()
        })
        .unwrap_or_else(|| "Hold a shape card in your main hand".to_owned());
    }
    if material == "all" {
        return with_held_card(host, |data| {
            data.card.voiding = runtime::VOID_MATERIALS
                .iter()
                .fold(Voiding::empty(), |void, material| void.with(material));
            "Card voids every material: stone, cobble, dirt, sand, gravel, netherrack, endstone"
                .to_owned()
        })
        .unwrap_or_else(|| "Hold a shape card in your main hand".to_owned());
    }
    if !runtime::VOID_MATERIALS.contains(&material.as_str()) {
        return format!(
            "unknown material '{material}'; try one of: {}",
            runtime::VOID_MATERIALS.join(", ")
        );
    }
    with_held_card(host, |data| {
        data.card.voiding = data.card.voiding.with(&material);
        format!("Card voids {material}")
    })
    .unwrap_or_else(|| "Hold a shape card in your main hand".to_owned())
}

/// `/rftoolsbuilder tagmatching <on|off>`: `ShapeCardData.tagMatching`.
fn write_tag_matching(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    let mode = match event.command.argument("mode") {
        Some(CommandArgumentValue::String(word)) if word.eq_ignore_ascii_case("on") => true,
        Some(CommandArgumentValue::String(word)) if word.eq_ignore_ascii_case("off") => false,
        _ => return "usage: /rftoolsbuilder tagmatching <on|off>".to_owned(),
    };
    with_held_card(host, |data| {
        data.card.tag_matching = mode;
        format!("Card tag matching {}", if mode { "on" } else { "off" })
    })
    .unwrap_or_else(|| "Hold a shape card in your main hand".to_owned())
}

/// `/rftoolsbuilder filter <block|tag> <allow|deny>`: author the filter module's data on the held
/// card. A value starting with `#` names a block tag, anything else a block id. `allow` is the
/// jar's `blacklist = false` (only the value passes), `deny` its `blacklist = true` (the value is
/// skipped). `none` clears the filter (the jar's empty slot 1).
fn write_filter(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    // `/rftoolsbuilder filter none` (no `value` argument) clears the filter. A real value is a
    // resource id (`minecraft:stone`) or a `#tag`; `word` cannot carry the `:`.
    let value = match event.command.argument("value") {
        None => {
            return with_held_card(host, |data| {
                data.filter = Filter::default();
                "Card filter cleared".to_owned()
            })
            .unwrap_or_else(|| "Hold a shape card in your main hand".to_owned());
        }
        Some(CommandArgumentValue::Id(id)) => id.to_string(),
        _ => return "usage: /rftoolsbuilder filter <block|tag> <allow|deny>".to_owned(),
    };
    let Some(CommandArgumentValue::String(word)) = event.command.argument("mode") else {
        return "usage: /rftoolsbuilder filter <block|tag> <allow|deny>".to_owned();
    };
    let Some(mode) = FilterMode::parse(word) else {
        return format!("unknown filter mode '{word}'; try allow or deny");
    };
    with_held_card(host, |data| {
        if value.eq_ignore_ascii_case("none") {
            data.filter = Filter::default();
            "Card filter cleared".to_owned()
        } else {
            data.filter = Filter {
                mode,
                value: value.clone(),
            };
            format!("Card filters {} blocks ({})", value, mode.as_str())
        }
    })
    .unwrap_or_else(|| "Hold a shape card in your main hand".to_owned())
}

/// `/rftoolsbuilder replace <pos> <block>`: the Builder's replacement block
/// (`BuilderConfiguration.quarryReplace`, kept per Builder — `notes.md`).
///
/// An administrative setter at gamemaster level: the usage is registered with
/// [`Command::op`], and the handler refuses again server-side, so a dispatcher that only
/// hides the usage cannot turn it into a player command. The console (no player) may run it.
fn write_replace(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    let permission = match &event.source {
        CommandSource::Player { player, .. } => player.permission_level(host),
        _ => None,
    };
    if !replace_permitted(permission) {
        return REPLACE_DENIED.to_owned();
    }
    let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
        return "usage: /rftoolsbuilder replace <x> <y> <z> <block>".to_owned();
    };
    let Some(CommandArgumentValue::Id(block)) = event.command.argument("block") else {
        return "usage: /rftoolsbuilder replace <x> <y> <z> <block>".to_owned();
    };
    let pos = *pos;
    if !is_builder(host, pos) {
        return "not a builder".to_owned();
    }
    let Some(entity) = entity_at(host, pos) else {
        return "not a builder".to_owned();
    };
    let mut data = entity.data(&*host).unwrap_or_default();
    data.insert(
        key!(K_REPLACE),
        Tag::String(block.to_string().as_str().into()),
    );
    if entity.replace_data(host, data).is_err() {
        return "the Builder could not take the replacement block".to_owned();
    }
    let _ = entity.set_changed(host);
    format!("Builder replacement set to {block}")
}

/// `/rftoolsbuilder shape <shape> <dx> <dy> <dz> [solid|hollow]`.
fn write_shape(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    let Some(CommandArgumentValue::String(name)) = event.command.argument("shape") else {
        return "usage: /rftoolsbuilder shape <shape> <dx> <dy> <dz> [solid|hollow]".to_owned();
    };
    let Some(shape) = Shape::parse(name) else {
        return format!(
            "unknown shape '{name}'; try one of: {}",
            Shape::ALL
                .iter()
                .map(|shape| shape.id())
                .collect::<Vec<_>>()
                .join(", ")
        );
    };
    let size = ["dx", "dy", "dz"].map(|name| match event.command.argument(name) {
        Some(CommandArgumentValue::Integer(value)) => Some(*value),
        _ => None,
    });
    let [Some(dx), Some(dy), Some(dz)] = size else {
        return "usage: /rftoolsbuilder shape <shape> <dx> <dy> <dz> [solid|hollow]".to_owned();
    };
    let solid = match event.command.argument("solid") {
        None => true,
        Some(CommandArgumentValue::String(word)) if word.eq_ignore_ascii_case("solid") => true,
        Some(CommandArgumentValue::String(word)) if word.eq_ignore_ascii_case("hollow") => false,
        Some(_) => return "the last argument is 'solid' or 'hollow'".to_owned(),
    };
    let card = Card {
        shape,
        solid,
        dimension: [dx, dy, dz],
        ..Card::default()
    };
    if let Err(error) = card.validate() {
        return error.to_string();
    }
    with_held_card(host, |data| {
        data.card = card;
        format!(
            "Card set to {} ({}) {dx}x{dy}x{dz}",
            shape.description(),
            card.solid_word()
        )
    })
    .unwrap_or_else(|| "Hold a shape card in your main hand".to_owned())
}

/// `/rftoolsbuilder compose <shape> <dx> <dy> <dz> <ox> <oy> <oz> [op]`: add a
/// child to the held card and turn it into a composition card. `compose clear`
/// empties the children and returns the card to the jar's default. The child's
/// box is centred on its offset, exactly as a standalone card's is, and `op`
/// is the jar's `ShapeOperation`.
fn write_compose(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    if event.command.literals.get(2).map(String::as_str) == Some("clear") {
        return with_held_card(host, |data| {
            data.children.clear();
            data.card = Card::default();
            "Composer children cleared".to_owned()
        })
        .unwrap_or_else(|| "Hold a shape card in your main hand".to_owned());
    }
    let Some(CommandArgumentValue::String(name)) = event.command.argument("shape") else {
        return "usage: /rftoolsbuilder compose <shape> <dx> <dy> <dz> <ox> <oy> <oz> [op]"
            .to_owned();
    };
    let Some(shape) = Shape::parse(name) else {
        return format!("unknown shape '{name}'");
    };
    let number = |name: &str| match event.command.argument(name) {
        Some(CommandArgumentValue::Integer(value)) => Some(*value),
        _ => None,
    };
    let [Some(dx), Some(dy), Some(dz), Some(ox), Some(oy), Some(oz)] =
        ["dx", "dy", "dz", "ox", "oy", "oz"].map(number)
    else {
        return "usage: /rftoolsbuilder compose <shape> <dx> <dy> <dz> <ox> <oy> <oz> [op]"
            .to_owned();
    };
    let operation = match event.command.argument("op") {
        None => runtime::ShapeOperation::Union,
        Some(CommandArgumentValue::String(word)) => match runtime::ShapeOperation::parse(word) {
            Some(operation) => operation,
            None => return format!("unknown composition operation '{word}'"),
        },
        Some(_) => return "the operation is union, subtract or intersect".to_owned(),
    };
    let child_card = Card {
        shape,
        solid: true,
        dimension: [dx, dy, dz],
        offset: [ox, oy, oz],
        ..Card::default()
    };
    if let Err(error) = child_card.validate() {
        return error.to_string();
    }
    with_held_card(host, |data| {
        let number = data.children.len() + 1;
        data.children.push(runtime::CompositionChild {
            card: child_card,
            operation,
            ghost: None,
        });
        data.card = Card {
            shape: Shape::Composition,
            solid: true,
            dimension: [dx, dy, dz],
            ..Card::default()
        };
        format!(
            "Composer child {number}: {} {dx}x{dy}x{dz} offset {ox} {oy} {oz} ({})",
            shape.description(),
            operation.id()
        )
    })
    .unwrap_or_else(|| "Hold a shape card in your main hand".to_owned())
}

/// `/rftoolsbuilder scan <pos> <dx> <dy> <dz>`: record the world volume around
/// `pos` into the held card as cells relative to `pos`, then make the card a
/// scan card. Installing it in a Builder replays the volume around that Builder
/// (the jar's scanner → projector path, with the GUI replaced by a command).
fn scan_volume(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    let Some(CommandArgumentValue::BlockPos(at)) = event.command.argument("pos") else {
        return "usage: /rftoolsbuilder scan <pos> <dx> <dy> <dz>".to_owned();
    };
    let at = *at;
    let number = |name: &str| match event.command.argument(name) {
        Some(CommandArgumentValue::Integer(value)) => Some(*value),
        _ => None,
    };
    let [Some(dx), Some(dy), Some(dz)] = ["dx", "dy", "dz"].map(number) else {
        return "usage: /rftoolsbuilder scan <pos> <dx> <dy> <dz>".to_owned();
    };
    let Some(level) = host.level(host.dimension()) else {
        return "no level to scan".to_owned();
    };
    let min = [at[0] - dx / 2, at[1] - dy / 2, at[2] - dz / 2];
    let mut volume = Vec::new();
    for x in min[0]..min[0] + dx {
        for y in min[1]..min[1] + dy {
            for z in min[2]..min[2] + dz {
                let cell = [x, y, z];
                if let Some(block) = level.block(host, cell) {
                    volume.push(runtime::ScanCell {
                        relative: [x - at[0], y - at[1], z - at[2]],
                        block: block.id(&*host).to_string(),
                    });
                }
            }
        }
    }
    let cells = volume.len();
    with_held_card(host, |data| {
        data.volume = volume;
        data.card = Card {
            shape: Shape::Scan,
            solid: true,
            dimension: [dx, dy, dz],
            ..Card::default()
        };
        format!(
            "Card scanned {cells} cells around {} {} {}",
            at[0], at[1], at[2]
        )
    })
    .unwrap_or_else(|| "Hold a shape card in your main hand".to_owned())
}

/// `/rftoolsbuilder offset <x> <y> <z>`.
fn write_offset(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    let offset = ["x", "y", "z"].map(|name| match event.command.argument(name) {
        Some(CommandArgumentValue::Integer(value)) => Some(*value),
        _ => None,
    });
    let [Some(x), Some(y), Some(z)] = offset else {
        return "usage: /rftoolsbuilder offset <x> <y> <z>".to_owned();
    };
    with_held_card(host, |data| {
        data.card.offset = [x, y, z];
        format!("Card offset set to {x} {y} {z}")
    })
    .unwrap_or_else(|| "Hold a shape card in your main hand".to_owned())
}

/// Applies `edit` to the card the acting player holds.
fn with_held_card(
    host: &mut dyn ServerHost,
    edit: impl FnOnce(&mut CardData) -> String,
) -> Option<String> {
    let player = host.players().acting_player()?;
    let mut data = held_card(host, &player)?;
    let line = edit(&mut data);
    write_held_card(host, &player, &data).then_some(line)
}

/// The command's answer, in the player's chat.
fn feedback(host: &mut dyn ServerHost, line: &str) {
    let _ = host.commands().feedback(Text::literal(line));
}

/// Whether `pos` is protected from this Builder: outside the world border, or outside the
/// world's bounds. The pin has no `ServerLevel.mayInteract` helper, so the check is the part of it
/// the API can answer; the difference is recorded in `notes.md`.
fn cell_protected(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    if level.in_world_bounds(&*host, pos) == Some(false) {
        return true;
    }
    let Some([min_x, min_z, max_x, max_z]) = level.world_border(&*host) else {
        return false;
    };
    let x = f64::from(pos[0]) + 0.5;
    let z = f64::from(pos[2]) + 0.5;
    !(min_x..=max_x).contains(&x) || !(min_z..=max_z).contains(&z)
}

/// Reads a Builder out as `/rftoolsbuilder status` and the action bar say it.
fn status_at(host: &dyn Host, pos: [i32; 3]) -> String {
    let Some(entity) = entity_at(host, pos) else {
        return format!(
            "Builder at {} {} {}: no block entity",
            pos[0], pos[1], pos[2]
        );
    };
    let saved = entity.data(host).unwrap_or_default();
    let state = State::read(&saved);
    // The card comes from the saved data, which every path agrees on; the container slot is this
    // tick's mirror of it (`sync_card`).
    let payload = saved_card(&saved);
    let card = payload.as_ref().map(|(_, payload)| payload.card);
    let (card, refused_card) = match card {
        Some(card) => match card.validate() {
            Ok(valid) => (Some(valid), None),
            Err(error) => (None, Some(error)),
        },
        None => (None, None),
    };
    // A composition/scan card's cells are saved data, not a fixed formula: its
    // readout comes from the very set the pass walks, so the count is the same
    // number the chest and the in-game assertion check.
    if let (Some(card), Some((_, saved_payload))) = (card, payload.as_ref()) {
        match card.shape {
            Shape::Composition => {
                let set = runtime::composition_cells_at(&saved_payload.children, card.offset);
                return runtime::composition_line(
                    pos,
                    set.len(),
                    state.progress.placed,
                    state.done,
                );
            }
            Shape::Scan => {
                let set = runtime::scan_cells_at(&saved_payload.volume, card.offset);
                return runtime::scan_line(pos, set.len(), state.progress.placed, state.done);
            }
            _ => {}
        }
    }
    runtime::status_line(&Status {
        at: pos,
        card,
        refused_card,
        progress: state.progress,
        refusal: state.refusal,
        complete: state.done,
        cells: state.cells,
        replace: string(&entity.data(host).unwrap_or_default(), K_REPLACE)
            .unwrap_or_else(|| QUARRY_REPLACE.to_owned()),
    })
}

/// `/rftoolsbuilder forced`: the chunks this Builder's ticket actually holds, as
/// the game reports them (`LevelRef::mod_forced_chunks`) — the authoritative
/// proof of the ticket, not just the saved copy in the block entity.
fn forced_at(host: &mut dyn ServerHost, pos: [i32; 3]) -> String {
    let owner = TicketOwner::Entity(runtime::ticket_owner(pos));
    let chunks: Vec<[i32; 2]> = host
        .level(host.dimension())
        .and_then(|level| level.mod_forced_chunks(host, ticket_controller()))
        .unwrap_or_default()
        .into_iter()
        .filter(|(ticket_owner, _, _)| *ticket_owner == owner)
        .map(|(_, chunk, _)| chunk)
        .collect();
    runtime::forced_line(pos, &chunks)
}

/// `/rftoolsbuilder fluid <pos>`: the Builder's tank, read from the `fluids` compound the
/// game's tank capability reads — an exact, parseable millibucket answer.
fn fluid_at(host: &dyn Host, pos: [i32; 3]) -> String {
    if !is_builder(host, pos) {
        return "not a builder".to_owned();
    }
    let saved = entity_at(host, pos)
        .and_then(|entity| entity.data(host))
        .unwrap_or_default();
    let (fluid, amount) = tank_of(&saved);
    fluid_line(&FluidStatus {
        at: pos,
        fluid,
        amount,
    })
}

/// `/rftoolsbuilder energy <pos>`: this Builder's FE buffer and lifetime spend, read from its
/// saved compound (the same `energy` int the capability reads) — an exact, parseable answer.
fn energy_at(host: &dyn Host, pos: [i32; 3]) -> String {
    if !is_builder(host, pos) {
        return "not a builder".to_owned();
    }
    let saved = entity_at(host, pos)
        .and_then(|entity| entity.data(host))
        .unwrap_or_default();
    let state = State::read(&saved);
    energy_line(&EnergyStatus {
        at: pos,
        stored: energy_of(&saved),
        spent: state.energy_spent,
        filter_skipped: state.filter_skipped,
        infused: infused_of(&saved),
    })
}

/// `/rftoolsbuilder charge <pos> <amount>`: bring a Builder's buffer **to** `amount` FE the way
/// a cable would, through the block's `ENERGY` capability and as many inserts as its
/// `max_insert` needs. A buffer already at or above the target is left alone (the jar's
/// `GenericEnergyStorage` gives nothing out). Prints the before/after from the saved compound.
fn charge_block(host: &mut dyn ServerHost, pos: [i32; 3], amount: i32) -> String {
    if !is_builder(host, pos) {
        return "not a builder".to_owned();
    }
    let Some(level) = host.level(host.dimension()) else {
        return format!("no level for Builder at {},{},{}", pos[0], pos[1], pos[2]);
    };
    let stored = |host: &dyn ServerHost| {
        host.block_entity(level, pos)
            .and_then(|entity| entity.data(host))
            .map_or(0, |saved| energy_of(&saved))
    };
    let before = stored(&*host);
    let wanted = u32::try_from(amount.max(0))
        .unwrap_or(u32::MAX)
        .saturating_sub(before);
    let mut inserted = 0u32;
    // One insert moves at most `ENERGY_MAX_INSERT`, so fill in bounded passes; a full buffer
    // (or one with no capability) inserts nothing and ends the loop.
    for _ in 0..64 {
        if inserted >= wanted {
            break;
        }
        let missing = wanted - inserted;
        let took = host
            .transaction(|host, tx| -> Result<u32, ()> {
                let Some(buffer) = level.capability(&mut *host, &ENERGY, pos, None) else {
                    return Ok(0);
                };
                Ok(buffer.insert(&mut *host, tx, missing))
            })
            .unwrap_or(0);
        if took == 0 {
            break;
        }
        inserted += took;
    }
    let after = stored(&*host);
    format!(
        "charged Builder at {} {} {}: {} -> {} FE (inserted {})",
        pos[0], pos[1], pos[2], before, after, inserted
    )
}

// ---------------------------------------------------------------------------
// The shields (0.2.11)
// ---------------------------------------------------------------------------

fn is_projector(host: &dyn Host, pos: [i32; 3]) -> bool {
    is_of(host, pos, shield_key())
}

/// A projector's in-memory state, read from outside its own tick (the same
/// command→tick channel the mover uses). Composed/mode/radius/cells/hits.
fn shield_data(host: &dyn Host, pos: [i32; 3]) -> Option<Vec<i32>> {
    let level = host.level(host.dimension())?;
    host.block_entity(level, pos)?.data_slots(host)
}

fn write_shield_data(host: &mut dyn ServerHost, pos: [i32; 3], mut slots: Vec<i32>) -> bool {
    slots.resize(SH_SLOT_COUNT, 0);
    let Some(level) = host.level(host.dimension()) else {
        return false;
    };
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    entity.set_data_slots(host, slots).unwrap_or(false)
}

/// One projector tick. The jar composes a shield from template blocks and
/// damages entities when they walk into a `ShieldingBlock`; this port keeps the
/// composed volume in the projector's data slots and applies the same
/// `entity.hurt(source, damage)` from the projector's own tick over the volume
/// AABB (`LevelRef::entities_in`, proven reachable from a BE tick in 0.2.10).
fn shield_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let at = event.pos;
    let flags = event.entity.data.get(SH_SLOT_FLAGS).copied().unwrap_or(0);
    if flags & SH_COMPOSED == 0 {
        return;
    }
    let radius = event.entity.data.get(SH_SLOT_RADIUS).copied().unwrap_or(0);
    let cells = ((2 * radius + 1).pow(3) as u32).max(1);
    let mode = match event.entity.data.get(SH_SLOT_MODE).copied().unwrap_or(0) {
        1 => ShieldMode::Player,
        _ => ShieldMode::Generic,
    };
    let per_tick = shield_rf_per_tick(cells, flags & SH_ACTIVE != 0);
    if !shield_powered(shield_energy_of(&event.entity.nbt), per_tick) {
        // The jar sets a 100-tick timeout and deactivates. Here the shield
        // simply stays inert until charged again (a recorded difference).
        return;
    }
    let centre = [
        event
            .entity
            .data
            .get(SH_SLOT_CENTRE_X)
            .copied()
            .unwrap_or(at[0]),
        event
            .entity
            .data
            .get(SH_SLOT_CENTRE_Y)
            .copied()
            .unwrap_or(at[1]),
        event
            .entity
            .data
            .get(SH_SLOT_CENTRE_Z)
            .copied()
            .unwrap_or(at[2]),
    ];
    let (min, max) = shield_volume(centre, radius);
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let Some(entities) = level.entities_in(host, min, max) else {
        return;
    };
    let (cost, damage) = shield_spike(infused_of(&event.entity.nbt), mode);
    let mut hits = event.entity.data.get(SH_SLOT_HITS).copied().unwrap_or(0) as u32;
    let mut changed = false;
    for entity in entities {
        let stored = shield_energy_of(&event.entity.nbt);
        if stored < cost {
            break;
        }
        if entity.hurt(host, mode.damage_type(), damage, None, None) == Some(true) {
            set_shield_energy(&mut event.entity.nbt, stored - cost);
            hits = hits.saturating_add(1);
            event.entity.data[SH_SLOT_LAST_DAMAGE] = (damage * 10.0) as i32;
            changed = true;
        }
    }
    if changed {
        event.entity.data[SH_SLOT_HITS] = hits as i32;
        *event.reply = mod_api::BlockEntityTickReply::Changed;
    }
}

/// `/rftoolsbuilder shield <pos> <compose|decompose> <centre> <radius>`:
/// compose writes the volume into the projector's data slots; decompose clears
/// it. The jar composes by scanning template blocks around the projector.
fn shield_compose(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
        return "usage: /rftoolsbuilder shield <pos> <compose|decompose> <centre> <radius>"
            .to_owned();
    };
    let Some(CommandArgumentValue::String(action)) = event.command.argument("action") else {
        return "usage: /rftoolsbuilder shield <pos> <compose|decompose> <centre> <radius>"
            .to_owned();
    };
    let Some(CommandArgumentValue::BlockPos(centre)) = event.command.argument("center") else {
        return "usage: /rftoolsbuilder shield <pos> <compose|decompose> <centre> <radius>"
            .to_owned();
    };
    let Some(CommandArgumentValue::Integer(radius)) = event.command.argument("radius") else {
        return "usage: /rftoolsbuilder shield <pos> <compose|decompose> <centre> <radius>"
            .to_owned();
    };
    if !is_projector(host, *pos) {
        return "not a shield projector".to_owned();
    }
    let mut slots = shield_data(host, *pos).unwrap_or_default();
    slots.resize(SH_SLOT_COUNT, 0);
    let r = (*radius).max(0).min(SHIELD_MAX_SIZE as i32 / 2);
    match action.as_str() {
        "compose" => {
            let cells = ((2 * r + 1).pow(3) as u32).max(1);
            slots[SH_SLOT_FLAGS] |= SH_COMPOSED | SH_ACTIVE;
            slots[SH_SLOT_RADIUS] = r;
            slots[SH_SLOT_CENTRE_X] = centre[0];
            slots[SH_SLOT_CENTRE_Y] = centre[1];
            slots[SH_SLOT_CENTRE_Z] = centre[2];
            slots[SH_SLOT_CELLS] = cells as i32;
            slots[SH_SLOT_HITS] = 0;
            slots[SH_SLOT_LAST_DAMAGE] = 0;
            if write_shield_data(host, *pos, slots) {
                format!(
                    "shield at {} {} {}: composed {} cells around {} {} {}, radius {}",
                    pos[0], pos[1], pos[2], cells, centre[0], centre[1], centre[2], r
                )
            } else {
                "cannot write the shield projector".to_owned()
            }
        }
        "decompose" => {
            slots[SH_SLOT_FLAGS] &= !(SH_COMPOSED | SH_ACTIVE);
            if write_shield_data(host, *pos, slots) {
                format!("shield at {} {} {}: decomposed", pos[0], pos[1], pos[2])
            } else {
                "cannot write the shield projector".to_owned()
            }
        }
        _ => "usage: /rftoolsbuilder shield <pos> <compose|decompose> <centre> <radius>".to_owned(),
    }
}

/// `/rftoolsbuilder shieldmode <pos> <generic|player>`: the jar's
/// `DamageTypeMode` (generic spike vs fake-player attack).
fn shield_mode(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
        return "usage: /rftoolsbuilder shieldmode <pos> <generic|player>".to_owned();
    };
    let Some(CommandArgumentValue::String(name)) = event.command.argument("mode") else {
        return "usage: /rftoolsbuilder shieldmode <pos> <generic|player>".to_owned();
    };
    if !is_projector(host, *pos) {
        return "not a shield projector".to_owned();
    }
    let Some(mode) = ShieldMode::from_name(name.as_str()) else {
        return "usage: /rftoolsbuilder shieldmode <pos> <generic|player>".to_owned();
    };
    let mut slots = shield_data(host, *pos).unwrap_or_default();
    slots.resize(SH_SLOT_COUNT, 0);
    slots[SH_SLOT_MODE] = i32::from(mode == ShieldMode::Player);
    if !write_shield_data(host, *pos, slots) {
        return "cannot write the shield projector".to_owned();
    }
    format!(
        "shield damage mode at {} {} {}: {}",
        pos[0],
        pos[1],
        pos[2],
        mode.as_str()
    )
}

/// `/rftoolsbuilder shieldcharge <pos> <amount>`: bring the projector's buffer
/// to `amount` FE through its capability, as a cable would.
fn shield_charge(host: &mut dyn ServerHost, pos: [i32; 3], amount: i32) -> String {
    if !is_projector(host, pos) {
        return "not a shield projector".to_owned();
    }
    let Some(level) = host.level(host.dimension()) else {
        return format!(
            "no level for Shield Projector at {},{},{}",
            pos[0], pos[1], pos[2]
        );
    };
    let stored = |host: &dyn Host| {
        host.block_entity(level, pos)
            .and_then(|entity| entity.data(host))
            .map_or(0, |saved| shield_energy_of(&saved))
    };
    let before = stored(&*host);
    let wanted = u32::try_from(amount.max(0))
        .unwrap_or(u32::MAX)
        .saturating_sub(before);
    let mut inserted = 0u32;
    for _ in 0..=SHIELD_MAX_RF / SHIELD_RECEIVE_PER_TICK {
        if inserted >= wanted {
            break;
        }
        let missing = wanted - inserted;
        let took = host
            .transaction(|host, tx| -> Result<u32, ()> {
                let Some(buffer) = level.capability(&mut *host, &ENERGY, pos, None) else {
                    return Ok(0);
                };
                Ok(buffer.insert(&mut *host, tx, missing))
            })
            .unwrap_or(0);
        if took == 0 {
            break;
        }
        inserted += took;
    }
    let after = stored(&*host);
    format!(
        "charged Shield Projector at {} {} {}: {} -> {} FE (inserted {})",
        pos[0], pos[1], pos[2], before, after, inserted
    )
}

/// `/rftoolsbuilder shieldstatus <pos>`: the byte-stable projector readout.
fn shield_status(host: &dyn Host, pos: [i32; 3]) -> String {
    if !is_projector(host, pos) {
        return "not a shield projector".to_owned();
    }
    let slots = shield_data(host, pos).unwrap_or_default();
    let get = |index: usize| slots.get(index).copied().unwrap_or(0);
    let flags = get(SH_SLOT_FLAGS);
    let saved = entity_at(host, pos)
        .and_then(|entity| entity.data(host))
        .unwrap_or_default();
    shield_line(&runtime::ShieldStatus {
        at: pos,
        mode: if get(SH_SLOT_MODE) == 1 {
            ShieldMode::Player
        } else {
            ShieldMode::Generic
        },
        cells: get(SH_SLOT_CELLS).max(0) as u32,
        active: flags & SH_ACTIVE != 0 && flags & SH_COMPOSED != 0,
        energy: shield_energy_of(&saved),
        hits: get(SH_SLOT_HITS).max(0) as u32,
        last_damage: get(SH_SLOT_LAST_DAMAGE) as f32 / 10.0,
        infused: infused_of(&saved),
    })
}

// ---------------------------------------------------------------------------
// The scanner module blocks (slice 18)
// ---------------------------------------------------------------------------

fn is_scanner(host: &dyn Host, pos: [i32; 3]) -> bool {
    is_of(host, pos, scanner_key())
}

fn is_composer(host: &dyn Host, pos: [i32; 3]) -> bool {
    is_of(host, pos, composer_key())
}

fn is_shape_projector(host: &dyn Host, pos: [i32; 3]) -> bool {
    is_of(host, pos, projector_key())
}

/// Write one named card slot into a saved compound (`<prefix>Item` + the card
/// data compound under `<prefix>Data`), the Builder's `cardItem`/`cardData`
/// pattern generalized to the scanner module's slots.
fn put_named_slot(nbt: &mut Compound, prefix: &str, slot: Option<&(String, CardData)>) {
    let item_key = format!("{prefix}Item");
    let data_key = format!("{prefix}Data");
    match slot {
        Some((item, payload)) => {
            nbt.insert(key!(item_key.as_str()), Tag::String(item.as_str().into()));
            let mut fields = Compound::new();
            put_card(&mut fields, payload.card);
            put_selection(&mut fields, &payload.selection);
            put_filter(&mut fields, &payload.filter);
            put_children(&mut fields, &payload.children);
            put_volume(&mut fields, &payload.volume);
            nbt.insert(key!(data_key.as_str()), Tag::Compound(fields));
        }
        None => {
            nbt.remove(&key!(item_key.as_str()));
            nbt.remove(&key!(data_key.as_str()));
        }
    }
}

/// The named card slot a saved compound holds.
fn named_slot(nbt: &Compound, prefix: &str) -> Option<(String, CardData)> {
    let item_key = format!("{prefix}Item");
    let data_key = format!("{prefix}Data");
    let item = string(nbt, &item_key)?;
    let Some(Tag::Compound(card)) = nbt.get(&key!(data_key.as_str())) else {
        return None;
    };
    Some((
        item,
        CardData {
            card: card_of(card),
            selection: selection_of(card),
            filter: filter_of(card),
            children: children_of(card),
            volume: volume_of(card),
        },
    ))
}

/// The stack the acting player holds in the selected slot, when it is a card.
fn selected_card_stack(host: &dyn ServerHost, player: &PlayerRef) -> Option<ItemStack> {
    let slot = player.selected_slot(host)?;
    let held = player
        .inventory_slots(host)?
        .into_iter()
        .find(|(at, _)| *at == u32::try_from(slot).unwrap_or(u32::MAX))?
        .1;
    (held.item().id(host) == CARD_ITEM).then_some(held)
}

/// Takes one card off the held stack once it was saved into a machine slot.
fn consume_selected(host: &mut dyn ServerHost, player: &PlayerRef, stack: &ItemStack) -> bool {
    let Some(slot) = player.selected_slot(host) else {
        return false;
    };
    let remainder = if stack.count() > 1 {
        let mut rest = stack.clone();
        let _ = rest.set_count(stack.count() - 1);
        Some(rest)
    } else {
        None
    };
    player
        .set_inventory_slot(host, u32::try_from(slot).unwrap_or(u32::MAX), remainder)
        .is_ok()
}

/// Gives a saved card back to a player (the `take_card` route).
fn give_saved_card(
    host: &mut dyn ServerHost,
    player: &PlayerRef,
    slot: &(String, CardData),
) -> bool {
    let Some(stack) = card_stack(&*host, slot) else {
        return false;
    };
    player.give_stack(host, stack).is_ok()
}

/// Edits a block entity's saved compound and writes it back outside any
/// transaction (the `install` route: a `replace_data` inside one is rolled
/// back at this pin).
fn edit_saved(host: &mut dyn ServerHost, pos: [i32; 3], edit: impl FnOnce(&mut Compound)) -> bool {
    let Some(entity) = entity_at(host, pos) else {
        return false;
    };
    let mut data = entity.data(&*host).unwrap_or_default();
    edit(&mut data);
    if entity.replace_data(host, data).is_err() {
        return false;
    }
    let _ = entity.set_changed(host);
    true
}

/// How many cells a held card projects (`FormulaScan`/`FormulaComposition`
/// counts; a plain shape counts its bounded formula cells).
fn card_cells(data: &CardData) -> u64 {
    match data.card.shape {
        Shape::Composition => runtime::composition_cells_at(&data.children, data.card.offset).len(),
        Shape::Scan => runtime::scan_cells_at(&data.volume, data.card.offset).len(),
        _ => data.card.count(1_000_000).0,
    }
}

// --- the scanner -------------------------------------------------------------

/// One x-slice of the scan walk (`progressScan`): the `dimY * dimZ` cells at
/// cursor x, non-empty ones appended relative to the scan centre. The jar
/// stores palette indices with 0 for empty/filtered cells; this package's
/// scan cards store only the non-empty cells (slice 13), and the scanner's
/// FILTER slot item is not carried, so no cell is filter-rejected here.
fn scan_slice(
    host: &dyn Host,
    level: LevelRef,
    centre: [i32; 3],
    tl: [i32; 3],
    dim: [i32; 3],
    x: i32,
    cells: &mut Vec<runtime::ScanCell>,
) {
    for y in tl[1]..tl[1] + dim[1] {
        for z in tl[2]..tl[2] + dim[2] {
            let cell = [x, y, z];
            let Some(block) = level.block(host, cell) else {
                continue;
            };
            let id = block.id(host);
            if id == "minecraft:air" || id == "minecraft:cave_air" || id == "minecraft:void_air" {
                continue;
            }
            cells.push(runtime::ScanCell {
                relative: [
                    cell[0] - centre[0],
                    cell[1] - centre[1],
                    cell[2] - centre[2],
                ],
                block: id,
            });
        }
    }
}

/// One scanner tick (`ScannerTileEntity.tickServer`): start a scan when an
/// IN card is present and none runs, walk x-slices within the surface budget,
/// and stamp the OUT card when the walk ends.
fn scanner_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let pos = event.pos;
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let input = named_slot(&event.entity.nbt, SCAN_IN);
    let mut dim = ints(&event.entity.nbt, K_SCAN_DIM);
    let mut offset = ints(&event.entity.nbt, K_SCAN_OFFSET);
    let mut cursor = match event.entity.nbt.get(&key!(K_SCAN_X)) {
        Some(Tag::Int(value)) => Some(*value),
        _ => None,
    };
    let mut done = matches!(event.entity.nbt.get(&key!(K_SCAN_DONE)), Some(Tag::Byte(1)));
    let mut cells = volume_of(&event.entity.nbt);
    let mut changed = false;

    if !done
        && cursor.is_none()
        && let Some((_, data)) = &input
    {
        dim = Some(scanner_clamp_dimension(data.card.dimension));
        offset = Some(scanner_clamp_offset(data.card.offset));
        cells.clear();
        let centre = [
            pos[0] + offset.unwrap()[0],
            pos[1] + offset.unwrap()[1],
            pos[2] + offset.unwrap()[2],
        ];
        cursor = Some(centre[0] - dim.unwrap()[0] / 2);
        changed = true;
    }
    if let (Some(dim_), Some(offset_), Some(x0)) = (dim, offset, cursor)
        && !done
    {
        let centre = [
            pos[0] + offset_[0],
            pos[1] + offset_[1],
            pos[2] + offset_[2],
        ];
        let tl = [
            centre[0] - dim_[0] / 2,
            centre[1] - dim_[1] / 2,
            centre[2] - dim_[2] / 2,
        ];
        let mut x = x0;
        let mut budget = SCANNER_SURFACE_PER_TICK;
        while x < tl[0] + dim_[0] && budget > 0 {
            scan_slice(host, level, centre, tl, dim_, x, &mut cells);
            budget -= dim_[1].saturating_mul(dim_[2]);
            x += 1;
            changed = true;
        }
        cursor = Some(x);
        if x >= tl[0] + dim_[0] {
            done = true;
            // `stopScanArea` + `updateScanCard`: stamp the OUT stack with the
            // scan shape, dimension, offset and the captured volume. The jar
            // only stamps a stack the player placed in OUT (and a private
            // render stack); this package creates the output card when OUT is
            // empty so the command flow can take it (recorded deviation).
            let mut out = named_slot(&event.entity.nbt, SCAN_OUT).unwrap_or_default();
            if out.0.is_empty() {
                out.0 = CARD_ITEM.to_owned();
            }
            out.1.card.shape = Shape::Scan;
            out.1.card.solid = true;
            out.1.card.dimension = dim_;
            out.1.card.offset = offset_;
            out.1.volume = cells.clone();
            put_named_slot(&mut event.entity.nbt, SCAN_OUT, Some(&out));
        }
    }

    if changed {
        match dim {
            Some(dim_) => put_ints(&mut event.entity.nbt, K_SCAN_DIM, dim_),
            None => {
                event.entity.nbt.remove(&key!(K_SCAN_DIM));
            }
        }
        match offset {
            Some(offset_) => put_ints(&mut event.entity.nbt, K_SCAN_OFFSET, offset_),
            None => {
                event.entity.nbt.remove(&key!(K_SCAN_OFFSET));
            }
        }
        match cursor {
            Some(x) => event.entity.nbt.insert(key!(K_SCAN_X), Tag::Int(x)),
            None => event.entity.nbt.remove(&key!(K_SCAN_X)),
        };
        event
            .entity
            .nbt
            .insert(key!(K_SCAN_DONE), Tag::Byte(i8::from(done)));
        if cells.is_empty() {
            event.entity.nbt.remove(&key!(K_VOLUME));
        } else {
            put_volume(&mut event.entity.nbt, &cells);
        }
        *event.reply = mod_api::BlockEntityTickReply::Changed;
    }
    // Mirror the saved slots into the container the jar declares (FILTER and
    // MODIFIER stay empty: their items are not carried).
    let output = named_slot(&event.entity.nbt, SCAN_OUT);
    let want = vec![
        input.as_ref().and_then(|slot| card_stack(&*host, slot)),
        output.as_ref().and_then(|slot| card_stack(&*host, slot)),
        None,
        None,
    ];
    if event.entity.items != want {
        event.entity.items = want;
        *event.reply = mod_api::BlockEntityTickReply::Changed;
    }
}

/// `/rftoolsbuilder scanner <pos> load|unload|out|take`.
fn scanner_command(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
        return "usage: /rftoolsbuilder scanner <x> <y> <z> <load|unload|out|take>".to_owned();
    };
    let Some(CommandArgumentValue::String(mode)) = event.command.argument("mode") else {
        return "usage: /rftoolsbuilder scanner <x> <y> <z> <load|unload|out|take>".to_owned();
    };
    let pos = *pos;
    if !is_scanner(host, pos) {
        return "not a scanner".to_owned();
    }
    let saved = entity_at(host, pos)
        .and_then(|entity| entity.data(&*host))
        .unwrap_or_default();
    match mode.as_str() {
        "load" | "out" => {
            let prefix = if mode == "load" { SCAN_IN } else { SCAN_OUT };
            let what = if mode == "load" { "input" } else { "output" };
            if named_slot(&saved, prefix).is_some() {
                return format!("the scanner already holds an {what} card");
            }
            let CommandSource::Player { player, .. } = &event.source else {
                return "only a player can load a scanner".to_owned();
            };
            let player = *player;
            let Some(stack) = selected_card_stack(host, &player) else {
                return "Hold a shape card in your main hand".to_owned();
            };
            let data = CardData::read(&stack);
            let card = data.card;
            let loaded = edit_saved(host, pos, |nbt| {
                put_named_slot(nbt, prefix, Some(&(CARD_ITEM.to_owned(), data.clone())));
                if prefix == SCAN_IN {
                    // A new input card starts a new scan (`handleSlotUpdate`
                    // refresh): the walk state goes with the old card.
                    nbt.remove(&key!(K_SCAN_DIM));
                    nbt.remove(&key!(K_SCAN_OFFSET));
                    nbt.remove(&key!(K_SCAN_X));
                    nbt.remove(&key!(K_SCAN_DONE));
                    nbt.remove(&key!(K_VOLUME));
                }
            });
            if !loaded || !consume_selected(host, &player, &stack) {
                return "the card could not be put in the scanner".to_owned();
            }
            format!(
                "Scanner {what} card loaded: {} {}x{}x{} offset {} {} {}",
                card.shape.description(),
                card.dimension[0],
                card.dimension[1],
                card.dimension[2],
                card.offset[0],
                card.offset[1],
                card.offset[2]
            )
        }
        "unload" => {
            let Some(slot) = named_slot(&saved, SCAN_IN) else {
                return "no input card in the scanner".to_owned();
            };
            let CommandSource::Player { player, .. } = &event.source else {
                return "only a player can unload a scanner".to_owned();
            };
            let player = *player;
            if !edit_saved(host, pos, |nbt| {
                put_named_slot(nbt, SCAN_IN, None);
                nbt.remove(&key!(K_SCAN_DIM));
                nbt.remove(&key!(K_SCAN_OFFSET));
                nbt.remove(&key!(K_SCAN_X));
                nbt.remove(&key!(K_SCAN_DONE));
                nbt.remove(&key!(K_VOLUME));
            }) {
                return "the input card could not be taken out".to_owned();
            }
            if !give_saved_card(host, &player, &slot) {
                // The card stays in the scanner rather than vanishing.
                let _ = edit_saved(host, pos, |nbt| {
                    put_named_slot(nbt, SCAN_IN, Some(&slot));
                });
                return "the input card could not be given back".to_owned();
            }
            "Scanner input card taken".to_owned()
        }
        "take" => {
            let Some(slot) = named_slot(&saved, SCAN_OUT) else {
                return "no output card in the scanner".to_owned();
            };
            let CommandSource::Player { player, .. } = &event.source else {
                return "only a player can take from a scanner".to_owned();
            };
            let player = *player;
            if !edit_saved(host, pos, |nbt| put_named_slot(nbt, SCAN_OUT, None)) {
                return "the output card could not be taken out".to_owned();
            }
            if !give_saved_card(host, &player, &slot) {
                let _ = edit_saved(host, pos, |nbt| {
                    put_named_slot(nbt, SCAN_OUT, Some(&slot));
                });
                return "the output card could not be given back".to_owned();
            }
            format!("Scanner output card taken: {} cells", slot.1.volume.len())
        }
        _ => "usage: /rftoolsbuilder scanner <x> <y> <z> <load|unload|out|take>".to_owned(),
    }
}

/// `/rftoolsbuilder scannerstatus <pos>`.
fn scanner_status(host: &dyn Host, pos: [i32; 3]) -> String {
    if !is_scanner(host, pos) {
        return "not a scanner".to_owned();
    }
    let saved = entity_at(host, pos)
        .and_then(|entity| entity.data(host))
        .unwrap_or_default();
    let Some((_, input)) = named_slot(&saved, SCAN_IN) else {
        return format!("Scanner at {} {} {}: no input card", pos[0], pos[1], pos[2]);
    };
    let dimension =
        ints(&saved, K_SCAN_DIM).unwrap_or_else(|| scanner_clamp_dimension(input.card.dimension));
    let offset =
        ints(&saved, K_SCAN_OFFSET).unwrap_or_else(|| scanner_clamp_offset(input.card.offset));
    let done = matches!(saved.get(&key!(K_SCAN_DONE)), Some(Tag::Byte(1)));
    let cursor = match saved.get(&key!(K_SCAN_X)) {
        Some(Tag::Int(value)) => Some(*value),
        _ => None,
    };
    let progress = if done {
        100
    } else {
        let tl_x = pos[0] + offset[0] - dimension[0] / 2;
        scanner_progress(cursor, tl_x, dimension[0])
    };
    scanner_line(
        pos,
        dimension,
        offset,
        progress,
        volume_of(&saved).len() as u64,
        done,
        named_slot(&saved, SCAN_OUT).is_some(),
    )
}

// --- the composer ------------------------------------------------------------

/// One tab's saved modifier (`ComposerTileEntity.modifiers[slot]`).
#[derive(Clone, Copy, Debug)]
struct CompMod {
    operation: ShapeOperation,
    modifier: runtime::Modifier,
}

impl Default for CompMod {
    fn default() -> Self {
        Self {
            operation: ShapeOperation::Union,
            modifier: runtime::Modifier::default(),
        }
    }
}

/// The nine tab modifiers a saved compound holds (`ops` list, jar keys).
fn comp_mods(nbt: &Compound) -> [CompMod; COMPOSER_TABS] {
    let mut mods = [CompMod::default(); COMPOSER_TABS];
    let Some(Tag::Compound(ops)) = nbt.get(&key!(K_COMP_OPS)) else {
        return mods;
    };
    for (index, slot) in mods.iter_mut().enumerate() {
        let Some(Tag::Compound(entry)) = ops.get(&key!(index.to_string().as_str())) else {
            continue;
        };
        *slot = CompMod {
            operation: string(entry, K_MOD_OP)
                .and_then(|op| ShapeOperation::parse(&op))
                .unwrap_or_default(),
            modifier: runtime::Modifier {
                rotation: string(entry, K_MOD_ROT)
                    .and_then(|code| runtime::Rotation::parse(&code))
                    .unwrap_or_default(),
                flip_y: matches!(entry.get(&key!(K_MOD_FLIP_Y)), Some(Tag::Byte(1))),
            },
        };
    }
    mods
}

/// Write the tab modifiers into a saved compound.
fn put_comp_mods(nbt: &mut Compound, mods: &[CompMod]) {
    let mut ops = Compound::new();
    for (index, slot) in mods.iter().enumerate() {
        let mut entry = Compound::new();
        entry.insert(key!(K_MOD_OP), Tag::String(slot.operation.id().into()));
        entry.insert(
            key!(K_MOD_ROT),
            Tag::String(slot.modifier.rotation.id().into()),
        );
        entry.insert(
            key!(K_MOD_FLIP_Y),
            Tag::Byte(i8::from(slot.modifier.flip_y)),
        );
        ops.insert(key!(index.to_string().as_str()), Tag::Compound(entry));
    }
    nbt.insert(key!(K_COMP_OPS), Tag::Compound(ops));
}

/// The composer inputs its tabs hold, in slot order, each with its ghost
/// slot's material (`SLOT_GHOSTS`).
fn composer_inputs(nbt: &Compound) -> Vec<Option<ComposerInput>> {
    let mods = comp_mods(nbt);
    (1..=COMPOSER_TABS)
        .map(|tab| {
            named_slot(nbt, &format!("{COMP_TAB}{tab}")).map(|(_, data)| ComposerInput {
                card: data.card,
                operation: mods[tab - 1].operation,
                modifier: mods[tab - 1].modifier,
                ghost: string(nbt, &format!("{COMP_GHOST}{tab}"))
                    .filter(|ghost| !ghost.is_empty() && ghost != "minecraft:air"),
            })
        })
        .collect()
}

/// The item stack a composer ghost slot mirrors into the container: the
/// block item its saved id names, or `None` for an empty/air slot.
fn ghost_stack(host: &dyn Host, nbt: &Compound, tab: usize) -> Option<ItemStack> {
    let id = string(nbt, &format!("{COMP_GHOST}{tab}"))
        .filter(|id| !id.is_empty() && id != "minecraft:air")?;
    let identifier = Identifier::parse_namespaced(&id)?;
    host.item_key(&identifier).map(ItemStack::of)
}

/// One composer tick (`ComposerTileEntity.tickServer`): when the output card
/// is present, rewrite its children from the tabs (`updateOutput` runs when
/// the composer is dirty; here the comparison is the dirtiness).
fn composer_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let mut changed = false;
    if let Some(mut out) = named_slot(&event.entity.nbt, COMP_OUT) {
        let children = composer_children(&composer_inputs(&event.entity.nbt));
        if out.1.children != children {
            out.1.card.shape = Shape::Composition;
            out.1.card.solid = true;
            out.1.children = children;
            put_named_slot(&mut event.entity.nbt, COMP_OUT, Some(&out));
            changed = true;
        }
    }
    // Mirror OUT + tabs into the container, and each ghost slot (10..=18) as
    // the block item its saved id names.
    let mut want: Vec<Option<ItemStack>> = Vec::with_capacity(19);
    want.push(
        named_slot(&event.entity.nbt, COMP_OUT)
            .as_ref()
            .and_then(|slot| card_stack(&*host, slot)),
    );
    for tab in 1..=COMPOSER_TABS {
        want.push(
            named_slot(&event.entity.nbt, &format!("{COMP_TAB}{tab}"))
                .as_ref()
                .and_then(|slot| card_stack(&*host, slot)),
        );
    }
    for tab in 1..=COMPOSER_TABS {
        want.push(ghost_stack(&*host, &event.entity.nbt, tab));
    }
    want.resize(19, None);
    if event.entity.items != want {
        event.entity.items = want;
        changed = true;
    }
    if changed {
        *event.reply = mod_api::BlockEntityTickReply::Changed;
    }
}

/// `/rftoolsbuilder composer <pos> load|unload|out|take [slot]`.
fn composer_command(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    let usage = "usage: /rftoolsbuilder composer <x> <y> <z> <load|unload|out|take> [slot]";
    let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
        return usage.to_owned();
    };
    let Some(CommandArgumentValue::String(mode)) = event.command.argument("mode") else {
        return usage.to_owned();
    };
    let pos = *pos;
    if !is_composer(host, pos) {
        return "not a composer".to_owned();
    }
    let saved = entity_at(host, pos)
        .and_then(|entity| entity.data(&*host))
        .unwrap_or_default();
    let tab_prefix = |slot: usize| format!("{COMP_TAB}{slot}");
    let checked_slot = |event: &RunModCommandEvent<'_>| -> Option<usize> {
        match event.command.argument("slot") {
            Some(CommandArgumentValue::Integer(value))
                if (1..=COMPOSER_TABS as i32).contains(value) =>
            {
                Some(*value as usize)
            }
            _ => None,
        }
    };
    match mode.as_str() {
        "load" => {
            let Some(slot) = checked_slot(event) else {
                return "usage: /rftoolsbuilder composer <x> <y> <z> load <slot 1-9>".to_owned();
            };
            if named_slot(&saved, &tab_prefix(slot)).is_some() {
                return format!("composer tab {slot} already holds a card");
            }
            let CommandSource::Player { player, .. } = &event.source else {
                return "only a player can load a composer".to_owned();
            };
            let player = *player;
            let Some(stack) = selected_card_stack(host, &player) else {
                return "Hold a shape card in your main hand".to_owned();
            };
            let data = CardData::read(&stack);
            let card = data.card;
            let prefix = tab_prefix(slot);
            if !edit_saved(host, pos, |nbt| {
                put_named_slot(nbt, &prefix, Some(&(CARD_ITEM.to_owned(), data.clone())));
            }) {
                return "the card could not be put in the composer".to_owned();
            }
            if !consume_selected(host, &player, &stack) {
                let _ = edit_saved(host, pos, |nbt| put_named_slot(nbt, &prefix, None));
                return "the card could not be taken from your hand".to_owned();
            }
            format!(
                "Composer tab {slot} loaded: {} {}x{}x{} offset {} {} {}",
                card.shape.description(),
                card.dimension[0],
                card.dimension[1],
                card.dimension[2],
                card.offset[0],
                card.offset[1],
                card.offset[2]
            )
        }
        "unload" => {
            let Some(slot) = checked_slot(event) else {
                return "usage: /rftoolsbuilder composer <x> <y> <z> unload <slot 1-9>".to_owned();
            };
            let Some(saved_slot) = named_slot(&saved, &tab_prefix(slot)) else {
                return format!("composer tab {slot} is empty");
            };
            let CommandSource::Player { player, .. } = &event.source else {
                return "only a player can unload a composer".to_owned();
            };
            let player = *player;
            let prefix = tab_prefix(slot);
            if !edit_saved(host, pos, |nbt| put_named_slot(nbt, &prefix, None)) {
                return "the card could not be taken out".to_owned();
            }
            if !give_saved_card(host, &player, &saved_slot) {
                let _ = edit_saved(host, pos, |nbt| {
                    put_named_slot(nbt, &prefix, Some(&saved_slot));
                });
                return "the card could not be given back".to_owned();
            }
            format!("Composer tab {slot} unloaded")
        }
        "out" => {
            if named_slot(&saved, COMP_OUT).is_some() {
                return "the composer already holds an output card".to_owned();
            }
            let CommandSource::Player { player, .. } = &event.source else {
                return "only a player can load a composer".to_owned();
            };
            let player = *player;
            let Some(stack) = selected_card_stack(host, &player) else {
                return "Hold a shape card in your main hand".to_owned();
            };
            let data = CardData::read(&stack);
            if !edit_saved(host, pos, |nbt| {
                put_named_slot(nbt, COMP_OUT, Some(&(CARD_ITEM.to_owned(), data.clone())));
            }) {
                return "the card could not be put in the composer".to_owned();
            }
            if !consume_selected(host, &player, &stack) {
                let _ = edit_saved(host, pos, |nbt| put_named_slot(nbt, COMP_OUT, None));
                return "the card could not be taken from your hand".to_owned();
            }
            "Composer output card loaded".to_owned()
        }
        "take" => {
            let Some(slot) = named_slot(&saved, COMP_OUT) else {
                return "no output card in the composer".to_owned();
            };
            let CommandSource::Player { player, .. } = &event.source else {
                return "only a player can take from a composer".to_owned();
            };
            let player = *player;
            if !edit_saved(host, pos, |nbt| put_named_slot(nbt, COMP_OUT, None)) {
                return "the output card could not be taken out".to_owned();
            }
            if !give_saved_card(host, &player, &slot) {
                let _ = edit_saved(host, pos, |nbt| {
                    put_named_slot(nbt, COMP_OUT, Some(&slot));
                });
                return "the output card could not be given back".to_owned();
            }
            format!(
                "Composer output card taken: {} children",
                slot.1.children.len()
            )
        }
        _ => usage.to_owned(),
    }
}

/// `/rftoolsbuilder composerop <pos> <slot> <op> <rot> <flip>`: one tab's
/// `ShapeModifier` (`PARAM_OPS`/`PARAM_ROTS`/`PARAM_FLIPS`).
fn composer_op(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    let usage = "usage: /rftoolsbuilder composerop <x> <y> <z> <slot> <union|subtract|intersect> <none|x|y|z> <true|false>";
    let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
        return usage.to_owned();
    };
    let Some(CommandArgumentValue::Integer(slot)) = event.command.argument("slot") else {
        return usage.to_owned();
    };
    let Some(CommandArgumentValue::String(op)) = event.command.argument("op") else {
        return usage.to_owned();
    };
    let Some(CommandArgumentValue::String(rot)) = event.command.argument("rot") else {
        return usage.to_owned();
    };
    let Some(CommandArgumentValue::String(flip)) = event.command.argument("flip") else {
        return usage.to_owned();
    };
    if !(1..=COMPOSER_TABS as i32).contains(slot) {
        return usage.to_owned();
    }
    let pos = *pos;
    if !is_composer(host, pos) {
        return "not a composer".to_owned();
    }
    let Some(operation) = ShapeOperation::parse(op) else {
        return format!("unknown composition operation '{op}'");
    };
    let Some(rotation) = runtime::Rotation::parse(rot) else {
        return format!("unknown rotation '{rot}'");
    };
    let flip_y = match flip.as_str() {
        "true" => true,
        "false" => false,
        _ => return usage.to_owned(),
    };
    let slot = *slot as usize;
    let saved = entity_at(host, pos)
        .and_then(|entity| entity.data(&*host))
        .unwrap_or_default();
    let mut mods = comp_mods(&saved);
    mods[slot - 1] = CompMod {
        operation,
        modifier: runtime::Modifier { rotation, flip_y },
    };
    if !edit_saved(host, pos, |nbt| put_comp_mods(nbt, &mods)) {
        return "the modifier could not be saved".to_owned();
    }
    format!(
        "Composer tab {slot}: {} {} flipY {}",
        operation.id(),
        rotation.id(),
        flip_y
    )
}

/// `/rftoolsbuilder composerghost <pos> <slot> <block|none>`: stamp one tab's
/// ghost slot (`ComposerTileEntity.SLOT_GHOSTS`), the material the composer
/// copies onto that child's `ghostBlock` (`ShapeCardItem.setGhostMaterial`:
/// an empty slot or an air item clears it). The slot is saved as the block id
/// it names; the tick mirrors it into container slot 10+slot-1 as that
/// block's item and rewrites the output card's children when it changes.
fn composer_ghost(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    let usage =
        "usage: /rftoolsbuilder composerghost <x> <y> <z> <slot 1-9> <block|none>".to_owned();
    let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
        return usage;
    };
    let Some(CommandArgumentValue::Integer(slot)) = event.command.argument("slot") else {
        return usage;
    };
    if !(1..=COMPOSER_TABS as i32).contains(slot) {
        return usage;
    }
    let pos = *pos;
    if !is_composer(host, pos) {
        return "not a composer".to_owned();
    }
    let slot = *slot as usize;
    let ghost = match event.command.argument("block") {
        None => None,
        Some(CommandArgumentValue::Id(id)) => {
            let id = id.to_string();
            // `setGhostMaterial` clears on an air block item.
            (!id.is_empty() && id != "minecraft:air").then_some(id)
        }
        Some(_) => return usage,
    };
    let key = format!("{COMP_GHOST}{slot}");
    if !edit_saved(host, pos, |nbt| {
        if let Some(ghost) = &ghost {
            nbt.insert(key!(key.as_str()), Tag::String(ghost.as_str().into()));
        } else {
            nbt.remove(&key!(key.as_str()));
        }
    }) {
        return "the ghost material could not be saved".to_owned();
    }
    match &ghost {
        Some(ghost) => format!("Composer tab {slot} ghost: {ghost}"),
        None => format!("Composer tab {slot} ghost cleared"),
    }
}

/// `/rftoolsbuilder composerstatus <pos>`.
fn composer_status(host: &dyn Host, pos: [i32; 3]) -> String {
    if !is_composer(host, pos) {
        return "not a composer".to_owned();
    }
    let saved = entity_at(host, pos)
        .and_then(|entity| entity.data(host))
        .unwrap_or_default();
    let children = composer_inputs(&saved)
        .into_iter()
        .filter(|input| input.is_some())
        .count();
    let cells = named_slot(&saved, COMP_OUT)
        .map(|(_, out)| runtime::composition_cells_at(&out.children, out.card.offset).len());
    composer_line(pos, children, cells)
}

// --- the projector -----------------------------------------------------------

/// The projector's saved state, in the integer units its opcodes speak.
#[derive(Clone, Copy, Debug)]
struct ProjState {
    active: bool,
    projecting: bool,
    offset: i32,
    offset_dest: i32,
    scale: i32,
    scale_dest: i32,
    angle: i32,
    angle_dest: i32,
    /// `grayscale`: the GRAYON/GRAYOFF toggle (jar default false).
    grayscale: bool,
    /// `autoRotate`: the auto-rotate toggle (jar default false).
    auto_rotate: bool,
    /// `sound`: the sound toggle (jar default true, contains-guarded load).
    sound: bool,
    /// `renderBlockModels`: the render-models toggle (jar default false).
    render_models: bool,
}

fn proj_state(nbt: &Compound) -> ProjState {
    let int = |key: &str, default: i32| match nbt.get(&key!(key)) {
        Some(Tag::Int(value)) => *value,
        _ => default,
    };
    ProjState {
        // The constructor defaults `active` on; an absent field is that default.
        active: !matches!(nbt.get(&key!(K_PROJ_ACTIVE)), Some(Tag::Byte(0))),
        projecting: matches!(nbt.get(&key!(K_PROJ_PROJECTING)), Some(Tag::Byte(1))),
        offset: int(K_PROJ_OFFSET, PROJECTOR_DEFAULT_OFFSET_INT),
        offset_dest: int(K_PROJ_OFFSET_DEST, PROJECTOR_DEFAULT_OFFSET_INT),
        scale: int(K_PROJ_SCALE, PROJECTOR_DEFAULT_SCALE_INT),
        scale_dest: int(K_PROJ_SCALE_DEST, PROJECTOR_DEFAULT_SCALE_INT),
        angle: int(K_PROJ_ANGLE, 0),
        angle_dest: int(K_PROJ_ANGLE_DEST, 0),
        // The jar constructor defaults `grayscale` off; an absent field is that.
        grayscale: matches!(nbt.get(&key!(K_PROJ_GRAYSCALE)), Some(Tag::Byte(1))),
        // The jar constructor defaults `autoRotate` off; an absent field is that.
        auto_rotate: matches!(nbt.get(&key!(K_PROJ_AUTOROTATE)), Some(Tag::Byte(1))),
        // The jar defaults `sound` on and both loads are contains-guarded
        // (`!contains("sound") || getBoolean("sound")`): only an explicit
        // off byte reads off — the `active` read shape above.
        sound: !matches!(nbt.get(&key!(K_PROJ_SOUND)), Some(Tag::Byte(0))),
        // The jar defaults `renderBlockModels` off and reads it unguarded;
        // an absent field is that default.
        render_models: matches!(nbt.get(&key!(K_PROJ_RENDER_MODELS)), Some(Tag::Byte(1))),
    }
}

fn put_proj_state(nbt: &mut Compound, state: &ProjState) {
    nbt.insert(key!(K_PROJ_ACTIVE), Tag::Byte(i8::from(state.active)));
    nbt.insert(
        key!(K_PROJ_PROJECTING),
        Tag::Byte(i8::from(state.projecting)),
    );
    nbt.insert(key!(K_PROJ_OFFSET), Tag::Int(state.offset));
    nbt.insert(key!(K_PROJ_OFFSET_DEST), Tag::Int(state.offset_dest));
    nbt.insert(key!(K_PROJ_SCALE), Tag::Int(state.scale));
    nbt.insert(key!(K_PROJ_SCALE_DEST), Tag::Int(state.scale_dest));
    nbt.insert(key!(K_PROJ_ANGLE), Tag::Int(state.angle));
    nbt.insert(key!(K_PROJ_ANGLE_DEST), Tag::Int(state.angle_dest));
    nbt.insert(key!(K_PROJ_GRAYSCALE), Tag::Byte(i8::from(state.grayscale)));
    nbt.insert(
        key!(K_PROJ_AUTOROTATE),
        Tag::Byte(i8::from(state.auto_rotate)),
    );
    nbt.insert(key!(K_PROJ_SOUND), Tag::Byte(i8::from(state.sound)));
    nbt.insert(
        key!(K_PROJ_RENDER_MODELS),
        Tag::Byte(i8::from(state.render_models)),
    );
}

/// One projector tick (`tickServer`): the redstone operations are not carried
/// (the command sets `active` and the destinations directly), `updateProjecting`
/// recomputes the flag, and the OFFSET/SCALE destinations step one integer
/// unit per tick toward their targets. The angle follows
/// `runtime::projector_angle_tick`: the manual destination chase, or — with
/// auto-rotate on — the jar's tick-side advance (there `tickClient`; this
/// port's one saved angle is advanced here, slice 18's stepping precedent,
/// so the synced submit pose and the status readout read the same angle).
fn projector_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let pos = event.pos;
    let card = saved_card(&event.entity.nbt);
    let mut state = proj_state(&event.entity.nbt);
    let stepped = ProjState {
        active: state.active,
        projecting: state.active && card.is_some(),
        offset: projector_step(state.offset, state.offset_dest),
        offset_dest: state.offset_dest,
        scale: projector_step(state.scale, state.scale_dest),
        scale_dest: state.scale_dest,
        angle: projector_angle_tick(state.angle, state.angle_dest, state.auto_rotate),
        angle_dest: state.angle_dest,
        grayscale: state.grayscale,
        auto_rotate: state.auto_rotate,
        sound: state.sound,
        render_models: state.render_models,
    };
    let changed = stepped.offset != state.offset
        || stepped.scale != state.scale
        || stepped.angle != state.angle
        || stepped.projecting != state.projecting;
    state = stepped;
    if changed {
        put_proj_state(&mut event.entity.nbt, &state);
        *event.reply = mod_api::BlockEntityTickReply::Changed;
        hud_sync(host, pos);
    }
    let want = vec![card.as_ref().and_then(|slot| card_stack(&*host, slot))];
    if event.entity.items != want {
        event.entity.items = want;
        *event.reply = mod_api::BlockEntityTickReply::Changed;
    }
}

/// The client's copy of a projector: its card and projection fields, so
/// `block_entity_submit` draws what the server saved (`saveClientDataToNBT`).
fn projector_update_tag(nbt: &Compound) -> Compound {
    let mut tag = Compound::new();
    if let Some((item, data)) = saved_card(nbt) {
        write_saved_card(&mut tag, Some((&item, &data)));
    }
    put_proj_state(&mut tag, &proj_state(nbt));
    tag
}

/// The face sprite a formula plane is tinted with: the jar's planes are
/// untextured `POSITION_COLOR` quads, so the nearest pin surface is a cube
/// whose faces are a texture times the material tint. The texture is this
/// package's own plain white tile (`textures/block/projector_plane.png`,
/// generated), so the tint reads as the jar's flat COL_DEFAULT.
const PROJECTOR_PLANE_SPRITE: &str = "rftoolsbuilder:block/projector_plane";

/// `ProjectorRenderer.render`: the held shape's cells drawn above the block.
/// Every cell of every card kind draws its tinted plane by default (the
/// jar's `renderBlockModels` off): a palette value of 0 is `COL_DEFAULT`
/// ([`runtime::projector_plane_tint`]), a cell carrying a block wears that
/// block's `MapColor` colour ([`runtime::projector_plane_tint_for`], read
/// from the pin's `map_color` + `map_color_rgba`), and the projector's
/// grayscale toggle greys either (the jar's `renderPlaneImmediate` branch).
/// With the render-models toggle on (slice 28) each cell draws its block
/// model instead — the cell's own block, else the dummy SUPPORT state every
/// palette-0 cell decodes to upstream, and no grayscale, as in the jar's
/// `renderBlockModels` path. Scanline is not carried (no additive-blend
/// submit at this pin — slices 26/27); the sound toggle is carried as saved
/// state and command only (the jar defines no playback consumer for it,
/// slice 27 gate). The synced angle already carries auto-rotate's advance
/// (the tick above), so the pose rotates as the jar's does.
fn projector_submit(host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
    if !matches!(
        event.entity.nbt.get(&key!(K_PROJ_PROJECTING)),
        Some(Tag::Byte(1))
    ) {
        return;
    }
    let Some((_, data)) = saved_card(&event.entity.nbt) else {
        return;
    };
    let state = proj_state(&event.entity.nbt);
    let scale = projector_scale_of_int(state.scale);
    let lift = 1.0 + state.offset as f32 / 20.0;
    event.draw.push();
    event.draw.translate([0.5, lift, 0.5]);
    if state.angle != 0 {
        event
            .draw
            .rotate_about([0.0, 1.0, 0.0], state.angle as f32, [0.0, 0.0, 0.0]);
    }
    event.draw.scale([scale, scale, scale]);
    // Full-bright light: the submit pose carries no light of its own here, and
    // unlit models read as a black cube (measured on the first screenshot).
    event.draw.set_light(0x00f0_00f0);
    // One cell list for both paths: a scan card's volume cells (each carrying
    // its scanned block id) and a plain/composition card's plane cells (each
    // carrying its winning ghost block, if any).
    let cells: Vec<runtime::ProjectorPlaneCell> = if data.card.shape == Shape::Scan {
        data.volume
            .iter()
            .take(PROJECTOR_MAX_DRAW_CELLS)
            .map(|cell| runtime::ProjectorPlaneCell {
                relative: cell.relative,
                block: Some(cell.block.clone()),
            })
            .collect()
    } else {
        projector_plane_cells(
            data.card,
            &data.children,
            &data.volume,
            PROJECTOR_MAX_DRAW_CELLS as u64,
        )
    };
    // A block's MapColor as the jar's getColor reads it: the state's id,
    // decoded at the base shade (`map_color_rgba` is the pin's id-to-RGB read).
    let map_rgba = |block: Option<&str>| -> Option<[u8; 4]> {
        let key = host.block_key(block?)?;
        let state = host.block_state_default(key)?;
        let id = host.block_states().map_color(state)?;
        host.block_states()
            .map_color_rgba(runtime::map_pixel(id, runtime::MAP_COLOUR_BASE_SHADE))
    };
    let face = CubeFace::new(PROJECTOR_PLANE_SPRITE);
    for cell in cells {
        // A ghost (or scan) block this world no longer knows leaves the
        // child's state null, which the server allocates palette value 0
        // (the jar's `Tools.getBlock(...) == null`): the cell then draws as a
        // plain cell (COL_DEFAULT).
        let ghost_key = cell.block.as_deref().and_then(|b| host.block_key(b));
        if projector_cell_draw(state.render_models) == ProjectorCellDraw::Model {
            // The cell's own block, else the dummy SUPPORT state a
            // palette-0 cell decodes to upstream (`decodePlane`).
            if let Some(key) = ghost_key.or_else(|| host.block_key(SUPPORT_BLOCK)) {
                event.draw.push();
                event.draw.translate([
                    cell.relative[0] as f32,
                    cell.relative[1] as f32,
                    cell.relative[2] as f32,
                ]);
                let _ = event.draw.block(key, &[]);
                event.draw.pop();
                continue;
            }
        }
        // `draw.cube` takes texels (16 to a block, as a model element's
        // box does — measured: block-unit coordinates drew a 3-texel speck),
        // and a face with no UVs takes the box's own texels, so the box
        // stays at 0..16 under a per-cell translate or its faces sample
        // neighbouring atlas sprites (measured: offset boxes drew atlas
        // neighbours instead of the flat tint).
        let [x, y, z] = cell.relative;
        let block = cell.block.as_deref();
        let tint = match block {
            None => projector_plane_tint(state.grayscale),
            Some(id) => {
                runtime::projector_plane_tint_for(Some(id), map_rgba(Some(id)), state.grayscale)
            }
        };
        event.draw.push();
        event.draw.translate([x as f32, y as f32, z as f32]);
        let _ = event
            .draw
            .cube([0.0, 0.0, 0.0], [16.0, 16.0, 16.0], [Some(face); 6], tint);
        event.draw.pop();
    }
    event.draw.pop();
}

/// `/rftoolsbuilder projector <pos>
/// load|unload|on|off|grayon|grayoff|rotateon|rotateoff|soundon|soundoff|rendermodelson|rendermodelsoff`.
fn projector_command(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    let usage = "usage: /rftoolsbuilder projector <x> <y> <z> \
                 <load|unload|on|off|grayon|grayoff|rotateon|rotateoff|soundon|soundoff|rendermodelson|rendermodelsoff>";
    let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
        return usage.to_owned();
    };
    let Some(CommandArgumentValue::String(mode)) = event.command.argument("mode") else {
        return usage.to_owned();
    };
    let pos = *pos;
    if !is_shape_projector(host, pos) {
        return "not a projector".to_owned();
    }
    let saved = entity_at(host, pos)
        .and_then(|entity| entity.data(&*host))
        .unwrap_or_default();
    match mode.as_str() {
        "load" => {
            if saved_card(&saved).is_some() {
                return "the projector already holds a shape card".to_owned();
            }
            let CommandSource::Player { player, .. } = &event.source else {
                return "only a player can load a projector".to_owned();
            };
            let player = *player;
            let Some(stack) = selected_card_stack(host, &player) else {
                return "Hold a shape card in your main hand".to_owned();
            };
            let data = CardData::read(&stack);
            if !edit_saved(host, pos, |nbt| {
                write_saved_card(nbt, Some((CARD_ITEM, &data)));
            }) {
                return "the card could not be put in the projector".to_owned();
            }
            if !consume_selected(host, &player, &stack) {
                let _ = edit_saved(host, pos, |nbt| write_saved_card(nbt, None));
                return "the card could not be taken from your hand".to_owned();
            }
            format!("Projector card loaded: {} cells", card_cells(&data))
        }
        "unload" => {
            let Some(slot) = saved_card(&saved) else {
                return "no shape card in the projector".to_owned();
            };
            let CommandSource::Player { player, .. } = &event.source else {
                return "only a player can unload a projector".to_owned();
            };
            let player = *player;
            if !edit_saved(host, pos, |nbt| write_saved_card(nbt, None)) {
                return "the card could not be taken out".to_owned();
            }
            if !give_saved_card(host, &player, &slot) {
                let _ = edit_saved(host, pos, |nbt| {
                    write_saved_card(nbt, Some((&slot.0, &slot.1)));
                });
                return "the card could not be given back".to_owned();
            }
            "Projector card taken".to_owned()
        }
        "on" | "off" => {
            let active = mode == "on";
            if !edit_saved(host, pos, |nbt| {
                let mut state = proj_state(nbt);
                state.active = active;
                put_proj_state(nbt, &state);
            }) {
                return "the projector state could not be saved".to_owned();
            }
            hud_sync(host, pos);
            format!("Projector {}", if active { "on" } else { "off" })
        }
        "grayon" | "grayoff" => {
            // The jar's GRAYON/GRAYOFF opcodes: idempotent set of the
            // `grayscale` field, then a projection refresh + client sync
            // (here `hud_sync` pushes the saved state the submit reads).
            let grayscale = mode == "grayon";
            if !edit_saved(host, pos, |nbt| {
                let mut state = proj_state(nbt);
                state.grayscale = grayscale;
                put_proj_state(nbt, &state);
            }) {
                return "the projector state could not be saved".to_owned();
            }
            hud_sync(host, pos);
            format!(
                "Projector grayscale {}",
                if grayscale { "on" } else { "off" }
            )
        }
        "rotateon" | "rotateoff" => {
            // The jar's GUI `PARAM_AUTO` toggle (there is no opcode for it):
            // an idempotent set of the `autoRotate` field, then a client sync
            // (here `hud_sync` pushes the saved state the submit reads); the
            // tick advances the angle while it is on.
            let auto_rotate = mode == "rotateon";
            if !edit_saved(host, pos, |nbt| {
                let mut state = proj_state(nbt);
                state.auto_rotate = auto_rotate;
                if !auto_rotate {
                    // Re-base the manual destination on the angle reached:
                    // off holds the angle steady (the jar's client copy stops
                    // advancing where it is) until a new destination is set.
                    state.angle_dest = state.angle;
                }
                put_proj_state(nbt, &state);
            }) {
                return "the projector state could not be saved".to_owned();
            }
            hud_sync(host, pos);
            format!(
                "Projector auto-rotate {}",
                if auto_rotate { "on" } else { "off" }
            )
        }
        "soundon" | "soundoff" => {
            // The jar's GUI `PARAM_SOUND` toggle (there is no opcode for
            // sound): an idempotent set of the `sound` field, then a client
            // sync — and, unlike the GRAY arm, no projection refresh, as in
            // the jar's `applySettings`. The jar defines no playback
            // consumer for the field (slice-27 gate), so nothing is played:
            // the toggle surface is carried, not a sound invented for it.
            let sound = mode == "soundon";
            if !edit_saved(host, pos, |nbt| {
                let mut state = proj_state(nbt);
                state.sound = sound;
                put_proj_state(nbt, &state);
            }) {
                return "the projector state could not be saved".to_owned();
            }
            hud_sync(host, pos);
            format!("Projector sound {}", if sound { "on" } else { "off" })
        }
        "rendermodelson" | "rendermodelsoff" => {
            // The jar's GUI `PARAM_RENDERMODELS` toggle (there is no opcode
            // for it): an idempotent set of the `renderBlockModels` field,
            // then a projection refresh + client sync. The refresh's
            // observable half here is `hud_sync`: the submit reads the
            // synced toggle every frame (the jar also re-requests shape
            // data with the solid-optimisation flag flipped, which this
            // port's all-cells enumeration already covers).
            let render_models = mode == "rendermodelson";
            if !edit_saved(host, pos, |nbt| {
                let mut state = proj_state(nbt);
                state.render_models = render_models;
                put_proj_state(nbt, &state);
            }) {
                return "the projector state could not be saved".to_owned();
            }
            hud_sync(host, pos);
            format!(
                "Projector render models {}",
                if render_models { "on" } else { "off" }
            )
        }
        _ => usage.to_owned(),
    }
}

/// `/rftoolsbuilder projectoradjust <pos> <offset|scale|angle> <value>`: set
/// one opcode destination; the tick steps toward it (`handleOpcode`).
fn projector_adjust(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    let usage = "usage: /rftoolsbuilder projectoradjust <x> <y> <z> <offset|scale|angle> <value>";
    let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
        return usage.to_owned();
    };
    let Some(CommandArgumentValue::String(what)) = event.command.argument("what") else {
        return usage.to_owned();
    };
    let Some(CommandArgumentValue::Integer(value)) = event.command.argument("value") else {
        return usage.to_owned();
    };
    let pos = *pos;
    if !is_shape_projector(host, pos) {
        return "not a projector".to_owned();
    }
    let value = *value;
    let saved = entity_at(host, pos)
        .and_then(|entity| entity.data(&*host))
        .unwrap_or_default();
    let mut state = proj_state(&saved);
    match what.as_str() {
        "offset" => state.offset_dest = value,
        "scale" => state.scale_dest = value,
        "angle" => state.angle_dest = value,
        _ => return usage.to_owned(),
    }
    if !edit_saved(host, pos, |nbt| put_proj_state(nbt, &state)) {
        return "the projector destination could not be saved".to_owned();
    }
    format!("Projector {what} destination {value}")
}

/// `/rftoolsbuilder projectorstatus <pos>`.
fn projector_status(host: &dyn Host, pos: [i32; 3]) -> String {
    if !is_shape_projector(host, pos) {
        return "not a projector".to_owned();
    }
    let saved = entity_at(host, pos)
        .and_then(|entity| entity.data(host))
        .unwrap_or_default();
    let state = proj_state(&saved);
    let card = saved_card(&saved);
    projector_line(
        pos,
        &ProjectorStatus {
            active: state.active,
            projecting: state.active && card.is_some(),
            cells: card.as_ref().map_or(0, |(_, data)| card_cells(data)),
            offset_int: state.offset,
            scale_int: state.scale,
            angle_int: state.angle,
        },
    )
}

/// `/rftoolsbuilder rgb <state>`: the state's MapColor id, its decoded RGBA
/// (base shade) and the jar's clamped plane tint. `state` is read as
/// `/setblock` reads a block state, so properties are allowed.
fn rgb_command(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    let usage = "usage: /rftoolsbuilder rgb <block state>";
    let Some(CommandArgumentValue::String(name)) = event.command.argument("state") else {
        return usage.to_owned();
    };
    let Some(state) = host.block_state_id(name) else {
        return format!("unknown block state: {name}");
    };
    let Some(id) = host.block_states().map_color(state) else {
        return format!("no map colour for: {name}");
    };
    let Some(rgba) = host
        .block_states()
        .map_color_rgba(runtime::map_pixel(id, runtime::MAP_COLOUR_BASE_SHADE))
    else {
        return format!("no map colour decode for: {name}");
    };
    let block = name.split('[').next().unwrap_or(name.as_str());
    runtime::map_colour_line(block, id, rgba)
}

// ---------------------------------------------------------------------------
// The shape card screen (`GuiShapeCard`): the card item's own mod screen
// ---------------------------------------------------------------------------

/// The mod's own screen id (`ClientHost::mod_screen_open`): every mod screen is
/// its mod's, so the hooks check it is ours before drawing or taking input.
const CARD_SCREEN: &str = "rftoolsbuilder";
/// The one channel the card screen sends its edit to the server on.
const CARD_CHANNEL: &str = "rftoolsbuilder:card";
/// The panel the card screen draws over the world.
const CARD_PANEL: [f32; 4] = [8.0, 8.0, 200.0, 176.0];
/// The shape button: it cycles the jar's shapes.
const CARD_SHAPE: [f32; 4] = [16.0, 32.0, 140.0, 20.0];
/// The solid/hollow toggle.
const CARD_SOLID: [f32; 4] = [16.0, 56.0, 140.0, 20.0];
/// The dimension text field (`"5 5 5"`).
const CARD_DIMENSION: [f32; 4] = [16.0, 80.0, 140.0, 20.0];
/// The offset text field (`"0 0 0"`).
const CARD_OFFSET: [f32; 4] = [16.0, 104.0, 140.0, 20.0];
/// The button that writes the card.
const CARD_APPLY: [f32; 4] = [16.0, 128.0, 68.0, 20.0];

/// The screen's state, kept by the mod: its widgets are the mod's own
/// (`Widgets`), not the game's screen's.
static CARD_GUI: Mutex<Option<CardGui>> = Mutex::new(None);

/// One open card screen: the card it edits, its widgets and the last answer.
struct CardGui {
    /// The card the screen was opened on: what it does not edit stays.
    base: Card,
    /// The fields its buttons and text boxes show.
    edit: runtime::CardEdit,
    /// The mod-owned widgets (buttons and text fields) and their focus.
    widgets: Widgets,
    /// The shape button.
    shape: WidgetId,
    /// The solid/hollow button.
    solid: WidgetId,
    /// The dimension field.
    dimension: WidgetId,
    /// The offset field.
    offset: WidgetId,
    /// The Apply button.
    apply: WidgetId,
    /// The last answer, drawn under the widgets.
    message: String,
}

impl CardGui {
    /// A screen for `base`, with every widget built and labelled.
    fn new(base: Card) -> Self {
        let edit = runtime::CardEdit::of(base);
        let mut widgets = Widgets::new();
        let shape = widgets.add_button(Button::new(CARD_SHAPE, Text::literal("")));
        let solid = widgets.add_button(Button::new(CARD_SOLID, Text::literal("")));
        let dimension = widgets.add_text_field(TextField::new(CARD_DIMENSION, 32));
        let offset = widgets.add_text_field(TextField::new(CARD_OFFSET, 32));
        let apply = widgets.add_button(Button::new(CARD_APPLY, Text::literal("Apply")));
        let mut gui = Self {
            base,
            edit,
            widgets,
            shape,
            solid,
            dimension,
            offset,
            apply,
            message: String::new(),
        };
        gui.refresh();
        gui
    }

    /// Writes the edit into the button labels and the text fields.
    fn refresh(&mut self) {
        let shape = format!("Shape: {}", self.edit.shape.description());
        let word = if self.edit.solid { "on" } else { "off" };
        let solid = format!("Solid: {word}");
        if let Some(button) = self.widgets.button_mut(self.shape) {
            button.label = Text::literal(shape);
        }
        if let Some(button) = self.widgets.button_mut(self.solid) {
            button.label = Text::literal(solid);
        }
        let [dx, dy, dz] = self.edit.dimension;
        let [ox, oy, oz] = self.edit.offset;
        let dimension = format!("{dx} {dy} {dz}");
        let offset = format!("{ox} {oy} {oz}");
        if let Some(field) = self.widgets.text_field_mut(self.dimension) {
            field.set_value(&dimension);
        }
        if let Some(field) = self.widgets.text_field_mut(self.offset) {
            field.set_value(&offset);
        }
    }

    /// A button was pressed: run its action.
    fn press(&mut self, id: WidgetId, host: &dyn ClientHost) {
        if id == self.shape {
            self.edit.next_shape();
        } else if id == self.solid {
            self.edit.toggle_solid();
        } else if id == self.apply {
            self.apply(host);
            return;
        } else {
            return;
        }
        self.message = self.edit.summary();
        self.refresh();
    }

    /// Writes the fields' values onto the held card: the text boxes are parsed
    /// (a malformed one keeps the last good value), the edit is validated and
    /// queued to the server, which owns the stack's write.
    fn apply(&mut self, host: &dyn ClientHost) {
        if let Some(field) = self.widgets.text_field(self.dimension)
            && let Some(dimension) = runtime::parse_dimension(field.value())
        {
            self.edit.dimension = dimension;
        }
        if let Some(field) = self.widgets.text_field(self.offset)
            && let Some(offset) = runtime::parse_offset(field.value())
        {
            self.edit.offset = offset;
        }
        let mut next = self.base;
        match self.edit.apply_to(&mut next) {
            Ok(()) => {
                self.base = next;
                let text = self.edit.encode();
                let encoded = mod_api::encode_payload(&text, mod_api::PAYLOAD_DECODE_BUDGET);
                match encoded {
                    Ok(bytes) => {
                        let id = PayloadId(CARD_CHANNEL.to_owned());
                        let sent = host.queue_payload_to_server(&id, PayloadBytes(bytes));
                        self.message = match sent {
                            Ok(_) => "Applied".to_owned(),
                            Err(error) => format!("Send failed: {error:?}"),
                        };
                    }
                    Err(error) => self.message = format!("Encode failed: {error:?}"),
                }
            }
            Err(runtime::CardError::TooLarge { cells, limit }) => {
                self.message = format!("Too large: {cells} cells (limit {limit})");
            }
        }
        self.refresh();
    }
}

/// A card in hand was used: on the client it opens the shape card screen.
/// The server has no screen to open and lets the item's own use run.
fn on_card_use_item(host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
    if event.hand != Hand::Main {
        return None;
    }
    let HostSide::Client(client) = host else {
        return None;
    };
    let data = CardData::read(event.stack);
    if event.stack.item().id(&*client) != CARD_ITEM {
        return None;
    }
    if let Ok(mut gui) = CARD_GUI.lock() {
        *gui = Some(CardGui::new(data.card));
    }
    let opened = client.mod_screen_open(CARD_SCREEN);
    opened.then_some(InteractionResult::Success)
}

/// Draws the card screen when it is the open one.
pub(crate) fn on_card_screen_render(host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
    if host.mod_screen() != Some(CARD_SCREEN) {
        return;
    }
    let Ok(mut gui) = CARD_GUI.lock() else {
        return;
    };
    let Some(gui) = gui.as_mut() else {
        return;
    };
    let draw = &mut *event.draw;
    draw.fill(CARD_PANEL, 0xf010_1418);
    draw.text("Shape Card", [16.0, 14.0], 0xffff_ffff, false);
    let summary = gui.edit.summary();
    draw.text(&summary, [16.0, 152.0], 0xffa0_a0a0, false);
    draw.text(&gui.message, [88.0, 134.0], 0xffff_ffff, false);
    let _ = gui.widgets.draw(draw, host, event.screen.mouse);
}

/// Takes a press on the card screen's widgets.
pub(crate) fn on_card_screen_press(
    host: &dyn ClientHost,
    event: &mut ScreenMouseButtonPressedPreEvent<'_>,
) -> Flow {
    if host.mod_screen() != Some(CARD_SCREEN) {
        return Flow::Continue;
    }
    let Ok(mut gui) = CARD_GUI.lock() else {
        return Flow::Continue;
    };
    let Some(gui) = gui.as_mut() else {
        return Flow::Continue;
    };
    let outcome = {
        let widgets = &mut gui.widgets;
        widgets.mouse_pressed(host, event.screen.mouse, event.button, event.modifiers)
    };
    if let Outcome::Pressed(id) = outcome {
        gui.press(id, host);
    }
    if outcome.handled() {
        event.cancelled = true;
        return Flow::Cancel;
    }
    Flow::Continue
}

/// Takes a release the card screen's widgets were dragging.
pub(crate) fn on_card_screen_release(
    host: &dyn ClientHost,
    event: &mut ScreenMouseButtonReleasedPreEvent<'_>,
) -> Flow {
    if host.mod_screen() != Some(CARD_SCREEN) {
        return Flow::Continue;
    }
    let Ok(mut gui) = CARD_GUI.lock() else {
        return Flow::Continue;
    };
    let Some(gui) = gui.as_mut() else {
        return Flow::Continue;
    };
    if gui.widgets.mouse_released(event.button).handled() {
        event.cancelled = true;
        return Flow::Cancel;
    }
    Flow::Continue
}

/// Takes a key on the card screen: Tab moves the focus, Enter presses, a field
/// edits.
pub(crate) fn on_card_screen_key(
    host: &dyn ClientHost,
    event: &mut ScreenKeyPressedPreEvent<'_>,
) -> Flow {
    if host.mod_screen() != Some(CARD_SCREEN) {
        return Flow::Continue;
    }
    let Ok(mut gui) = CARD_GUI.lock() else {
        return Flow::Continue;
    };
    let Some(gui) = gui.as_mut() else {
        return Flow::Continue;
    };
    let outcome = gui.widgets.key_pressed(host, event.key, event.modifiers);
    if let Outcome::Pressed(id) = outcome {
        gui.press(id, host);
    }
    if outcome.handled() {
        event.cancelled = true;
        return Flow::Cancel;
    }
    Flow::Continue
}

/// Takes a typed character into the card screen's focused text field.
pub(crate) fn on_card_screen_char(
    host: &dyn ClientHost,
    event: &mut ScreenCharTypedPreEvent<'_>,
) -> Flow {
    if host.mod_screen() != Some(CARD_SCREEN) {
        return Flow::Continue;
    }
    let Ok(mut gui) = CARD_GUI.lock() else {
        return Flow::Continue;
    };
    let Some(gui) = gui.as_mut() else {
        return Flow::Continue;
    };
    if gui.widgets.char_typed(host, event.c).handled() {
        event.cancelled = true;
        return Flow::Cancel;
    }
    Flow::Continue
}

/// Registers the card screen's edit channel (`register`): the client queues the
/// edit, the server writes it onto the held card.
fn register_card_channel(registrar: &mut dyn Registrar) {
    let mut payloads = registrar.payload_handlers();
    let mut view = payloads.registrar("1");
    let id = PayloadId(CARD_CHANNEL.to_owned());
    let _token =
        view.play_to_server_typed::<String>(id, |text, context| apply_card_edit(&text, context));
}

/// The card screen's edit reaching the server: the one place the held stack is
/// written, since a client cannot write its own inventory.
fn apply_card_edit(text: &str, context: &mut dyn IPayloadContext) -> Result<(), String> {
    let Some(edit) = runtime::CardEdit::decode(text) else {
        return Err("the card screen sent an unreadable card".to_owned());
    };
    let player = context.player().map_err(|error| format!("{error:?}"))?;
    let host = context
        .server_host()
        .map_err(|error| format!("{error:?}"))?;
    let Some(mut data) = held_card(host, &player) else {
        return Err("no shape card in the main hand".to_owned());
    };
    let applied = edit.apply_to(&mut data.card);
    if let Err(runtime::CardError::TooLarge { cells, limit }) = applied {
        return Err(format!("too large: {cells} cells (limit {limit})"));
    }
    if write_held_card(host, &player, &data) {
        Ok(())
    } else {
        Err("the card could not be written".to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mover_shield_and_chamber_charge_are_operator_only() {
        // `movercharge`, `shieldcharge` and `chambercharge` conjure FE into a
        // remote buffer at caller-chosen coordinates, exactly like the
        // Builder's `/charge`: all three register at gamemaster level with
        // the shared refusal, mirroring the 0.2.21 `/charge` fix.
        let mut commands = Vec::new();
        {
            let mut event = RegisterCommandsEvent {
                commands: &mut commands,
            };
            on_register_commands(&mut event);
        }
        for name in ["movercharge", "shieldcharge", "chambercharge"] {
            let usage = format!("rftoolsbuilder {name} ");
            let command = commands
                .iter()
                .find(|command| command.usage.starts_with(&usage))
                .unwrap_or_else(|| panic!("{name} is registered"));
            assert_eq!(
                command.level, LEVEL_GAMEMASTERS,
                "{name} needs an operator: {}",
                command.usage
            );
            assert_eq!(
                command.denied.as_deref(),
                Some(CHARGE_DENIED),
                "{name} answers below gamemasters with the charge refusal"
            );
        }
    }

    #[test]
    fn a_component_round_trips_a_card() {
        let card = Card {
            shape: Shape::Sphere,
            solid: false,
            dimension: [7, 3, 5],
            offset: [2, -1, 3],
            modifier: runtime::Modifier {
                rotation: runtime::Rotation::Y,
                flip_y: true,
            },
            kind: CardKind::Quarry(Quarry {
                silk: true,
                fortune: false,
                clearing: true,
                voids: false,
            }),
            voiding: Voiding::empty().with("gravel").with("dirt"),
            tag_matching: true,
        };
        let mut data = Compound::new();
        put_card(&mut data, card);
        assert_eq!(card_of(&data), card);
        assert_eq!(string(&data, K_SHAPE).as_deref(), Some("SHAPE_SPHERE"));
        assert_eq!(ints(&data, K_DIMENSION), Some([7, 3, 5]));
        assert_eq!(ints(&data, K_OFFSET), Some([2, -1, 3]));
    }

    #[test]
    fn a_missing_or_broken_component_is_the_jars_default_card() {
        assert_eq!(card_of(&Compound::new()), Card::default());
        let mut broken = Compound::new();
        broken.insert(key!(K_SHAPE), Tag::String("SHAPE_UNKNOWN".into()));
        broken.insert(key!(K_DIMENSION), Tag::String("nope".into()));
        let card = card_of(&broken);
        assert_eq!(card.shape, Shape::Box, "an uncarried shape falls back");
        assert_eq!(card.dimension, [5, 5, 5], "a broken box falls back");
        assert!(card.solid, "the jar's default is solid");
    }

    #[test]
    fn the_selection_round_trips_and_drops_what_it_does_not_use() {
        let selection = Selection {
            mode: 2,
            target: Some(("minecraft:overworld".to_owned(), [1, 2, 3])),
            corner1: Some([4, 5, 6]),
        };
        let mut data = Compound::new();
        put_selection(&mut data, &selection);
        assert_eq!(selection_of(&data), selection);
        put_selection(&mut data, &Selection::default());
        assert!(!data.contains_key(&key!(K_SELECTED)));
        assert!(!data.contains_key(&key!(K_CORNER1)));
        assert_eq!(selection_of(&data), Selection::default());
    }

    #[test]
    fn the_two_corner_click_is_the_jars_box() {
        // Corners (0,64,0) and (4,68,4) on a Builder at (10,64,10): a 5×5×5
        // box whose centre sits at (2,66,2), so the offset is (-8,2,-8).
        let card = from_corners([0, 64, 0], [4, 68, 4], [10, 64, 10]);
        assert_eq!(card.shape, Shape::Box);
        assert!(card.solid);
        assert_eq!(card.dimension, [5, 5, 5]);
        assert_eq!(card.offset, [-8, 2, -8]);
        // A single block is 1×1×1 at the clicked corner.
        let one = from_corners([3, 70, 3], [3, 70, 3], [0, 64, 0]);
        assert_eq!(one.dimension, [1, 1, 1]);
        assert_eq!(one.offset, [3, 6, 3]);
    }

    #[test]
    fn the_corner_guards_are_the_jars_three_refusals() {
        let target = Selection {
            mode: 1,
            target: Some(("minecraft:overworld".to_owned(), [1, 2, 3])),
            corner1: None,
        };
        assert!(matches!(
            selection_guard(&target, "minecraft:overworld", [9, 9, 9]),
            Guard::Ok
        ));
        assert!(matches!(
            selection_guard(&target, "minecraft:the_nether", [9, 9, 9]),
            Guard::OtherDimension
        ));
        assert!(matches!(
            selection_guard(&target, "minecraft:overworld", [1, 2, 3]),
            Guard::Cleared
        ));
        assert!(matches!(
            selection_guard(&Selection::default(), "minecraft:overworld", [9, 9, 9]),
            Guard::NoBuilder
        ));
    }

    #[test]
    fn the_installed_card_round_trips_through_the_saved_data() {
        // The card lives in the block entity's saved compound (the container slot did not carry a
        // click-time write through to the next command at this pin), so the saved form must hold
        // everything the stack's component held: the item and the card's data.
        let payload = CardData {
            card: Card {
                shape: Shape::Sphere,
                solid: false,
                dimension: [7, 3, 5],
                offset: [2, -1, 3],
                modifier: runtime::Modifier {
                    rotation: runtime::Rotation::Y,
                    flip_y: true,
                },
                kind: CardKind::Quarry(Quarry {
                    silk: false,
                    fortune: true,
                    clearing: false,
                    voids: false,
                }),
                voiding: Voiding::empty().with("stone"),
                tag_matching: false,
            },
            selection: Selection {
                mode: 2,
                target: Some(("minecraft:overworld".to_owned(), [10, 64, 10])),
                corner1: Some([1, 2, 3]),
            },
            filter: Filter {
                mode: FilterMode::Deny,
                value: "#c:stones".to_owned(),
            },
            ..CardData::default()
        };
        let mut data = Compound::new();
        write_saved_card(&mut data, Some(("rftoolsbuilder:shape_card_def", &payload)));
        let (item, read) = saved_card(&data).expect("the saved card comes back");
        assert_eq!(item, "rftoolsbuilder:shape_card_def");
        assert_eq!(
            read, payload,
            "shape, size, offset, turn and selection survive"
        );
        // An emptied slot leaves nothing behind.
        write_saved_card(&mut data, None);
        assert!(saved_card(&data).is_none());
    }

    #[test]
    fn a_builders_state_round_trips_through_its_compound() {
        let state = State {
            card: Some("SHAPE_BOX-true-5x5x5-0,0,0-0".to_owned()),
            cursor: Some([4, 65, -2]),
            progress: Progress {
                placed: 12,
                skipped: 40,
                voided: 2,
            },
            done: false,
            cells: Some(runtime::CellCount {
                cells: 125,
                more: false,
            }),
            refusal: Some(Refusal {
                at: [4, 66, -2],
                reason: RefusalReason::NoMaterial,
            }),
            forced_chunk: Some([3, -1]),
            energy_spent: 8_100,
            filter_skipped: 300,
        };
        let mut nbt = Compound::new();
        state.write(&mut nbt);
        assert_eq!(State::read(&nbt), state);
        // A finished pass drops the cursor and the refusal, and says so.
        let done = State {
            cursor: None,
            done: true,
            refusal: None,
            ..state.clone()
        };
        done.write(&mut nbt);
        assert_eq!(State::read(&nbt), done);
        assert!(!nbt.contains_key(&key!(K_CURSOR)));
        assert!(!nbt.contains_key(&key!(K_REFUSAL_POS)));
        assert_eq!(nbt.get(&key!(K_REFUSAL)), Some(&Tag::Byte(REFUSAL_NONE)));
    }

    #[test]
    fn a_buffer_pays_only_what_it_holds() {
        let mut nbt = Compound::new();
        set_energy(&mut nbt, 8_100);
        assert_eq!(energy_of(&nbt), 8_100);
        let mut spent = 0;
        assert!(spend(
            &mut nbt,
            &mut spent,
            cell_cost(CellCharge::Quarry),
            0.0
        ));
        assert_eq!(energy_of(&nbt), 7_800);
        assert_eq!(spent, 300);
        // An empty buffer cannot pay a cell and leaves both the buffer and the spend untouched.
        set_energy(&mut nbt, 50);
        assert!(!spend(
            &mut nbt,
            &mut spent,
            cell_cost(CellCharge::Quarry),
            0.0
        ));
        assert_eq!(energy_of(&nbt), 50);
        assert_eq!(spent, 300);
        // The jar's max, not an overflowing int, is what a saved compound reports.
        set_energy(&mut nbt, i32::MAX as u32);
        assert_eq!(energy_of(&nbt), ENERGY_CAPACITY as u32);
    }

    #[test]
    fn the_infused_level_rides_the_saved_compound() {
        let mut nbt = Compound::new();
        assert_eq!(infused_of(&nbt), 0);
        nbt.insert(key!(K_INFUSED), Tag::Int(128));
        assert_eq!(infused_of(&nbt), 128);
        // Out-of-range reads clamp to the jar's cap; a non-int is no level at all.
        nbt.insert(key!(K_INFUSED), Tag::Int(9_999));
        assert_eq!(infused_of(&nbt), runtime::MAX_INFUSE);
        nbt.insert(key!(K_INFUSED), Tag::String("x".into()));
        assert_eq!(infused_of(&nbt), 0);
    }

    #[test]
    fn an_infused_builder_cell_costs_less() {
        let mut nbt = Compound::new();
        set_energy(&mut nbt, 10_000);
        let mut spent = 0;
        // 300 * (3 - 0.5) / 3 = 250 exactly.
        assert!(spend(
            &mut nbt,
            &mut spent,
            cell_cost(CellCharge::Quarry),
            0.5
        ));
        assert_eq!(spent, 250);
        assert_eq!(energy_of(&nbt), 9_750);
    }

    #[test]
    fn twenty_seven_quarry_cells_spend_the_exact_buffer_difference() {
        let mut nbt = Compound::new();
        set_energy(&mut nbt, 20_000);
        let mut spent = 0;
        for _ in 0..27 {
            assert!(spend(
                &mut nbt,
                &mut spent,
                cell_cost(CellCharge::Quarry),
                0.0
            ));
        }
        assert_eq!(spent, 8_100);
        assert_eq!(energy_of(&nbt), 11_900);
        // A void card over the same 27 cells spends builderRfPerOperation × 0.5, not the
        // jar's void-list or truncating-supplier readings.
        set_energy(&mut nbt, 20_000);
        spent = 0;
        for _ in 0..27 {
            assert!(spend(
                &mut nbt,
                &mut spent,
                cell_cost(CellCharge::Void),
                0.0
            ));
        }
        assert_eq!(spent, 6_750);
    }

    #[test]
    fn a_pass_belongs_to_one_card() {
        let card = Card {
            shape: Shape::Sphere,
            ..Card::default()
        };
        assert_eq!(
            fingerprint(card, "minecraft:dirt"),
            fingerprint(card, "minecraft:dirt")
        );
        assert_eq!(
            fingerprint(card, "minecraft:dirt"),
            "SHAPE_SPHERE-true-5x5x5-0,0,0-0-shape--false-minecraft:dirt",
            "the note the saved compound holds"
        );
        // What a quarry's pass depends on beyond its geometry: the type, the void list, the
        // tag toggle and the Builder's replacement block.
        assert_ne!(
            fingerprint(card, "minecraft:dirt"),
            fingerprint(card, "minecraft:cobblestone"),
            "the replacement block is part of the pass"
        );
        for other in [
            Card {
                dimension: [7, 7, 7],
                ..card
            },
            Card {
                offset: [1, 0, 0],
                ..card
            },
            Card {
                solid: false,
                ..card
            },
            Card {
                shape: Shape::Box,
                ..card
            },
            Card {
                modifier: runtime::Modifier {
                    rotation: runtime::Rotation::Y,
                    flip_y: false,
                },
                ..card
            },
            Card {
                kind: CardKind::Quarry(Quarry {
                    silk: false,
                    fortune: false,
                    clearing: false,
                    voids: false,
                }),
                ..card
            },
            Card {
                voiding: Voiding::empty().with("stone"),
                ..card
            },
            Card {
                tag_matching: true,
                ..card
            },
        ] {
            assert_ne!(
                fingerprint(card, "minecraft:dirt"),
                fingerprint(other, "minecraft:dirt"),
                "{other:?}"
            );
        }
    }

    #[test]
    fn the_card_component_round_trips_the_quarry_type_and_void_list() {
        // A card that loses its type or its void list when it is moved is the defect this
        // pins: the component, the saved data and the stack a Builder hands back all carry
        // them.
        let cards = [
            Card {
                kind: CardKind::Quarry(Quarry {
                    silk: false,
                    fortune: false,
                    clearing: false,
                    voids: false,
                }),
                voiding: Voiding::empty().with("gravel").with("dirt"),
                tag_matching: true,
                ..Card::default()
            },
            Card {
                kind: CardKind::Quarry(Quarry {
                    silk: true,
                    fortune: false,
                    clearing: true,
                    voids: false,
                }),
                ..Card::default()
            },
            Card {
                kind: CardKind::Quarry(Quarry {
                    silk: false,
                    fortune: true,
                    clearing: true,
                    voids: false,
                }),
                voiding: Voiding::empty().with("endstone"),
                ..Card::default()
            },
        ];
        for card in cards {
            let mut data = Compound::new();
            put_card(&mut data, card);
            assert_eq!(card_of(&data), card, "{card:?} survives its component");
            // The jar's own field names and shapes: a string type and a string list.
            assert_eq!(
                string(&data, K_TYPE).as_deref(),
                Some(card.kind.suffix()),
                "the type is the card type's resource suffix"
            );
            match data.get(&key!(K_VOIDING)) {
                Some(Tag::List(values)) => {
                    let names: Vec<String> = values
                        .iter()
                        .filter_map(|tag| match tag {
                            Tag::String(text) => Some(text.to_string_lossy()),
                            _ => None,
                        })
                        .collect();
                    assert_eq!(names.join(", "), card.voiding.names());
                }
                other => panic!("voiding is a string list, got {other:?}"),
            }
        }
        // A card with no type at all is the jar's `shape_card_def`, and an unknown type does
        // not grow a behaviour this slice does not carry.
        let mut bare = Compound::new();
        put_card(&mut bare, Card::default());
        assert_eq!(card_of(&bare).kind, CardKind::Shape);
        let mut unknown = Compound::new();
        put_card(&mut unknown, Card::default());
        unknown.insert(key!(K_TYPE), Tag::String("mover".into()));
        assert_eq!(card_of(&unknown).kind, CardKind::Shape);
        let mut broken = Compound::new();
        broken.insert(key!(K_VOIDING), Tag::String("not a list".into()));
        assert!(card_of(&broken).voiding.is_empty());
    }

    #[test]
    fn the_component_is_registered_under_the_manifest_namespace() {
        assert_eq!(CardTag.id(), "rftoolsbuilder:shape_card");
        assert_eq!(COMPONENT, "rftoolsbuilder:shape_card");
        assert_eq!(runtime::SHAPE_CARD, "rftoolsbuilder:shape_card_def");
        assert_eq!(runtime::BUILDER, "rftoolsbuilder:builder");
    }

    #[test]
    fn shield_energy_round_trips_and_clamps_to_the_jars_buffer() {
        let mut nbt = Compound::new();
        set_shield_energy(&mut nbt, SHIELD_MAX_RF);
        assert_eq!(shield_energy_of(&nbt), SHIELD_MAX_RF);
        set_shield_energy(&mut nbt, SHIELD_MAX_RF + 50_000);
        assert_eq!(shield_energy_of(&nbt), SHIELD_MAX_RF);
    }

    #[test]
    fn shield_mode_words_are_the_jars_two_damage_modes() {
        assert_eq!(ShieldMode::from_name("generic"), Some(ShieldMode::Generic));
        assert_eq!(ShieldMode::from_name("player"), Some(ShieldMode::Player));
        assert_eq!(ShieldMode::from_name("other"), None);
        assert_eq!(ShieldMode::Generic.damage_type(), "minecraft:generic");
        assert_eq!(ShieldMode::Player.damage_type(), "minecraft:player");
    }

    #[test]
    fn a_half_infused_shield_spike_costs_875_and_deals_6_25() {
        // The projector's own DefaultInfusable: (int)(1000 * 1 * (4 - 0.5) / 4)
        // = 875 FE a spike where the plain rig pays 1000, and
        // 5.0 * 1 * (1 + 0.5 / 2) = 6.25 damage where the plain spike takes 5.0.
        assert_eq!(shield_spike(128, ShieldMode::Generic), (875, 6.25));
        assert_eq!(shield_spike(0, ShieldMode::Generic), (1_000, 5.0));
        // The player-type base is the jar's 2000: (int)(2000 * 3.5 / 4) = 1750.
        assert_eq!(shield_spike(128, ShieldMode::Player), (1_750, 6.25));
    }

    #[test]
    fn the_projector_grayscale_toggle_defaults_off_and_round_trips() {
        // The jar constructor defaults `grayscale` false and saves it under
        // the key "grayscale"; an absent field reads as that default, and the
        // toggle GRAYON sets survives the saved compound the submit reads.
        let empty = Compound::new();
        assert!(
            !proj_state(&empty).grayscale,
            "absent field is the jar default"
        );
        let mut nbt = Compound::new();
        let mut state = proj_state(&empty);
        state.grayscale = true;
        put_proj_state(&mut nbt, &state);
        assert_eq!(
            nbt.get(&key!("grayscale")),
            Some(&Tag::Byte(1)),
            "saved under the jar's own key"
        );
        assert!(proj_state(&nbt).grayscale);
        // The client update tag carries the same state the submit reads.
        let tag = projector_update_tag(&nbt);
        assert!(proj_state(&tag).grayscale);
    }

    #[test]
    fn the_projector_autorotate_toggle_defaults_off_and_round_trips() {
        // The jar constructor defaults `autoRotate` false and saves it under
        // the key "rot"; an absent field reads as that default, and the
        // toggle set survives the saved compound and the client update tag.
        let empty = Compound::new();
        assert!(
            !proj_state(&empty).auto_rotate,
            "absent field is the jar default"
        );
        let mut nbt = Compound::new();
        let mut state = proj_state(&empty);
        state.auto_rotate = true;
        put_proj_state(&mut nbt, &state);
        assert_eq!(
            nbt.get(&key!("rot")),
            Some(&Tag::Byte(1)),
            "saved under the jar's own key"
        );
        assert!(proj_state(&nbt).auto_rotate);
        let tag = projector_update_tag(&nbt);
        assert!(proj_state(&tag).auto_rotate);
    }

    #[test]
    fn the_projector_sound_toggle_defaults_on_and_round_trips() {
        // The jar constructor defaults `sound` true and both loads are
        // contains-guarded (`!contains("sound") || getBoolean("sound")`), so
        // an absent field reads on; the toggle set survives the saved
        // compound under the jar's own key and the client update tag.
        let empty = Compound::new();
        assert!(
            proj_state(&empty).sound,
            "absent field is the jar default (on)"
        );
        let mut nbt = Compound::new();
        let mut state = proj_state(&empty);
        state.sound = false;
        put_proj_state(&mut nbt, &state);
        assert_eq!(
            nbt.get(&key!("sound")),
            Some(&Tag::Byte(0)),
            "saved under the jar's own key"
        );
        assert!(!proj_state(&nbt).sound);
        let tag = projector_update_tag(&nbt);
        assert!(!proj_state(&tag).sound);
        // And back on: an explicit off byte is the only way the readout is off.
        state.sound = true;
        put_proj_state(&mut nbt, &state);
        assert_eq!(nbt.get(&key!("sound")), Some(&Tag::Byte(1)));
        assert!(proj_state(&nbt).sound);
    }

    #[test]
    fn the_projector_render_models_toggle_defaults_off_and_round_trips() {
        // The jar constructor defaults `renderBlockModels` false and both
        // loads read it unguarded, so an absent field is off; the toggle set
        // survives the saved compound under the jar's own key "render_models"
        // and the client update tag the submit reads.
        let empty = Compound::new();
        assert!(
            !proj_state(&empty).render_models,
            "absent field is the jar default (off)"
        );
        let mut nbt = Compound::new();
        let mut state = proj_state(&empty);
        state.render_models = true;
        put_proj_state(&mut nbt, &state);
        assert_eq!(
            nbt.get(&key!("render_models")),
            Some(&Tag::Byte(1)),
            "saved under the jar's own key"
        );
        assert!(proj_state(&nbt).render_models);
        let tag = projector_update_tag(&nbt);
        assert!(proj_state(&tag).render_models);
    }
}

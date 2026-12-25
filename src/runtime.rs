// RFTools Builder for Horizon — the shape geometry and the Builder's scan (pure).
//
// Ported from RFToolsBuilder 1.21-7.0.8 (`McJtyMods/RFToolsBuilder`, MIT),
// Minecraft Java 1.21.1 NeoForge, branch `1.21_neo` at commit
// `4090494663bd15e5776d9e407a59ec982129ef1f` (`gradle.properties`
// `version=1.21-7.0.8`, the jar's own version). The upstream source was read for
// behaviour only; this is a clean-room Rust rewrite.
//
// A shape card names a shape, a size, an offset and whether the shape is solid or
// hollow, and the Builder places a block into every replaceable cell of that shape.
// A **quarry** card is a card *type*, not a shape (`ShapeCardType.CARD_QUARRY*`): it
// keeps the card's box and breaks what is in it, collecting the drops and leaving the
// Builder's replacement block (or air, when the card clears); the card's void list
// removes blocks without collecting them. The movers, the shields, the space chamber
// and the composer are not carried (notes.md).
//
// Everything here is pure: no `mod_api` type, no host, no world. The glue in
// `support.rs` reads the game, calls these rules and writes the result back.

/// The block this slice implements, exactly as the content declares it.
pub const BUILDER: &str = "rftoolsbuilder:builder";
/// The one shape card this slice carries (`rftoolsbuilder:shape_card_def`).
pub const SHAPE_CARD: &str = "rftoolsbuilder:shape_card_def";
/// The item component that carries a card's shape (`component_types`).
pub const COMPONENT: &str = "rftoolsbuilder:shape_card";

/// `BuilderConfiguration.maxBuilderDimension`: the largest side a card's
/// dimension is clamped to before the shape is built.
pub const MAX_DIMENSION: i32 = 512;
/// `BuilderConfiguration.maxBuilderOffset`: the farthest a card's offset is
/// clamped to, either way.
pub const MAX_OFFSET: i32 = 260;
/// `ShapeCardItem.MAXIMUM_COUNT`: a card whose shape holds more cells than this
/// is refused (the GUI shows `#Blocks: ++` past it).
pub const MAX_CARD_CELLS: u64 = 50_000_000;
/// `maxSpaceChamberDimension^3` (128³): the most cells one Builder pass keeps,
/// the cap upstream passes to `composeFormula` from `getCachedBlocks`.
pub const MAX_PASS_CELLS: u64 = 2_097_152;
/// `BuilderConfiguration.quarryBaseSpeed`: blocks the Builder handles in one
/// tick at infusion 0 (the shaped path's `checkStateServerShaped`).
pub const BLOCKS_PER_TICK: u32 = 8;
/// The most shape cells one `/rftoolsbuilder status` readout may inspect. The card limit allows
/// 50,000,000, and a sparse shape (a shell, a torus) has to look at each of them to count its own:
/// enumerating that on the server thread stall the tick (review 1276-rftoolsbuilder). A status
/// answer therefore stops after this many candidates and says the count is at least what it found.
/// A box answers from its dimensions and never enumerates.
pub const STATUS_CANDIDATES: u64 = 250_000;

/// `100 * quarryBaseSpeed`: the most cells one tick looks at. Upstream's
/// `handleBlockShaped` looks at up to 100 cells per call and is called
/// `quarryBaseSpeed` times a tick, so a scan never touches more than this.
pub const LOOKUPS_PER_TICK: u32 = 800;

/// `ShapeCardData.DEFAULT_DIMENSIONS`: a fresh card is a 5×5×5 box.
pub const DEFAULT_DIMENSION: [i32; 3] = [5, 5, 5];

/// `BuilderConfiguration.quarryReplace`'s default: what a quarry leaves behind when the
/// card is not clearing. The jar's value is a server config; this port keeps it per Builder
/// (there is no config file in the package format yet — `notes.md`).
pub const QUARRY_REPLACE: &str = "minecraft:dirt";
/// The tool the quarry harvests with. Upstream's `SuperHarvestingTool` is
/// `new DiggerItem(Tiers.NETHERITE, BlockTags.MINEABLE_WITH_PICKAXE, …)`, so a netherite
/// pickaxe is the same item in everything the loot tables read.
pub const QUARRY_TOOL: &str = "minecraft:netherite_pickaxe";
/// `getHarvesterTool(…, …, fortune)`: the level a fortune quarry's tool carries
/// (`int fortune = getCardType().isFortune() ? 3 : 0`).
pub const FORTUNE_LEVEL: u32 = 3;
/// `BuilderConfiguration.voidShapeCardFactor` (0.5, range 0..1,000,000). The config's own comment
/// attaches it to "the RF per operation of the builder", so this port's void card costs
/// `builderRfPerOperation × 0.5` = 250 FE a cell (`cell_cost`). Two readings of the jar disagree
/// with that comment and are recorded in `notes.md`: `ShapeCardType`'s `CARD_VOID` supplier casts
/// the factor with `(int)` (0.5 → 0, so it charges nothing), and `handleSingleBlock` applies it to
/// `builderRfPerQuarry` (300 × 0.5 = 150). The port adopts the config's stated meaning.
pub const VOID_RF_FACTOR: f64 = 0.5;
/// `BuilderConfiguration.builderMaxRF`: the FE the Builder can hold (the jar's
/// `GenericEnergyStorage(1_000_000, …)` capacity).
pub const ENERGY_CAPACITY: i32 = 1_000_000;
/// `BuilderConfiguration.builderRFPerTick`: the most one insert into the buffer moves
/// (`GenericEnergyStorage(…, 20_000)`, the jar's receive-per-tick limit).
pub const ENERGY_MAX_INSERT: i32 = 20_000;
/// `BuilderConfiguration.builderRfPerOperation`: the base cost of a shaped build cell (500).
pub const RF_PER_OPERATION: u32 = 500;
/// `BuilderConfiguration.builderRfPerQuarry`: the base cost of a broken cell (300).
pub const RF_PER_QUARRY: u32 = 300;
/// `BuilderConfiguration.silkquarryShapeCardFactor`: the silk quarry card's multiplier on
/// that base (`ldc2_w … double 3.0d`), applied by `ShapeCardType.getRfNeeded()`.
pub const SILK_QUARRY_FACTOR: f64 = 3.0;
/// `BuilderConfiguration.fortunequarryShapeCardFactor`: the fortune quarry card's multiplier
/// (`double 2.0d`), applied the same way.
pub const FORTUNE_QUARRY_FACTOR: f64 = 2.0;
/// `BuilderConfiguration.builderRfPerSkipped`: the cost of a filtered-out cell (50). The port
/// carries no filter module, so no cell is skipped for a filter and this cost never fires here.
pub const RF_PER_SKIPPED: u32 = 50;

/// `BuilderConfiguration.builderRfPerLiquid`: the FE the jar charges per pumped or
/// placed liquid cell (`sipush 300` under "Base RF per block operation ... as a pump").
pub const RF_PER_LIQUID: u32 = 300;

/// One bucket in millibuckets. The jar's `checkFluidTank` accepts a fill only when
/// `fill(stack, SIMULATE) == 1000` and `findAndConsumeLiquid` drains exactly 1000 mB:
/// one source block in or out is a whole bucket, never a partial one.
pub const BUCKET_MB: u32 = 1000;

/// The capacity of the Builder's fluid tank. The jar keeps the pumped fluid in an
/// external tank above or below the Builder and the package has no tank block, so
/// the Builder declares its own 64-bucket tank (the millibucket rule is the jar's).
pub const FLUID_TANK_CAPACITY: u32 = 64_000;
/// `BuilderConfiguration.quarryInfusionSpeedFactor` (20): blocks per tick gained per infusion
/// point. The jar's *cost* uses `getInfusedFactor()` as `(3 - factor) / 3` instead.
pub const INFUSION_SPEED_FACTOR: i32 = 20;
/// `GeneralConfig.maxInfuse`'s default (256): the most infused levels a machine carries and
/// the divisor of [`infusion_factor`]. A server config upstream; the package format has no
/// config file yet (`notes.md`).
pub const MAX_INFUSE: i32 = 256;
/// The un-infused factor of the machines whose own infused level is not plumbed yet (the
/// movers, the shield projector, the space chamber). The Builder reads its live level instead:
/// [`infusion_factor`] of its saved `infusable` int.
pub const INFUSION_FACTOR: f32 = 0.0;

/// `IInfusable.getInfusedFactor()`: a machine's own infused level over the cap, 0..=1. The
/// level is the block entity's, seeded from the item's `mcjtylib:infusable` component when it
/// is placed (here `rftoolsbase:infused`, the sibling port's form of it).
#[must_use]
pub fn infusion_factor(infused: i32) -> f32 {
    infused.clamp(0, MAX_INFUSE) as f32 / MAX_INFUSE as f32
}

/// The walk's cells this tick: `checkStateServerShaped`'s
/// `for (i = 0; i < quarryBaseSpeed + factor × quarryInfusionSpeedFactor; i++)`. The bound is
/// the jar's float, so a fractional value admits the next whole `i` (factor 1/256 walks 9).
#[must_use]
pub fn cells_per_tick(infused: i32) -> u32 {
    let bound = BLOCKS_PER_TICK as f32 + infusion_factor(infused) * INFUSION_SPEED_FACTOR as f32;
    let mut cells = 0;
    while (cells as f32) < bound {
        cells += 1;
    }
    cells
}
/// `commonQuarryBlock`'s own guard: a 3×3×3 box around the Builder is never quarried.
pub const BUILDER_CELLS: i32 = 1;
/// `BuilderTileEntity.DONT_REMOVE_ME`, a block tag upstream creates and ships no members
/// for: a block a pack marks with it is never removed (the port also never rolls its
/// drops — upstream's order did, see `notes.md`).
pub const DONT_REMOVE_ME: &str = "rftoolsbuilder:dontremoveme";

/// The three blocks `BlockState.isAir()` answers true for.
pub const AIR_BLOCKS: [&str; 3] = ["minecraft:air", "minecraft:cave_air", "minecraft:void_air"];

/// Whether a block id is air (`BlockState.isAir`, which covers the three air blocks).
#[must_use]
pub fn is_air_block(block: &str) -> bool {
    AIR_BLOCKS.contains(&block)
}

/// `ShapeCardItem.getVoidedBlocks`'s material keys, in the jar's own order.
pub const VOID_MATERIALS: [&str; 7] = [
    "stone",
    "cobble",
    "dirt",
    "sand",
    "gravel",
    "netherrack",
    "endstone",
];

/// The material key a block belongs to by its own id: `getVoidedBlocks` adds exactly
/// `Blocks.STONE` for `stone`, `Blocks.COBBLESTONE` for `cobble`, `Blocks.DIRT` **and**
/// `Blocks.GRASS_BLOCK` for `dirt`, and one block for each other key. A block that is only
/// a tag member is not named here — that is what the card's tag matching is for.
#[must_use]
pub fn material_of(block: &str) -> Option<&'static str> {
    Some(match block {
        "minecraft:stone" => "stone",
        "minecraft:cobblestone" => "cobble",
        "minecraft:dirt" | "minecraft:grass_block" => "dirt",
        "minecraft:sand" => "sand",
        "minecraft:gravel" => "gravel",
        "minecraft:netherrack" => "netherrack",
        "minecraft:end_stone" => "endstone",
        _ => return None,
    })
}

/// The block tag a material expands to when the card's `tagMatching` is on
/// (`Tags.Blocks.STONES`, `COBBLESTONES`, `BlockTags.DIRT`, `SANDS`, `GRAVELS`,
/// `NETHERRACKS`, `END_STONES`).
#[must_use]
pub fn tag_of(material: &str) -> &'static str {
    match material {
        "stone" => "c:stones",
        "cobble" => "c:cobblestones",
        "dirt" => "minecraft:dirt",
        "sand" => "c:sands",
        "gravel" => "c:gravels",
        "netherrack" => "c:netherracks",
        _ => "c:end_stones",
    }
}

/// The shapes a card can name (`mcjty.rftoolsbuilder.shapes.Shape`, all
/// twelve constants: the ten pure formulas plus composition and scan; the
/// jar's separate "space" card is a card type, not a shape).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shape {
    /// `SHAPE_BOX`: the card's dimension, as a box.
    Box,
    /// `SHAPE_TOPDOME`: the sphere's upper half.
    TopDome,
    /// `SHAPE_BOTTOMDOME`: the sphere's lower half.
    BottomDome,
    /// `SHAPE_SPHERE`.
    Sphere,
    /// `SHAPE_CYLINDER`: the ellipse over the whole height.
    Cylinder,
    /// `SHAPE_CAPPEDCYLINDER`: the ellipse clipped to the card's height.
    CappedCylinder,
    /// `SHAPE_PRISM`: a box narrowing towards the top.
    Prism,
    /// `SHAPE_TORUS`.
    Torus,
    /// `SHAPE_HEART`.
    Heart,
    /// `SHAPE_CONE`.
    Cone,
    /// `SHAPE_COMPOSITION`: the union/subtract/intersect of the card's children.
    Composition,
    /// `SHAPE_SCAN`: the card's saved volume, replayed cell for cell.
    Scan,
}

/// Which way a composition child is turned (`ShapeRotation`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Rotation {
    /// `NONE`.
    #[default]
    None,
    /// `X`: y and z swap.
    X,
    /// `Y`: x and z swap.
    Y,
    /// `Z`: x and y swap.
    Z,
}

/// A card's turn and mirror (`ShapeModifier`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Modifier {
    /// Which way the shape is turned.
    pub rotation: Rotation,
    /// Whether the shape is mirrored top to bottom inside its box.
    pub flip_y: bool,
}

/// One quarry card type (`ShapeCardType.CARD_QUARRY*`): the three flags that decide what
/// `commonQuarryBlock` does to a cell. `silk` is upstream's handler choice
/// (`silkQuarryBlock` vs `quarryBlock`), `fortune` its `isFortune()` and `clearing` its
/// `isClearing()`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Quarry {
    /// `silkQuarryBlock`: harvest with silk touch.
    pub silk: bool,
    /// `isFortune()`: harvest with fortune III.
    pub fortune: bool,
    /// `isClearing()`: leave air behind instead of the replacement block.
    pub clearing: bool,
    /// `ShapeCardType.CARD_VOID`: the `voidBlock` handler voids every breakable cell instead of
    /// rolling its drops. The jar has no `isVoid()` flag — the handler is a different enum
    /// constant — so this field is how the one card item this port carries names that constant.
    pub voids: bool,
}

/// One of the jar's `CARD_PUMP*` types. `clearing` is `isClearing()` on
/// `CARD_PUMP_CLEAR`; a pump removes the fluid source either way, so the flag is
/// carried for the readout and for parity with the quarry's clearing cards.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Pump {
    /// `ShapeCardType.isClearing()` (false for `pump`, true for `pump_clear`).
    pub clearing: bool,
}

impl Pump {
    /// `CARD_PUMP` (`resourceSuffix "pump"`, handler `pumpBlock`).
    pub const PUMP: Pump = Pump { clearing: false };
    /// `CARD_PUMP_CLEAR` (`resourceSuffix "pump_clear"`, handler `pumpBlock`).
    pub const PUMP_CLEAR: Pump = Pump { clearing: true };

    /// The card type's resource suffix, the tail of the jar's item id.
    #[must_use]
    pub fn suffix(self) -> &'static str {
        if self.clearing { "pump_clear" } else { "pump" }
    }

    /// The jar's `hudLogEntry` for both pump cards (`"    Pump"`), without its
    /// four leading spaces as for every other card type.
    #[must_use]
    pub fn description(self) -> &'static str {
        "Pump"
    }
}

/// The card's type: upstream's `ShapeCardType`, which the jar reads from the **item id**
/// (`ShapeCardItem.type`). This port carries one card item, so the type rides the card's
/// own component (a documented deviation, `notes.md`); a card with none is upstream's
/// `shape_card_def`, `CARD_SHAPE`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CardKind {
    /// `CARD_SHAPE`: place a block into every cell of the shape.
    #[default]
    Shape,
    /// One of the six `CARD_QUARRY*` plus `CARD_VOID`: break the cells' blocks.
    Quarry(Quarry),
    /// `CARD_PUMP*` (`pump`, `pump_clear`): move a fluid source into the Builder's tank.
    Pump(Pump),
    /// `CARD_PUMP_LIQUID` (`liquid`): place a bucket of fluid from the tank.
    Liquid,
}

/// Which blocks a quarry card removes and collects nothing for (`getVoidedBlocks`).
///
/// Upstream keeps a `Set<String>` of the seven material keys; the port keeps the same keys
/// in a bitset, so a card stays `Copy` and the component still stores the jar's string list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Voiding(u8);

/// What the quarry rule needs to know about one cell (`commonQuarryBlock`'s inputs).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CellFacts {
    /// The cell is inside the Builder's own 3×3×3 box.
    pub near_builder: bool,
    /// `BlockState.isAir()`.
    pub air: bool,
    /// `BlockState.getDestroySpeed`: below zero means the block cannot be broken.
    pub destroy_speed: f32,
    /// The block is the Builder's replacement block.
    pub is_replacement: bool,
    /// The block is on the card's void list.
    pub voided: bool,
    /// The card's filter accepts this block (`FilterModuleCache.test` on its clone stack).
    /// `true` for no filter, as upstream's empty filter slot 1 has no predicate.
    pub filter_passes: bool,
    /// The cell is protected: outside the world border, or outside the world's bounds (the
    /// glue's `cell_protected` predicate — the part of `ServerLevel.mayInteract` the pin at
    /// `11cd443` can answer; it has no spawn-protection query, recorded in `notes.md`).
    pub protected: bool,
}

/// What the quarry does at one cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuarryStep {
    /// Nothing: the block stays, and no material is spent on it.
    Skip(SkipReason),
    /// Remove the block after clearing or replacing it, and **collect nothing** (it is on
    /// the card's void list).
    Void,
    /// Roll the block's drops into the Builder's container, then clear or replace it.
    Harvest,
}

/// Why a quarry skips a cell (`commonQuarryBlock`'s early returns).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkipReason {
    /// The Builder's own 3×3×3 box.
    NearBuilder,
    /// The cell is air: the jar's `forquarry` filter never puts it in the map.
    Empty,
    /// `getDestroySpeed < 0`: bedrock and the like.
    Unbreakable,
    /// The block is already the replacement block, and the card is not clearing.
    Replacement,
    /// The card's filter rejected the block (`FilterModuleCache.test` was false): the cell is
    /// skipped, charged `builderRfPerSkipped`, and its drops are never rolled.
    Filtered,
    /// The cell is protected (outside the world border or the world's bounds): the block
    /// stays, no drops are rolled and nothing is charged.
    Protected,
}

/// One shape card's parameters: the subset of upstream's `ShapeCardData` that
/// decides where a shape is. `channel`, `scanId`, `children` and the
/// corner-selection `mode` are not carried on the card itself (notes.md);
/// `kind`, `voiding` and `tag_matching` are the quarry's. A composition
/// *child* additionally carries its ghost material ([`CompositionChild`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Card {
    /// The shape this card draws.
    pub shape: Shape,
    /// Solid (every cell) or hollow (the shape's shell).
    pub solid: bool,
    /// The box the shape is fitted to, as the card stores it.
    pub dimension: [i32; 3],
    /// Where the shape's centre sits relative to the Builder.
    pub offset: [i32; 3],
    /// The card's turn and mirror.
    pub modifier: Modifier,
    /// The card's type: a shape card builds, a quarry card breaks.
    pub kind: CardKind,
    /// The materials this card's quarry collects nothing for.
    pub voiding: Voiding,
    /// `ShapeCardData.tagMatching`: expand the void list through each material's block tag.
    pub tag_matching: bool,
}

/// How a composition child combines with the children before it
/// (`mcjty.rftoolsbuilder.shapes.ShapeOperation`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ShapeOperation {
    /// `UNION`: a cell in this child is in the composition.
    #[default]
    Union,
    /// `SUBTRACT`: a cell in this child is removed from the composition.
    Subtract,
    /// `AND`: a cell stays only when it is in this child and all before it.
    Intersect,
}

impl ShapeOperation {
    /// The jar's enum name, lowercased for the command spelling.
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            ShapeOperation::Union => "union",
            ShapeOperation::Subtract => "subtract",
            ShapeOperation::Intersect => "intersect",
        }
    }

    /// The operation a word names, case-insensitively.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        match word.trim().to_ascii_lowercase().as_str() {
            "union" | "or" => Some(ShapeOperation::Union),
            "subtract" | "minus" => Some(ShapeOperation::Subtract),
            "intersect" | "and" => Some(ShapeOperation::Intersect),
            _ => None,
        }
    }
}

/// One child of a composition card (`ShapeCardData.ShapeCardChild`): a shape
/// card plus the operation and modifier the composer applies to it, and the
/// ghost material (`ghostBlock`, a block id) its ghost slot stamped onto it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompositionChild {
    /// The child card's own shape, dimension, offset and turn.
    pub card: Card,
    /// How this child combines with the ones before it.
    pub operation: ShapeOperation,
    /// The ghost block's id (`ShapeCardData.ghostBlock`): the material this
    /// child's projector planes wear, or `None` for the default material.
    pub ghost: Option<String>,
}

/// One cell of a scan card's saved volume: a position relative to the Builder
/// that scanned it and the stable block id written there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScanCell {
    /// Position relative to the scanning/placing Builder.
    pub relative: [i32; 3],
    /// The block's stable namespaced id (`minecraft:stone`).
    pub block: String,
}

/// A bounded set of cells relative to a Builder, in sorted order with no
/// duplicates. The composer and the scan card both produce one; a cell present
/// twice is still built once.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CellSet {
    cells: Vec<[i32; 3]>,
}

impl CellSet {
    /// Build a set from positions, sorting and deduplicating them.
    #[must_use]
    pub fn from_cells(cells: impl IntoIterator<Item = [i32; 3]>) -> Self {
        let mut cells: Vec<[i32; 3]> = cells.into_iter().collect();
        cells.sort_unstable();
        cells.dedup();
        Self { cells }
    }

    /// How many cells the set holds.
    #[must_use]
    pub fn len(&self) -> u64 {
        self.cells.len() as u64
    }

    /// Whether the set is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    /// The low corner, per axis, or `None` for an empty set.
    #[must_use]
    pub fn min(&self) -> Option<[i32; 3]> {
        self.cells.first().map(|first| {
            let mut out = *first;
            for axis in 0..3 {
                out[axis] = self
                    .cells
                    .iter()
                    .map(|cell| cell[axis])
                    .min()
                    .unwrap_or(first[axis]);
            }
            out
        })
    }

    /// The high corner, exclusive per axis, or `None` for an empty set.
    #[must_use]
    pub fn max(&self) -> Option<[i32; 3]> {
        self.cells.first().map(|first| {
            let mut out = [0; 3];
            for axis in 0..3 {
                out[axis] = self
                    .cells
                    .iter()
                    .map(|cell| cell[axis])
                    .max()
                    .unwrap_or(first[axis])
                    + 1;
            }
            out
        })
    }

    /// Whether a position relative to the Builder is one of the set's cells.
    #[must_use]
    pub fn contains(&self, relative: [i32; 3]) -> bool {
        self.cells.binary_search(&relative).is_ok()
    }

    /// The set's cells, in the sorted order they are stored in.
    #[must_use]
    pub fn positions(&self) -> &[[i32; 3]] {
        &self.cells
    }
}

/// The cells a composition covers, relative to the Builder at the origin.
///
/// Each child is a `FormulaComposition` child: its own box is centred at its
/// offset and its turn/flip is applied by [`Card::contains`], then its
/// `ShapeOperation` combines it with the children before it, in the jar's
/// order. The walk never enumerates more than [`MAX_CARD_CELLS`] candidates:
/// a card set is clamped to that limit, so a composition cannot outgrow it.
#[must_use]
pub fn composition_cells(children: &[CompositionChild]) -> CellSet {
    let Some((min, max)) = composition_bounds(children) else {
        return CellSet::default();
    };
    let mut cells = Vec::new();
    for x in min[0]..max[0] {
        for y in min[1]..max[1] {
            for z in min[2]..max[2] {
                let pos = [x, y, z];
                if composition_eval(children, pos).0 {
                    cells.push(pos);
                    if cells.len() as u64 >= MAX_CARD_CELLS {
                        break;
                    }
                }
            }
        }
    }
    CellSet::from_cells(cells)
}

/// One cell of a composition, evaluated the jar's way
/// (`FormulaComposition.isInside`): whether the composition covers `pos`
/// (relative to the Builder at the origin, children already offset) and the
/// block id of the winning child's material — the last state the jar's
/// `blockState` assignment leaves behind.
///
/// The jar assigns per hit: UNION overwrites with that child's ghost state
/// (its `blockStates` entry, or the child's own last state when it has no
/// ghost — null for every plain child this port carries), SUBTRACT clears
/// inside only, and INTERSECT assigns only while no earlier winner stands.
/// A winning `None` is the jar's palette value 0 (the default material).
fn composition_eval(children: &[CompositionChild], pos: [i32; 3]) -> (bool, Option<String>) {
    let mut inside = false;
    let mut winner: Option<String> = None;
    for child in children {
        let hit = child.card.contains([0, 0, 0], pos);
        match child.operation {
            ShapeOperation::Union => {
                if hit {
                    inside = true;
                    winner = child.ghost.clone();
                }
            }
            ShapeOperation::Subtract => {
                if hit {
                    inside = false;
                }
            }
            ShapeOperation::Intersect => {
                if hit && inside {
                    if winner.is_none() {
                        winner = child.ghost.clone();
                    }
                } else {
                    inside = false;
                }
            }
        }
    }
    (inside, winner)
}

/// The cells a composition covers with the composer card's own offset added,
/// each named with its winning ghost block (`None` for the default
/// material). Positions are relative to the Builder at the origin.
#[must_use]
pub fn composition_plane_cells(
    children: &[CompositionChild],
    offset: [i32; 3],
) -> Vec<([i32; 3], Option<String>)> {
    let moved: Vec<CompositionChild> = children
        .iter()
        .map(|child| CompositionChild {
            card: Card {
                offset: [
                    child.card.offset[0] + offset[0],
                    child.card.offset[1] + offset[1],
                    child.card.offset[2] + offset[2],
                ],
                ..child.card
            },
            operation: child.operation,
            ghost: child.ghost.clone(),
        })
        .collect();
    let Some((min, max)) = composition_bounds(&moved) else {
        return Vec::new();
    };
    let mut cells = Vec::new();
    for x in min[0]..max[0] {
        for y in min[1]..max[1] {
            for z in min[2]..max[2] {
                let pos = [x, y, z];
                let (inside, winner) = composition_eval(&moved, pos);
                if inside {
                    cells.push((pos, winner));
                    if cells.len() as u64 >= MAX_CARD_CELLS {
                        return cells;
                    }
                }
            }
        }
    }
    cells
}

/// The cells a composition covers with the composer card's own offset added
/// to every child (`FormulaComposition.setup` adds `parentOffset` to each
/// clamped child offset).
#[must_use]
pub fn composition_cells_at(children: &[CompositionChild], offset: [i32; 3]) -> CellSet {
    let moved: Vec<CompositionChild> = children
        .iter()
        .map(|child| CompositionChild {
            card: Card {
                offset: [
                    child.card.offset[0] + offset[0],
                    child.card.offset[1] + offset[1],
                    child.card.offset[2] + offset[2],
                ],
                ..child.card
            },
            operation: child.operation,
            ghost: child.ghost.clone(),
        })
        .collect();
    composition_cells(&moved)
}

/// How many cells two children share — the overlap the composer's union
/// subtracts, and the number the in-game 45-cell assertion pins down.
#[must_use]
pub fn composition_shared(children: &[CompositionChild]) -> u64 {
    let Some((min, max)) = composition_bounds(children) else {
        return 0;
    };
    let mut shared = 0u64;
    for x in min[0]..max[0] {
        for y in min[1]..max[1] {
            for z in min[2]..max[2] {
                let pos = [x, y, z];
                if children.len() > 1
                    && children[0].card.contains([0, 0, 0], pos)
                    && children[1].card.contains([0, 0, 0], pos)
                {
                    shared += 1;
                }
            }
        }
    }
    shared
}

/// The bounding box of a composition, relative to the Builder, as low and
/// exclusive high corners. A card's box is `min_corner`/`max_corner` at the
/// origin, the same arithmetic the jar's `Bounds` uses.
fn composition_bounds(children: &[CompositionChild]) -> Option<([i32; 3], [i32; 3])> {
    let first = children.first()?;
    let mut min = first.card.min_corner([0, 0, 0]);
    let mut max = first.card.max_corner([0, 0, 0]);
    for child in children.iter().skip(1) {
        let lo = child.card.min_corner([0, 0, 0]);
        let hi = child.card.max_corner([0, 0, 0]);
        for axis in 0..3 {
            min[axis] = min[axis].min(lo[axis]);
            max[axis] = max[axis].max(hi[axis]);
        }
    }
    Some((min, max))
}

/// The cells a scan card's saved volume replays, relative to the Builder.
#[must_use]
pub fn scan_cells(volume: &[ScanCell]) -> CellSet {
    CellSet::from_cells(volume.iter().map(|cell| cell.relative))
}

/// The cells a scan card replays with its own offset added, so the saved
/// volume can be projected away from the Builder's own cell.
#[must_use]
pub fn scan_cells_at(volume: &[ScanCell], offset: [i32; 3]) -> CellSet {
    CellSet::from_cells(volume.iter().map(|cell| {
        [
            cell.relative[0] + offset[0],
            cell.relative[1] + offset[1],
            cell.relative[2] + offset[2],
        ]
    }))
}

/// The stable saved form of one scanned cell: `x,y,z,block id`.
#[must_use]
pub fn scan_cell_key(cell: &ScanCell) -> String {
    let [x, y, z] = cell.relative;
    format!("{x},{y},{z},{}", cell.block)
}

/// Read one scanned cell back from its saved form. A malformed entry is
/// ignored rather than making a saved card unreadable.
#[must_use]
pub fn scan_cell_from_key(saved: &str) -> Option<ScanCell> {
    let parts: Vec<&str> = saved.split(',').collect();
    if parts.len() != 4 {
        return None;
    }
    let relative = [
        parts[0].parse().ok()?,
        parts[1].parse().ok()?,
        parts[2].parse().ok()?,
    ];
    if parts[3].is_empty() {
        return None;
    }
    Some(ScanCell {
        relative,
        block: parts[3].to_owned(),
    })
}

/// A byte-stable readout for a composed volume.
#[must_use]
pub fn composition_line(at: [i32; 3], cells: u64, placed: u64, complete: bool) -> String {
    let [x, y, z] = at;
    if complete {
        format!(
            "Builder at {x} {y} {z}: Composition, {cells} cells, {placed} placed, scan complete"
        )
    } else {
        format!("Builder at {x} {y} {z}: Composition, {cells} cells, {placed} placed")
    }
}

/// A byte-stable readout for a scanned volume.
#[must_use]
pub fn scan_line(at: [i32; 3], cells: u64, placed: u64, complete: bool) -> String {
    let [x, y, z] = at;
    if complete {
        format!("Builder at {x} {y} {z}: Scan, {cells} cells, {placed} placed, scan complete")
    } else {
        format!("Builder at {x} {y} {z}: Scan, {cells} cells, {placed} placed")
    }
}

/// `ScannerConfiguration.maxScannerDimension`: the widest box a scanned or
/// composed child may name (`ShapeCardItem.clampDimension`'s limit when the
/// scanner module asks).
pub const SCANNER_MAX_DIMENSION: i32 = 512;
/// `ScannerConfiguration.maxScannerOffset`: how far a scan/composition centre
/// may sit from its machine (`clampOffset`'s limit).
pub const SCANNER_MAX_OFFSET: i32 = 2048;
/// `ScannerConfiguration.surfaceAreaPerTick`: the cell budget one scanner tick
/// spends walking x-slices of the scan box.
pub const SCANNER_SURFACE_PER_TICK: i32 = 262_144;
/// `ComposerTileEntity.SLOT_COUNT`: the input card tabs, slots 1..=9 beside the
/// output slot 0 (and the ghost slots 10..=18 beside them).
pub const COMPOSER_TABS: usize = 9;
/// `ProjectorTileEntity`'s default `verticalOffset` 0.2, as `getOffsetInt`
/// reads it: round(0.2 * 20).
pub const PROJECTOR_DEFAULT_OFFSET_INT: i32 = 4;
/// The default `scale` 0.01 as `getScaleInt` reads it:
/// round(20 * ln(1 + (0.01 - 0.001) / 0.1 * 147.4131)).
pub const PROJECTOR_DEFAULT_SCALE_INT: i32 = 53;

/// Clamp a dimension to `[0, SCANNER_MAX_DIMENSION]` per axis, the jar's
/// `clampDimension(value, maxScannerDimension)`.
#[must_use]
pub fn scanner_clamp_dimension(dimension: [i32; 3]) -> [i32; 3] {
    dimension.map(|value| value.clamp(0, SCANNER_MAX_DIMENSION))
}

/// Clamp an offset to `±SCANNER_MAX_OFFSET` per axis, the jar's
/// `clampOffset(value, maxScannerOffset)`.
#[must_use]
pub fn scanner_clamp_offset(offset: [i32; 3]) -> [i32; 3] {
    offset.map(|value| value.clamp(-SCANNER_MAX_OFFSET, SCANNER_MAX_OFFSET))
}

/// The scanner's progress readout (`ScannerTileEntity.getScanProgress`):
/// -1 while no scan runs, else `(x - tl.x) * 100 / max(1, dimX)`.
#[must_use]
pub fn scanner_progress(cursor_x: Option<i32>, tl_x: i32, dim_x: i32) -> i32 {
    cursor_x.map_or(-1, |x| (x - tl_x) * 100 / dim_x.max(1))
}

/// A byte-stable readout for a scanner block.
#[must_use]
pub fn scanner_line(
    at: [i32; 3],
    dimension: [i32; 3],
    offset: [i32; 3],
    progress: i32,
    cells: u64,
    done: bool,
    has_output: bool,
) -> String {
    let [x, y, z] = at;
    let [dx, dy, dz] = dimension;
    let [ox, oy, oz] = offset;
    let centre = [x + ox, y + oy, z + oz];
    let base = format!(
        "Scanner at {x} {y} {z}: dim {dx}x{dy}x{dz} offset {ox} {oy} {oz} \
         centre {} {} {}, progress {progress}, {cells} cells",
        centre[0], centre[1], centre[2]
    );
    if done {
        format!(
            "{base}, scan complete, {}",
            if has_output {
                "output card ready"
            } else {
                "no output card"
            }
        )
    } else {
        base
    }
}

/// One composer input tab: the card in the tab (`SLOT_TABS`), the modifier
/// its slot applies to the copy the composer writes onto the output card
/// (its `ShapeModifier`), and the ghost material stamped onto that copy
/// (the matching `SLOT_GHOSTS` slot).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComposerInput {
    /// The card standing in the tab.
    pub card: Card,
    /// How this child combines (`ShapeModifier.operation`).
    pub operation: ShapeOperation,
    /// The turn and mirror set into the child copy (`ShapeModifier`).
    pub modifier: Modifier,
    /// The ghost slot's block id (`ShapeCardChild.ghostBlock`), if the slot
    /// holds one.
    pub ghost: Option<String>,
}

/// The children `ComposerTileEntity.updateOutput` writes onto the output card:
/// slots 1..=9 in order, empty tabs skipped, each card copied with its slot's
/// modifier set into it and its ghost slot's material stamped onto the child
/// (`ShapeCardItem.setGhostMaterial`: an empty slot or an air item leaves the
/// child's `ghostBlock` empty, which the caller normalizes to `None`).
#[must_use]
pub fn composer_children(inputs: &[Option<ComposerInput>]) -> Vec<CompositionChild> {
    inputs
        .iter()
        .filter_map(|input| input.as_ref())
        .map(|input| CompositionChild {
            card: Card {
                modifier: input.modifier,
                ..input.card
            },
            operation: input.operation,
            ghost: input.ghost.clone(),
        })
        .collect()
}

/// A byte-stable readout for a composer block.
#[must_use]
pub fn composer_line(at: [i32; 3], children: usize, cells: Option<u64>) -> String {
    let [x, y, z] = at;
    match cells {
        Some(cells) => format!("Composer at {x} {y} {z}: {children} children, {cells} cells"),
        None => format!("Composer at {x} {y} {z}: {children} children, no output card"),
    }
}

/// A projector's readout state (`ProjectorTileEntity`'s saved fields, in the
/// integer units its GUI and redstone opcodes speak).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProjectorStatus {
    /// `active`: projection switched on (the constructor defaults it on).
    pub active: bool,
    /// `projecting`: `active && card present` (`updateProjecting`).
    pub projecting: bool,
    /// Cells the held card projects.
    pub cells: u64,
    /// `getOffsetInt`: round(verticalOffset * 20).
    pub offset_int: i32,
    /// `getScaleInt`: the log-mapped scale slider.
    pub scale_int: i32,
    /// `getAngleInt`: round(angle).
    pub angle_int: i32,
}

/// `getOffsetInt`: `Math.round(verticalOffset * 20.0f)`.
#[must_use]
pub fn projector_offset_int(vertical_offset: f32) -> i32 {
    (vertical_offset * 20.0).round() as i32
}

/// `getScaleInt`: `round((float)(20 * log(1 + (scale - 0.001) / 0.1 * 147.4131)))`
/// with the jar's float arithmetic.
#[must_use]
pub fn projector_scale_int(scale: f32) -> i32 {
    (20.0 * (1.0 + (scale - 0.001) / 0.1 * 147.4131).ln()).round() as i32
}

/// `setScaleInt`'s inverse: the float scale an integer slider value names.
#[must_use]
pub fn projector_scale_of_int(scale_int: i32) -> f32 {
    0.001 + 0.1 * ((scale_int as f32 / 20.0).exp() - 1.0) / 147.4131
}

/// One opcode step (`handleOpcode` OFFSET/ROT/SCALE): move one integer unit
/// toward the destination value, holding still once reached. The jar compares
/// in the doubles those ints came from (deadband 0.3, below one int unit), so
/// an integer destination steps exactly like the jar's.
#[must_use]
pub fn projector_step(current: i32, destination: i32) -> i32 {
    if current < destination {
        current + 1
    } else if current > destination {
        current - 1
    } else {
        current
    }
}

/// One tick of a projector's angle. With auto-rotate on, the jar's
/// `tickClient` rule: `angle += 1.0`, and `angle >= 360.0` resets to `0`
/// (a reset, not a modulo) — this port carries the angle in the integer
/// units its manual destinations speak, and a whole-degree advance from a
/// whole-degree base is exact. With it off, the angle chases the manual
/// destination by [`projector_step`]. While on, the advance replaces the
/// chase: chase-then-advance would net to a standstill at the destination,
/// and the jar's client advance is likewise independent of the manual
/// ROT/GUI angle, which only re-bases it on the next sync.
#[must_use]
pub fn projector_angle_tick(angle: i32, destination: i32, auto_rotate: bool) -> i32 {
    if auto_rotate {
        let next = angle + 1;
        if next >= 360 { 0 } else { next }
    } else {
        projector_step(angle, destination)
    }
}

/// A byte-stable readout for a projector block.
#[must_use]
pub fn projector_line(at: [i32; 3], status: &ProjectorStatus) -> String {
    let [x, y, z] = at;
    let tail = format!(
        "offset {}, scale {}, angle {}",
        status.offset_int, status.scale_int, status.angle_int
    );
    if status.projecting {
        format!(
            "Projector at {x} {y} {z}: projecting {} cells, {tail}",
            status.cells
        )
    } else if status.cells == 0 {
        format!("Projector at {x} {y} {z}: idle, no shape card, {tail}")
    } else {
        format!(
            "Projector at {x} {y} {z}: idle, {} cells held, {tail}",
            status.cells
        )
    }
}

/// `ShapeBlockInfo.COL_DEFAULT`: the (r, g, b) every palette value of 0 is
/// coloured with. That is the jar's verdict for a cell whose formula has no
/// block state of its own — `IFormula.getLastState` defaults to null, the
/// server allocates it palette value 0 (`StatePalette.alloc(null, -1)`), and
/// the client decodes 0 to the SUPPORT block's state, whose colour
/// `ShapeBlockInfo.getColor` special-cases to this. Plain formula cards and
/// ghost-less composition children therefore draw in this colour.
pub const PROJECTOR_DEFAULT_COLOUR: [f32; 3] = [0.5, 0.3, 0.5];

/// [`PROJECTOR_DEFAULT_COLOUR`] packed as the `0xRRGGBB` tint the pin's
/// `BlockEntityDrawContext::cube` takes.
pub const PROJECTOR_DEFAULT_TINT: u32 = 0x007F_4C7F;

/// The grayscale of [`PROJECTOR_DEFAULT_COLOUR`] packed the same way:
/// `0.21*0.5 + 0.72*0.3 + 0.07*0.5 = 0.356`, packed `0x5A5A5A`.
pub const PROJECTOR_GREY_TINT: u32 = 0x005A_5A5A;

/// `ShapeRenderer.renderPlaneImmediate`'s grayscale branch: the jar weights
/// the colour `0.21*r + 0.72*g + 0.07*b` (f32, that order) and draws the
/// luminance on every channel when the projector's `grayscale` flag is on.
#[must_use]
pub fn projector_grey_colour(colour: [f32; 3]) -> [f32; 3] {
    let lum = 0.21 * colour[0] + 0.72 * colour[1] + 0.07 * colour[2];
    [lum, lum, lum]
}

/// Pack a colour as the `0xRRGGBB` tint `BlockEntityDrawContext::cube` takes,
/// each channel truncated from `channel * 255` (the packing that reproduces
/// [`PROJECTOR_DEFAULT_TINT`] from [`PROJECTOR_DEFAULT_COLOUR`]).
#[must_use]
pub fn projector_tint(colour: [f32; 3]) -> u32 {
    let pack = |channel: f32| (channel.clamp(0.0, 1.0) * 255.0) as u32;
    (pack(colour[0]) << 16) | (pack(colour[1]) << 8) | pack(colour[2])
}

/// The tint a palette-value-0 plane draws with: the jar's `COL_DEFAULT`
/// purple, or its grayscale when the projector's toggle is on.
#[must_use]
pub fn projector_plane_tint(grayscale: bool) -> u32 {
    if grayscale {
        PROJECTOR_GREY_TINT
    } else {
        PROJECTOR_DEFAULT_TINT
    }
}

/// `ShapeBlockInfo.COL_LAVA`: the jar's flat lava plane colour.
pub const PROJECTOR_COLOUR_LAVA: [f32; 3] = [0.831_372_56, 0.352_941_2, 0.070_588_24];

/// `ShapeBlockInfo.COL_NETHERBRICK`: the flat colour of the three
/// nether-brick blocks.
pub const PROJECTOR_COLOUR_NETHERBRICK: [f32; 3] = [0.176_470_6, 0.090_196_08, 0.105_882_354];

/// The block whose plane the jar special-cases back to
/// [`PROJECTOR_DEFAULT_COLOUR`].
pub const PROJECTOR_SUPPORT_BLOCK: &str = "rftoolsbuilder:support";

/// The shade index whose map-pixel decode is the unshaded `MapColor.col`:
/// `MapColor.getColorFromPackedId` scales by 255/255 for shade 2, so
/// `map_color_rgba((id << 2) | 2)` is the colour `ShapeBlockInfo.getColor`
/// reads from the block's `MapColor`.
pub const MAP_COLOUR_BASE_SHADE: u8 = 2;

/// Pack a `MapColor` id and a shade index into the byte
/// `MapColor.getColorFromPackedId` decodes: the upper six bits are the id,
/// the lower two the shade.
#[must_use]
pub fn map_pixel(id: u8, shade: u8) -> u8 {
    (id << 2) | (shade & 3)
}

/// `ShapeBlockInfo.getColor`'s final clamp: a channel whose `c * 1.2`
/// overshoots 1.0 is replaced by 0.825 (the jar tests the scaled value).
#[must_use]
pub fn projector_colour_clamp(colour: [f32; 3]) -> [f32; 3] {
    colour.map(|channel| if channel * 1.2 > 1.0 { 0.825 } else { channel })
}

/// `MapColor.col` as the jar's float colour: the RGBA bytes over 255.
#[must_use]
pub fn projector_map_colour(rgba: [u8; 4]) -> [f32; 3] {
    [
        f32::from(rgba[0]) / 255.0,
        f32::from(rgba[1]) / 255.0,
        f32::from(rgba[2]) / 255.0,
    ]
}

/// The jar's `ShapeBlockInfo.getColor` for one palette cell: a palette
/// value of 0 (`None`) is [`PROJECTOR_DEFAULT_COLOUR`]; lava and the three
/// nether-brick blocks are their constants; the package's support block is
/// the default again; every other block is its `MapColor` (`map_rgba`, the
/// state's decoded colour), falling back to the default when the state does
/// not resolve, as the jar's setup path leaves such a cell at palette 0.
/// Every branch is clamped by [`projector_colour_clamp`].
#[must_use]
pub fn projector_block_colour(block: Option<&str>, map_rgba: Option<[u8; 4]>) -> [f32; 3] {
    let colour = match block {
        None => PROJECTOR_DEFAULT_COLOUR,
        Some("minecraft:lava") => PROJECTOR_COLOUR_LAVA,
        Some(
            "minecraft:nether_bricks"
            | "minecraft:nether_brick_fence"
            | "minecraft:nether_brick_stairs",
        ) => PROJECTOR_COLOUR_NETHERBRICK,
        Some(PROJECTOR_SUPPORT_BLOCK) => PROJECTOR_DEFAULT_COLOUR,
        Some(_) => map_rgba.map_or(PROJECTOR_DEFAULT_COLOUR, projector_map_colour),
    };
    projector_colour_clamp(colour)
}

/// A plane's colour: [`projector_block_colour`], greyscaled when the
/// projector's toggle is on (the jar's `renderPlaneImmediate` branch).
#[must_use]
pub fn projector_plane_colour(
    block: Option<&str>,
    map_rgba: Option<[u8; 4]>,
    grayscale: bool,
) -> [f32; 3] {
    let colour = projector_block_colour(block, map_rgba);
    if grayscale {
        projector_grey_colour(colour)
    } else {
        colour
    }
}

/// [`projector_plane_colour`] packed as the `0xRRGGBB` tint the pin's
/// `BlockEntityDrawContext::cube` takes.
#[must_use]
pub fn projector_plane_tint_for(
    block: Option<&str>,
    map_rgba: Option<[u8; 4]>,
    grayscale: bool,
) -> u32 {
    projector_tint(projector_plane_colour(block, map_rgba, grayscale))
}

/// `/rftoolsbuilder rgb`'s reply: the block's MapColor id, its decoded RGBA
/// and the jar's clamped plane tint.
#[must_use]
pub fn map_colour_line(block: &str, id: u8, rgba: [u8; 4]) -> String {
    let tint = projector_tint(projector_block_colour(Some(block), Some(rgba)));
    format!(
        "{block}: map colour {id}, rgba {:02x}{:02x}{:02x}{:02x}, tint {tint:06x}",
        rgba[0], rgba[1], rgba[2], rgba[3]
    )
}

/// The jar's `ScannerConfiguration.baseProjectorVolume` default: "The volume
/// for the projector sound (0.0 is off)".
pub const PROJECTOR_SOUND_VOLUME: f32 = 0.4;

/// The volume the projector's `sound` toggle (jar default on) selects: the
/// config volume while on, silence while off. The jar defines no playback
/// consumer for the toggle (slice-27 gate), so this pins the toggle + config
/// rule without inventing a sound event the jar does not register.
#[must_use]
pub fn projector_sound_volume(sound_on: bool) -> f32 {
    if sound_on {
        PROJECTOR_SOUND_VOLUME
    } else {
        0.0
    }
}

/// How one projector cell is drawn: its block model, or a tinted plane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectorCellDraw {
    /// The cell's block model (a ghost/scan cell's own block, or the dummy
    /// SUPPORT state a palette-0 cell decodes to).
    Model,
    /// A tinted plane cube (the jar's `renderPlaneImmediate` faces).
    Plane,
}

/// The jar's `renderShapeInWorld` branch per cell: with `renderBlockModels`
/// on every cell draws its block model; off, every cell draws its tinted
/// plane (a palette-0 cell [`projector_plane_tint`], a cell carrying a block
/// its MapColor colour [`projector_plane_tint_for`]).
#[must_use]
pub fn projector_cell_draw(render_models: bool) -> ProjectorCellDraw {
    if render_models {
        ProjectorCellDraw::Model
    } else {
        ProjectorCellDraw::Plane
    }
}

/// One cell the projector draws for a held card, in projector-local block
/// coordinates (the shape centred on the projector, as the jar's
/// `getRenderPositions` enumerates `x - dim/2 .. dim/2`).
///
/// `block` is the cell's palette state when the formula names one — a scan
/// cell's scanned block (`FormulaScan.getLastState`), or a composition
/// cell's winning child's ghost block (`FormulaComposition.setup` reads
/// `ShapeCardChild.ghostBlock` into that child's state) — and `None` for the
/// palette value 0 described at [`PROJECTOR_DEFAULT_COLOUR`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectorPlaneCell {
    /// The cell's position relative to the projector's centre.
    pub relative: [i32; 3],
    /// The palette block's id, or `None` for the default (value 0) material.
    pub block: Option<String>,
}

/// The plane cells a projector emits for a held card, at most `cap` of them
/// (`ShapeCardItem.getRenderPositions`): inside cells, with the interior of
/// a solid card culled by the jar's visibility test (a cell is emitted when
/// it sits on the box boundary or a neighbour is clear — for a plain formula
/// `isClear` is just "outside", so the emitted set is the shell). A hollow
/// card's ShapeID is not solid, so every cell of its corrected formula is
/// emitted. The card's own offset is subtracted: the jar's projector shows
/// the shape centred and hovering, and the offset only places a Builder's
/// build. A scan card lists its volume cells with their blocks and is not
/// culled here (the submit draws it as block models, as before).
#[must_use]
pub fn projector_plane_cells(
    card: Card,
    children: &[CompositionChild],
    volume: &[ScanCell],
    cap: u64,
) -> Vec<ProjectorPlaneCell> {
    if cap == 0 {
        return Vec::new();
    }
    let centred = |pos: [i32; 3]| {
        [
            pos[0] - card.offset[0],
            pos[1] - card.offset[1],
            pos[2] - card.offset[2],
        ]
    };
    let cells: Vec<([i32; 3], Option<String>)> = match card.shape {
        Shape::Scan => volume
            .iter()
            .map(|cell| (cell.relative, Some(cell.block.clone())))
            .collect(),
        Shape::Composition => composition_plane_cells(children, card.offset)
            .into_iter()
            .map(|(pos, ghost)| (centred(pos), ghost))
            .collect(),
        _ => {
            // Culling can drop cells, so enumerate past the emit cap; the
            // enumeration itself stays bounded (a submit must not walk a
            // 50M-cell box every frame).
            let enum_cap = cap.saturating_mul(8).saturating_add(4096);
            let (found, _) = card.cells_within([0, 0, 0], enum_cap, enum_cap);
            found.into_iter().map(|pos| (centred(pos), None)).collect()
        }
    };
    let set = CellSet::from_cells(cells.iter().map(|(pos, _)| *pos));
    const NEIGHBOURS: [[i32; 3]; 6] = [
        [-1, 0, 0],
        [1, 0, 0],
        [0, -1, 0],
        [0, 1, 0],
        [0, 0, -1],
        [0, 0, 1],
    ];
    let cull = card.solid && card.shape != Shape::Scan;
    let mut out = Vec::new();
    'emit: for (pos, block) in cells {
        if cull
            && NEIGHBOURS
                .iter()
                .all(|step| set.contains([pos[0] + step[0], pos[1] + step[1], pos[2] + step[2]]))
        {
            continue;
        }
        out.push(ProjectorPlaneCell {
            relative: pos,
            block,
        });
        if out.len() as u64 >= cap {
            break 'emit;
        }
    }
    out
}

/// Why a card cannot be used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardError {
    /// `ShapeCardItem.MAXIMUM_COUNT`: the shape holds more cells than a card
    /// may name.
    TooLarge {
        /// The cells the clamped dimension holds.
        cells: u64,
        /// `MAX_CARD_CELLS`.
        limit: u64,
    },
}

/// Why the Builder stopped at a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefusalReason {
    /// The cell is empty and nothing the Builder can place is in reach.
    NoMaterial,
    /// The shape lies outside the world's build height.
    OutOfWorld,
    /// The cell is protected: outside the world border, or spawn-protected.
    Protected,
    /// A quarry's drops do not fit in the container above or below it.
    NoRoom,
    /// The cell's chunk is not loaded, so it cannot be read or written this tick.
    Unloaded,
    /// The Builder's FE buffer cannot pay for this cell (the jar's `Not enough power!`
    /// suspension). Nothing is broken or placed while it waits.
    NoPower,
    /// A liquid placement found no whole bucket in the tank ("Cannot find liquid!").
    NoLiquid,
}

/// The cell the Builder is waiting at, and why.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// Where the Builder stopped.
    pub at: [i32; 3],
    /// What stopped it.
    pub reason: RefusalReason,
}

/// How far one scan has got.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    /// Cells a block was placed into (a shape card) or a block was broken in (a quarry).
    pub placed: u64,
    /// Cells looked at that needed nothing (already filled, not in the shape, or a quarry
    /// cell it must not break).
    pub skipped: u64,
    /// Quarry cells whose block was removed without its drops being collected (the card's
    /// void list).
    pub voided: u64,
}

/// A Builder's scan: where it looks next, and the box it walks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scan {
    /// The card being built.
    pub card: Card,
    /// The Builder's own position.
    pub origin: [i32; 3],
    /// The low corner of the walk, from the (turned) dimension and the offset.
    pub min: [i32; 3],
    /// The high corner, exclusive.
    pub max: [i32; 3],
    /// The next cell the walk looks at; `None` before the first tick and after
    /// a completed pass.
    pub cursor: Option<[i32; 3]>,
}

/// What a status readout says about one Builder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Status {
    /// The Builder's position.
    pub at: [i32; 3],
    /// Its card, when one is installed and usable.
    pub card: Option<Card>,
    /// Why the card is unusable, when it is installed but refused.
    pub refused_card: Option<CardError>,
    /// How far the scan has got.
    pub progress: Progress,
    /// Where it stopped, when it did.
    pub refusal: Option<Refusal>,
    /// Whether the pass has finished.
    pub complete: bool,
    /// The cells the readout prints: the pass's cached count when the block entity holds one, so a
    /// repeated `/rftoolsbuilder status` costs nothing. `None` computes it within
    /// [`STATUS_CANDIDATES`] candidates.
    pub cells: Option<CellCount>,
    /// The Builder's replacement block (`BuilderConfiguration.quarryReplace`), as the block
    /// entity holds it. Only a non-clearing quarry card prints it.
    pub replace: String,
}

/// A shape's cell count as a readout prints it: the number found, and whether the shape holds
/// more (past [`MAX_PASS_CELLS`] kept cells, or past the candidates the readout may inspect).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellCount {
    /// The cells counted, at least.
    pub cells: u64,
    /// Whether the shape holds more than `cells`.
    pub more: bool,
}

impl Default for Card {
    /// `ShapeCardData.DEFAULT`: a solid 5×5×5 box around the Builder.
    fn default() -> Self {
        Self {
            shape: Shape::Box,
            solid: true,
            dimension: DEFAULT_DIMENSION,
            offset: [0, 0, 0],
            modifier: Modifier::default(),
            kind: CardKind::Shape,
            voiding: Voiding::empty(),
            tag_matching: false,
        }
    }
}

impl Quarry {
    /// The six `CARD_QUARRY*` constants, in the jar's enum order, followed by `CARD_VOID`
    /// (the seventh card type this port carries).
    pub const ALL: &'static [Quarry] = &[
        Quarry {
            silk: false,
            fortune: false,
            clearing: false,
            voids: false,
        },
        Quarry {
            silk: true,
            fortune: false,
            clearing: false,
            voids: false,
        },
        Quarry {
            silk: false,
            fortune: true,
            clearing: false,
            voids: false,
        },
        Quarry {
            silk: false,
            fortune: false,
            clearing: true,
            voids: false,
        },
        Quarry {
            silk: true,
            fortune: false,
            clearing: true,
            voids: false,
        },
        Quarry {
            silk: false,
            fortune: true,
            clearing: true,
            voids: false,
        },
        Self::VOID,
    ];

    /// `ShapeCardType.CARD_VOID`: resourceSuffix `void`, quarry=false, clearing=false,
    /// fortune=false, handler `BuilderTileEntity::voidBlock`, HUD `"    Void mode"` and
    /// `voidShapeCardFactor = 0.5` ([`VOID_RF_FACTOR`]). Voids every breakable cell instead of
    /// collecting its drops; the port uses the already-tested [`QuarryStep::Void`] path, which
    /// leaves the Builder's replacement block behind (a deliberate difference from the jar's
    /// `voidBlock`, which writes air — recorded in `notes.md`).
    pub const VOID: Quarry = Quarry {
        silk: false,
        fortune: false,
        clearing: false,
        voids: true,
    };

    /// The card type's resource suffix (`ShapeCardType.getResourceSuffix`), which is the
    /// tail of the jar's item id (`rftoolsbuilder:shape_card_quarry_silk`).
    #[must_use]
    pub fn suffix(self) -> &'static str {
        if self.voids {
            return "void";
        }
        match (self.clearing, self.silk, self.fortune) {
            (false, false, false) => "quarry",
            (false, true, _) => "quarry_silk",
            (false, false, true) => "quarry_fortune",
            (true, false, false) => "quarry_clear",
            (true, true, _) => "quarry_clear_silk",
            (true, false, true) => "quarry_clear_fortune",
        }
    }

    /// The card type a suffix names; the jar's item id (`shape_card_quarry_silk`) reads
    /// too. `None` for anything that is not one of the seven.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        let wanted = bare_name(name);
        Self::ALL
            .iter()
            .copied()
            .find(|quarry| quarry.suffix() == wanted)
    }

    /// The header the HUD log prints (`hudLogEntry`), which the readout reuses. The jar's
    /// `CARD_VOID` entry is `"    Void mode"`; like the other entries, the four leading spaces
    /// are dropped for the readout.
    #[must_use]
    pub fn description(self) -> &'static str {
        if self.voids {
            "Void mode"
        } else if self.fortune {
            "Fortune quarry"
        } else if self.silk {
            "Silktouch quarry"
        } else {
            "Normal quarry"
        }
    }

    /// One cell's base FE cost for this card, before the hardness and infusion multipliers:
    /// `ShapeCardType.getRfNeeded()`, `builderRfPerQuarry` times the silk
    /// ([`SILK_QUARRY_FACTOR`]) or fortune ([`FORTUNE_QUARRY_FACTOR`]) factor. The void card
    /// returns the port's slice-6 ruling ([`cell_cost`]'s `Void`, 250) instead of the jar's
    /// `(int)(builderRfPerQuarry × 0.5)` = 150; the difference is recorded in `notes.md`.
    #[must_use]
    pub fn base_cost(self) -> u32 {
        if self.voids {
            return cell_cost(CellCharge::Void);
        }
        let factor = if self.silk {
            SILK_QUARRY_FACTOR
        } else if self.fortune {
            FORTUNE_QUARRY_FACTOR
        } else {
            1.0
        };
        (f64::from(RF_PER_QUARRY) * factor) as u32
    }
}

impl CardKind {
    /// The type's suffix, as the card's component stores it.
    #[must_use]
    pub fn suffix(self) -> &'static str {
        match self {
            CardKind::Shape => "shape",
            CardKind::Quarry(quarry) => quarry.suffix(),
            CardKind::Pump(pump) => pump.suffix(),
            CardKind::Liquid => "liquid",
        }
    }

    /// The jar's `hudLogEntry` for this card type, without its four leading spaces.
    #[must_use]
    pub fn description(self) -> &'static str {
        match self {
            CardKind::Shape => "",
            CardKind::Quarry(quarry) => quarry.description(),
            CardKind::Pump(pump) => pump.description(),
            CardKind::Liquid => "Place liquids",
        }
    }

    /// The card type a name names: the quarry suffixes plus `void`, the two pump
    /// suffixes, `liquid`, or the plain shape card (`shape`, `def`, `shape_card_def`).
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        if matches!(bare_name(name), "shape" | "def") {
            return Some(CardKind::Shape);
        }
        if let Some(quarry) = Quarry::parse(name) {
            return Some(CardKind::Quarry(quarry));
        }
        match bare_name(name) {
            "pump" => Some(CardKind::Pump(Pump::PUMP)),
            "pump_clear" => Some(CardKind::Pump(Pump::PUMP_CLEAR)),
            "liquid" => Some(CardKind::Liquid),
            _ => None,
        }
    }
}

/// A card type name without the namespace and upstream's `shape_card_` item prefix:
/// `rftoolsbuilder:shape_card_quarry_silk` and `quarry_silk` both read as `quarry_silk`.
fn bare_name(name: &str) -> &str {
    let bare = name
        .trim()
        .trim_start_matches('/')
        .rsplit(':')
        .next()
        .unwrap_or_default();
    bare.strip_prefix("shape_card_").unwrap_or(bare)
}

impl Voiding {
    /// The list with nothing on it.
    #[must_use]
    pub const fn empty() -> Self {
        Self(0)
    }

    /// The list a card's `voiding` string list names, ignoring keys it does not know (a jar
    /// card may carry any string).
    #[must_use]
    pub fn from_names<I, S>(names: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        names
            .into_iter()
            .fold(Self::empty(), |void, name| void.with(name.as_ref()))
    }

    /// The bit a material key names.
    fn bit(material: &str) -> Option<u8> {
        VOID_MATERIALS
            .iter()
            .position(|known| known.eq_ignore_ascii_case(material.trim()))
            .and_then(|index| u8::try_from(index).ok())
            .map(|index| 1 << index)
    }

    /// Whether the card voided this material.
    #[must_use]
    pub fn contains(self, material: &str) -> bool {
        Self::bit(material).is_some_and(|bit| self.0 & bit != 0)
    }

    /// This list plus `material`; an unknown key changes nothing.
    #[must_use]
    pub fn with(self, material: &str) -> Self {
        Self(self.0 | Self::bit(material).unwrap_or(0))
    }

    /// This list without `material`.
    #[must_use]
    pub fn without(self, material: &str) -> Self {
        Self(self.0 & !Self::bit(material).unwrap_or(0))
    }

    /// Whether the card voids nothing at all.
    #[must_use]
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// The materials, in the jar's own order.
    pub fn iter(self) -> impl Iterator<Item = &'static str> {
        VOID_MATERIALS
            .iter()
            .enumerate()
            .filter(move |(index, _)| {
                u8::try_from(*index).is_ok_and(|index| self.0 & (1 << index) != 0)
            })
            .map(|(_, material)| *material)
    }

    /// The materials, in the jar's own order, as the readout and the component write them.
    #[must_use]
    pub fn names(self) -> String {
        self.iter().collect::<Vec<_>>().join(", ")
    }
}

/// What a quarry card does at one cell: the jar's `commonQuarryBlock` decision tree, in its
/// own order. It says *what* to do, not how — rolling the drops, filling the container and
/// writing the block are the glue's.
#[must_use]
pub fn quarry_step(quarry: Quarry, facts: CellFacts) -> QuarryStep {
    // Protection first, fail closed: a protected cell is inert for every card type, before
    // the void list, the filter charge or any drop roll can touch it.
    if facts.protected {
        return QuarryStep::Skip(SkipReason::Protected);
    }
    if facts.near_builder {
        return QuarryStep::Skip(SkipReason::NearBuilder);
    }
    if facts.air {
        return QuarryStep::Skip(SkipReason::Empty);
    }
    if facts.destroy_speed < 0.0 {
        return QuarryStep::Skip(SkipReason::Unbreakable);
    }
    if !quarry.clearing && facts.is_replacement {
        return QuarryStep::Skip(SkipReason::Replacement);
    }
    // The filter module is consulted in **both** paths (`commonQuarryBlock` bytecode 298..351,
    // after `allowedToBreak`, before the void list and the drop roll): a rejected block is
    // skipped without being broken or handing out drops, and the glue charges 50 FE for it.
    if !facts.filter_passes {
        return QuarryStep::Skip(SkipReason::Filtered);
    }
    // `CARD_VOID`'s `voidBlock` — every breakable cell goes down the same no-drops path the
    // quarry's void list uses; no per-material list is consulted for this type.
    if quarry.voids || facts.voided {
        return QuarryStep::Void;
    }
    QuarryStep::Harvest
}

/// `Commands.LEVEL_GAMEMASTERS`: an operator (permission level 2) may run the replacement
/// setter, the level `/setblock` takes.
pub const LEVEL_GAMEMASTERS: u8 = 2;

/// The answer `/rftoolsbuilder replace` gives a source that may not run it. The setter
/// rewrites what every quarry at a Builder leaves behind, at coordinates the caller chooses,
/// so it is an administrative command and not a player one.
pub const REPLACE_DENIED: &str = "rftoolsbuilder: this command needs permission level 2";

/// Whether a command source with `permission` may set a Builder's replacement block. The
/// console has no player (`None`) and is always allowed; a player needs
/// [`LEVEL_GAMEMASTERS`].
#[must_use]
pub fn replace_permitted(permission: Option<u8>) -> bool {
    permission.is_none_or(|level| level >= LEVEL_GAMEMASTERS)
}

/// The answer `/rftoolsbuilder charge` and `/rftoolsbuilder energy` give a
/// source that may not run them.
pub const CHARGE_DENIED: &str = "rftoolsbuilder: this command needs permission level 2";

/// Whether a command source with `permission` may charge a Builder or read
/// its energy buffer. `/rftoolsbuilder charge` conjures FE (up to the
/// 1,000,000 capacity) into any Builder at caller-chosen coordinates, so it
/// is an administrative command like `/replace`; `/energy` is its paired
/// readout and takes the same gate. `/movercharge`, `/shieldcharge` and
/// `/chambercharge` conjure into the mover controller, shield projector and
/// space chamber buffers the same way and reuse this gate. The console has
/// no player (`None`) and is always allowed; a player needs
/// [`LEVEL_GAMEMASTERS`].
#[must_use]
pub fn charge_permitted(permission: Option<u8>) -> bool {
    permission.is_none_or(|level| level >= LEVEL_GAMEMASTERS)
}

impl Shape {
    /// Every shape this slice carries, in the jar's enum order.
    pub const ALL: &'static [Shape] = &[
        Shape::Box,
        Shape::TopDome,
        Shape::BottomDome,
        Shape::Sphere,
        Shape::Cylinder,
        Shape::CappedCylinder,
        Shape::Prism,
        Shape::Torus,
        Shape::Heart,
        Shape::Cone,
        Shape::Composition,
        Shape::Scan,
    ];

    /// The jar's enum name, as `Shape.getSerializedName` writes it.
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Shape::Box => "SHAPE_BOX",
            Shape::TopDome => "SHAPE_TOPDOME",
            Shape::BottomDome => "SHAPE_BOTTOMDOME",
            Shape::Sphere => "SHAPE_SPHERE",
            Shape::Cylinder => "SHAPE_CYLINDER",
            Shape::CappedCylinder => "SHAPE_CAPPEDCYLINDER",
            Shape::Prism => "SHAPE_PRISM",
            Shape::Torus => "SHAPE_TORUS",
            Shape::Heart => "SHAPE_HEART",
            Shape::Cone => "SHAPE_CONE",
            Shape::Composition => "SHAPE_COMPOSITION",
            Shape::Scan => "SHAPE_SCAN",
        }
    }

    /// The name the card's tooltip shows (`Shape.getDescription`).
    #[must_use]
    pub fn description(self) -> &'static str {
        match self {
            Shape::Box => "Box",
            Shape::TopDome => "Top Dome",
            Shape::BottomDome => "Bottom Dome",
            Shape::Sphere => "Sphere",
            Shape::Cylinder => "Cylinder",
            Shape::CappedCylinder => "Capped Cylinder",
            Shape::Prism => "Prism",
            Shape::Torus => "Torus",
            Shape::Heart => "Heart",
            Shape::Cone => "Cone",
            Shape::Composition => "Composition",
            Shape::Scan => "Scan",
        }
    }

    /// The shape a name, enum id or description names, ignoring case, spaces
    /// and underscores (`box`, `SHAPE_BOX`, `Capped Cylinder`, `cappedcylinder`).
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        let wanted: String = name
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .map(|c| c.to_ascii_lowercase())
            .collect();
        Self::ALL.iter().copied().find(|shape| {
            let id: String = shape
                .id()
                .chars()
                .filter(|c| c.is_ascii_alphanumeric())
                .map(|c| c.to_ascii_lowercase())
                .collect();
            let description: String = shape
                .description()
                .chars()
                .filter(|c| c.is_ascii_alphanumeric())
                .map(|c| c.to_ascii_lowercase())
                .collect();
            wanted == id || wanted == description
        })
    }
}

impl Rotation {
    /// The jar's `ShapeRotation.getCode`.
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Rotation::None => "0",
            Rotation::X => "X",
            Rotation::Y => "Y",
            Rotation::Z => "Z",
        }
    }

    /// The rotation a code names (`ShapeRotation.getByName`); `0` is none.
    #[must_use]
    pub fn parse(code: &str) -> Option<Self> {
        match code.trim().to_ascii_uppercase().as_str() {
            "0" | "NONE" => Some(Rotation::None),
            "X" => Some(Rotation::X),
            "Y" => Some(Rotation::Y),
            "Z" => Some(Rotation::Z),
            _ => None,
        }
    }

    /// The box a shape of this dimension is turned into
    /// (`ShapeRotation.transformDimension`).
    #[must_use]
    pub fn transform_dimension(self, [x, y, z]: [i32; 3]) -> [i32; 3] {
        match self {
            Rotation::None => [x, y, z],
            Rotation::X => [x, z, y],
            Rotation::Y => [z, y, x],
            Rotation::Z => [y, x, z],
        }
    }
}

impl Card {
    /// This card with the jar's clamps applied: the dimension into
    /// `0..=MAX_DIMENSION`, the offset into `-MAX_OFFSET..=MAX_OFFSET`
    /// (`getClampedDimension` / `getClampedOffset`).
    #[must_use]
    pub fn clamped(self) -> Self {
        Self {
            dimension: self.dimension.map(|d| d.clamp(0, MAX_DIMENSION)),
            offset: self.offset.map(|o| o.clamp(-MAX_OFFSET, MAX_OFFSET)),
            ..self
        }
    }

    /// The cells the card's *requested* dimension names, before clamping: the
    /// product, saturating.
    #[must_use]
    pub fn requested_cells(self) -> u64 {
        cells_of(self.dimension.map(|d| d.max(0)))
    }

    /// The cells the clamped bounding box holds: the product of the clamped
    /// dimension, saturating.
    #[must_use]
    pub fn box_cells(self) -> u64 {
        cells_of(self.clamped().dimension)
    }

    /// This card ready to build, or `CardError::TooLarge` when its clamped box
    /// holds more than [`MAX_CARD_CELLS`] (upstream's `#Blocks: ++` refusal).
    ///
    /// # Errors
    ///
    /// `CardError::TooLarge` carries the clamped box's cell count and the limit.
    pub fn validate(self) -> Result<Self, CardError> {
        let card = self.clamped();
        let cells = card.box_cells();
        if cells > MAX_CARD_CELLS {
            Err(CardError::TooLarge {
                cells,
                limit: MAX_CARD_CELLS,
            })
        } else {
            Ok(card)
        }
    }

    /// `Solid` or `Hollow`, as the card's tooltip says it.
    #[must_use]
    pub fn solid_word(self) -> &'static str {
        if self.solid { "Solid" } else { "Hollow" }
    }

    /// The shape's low corner for a Builder at `origin`
    /// (`ShapeCardItem.getMinCorner`, on the turned dimension).
    #[must_use]
    pub fn min_corner(self, origin: [i32; 3]) -> [i32; 3] {
        let dim = self.modifier.rotation.transform_dimension(self.dimension);
        let mut out = [0; 3];
        for axis in 0..3 {
            out[axis] = origin[axis] - dim[axis] / 2 + self.offset[axis];
        }
        out
    }

    /// The high corner, exclusive (`getMaxCorner`).
    #[must_use]
    pub fn max_corner(self, origin: [i32; 3]) -> [i32; 3] {
        let dim = self.modifier.rotation.transform_dimension(self.dimension);
        let min = self.min_corner(origin);
        [min[0] + dim[0], min[1] + dim[1], min[2] + dim[2]]
    }

    /// Whether `pos` is a cell of this shape for a Builder at `origin`: inside
    /// the walked box **and** inside the shape (the jar's `composeFormula`
    /// iterates the box and asks the formula).
    #[must_use]
    pub fn contains(self, origin: [i32; 3], pos: [i32; 3]) -> bool {
        let min = self.min_corner(origin);
        let max = self.max_corner(origin);
        if (0..3).any(|axis| pos[axis] < min[axis] || pos[axis] >= max[axis]) {
            return false;
        }
        if self.modifier == Modifier::default() {
            return self.inside(origin, pos);
        }
        // The jar's composition transform (`FormulaComposition.isInside`): turn
        // the relative coordinate about the card's offset, mirror it inside the
        // walked box, then ask the shape's own formula.
        let rel = [pos[0] - origin[0], pos[1] - origin[1], pos[2] - origin[2]];
        let [ox, oy, oz] = self.offset;
        let (mut tx, mut ty, mut tz) = (rel[0], rel[1], rel[2]);
        match self.modifier.rotation {
            Rotation::None => {}
            Rotation::X => {
                ty = (rel[2] - oz) + oy;
                tz = (rel[1] - oy) + oz;
            }
            Rotation::Y => {
                tx = (rel[2] - oz) + ox;
                tz = (rel[0] - ox) + oz;
            }
            Rotation::Z => {
                tx = (rel[1] - oy) + ox;
                ty = (rel[0] - ox) + oy;
            }
        }
        if self.modifier.flip_y {
            let p1 = min[1] - origin[1];
            let p2 = max[1] - origin[1];
            ty = p1 + p2 - 1 - ty;
        }
        self.inside(origin, [origin[0] + tx, origin[1] + ty, origin[2] + tz])
    }

    /// The shape's own test, with the box left out: the jar's formula, which
    /// for the cylinder ignores the height (so a hollow one-block-high
    /// cylinder has no shell — upstream's own behaviour, kept).
    fn inside(self, origin: [i32; 3], pos: [i32; 3]) -> bool {
        if self.solid {
            return inside_shape(self.shape, self.dimension, self.offset, origin, pos);
        }
        // Hollow: the jar's `correctFormula(false)` replaces the test with the
        // border test, which asks the *solid* test of the six neighbours.
        const NEIGHBOURS: [[i32; 3]; 6] = [
            [-1, 0, 0],
            [1, 0, 0],
            [0, -1, 0],
            [0, 1, 0],
            [0, 0, -1],
            [0, 0, 1],
        ];
        inside_shape(self.shape, self.dimension, self.offset, origin, pos)
            && NEIGHBOURS.iter().any(|step| {
                !inside_shape(
                    self.shape,
                    self.dimension,
                    self.offset,
                    origin,
                    [pos[0] + step[0], pos[1] + step[1], pos[2] + step[2]],
                )
            })
    }

    /// The cells of this shape for a Builder at `origin`, in the jar's
    /// `composeFormula` order (x slowest, then z, then y), stopping once `cap`
    /// cells have been kept. `truncated` says the shape holds more.
    #[must_use]
    pub fn cells(self, origin: [i32; 3], cap: u64) -> (Vec<[i32; 3]>, bool) {
        self.cells_within(origin, cap, u64::MAX)
    }

    /// [`Card::cells`] with a bound on how many candidates it may test, so a readout that only
    /// needs a count never walks a shape whose box holds tens of millions of cells.
    #[must_use]
    pub fn cells_within(self, origin: [i32; 3], cap: u64, work: u64) -> (Vec<[i32; 3]>, bool) {
        let min = self.min_corner(origin);
        let dim = self.modifier.rotation.transform_dimension(self.dimension);
        let mut out = Vec::new();
        let mut truncated = false;
        let mut looked = 0u64;
        'outer: for ox in 0..dim[0] {
            for oz in 0..dim[2] {
                for oy in 0..dim[1] {
                    if looked >= work {
                        truncated = true;
                        break 'outer;
                    }
                    looked += 1;
                    let pos = [min[0] + ox, min[1] + oy, min[2] + oz];
                    if !(self.contains(origin, pos)) {
                        continue;
                    }
                    if out.len() as u64 == cap {
                        truncated = true;
                        break 'outer;
                    }
                    out.push(pos);
                }
            }
        }
        (out, truncated)
    }

    /// How many cells this shape holds, counted up to `cap` (so a box answers
    /// in constant time and the others stop early). `truncated` says the shape
    /// holds more than `cap`.
    #[must_use]
    pub fn count(self, cap: u64) -> (u64, bool) {
        self.count_within(cap, u64::MAX)
    }

    /// [`Card::count`] with a bound on the candidates it may inspect, so a readout can answer in
    /// bounded time: it stops once `work` cells have been looked at and reports that there are
    /// more, exactly as it does past `cap` kept cells. A box is answered from its dimensions and
    /// inspects nothing.
    #[must_use]
    pub fn count_within(self, cap: u64, work: u64) -> (u64, bool) {
        if self.modifier == Modifier::default() && self.shape == Shape::Box {
            let volume = self.box_cells();
            if self.solid {
                return (volume.min(cap), volume > cap);
            }
            // Hollow box: the box minus the shell's interior.
            let interior = self
                .clamped()
                .dimension
                .map(|d| u64::from(u32::try_from(d - 2).unwrap_or(0)))
                .into_iter()
                .product::<u64>();
            let shell = volume - interior;
            return (shell.min(cap), shell > cap);
        }
        let (cells, truncated) = self.cells_within([0, 0, 0], cap, work);
        (cells.len() as u64, truncated)
    }
}

/// One shape card screen's card fields, as its buttons and text boxes change them.
///
/// This is the pure half of the screen (`GuiShapeCard`): the glue owns the
/// widgets and the host, and calls these rules when a button is pressed or a
/// field typed. [`CardEdit::apply_to`] writes the fields onto a card keeping
/// everything the screen does not edit (the card type, its void list, its turn
/// and its saved children).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CardEdit {
    /// The shape shown.
    pub shape: Shape,
    /// Solid or hollow.
    pub solid: bool,
    /// The box size shown, clamped as the card stores it.
    pub dimension: [i32; 3],
    /// The offset shown, clamped as the card stores it.
    pub offset: [i32; 3],
}

impl CardEdit {
    /// The editable fields of `card`, clamped as the card's own readout is.
    #[must_use]
    pub fn of(card: Card) -> Self {
        let card = card.clamped();
        Self {
            shape: card.shape,
            solid: card.solid,
            dimension: card.dimension,
            offset: card.offset,
        }
    }

    /// Moves to the next shape in the jar's enum order, wrapping to the first.
    pub fn next_shape(&mut self) -> Shape {
        let all = Shape::ALL;
        let at = all
            .iter()
            .position(|shape| *shape == self.shape)
            .unwrap_or(0);
        self.shape = all[(at + 1) % all.len()];
        self.shape
    }

    /// Flips solid to hollow and back.
    pub fn toggle_solid(&mut self) -> bool {
        self.solid = !self.solid;
        self.solid
    }

    /// Writes these fields onto `card` (the card's clamps applied) and validates it.
    /// The card is left untouched when the result is refused.
    ///
    /// # Errors
    ///
    /// [`CardError::TooLarge`] when the clamped box holds more than [`MAX_CARD_CELLS`].
    pub fn apply_to(self, card: &mut Card) -> Result<(), CardError> {
        let mut next = *card;
        next.shape = self.shape;
        next.solid = self.solid;
        next.dimension = self.dimension;
        next.offset = self.offset;
        let checked = next.validate()?;
        *card = checked;
        Ok(())
    }

    /// The one-line summary the screen shows: the shape, its solidity, its size
    /// and its offset, as the card tooltip words them.
    #[must_use]
    pub fn summary(self) -> String {
        format!(
            "{} ({}) {}x{}x{} offset {} {} {}",
            self.shape.description(),
            if self.solid { "Solid" } else { "Hollow" },
            self.dimension[0],
            self.dimension[1],
            self.dimension[2],
            self.offset[0],
            self.offset[1],
            self.offset[2]
        )
    }

    /// The canonical text the screen sends to the server and the server reads
    /// back: the shape's description, the solid flag and both vectors.
    #[must_use]
    pub fn encode(self) -> String {
        format!(
            "{}|{}|{} {} {}|{} {} {}",
            self.shape.description(),
            u8::from(self.solid),
            self.dimension[0],
            self.dimension[1],
            self.dimension[2],
            self.offset[0],
            self.offset[1],
            self.offset[2]
        )
    }

    /// Reads [`CardEdit::encode`]'s text back, clamping each vector as a field does.
    /// `None` when the text is not one this screen wrote.
    #[must_use]
    pub fn decode(text: &str) -> Option<Self> {
        let mut parts = text.split('|');
        let shape = Shape::parse(parts.next()?)?;
        let solid = match parts.next()? {
            "0" => false,
            "1" => true,
            _ => return None,
        };
        let dimension = parse_dimension(parts.next()?)?;
        let offset = parse_offset(parts.next()?)?;
        if parts.next().is_some() {
            return None;
        }
        Some(Self {
            shape,
            solid,
            dimension,
            offset,
        })
    }
}

/// Parses a dimension field (`"5 5 5"`): exactly three integers, each clamped
/// into the jar's `0..=MAX_DIMENSION` as the card stores it.
#[must_use]
pub fn parse_dimension(text: &str) -> Option<[i32; 3]> {
    parse_vector(text, 0, MAX_DIMENSION)
}

/// Parses an offset field (`"0 0 0"`): exactly three integers, each clamped
/// into the jar's `-MAX_OFFSET..=MAX_OFFSET`.
#[must_use]
pub fn parse_offset(text: &str) -> Option<[i32; 3]> {
    parse_vector(text, -MAX_OFFSET, MAX_OFFSET)
}

/// Exactly three whitespace-separated integers, each clamped into `low..=high`.
fn parse_vector(text: &str, low: i32, high: i32) -> Option<[i32; 3]> {
    let mut out = [0; 3];
    let mut parts = text.split_whitespace();
    for value in &mut out {
        *value = parts.next()?.parse::<i32>().ok()?.clamp(low, high);
    }
    parts.next().is_none().then_some(out)
}

/// The number of cells a box of `dim` holds, saturating.
fn cells_of(dim: [i32; 3]) -> u64 {
    dim.into_iter()
        .map(|d| u64::from(u32::try_from(d).unwrap_or(0)))
        .product()
}

/// The jar's shape formulas (`Formulas.*.isInside`), in absolute coordinates:
/// `origin` is the Builder, `dim` the card's dimension and `offset` its offset.
fn inside_shape(
    shape: Shape,
    dim: [i32; 3],
    offset: [i32; 3],
    origin: [i32; 3],
    pos: [i32; 3],
) -> bool {
    let frame = Frame::new(dim, origin, offset);
    match shape {
        Shape::Box => {
            let min = frame.min();
            (0..3).all(|axis| pos[axis] >= min[axis] && pos[axis] < min[axis] + dim[axis])
        }
        Shape::Sphere => frame.sphere(pos, None),
        Shape::TopDome => frame.sphere(pos, Some(true)),
        Shape::BottomDome => frame.sphere(pos, Some(false)),
        Shape::Cylinder => frame.cylinder(pos, false),
        Shape::CappedCylinder => frame.cylinder(pos, true),
        Shape::Cone => frame.cone(pos),
        Shape::Prism => frame.prism(pos),
        Shape::Torus => frame.torus(pos),
        Shape::Heart => frame.heart(pos),
        // A composition/scan card's cells come from its saved children or
        // volume (see `CellSet` in support.rs), not from a fixed formula. On
        // its own the card holds no cells, so a plain `contains` is empty.
        Shape::Composition | Shape::Scan => false,
    }
}

/// One shape's box, centre and Builder, as the jar's formulas set them up
/// (`Formulas.*.setup`): `thisCoord` is the Builder's own position.
struct Frame {
    dim: [i32; 3],
    origin: [i32; 3],
    offset: [i32; 3],
    min: [i32; 3],
    centre: [f32; 3],
}

impl Frame {
    fn new(dim: [i32; 3], origin: [i32; 3], offset: [i32; 3]) -> Self {
        let mut min = [0; 3];
        let mut centre = [0.0; 3];
        for axis in 0..3 {
            // Java's `/` truncates towards zero, as Rust's does.
            min[axis] = origin[axis] - dim[axis] / 2 + offset[axis];
            // `xCoord + offset + ((dim % 2 != 0) ? 0.0f : -.5f)`
            centre[axis] = origin[axis] as f32 + offset[axis] as f32 + parity(dim[axis]);
        }
        Self {
            dim,
            origin,
            offset,
            min,
            centre,
        }
    }

    /// The box's low corner.
    fn min(&self) -> [i32; 3] {
        self.min
    }

    /// The position as the formulas' floats.
    fn local(&self, pos: [i32; 3]) -> [f32; 3] {
        [pos[0] as f32, pos[1] as f32, pos[2] as f32]
    }

    /// `((d + factor)²) / 4` per axis.
    fn ellipse(&self, factor: f32) -> [f32; 3] {
        self.dim
            .map(|d| (d as f32 + factor) * (d as f32 + factor) / 4.0)
    }

    /// `(int) ((dx + dy + dz + factor * 3) / 3)`: the sphere's `davg`.
    fn average3(&self, factor: f32) -> i32 {
        let total = self.dim[0] as f32 + self.dim[1] as f32 + self.dim[2] as f32 + factor * 3.0;
        (total / 3.0) as i32
    }

    /// `(int) ((dx + dz + factor * 2) / 2)`: the cylinder's and cone's `davg`.
    fn average2(&self, factor: f32) -> i32 {
        let total = self.dim[0] as f32 + self.dim[2] as f32 + factor * 2.0;
        (total / 2.0) as i32
    }

    /// `Formulas.FormulaSphere` and the two domes: the ellipse test over all
    /// three axes, `half` selecting the upper (`Some(true)`) or lower part.
    fn sphere(&self, pos: [i32; 3], half: Option<bool>) -> bool {
        let y = pos[1] as f32;
        if let Some(top) = half {
            if top && y < self.centre[1] {
                return false;
            }
            if !top && y > self.centre[1] {
                return false;
            }
        }
        let [x, y, z] = self.local(pos);
        let [dx2, dy2, dz2] = self.ellipse(1.8);
        let davg = self.average3(1.8);
        let squared = (x - self.centre[0]) * (x - self.centre[0]) / dx2
            + (y - self.centre[1]) * (y - self.centre[1]) / dy2
            + (z - self.centre[2]) * (z - self.centre[2]) / dz2;
        let distance = f64::from(squared).sqrt();
        ((distance * f64::from(davg / 2 + 1)) as i32) < davg / 2
    }

    /// `Formulas.FormulaCylinder` and `FormulaCappedCylinder`: the ellipse over
    /// x and z only, the capped one clipped to the card's height.
    fn cylinder(&self, pos: [i32; 3], capped: bool) -> bool {
        if capped && !(self.min[1]..self.min[1] + self.dim[1]).contains(&pos[1]) {
            return false;
        }
        let [x, _, z] = self.local(pos);
        let davg = self.average2(1.7);
        let [dx2, _, dz2] = self.ellipse(1.7);
        let squared = (x - self.centre[0]) * (x - self.centre[0]) / dx2
            + (z - self.centre[2]) * (z - self.centre[2]) / dz2;
        let distance = f64::from(squared).sqrt();
        ((distance * f64::from(davg / 2 + 1)) as i32) < davg / 2
    }

    /// `Formulas.FormulaCone`: the ellipse narrowed towards the top.
    fn cone(&self, pos: [i32; 3]) -> bool {
        let [x, y, z] = self.local(pos);
        let davg = self.average2(1.7);
        let [dx2, _, dz2] = self.ellipse(1.7);
        let squared = (x - self.centre[0]) * (x - self.centre[0]) / dx2
            + (z - self.centre[2]) * (z - self.centre[2]) / dz2;
        let distance = f64::from(squared).sqrt();
        let top = self.origin[1] + self.offset[1] + self.dim[1] / 2;
        let height = self.dim[1] as f32 + 0.5;
        let limit = (davg / 2 - 1) as f32 * (top as f32 - y) / height;
        // Java truncates the reach to an int before comparing it with the
        // float limit.
        let reach = (distance * f64::from(davg / 2 + 1)) as i32;
        reach as f32 <= limit
    }

    /// `Formulas.FormulaPrism`: a box narrowing towards the top.
    fn prism(&self, pos: [i32; 3]) -> bool {
        let min = self.min;
        let slice = pos[1] - min[1];
        if !(0..self.dim[1]).contains(&slice) {
            return false;
        }
        pos[0] >= min[0] + slice
            && pos[0] < min[0] + self.dim[0] - slice
            && pos[2] >= min[2] + slice
            && pos[2] < min[2] + self.dim[2] - slice
    }

    /// `Formulas.FormulaTorus`.
    fn torus(&self, pos: [i32; 3]) -> bool {
        let [x, y, z] = self.local(pos);
        let small = (self.dim[1] - 2) as f32 / 2.0;
        let big = (self.dim[0] - 2) as f32 / 2.0 - small;
        let squared = (x - self.centre[0]) * (x - self.centre[0])
            + (z - self.centre[2]) * (z - self.centre[2]);
        let ring = f64::from(big) - f64::from(squared).sqrt();
        let f = ring * ring + f64::from(y - self.centre[1]) * f64::from(y - self.centre[1])
            - f64::from(small) * f64::from(small);
        f < 0.0
    }

    /// `Formulas.FormulaHeart`, whose three constants push the surface
    /// off-centre (so it mirrors on no axis).
    fn heart(&self, pos: [i32; 3]) -> bool {
        let [x, y, z] = self.local(pos);
        let xx = f64::from(x - self.centre[0]) * 2.6 / f64::from(self.dim[0]) + 0.1;
        let zz = f64::from(y - self.centre[1]) * 2.4 / f64::from(self.dim[1]) + 0.2;
        let yy = f64::from(z - self.centre[2]) * 1.6 / f64::from(self.dim[2]) + 0.1;
        let f1 = (xx * xx + 2.25 * yy * yy + zz * zz - 1.0).powi(3);
        let f2 = xx * xx * zz * zz * zz;
        let f3 = (9.0 / 80.0) * yy * yy * zz * zz * zz;
        f1 - f2 - f3 < 0.0
    }
}

/// The jar's `(dim % 2 != 0) ? 0.0f : -.5f`.
fn parity(dim: i32) -> f32 {
    if dim % 2 == 0 { -0.5 } else { 0.0 }
}

/// The one-cell step of the Builder's walk: x fastest, then z, then y from the
/// top down, over the walked box, so every cell of the box is looked at exactly
/// once per pass.
///
/// `None` means the pass completed and the caller restarts at the top.
///
/// **Upstream defect fixed.** The jar's `nextLocationQuarry`
/// (`BuilderTileEntity.java:2198-2228`) steps `x` by one but snaps `x` and `z`
/// **down to the enclosing 16-block chunk** whenever it advances `z` or drops a
/// layer (`(x >> 4) << 4`), the remnant of its quarry chunk-loading. A box
/// whose low corner is in an earlier chunk than its high corner therefore has
/// whole columns that no pass ever looks at: for the default 5×5×5 box at a
/// Builder on a chunk boundary (`min.x = -2, max.x = 3`) the jar's walk reaches
/// **50 of its 125 cells**, and every later pass repeats the same miss, so the
/// other 75 are never built. This walk keeps the jar's top-down, x-fastest
/// order and reaches all 125 (see `the_walk_looks_at_every_cell_of_a_straddling_box`).
#[must_use]
pub fn next_cursor(cursor: [i32; 3], min: [i32; 3], max: [i32; 3]) -> Option<[i32; 3]> {
    let [x, y, z] = cursor;
    if x + 1 < max[0] {
        return Some([x + 1, y, z]);
    }
    if z + 1 < max[2] {
        return Some([min[0], y, z + 1]);
    }
    if y > min[1] {
        return Some([min[0], y - 1, min[2]]);
    }
    None
}

impl Scan {
    /// A scan of `card` for a Builder at `origin`, starting where the jar's
    /// `restartScan` starts a shaped build — the top of the low corner — on the
    /// topmost cell of the box (the jar's cursor sits one block above it, in
    /// the empty layer, and spends its first layer looking at nothing).
    #[must_use]
    pub fn start(origin: [i32; 3], card: Card) -> Self {
        let min = card.min_corner(origin);
        let max = card.max_corner(origin);
        Self {
            card,
            origin,
            min,
            max,
            cursor: Some([min[0], max[1] - 1, min[2]]),
        }
    }

    /// A scan over an explicit pair of corners, for a composition/scan card
    /// whose cells come from saved data rather than a fixed formula. The
    /// cursor starts on the topmost cell of the low corner, as [`Scan::start`].
    #[must_use]
    pub fn from_bounds(origin: [i32; 3], card: Card, min: [i32; 3], max: [i32; 3]) -> Self {
        Self {
            card,
            origin,
            min,
            max,
            cursor: Some([min[0], max[1] - 1, min[2]]),
        }
    }

    /// The scan resumed from a saved cursor (or not yet started). A cursor
    /// outside the walked box (a card that changed under a running pass) is
    /// dropped and the pass starts again at the top.
    #[must_use]
    pub fn resume(origin: [i32; 3], card: Card, cursor: Option<[i32; 3]>) -> Self {
        let mut scan = Self::start(origin, card);
        scan.cursor = match cursor {
            None => None,
            Some(cursor)
                if (0..3).all(|axis| {
                    cursor[axis] >= scan.min[axis] && cursor[axis] < scan.max[axis]
                }) =>
            {
                Some(cursor)
            }
            // A card that changed under a running pass: start the pass again.
            Some(_) => scan.cursor,
        };
        scan
    }

    /// Step to the next cell the walk looks at; `false` when the pass finished
    /// and the scan restarted (its cursor is then back at the start).
    pub fn advance(&mut self) -> bool {
        match self
            .cursor
            .and_then(|cursor| next_cursor(cursor, self.min, self.max))
        {
            Some(next) => {
                self.cursor = Some(next);
                true
            }
            None => {
                self.cursor = Some([self.min[0], self.max[1] - 1, self.min[2]]);
                false
            }
        }
    }

    /// Clip the walk's height to the world's build height, as the jar's
    /// `calculateBoxShaped` clips its box: `false` when the shape lies wholly
    /// outside it and there is nothing to build.
    pub fn clamp_y(&mut self, min_y: i32, max_y: i32) -> bool {
        self.min[1] = self.min[1].max(min_y);
        self.max[1] = self.max[1].min(max_y);
        if self.min[1] >= self.max[1] {
            return false;
        }
        if self
            .cursor
            .is_some_and(|cursor| cursor[1] < self.min[1] || cursor[1] >= self.max[1])
        {
            self.cursor = Some([self.min[0], self.max[1] - 1, self.min[2]]);
        }
        true
    }
}

/// The cells of `cells` that lie inside the world's build height, in order.
#[must_use]
pub fn clip_to_height(cells: &[[i32; 3]], min_y: i32, max_y: i32) -> Vec<[i32; 3]> {
    cells
        .iter()
        .copied()
        .filter(|pos| pos[1] >= min_y && pos[1] < max_y)
        .collect()
}

/// Whether `pos` lies inside the world's build height.
#[must_use]
pub fn in_height(pos: [i32; 3], min_y: i32, max_y: i32) -> bool {
    pos[1] >= min_y && pos[1] < max_y
}

impl RefusalReason {
    /// The words the readout and the action bar use.
    #[must_use]
    pub fn text(self) -> &'static str {
        match self {
            RefusalReason::NoMaterial => "no block to place (put one above or below the builder)",
            RefusalReason::OutOfWorld => "outside the world's build height",
            RefusalReason::Protected => "protected (outside the world border)",
            RefusalReason::NoRoom => {
                "no room for the drops (put a container above or below the builder)"
            }
            RefusalReason::Unloaded => "the chunk is not loaded",
            RefusalReason::NoPower => "not enough power",
            RefusalReason::NoLiquid => "cannot find liquid (put a tank above or below the builder)",
        }
    }
}

impl CardError {
    /// The cells the refused card's clamped box holds.
    #[must_use]
    pub fn cells(&self) -> u64 {
        match self {
            CardError::TooLarge { cells, .. } => *cells,
        }
    }

    /// The limit it passed.
    #[must_use]
    pub fn limit(&self) -> u64 {
        match self {
            CardError::TooLarge { limit, .. } => *limit,
        }
    }
}

impl std::fmt::Display for CardError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CardError::TooLarge { cells, limit } => {
                write!(f, "shape of {cells} cells past the {limit}-cell card limit")
            }
        }
    }
}

/// `BuilderHeader` + the card + the progress, as `/rftoolsbuilder status` says
/// it. Byte-stable: the tests pin every branch.
#[must_use]
pub fn status_line(status: &Status) -> String {
    let [x, y, z] = status.at;
    let Some(card) = status.card else {
        return match &status.refused_card {
            Some(error) => format!(
                "Builder at {x} {y} {z}: card refused, shape of {} cells past the {}-cell card limit",
                error.cells(),
                error.limit()
            ),
            None => format!("Builder at {x} {y} {z}: no shape card"),
        };
    };
    let [dx, dy, dz] = card.dimension;
    let [ox, oy, oz] = card.offset;
    let count = status.cells.unwrap_or_else(|| {
        let (cells, more) = card.count_within(MAX_PASS_CELLS, STATUS_CANDIDATES);
        CellCount { cells, more }
    });
    let (cells, truncated) = (count.cells, count.more);
    let cap = if truncated {
        format!(" (first {cells} cells)")
    } else {
        String::new()
    };
    // What the card is: a shape card builds, a quarry card breaks. The words are the jar's
    // own `hudLogEntry` plus its `(clearing)` line.
    let kind = match card.kind {
        CardKind::Shape => String::new(),
        CardKind::Quarry(quarry) => format!(
            ", quarry ({}{})",
            quarry.description(),
            if quarry.clearing { ", clearing" } else { "" }
        ),
        CardKind::Pump(pump) => format!(
            ", pump ({}{})",
            pump.description(),
            if pump.clearing { ", clearing" } else { "" }
        ),
        CardKind::Liquid => ", liquid (Place liquids)".to_owned(),
    };
    let replace = match card.kind {
        CardKind::Quarry(quarry) if !quarry.clearing => {
            format!(", replacing with {}", status.replace)
        }
        _ => String::new(),
    };
    let voids = if card.voiding.is_empty() {
        String::new()
    } else {
        format!(
            ", voiding {}{}",
            card.voiding.names(),
            if card.tag_matching { " (tags too)" } else { "" }
        )
    };
    let head = format!(
        "Builder at {x} {y} {z}: {} ({}) {dx}x{dy}x{dz} offset {ox} {oy} {oz}, {cells} cells{cap}{kind}{replace}{voids}",
        card.shape.description(),
        card.solid_word()
    );
    let action = match card.kind {
        CardKind::Quarry(_) => "quarried",
        CardKind::Pump(_) => "pumped",
        CardKind::Shape | CardKind::Liquid => "placed",
    };
    let voided = if status.progress.voided == 0 {
        String::new()
    } else {
        format!(", {} voided", status.progress.voided)
    };
    if let Some(refusal) = status.refusal {
        let [rx, ry, rz] = refusal.at;
        return format!(
            "{head}, {} {action}{voided}, refused at {rx} {ry} {rz}: {}",
            status.progress.placed,
            refusal.reason.text()
        );
    }
    if status.complete {
        if status.progress.skipped == 0 {
            return format!(
                "{head}, {} {action}{voided}, scan complete",
                status.progress.placed
            );
        }
        // A filtered-out (or otherwise skipped) cell is named in the finished readout too, so
        // `/rftoolsbuilder status` answers the exact `N placed, M skipped` the filter proves.
        return format!(
            "{head}, {} {action}{voided}, {} skipped, scan complete",
            status.progress.placed, status.progress.skipped
        );
    }
    if status.progress.placed == 0 && status.progress.skipped == 0 && status.progress.voided == 0 {
        return format!("{head}, not started");
    }
    format!(
        "{head}, {} {action}{voided}, {} skipped",
        status.progress.placed, status.progress.skipped
    )
}

// ---------------------------------------------------------------------------
// Chunk loading: the force-load branch of `BuilderTileEntity.chunkLoad`
// ---------------------------------------------------------------------------

/// The chunk `(x >> 4, z >> 4)` holding a block, with the jar's Java arithmetic
/// shift (negative coordinates round toward negative infinity, as `ChunkPos` does).
#[must_use]
pub fn chunk_of(pos: [i32; 3]) -> [i32; 2] {
    [pos[0] >> 4, pos[2] >> 4]
}

/// The ticket change a Builder must make on one tick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TicketPlan {
    /// The chunk whose ticket is released (the one held on the previous tick).
    pub release: Option<[i32; 2]>,
    /// The chunk whose ticket is acquired (the current cell's chunk).
    pub force: Option<[i32; 2]>,
}

/// The jar's `chunkLoad` decision when the Builder waits at an unloaded cell:
/// force that cell's chunk, releasing the chunk it held before. Holding the
/// same chunk again is a no-op — the jar's `cp.equals(forcedChunk)` early return.
#[must_use]
pub fn ticket_step(held: Option<[i32; 2]>, at: [i32; 3]) -> TicketPlan {
    let chunk = chunk_of(at);
    if held == Some(chunk) {
        TicketPlan::default()
    } else {
        TicketPlan {
            release: held,
            force: Some(chunk),
        }
    }
}

/// The release-only decision when a pass ends, a card is removed, or the block
/// is broken: the jar's `chunkUnload`.
#[must_use]
pub fn ticket_release(held: Option<[i32; 2]>) -> TicketPlan {
    TicketPlan {
        release: held,
        force: None,
    }
}

/// The ticket owner the jar uses is a UUID (`getOwnerUUID` in `chunkLoad` and
/// `chunkUnload`), not a block position. This port has no persistent owner UUID,
/// so it derives a stable one from the Builder's block: two Builders in one
/// chunk release separately, and the same Builder keeps its ticket across ticks.
#[must_use]
pub fn ticket_owner(pos: [i32; 3]) -> u128 {
    let coord = |value: i32| (value as u32) as u128;
    // `RFB` in the high 32 bits, then the three signed coordinates in 32 bits
    // each. Non-zero, stable, and unique per Builder position.
    (0x5246_4275u128 << 96) | (coord(pos[0]) << 64) | (coord(pos[1]) << 32) | coord(pos[2])
}

/// The words `/rftoolsbuilder forced` uses for one Builder's held chunks. It
/// starts with `Forced` so a status readout can never be mistaken for it.
#[must_use]
pub fn forced_line(at: [i32; 3], chunks: &[[i32; 2]]) -> String {
    let [x, y, z] = at;
    if chunks.is_empty() {
        format!("Forced chunks at {x} {y} {z}: none")
    } else {
        let list = chunks
            .iter()
            .map(|[cx, cz]| format!("[{cx},{cz}]"))
            .collect::<Vec<_>>()
            .join(", ");
        format!("Forced chunks at {x} {y} {z}: {list}")
    }
}

// ---------------------------------------------------------------------------
// Fake-player placement: the game's own placement path (slice 33)
// ---------------------------------------------------------------------------

/// The fake actor's name: the pin refuses names outside 1–16 printable characters
/// (`lan/conn.rs`), so it stays inside the vanilla cap.
pub const FAKE_ACTOR_NAME: &str = "RFToolsBuilder";

/// A stable uuid for the Builder's fake actor, from its block position: the pin finds or
/// creates a fake by uuid, so one Builder reuses its actor while two Builders never share
/// one. A different prefix from [`ticket_owner`]'s keeps the actor and the chunk ticket
/// separate identities.
#[must_use]
pub fn fake_actor_uuid(pos: [i32; 3]) -> u128 {
    let coord = |value: i32| (value as u32) as u128;
    // `FP` in the high 32 bits, then the three signed coordinates in 32 bits each.
    (0x4650_0001u128 << 96) | (coord(pos[0]) << 64) | (coord(pos[1]) << 32) | coord(pos[2])
}

/// What a player-turn placement of one cell answered (`PlayerWorldRefusal`'s cases
/// folded to what the Builder does with them).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerPlace {
    /// The state was written; the block's own `setPlacedBy` ran with it.
    Written,
    /// The cell already held exactly that state; nothing was written.
    Unchanged,
    /// The game refused (no level, out of the world, unloaded, a stale handle).
    Refused,
}

/// What the Builder does after one player-turn placement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaceResult {
    /// The block is in place: charge the cell and move on.
    Placed,
    /// Nothing was written but the item was taken: put it back.
    Lost,
    /// The game would not place: write the default state directly, as before.
    Fallback,
}

/// The outcome of one player-turn placement: a write is charged, an unchanged cell
/// gives the item back, and a refusal falls back to the direct write.
#[must_use]
pub fn place_result(answer: PlayerPlace) -> PlaceResult {
    match answer {
        PlayerPlace::Written => PlaceResult::Placed,
        PlayerPlace::Unchanged => PlaceResult::Lost,
        PlayerPlace::Refused => PlaceResult::Fallback,
    }
}

// ---------------------------------------------------------------------------
// Energy: the Builder's FE buffer and the jar's per-cell cost (slice 6)
// ---------------------------------------------------------------------------

/// The jar's `ShapeCardType` cost supplier for one cell: a shaped build, a quarry break,
/// a void-card removal, or a filtered-out skip. The amounts are the config values above.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellCharge {
    /// `CARD_SHAPE`'s `builderRfPerOperation`.
    Build,
    /// `CARD_QUARRY*`'s `builderRfPerQuarry`.
    Quarry,
    /// `CARD_VOID`'s `builderRfPerOperation × voidShapeCardFactor`.
    Void,
    /// `builderRfPerSkipped` (a filter the port does not carry).
    Skipped,
}

/// One cell's base FE cost, from the jar's config suppliers.
#[must_use]
pub fn cell_cost(charge: CellCharge) -> u32 {
    match charge {
        CellCharge::Build => RF_PER_OPERATION,
        CellCharge::Quarry => RF_PER_QUARRY,
        CellCharge::Void => (RF_PER_OPERATION as f64 * VOID_RF_FACTOR) as u32,
        CellCharge::Skipped => RF_PER_SKIPPED,
    }
}

/// `BuilderTileEntity.getEnergyForBlock`'s infusion multiplier, `(3 - factor) / 3`. Factor 0
/// is 1 and a fully infused factor of 1 is two thirds. Read only; the jar's arithmetic order
/// (multiply by `3 - factor`, then divide) is in [`adjusted_cost`].
#[must_use]
pub fn infusion_multiplier(factor: f32) -> f32 {
    (3.0 - factor) / 3.0
}

/// A cell's cost at a given infusion factor, in the jar's own `f32` order:
/// `rf = (int)(rf × (3.0 - infused) / 3.0)` multiplies first, then divides. Computing
/// `cost × ((3 - factor) / 3)` instead rounds a factor-0.5 stone cell to 1249 where the jar
/// pays 1250.
#[must_use]
pub fn adjusted_cost(cost: u32, factor: f32) -> u32 {
    (cost as f32 * (3.0 - factor) / 3.0) as u32
}

/// The fluid blocks this pin's world expresses as blocks: the same two ids the fluid path's
/// source read names. `handleSingleBlock` gives a fluid block hardness 1.0 whatever its
/// state's destroy speed (`isFluidBlock`); the jar asks `instanceof LiquidBlock`, which would
/// also catch a modded fluid, while this package's fluid model already knows only these two.
#[must_use]
pub fn is_fluid_block(block: &str) -> bool {
    matches!(block, "minecraft:water" | "minecraft:lava")
}

/// `BuilderTileEntity.handleSingleBlock`'s per-block multiplier on a machine card's cost:
/// `(int)((hardness + 1) × 2)`, the Java `f2i` truncation of the float product. Shape and
/// liquid cards never reach it (the jar skips both), air is skipped before it, and an
/// unbreakable cell is skipped too, so the hardness here is a real block's.
#[must_use]
pub fn hardness_factor(hardness: f32) -> u32 {
    ((hardness + 1.0) * 2.0) as u32
}

/// One acted quarry cell's FE cost: the card's base cost times the block's hardness factor,
/// then the infusion multiplier, in the jar's own order
/// (`rf *= (int)((hardness + 1) × 2)`, then `rf = (int)(rf × (3 - infused) / 3)`).
#[must_use]
pub fn hardened_cost(base: u32, hardness: f32, infusion: f32) -> u32 {
    adjusted_cost(base.saturating_mul(hardness_factor(hardness)), infusion)
}

/// What `/rftoolsbuilder energy <pos>` reports: the saved buffer and what this Builder has spent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EnergyStatus {
    /// The Builder's position.
    pub at: [i32; 3],
    /// FE currently in the buffer (the saved compound's `energy` int).
    pub stored: u32,
    /// FE spent by this Builder's passes so far (`energySpent`).
    pub spent: u64,
    /// FE spent specifically on filtered-out cells (`builderRfPerSkipped`), so an in-game
    /// assertion can read `M × 50` for the skipped cells apart from the build/quarry spend.
    pub filter_skipped: u64,
    /// The Builder's own infused level (the saved `infusable` int, 0..=256), printed as its
    /// factor so an infused rig's readout proves the level reached the cost.
    pub infused: i32,
}

/// The parsed energy readout: stored/capacity, lifetime spend, every per-cell cost and the
/// infusion factor, so a charge-and-quarry assertion reads the numbers, not the absence of an
/// error. Byte-stable; the format is pinned by `the_energy_readout_prints_the_buffer_and_what_was_spent`.
#[must_use]
pub fn energy_line(status: &EnergyStatus) -> String {
    let [x, y, z] = status.at;
    format!(
        "Builder at {x} {y} {z}: energy {}/{} FE, spent {} FE, build {} FE/cell, quarry {} FE/cell, void {} FE/cell, skip {} FE/cell, infusion {}, filter skipped {} FE",
        status.stored,
        ENERGY_CAPACITY,
        status.spent,
        cell_cost(CellCharge::Build),
        cell_cost(CellCharge::Quarry),
        cell_cost(CellCharge::Void),
        cell_cost(CellCharge::Skipped),
        infusion_factor(status.infused),
        status.filter_skipped,
    )
}

// ---------------------------------------------------------------------------
// The pump/liquid cards (slice 9): the Builder's fluid tank and the bucket rule
// ---------------------------------------------------------------------------

/// What a pump/liquid cell needs to know, mirroring `BuilderTileEntity.pumpBlock`
/// and `placeLiquidBlock` inputs (`FluidState.isSource`, `getDestroySpeed`,
/// `isEmptyOrReplacable` and what the tank holds).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FluidFacts<'a> {
    /// The cell is inside the Builder's own 3×3×3 box.
    pub near_builder: bool,
    /// The fluid block id at this cell when it is a **source** (`LiquidBlock` with
    /// `FluidState.isSource()`); `None` for air, a flowing fluid or a solid block.
    pub source: Option<&'static str>,
    /// `BlockState.getDestroySpeed`: below zero means the block cannot be broken.
    pub destroy_speed: f32,
    /// `isEmptyOrReplacable`: a liquid cell may be written here.
    pub replaceable: bool,
    /// What the Builder's tank holds, borrowed from the BE's saved compound.
    pub tank_fluid: Option<&'a str>,
    /// The tank's amount in millibuckets.
    pub tank_amount: u32,
}

/// The early returns of `pumpBlock`/`placeLiquidBlock`: the cell is left alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FluidSkip {
    /// The Builder's own 3×3×3 box.
    NearBuilder,
    /// No fluid source here (`FluidState.isEmpty()` or `!isSource()`).
    NotSource,
    /// `getDestroySpeed < 0`: bedrock and the like.
    Unbreakable,
    /// The cell already holds a block that a liquid cannot replace.
    NotReplaceable,
}

/// A wait at a fluid cell: the jar's `waitOrSkip` suspension, with its message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FluidWait {
    /// `checkFluidTank` refused a whole 1000 mB ("No room for liquid or no usable
    /// tank above or below!").
    NoRoom,
    /// `findAndConsumeLiquid` found no bucket ("Cannot find liquid!").
    NoLiquid,
}

/// What the tick does at one pump/liquid cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FluidStep {
    /// Leave the cell alone.
    Skip(FluidSkip),
    /// Remove the fluid source and add one bucket to the tank (`pumpBlock`).
    PumpIn,
    /// Drain one bucket from the tank and write its fluid block (`placeLiquidBlock`).
    Place,
    /// Wait here; nothing moves.
    Wait(FluidWait),
}

/// The jar's per-cell decision, in the order of its two handlers. The rule is
/// pure: filling/draining the tank and writing the block are the glue's.
#[must_use]
pub fn fluid_step(kind: CardKind, facts: FluidFacts<'_>) -> FluidStep {
    if facts.near_builder {
        return FluidStep::Skip(FluidSkip::NearBuilder);
    }
    match kind {
        CardKind::Pump(_) => {
            let Some(fluid) = facts.source else {
                return FluidStep::Skip(FluidSkip::NotSource);
            };
            if facts.destroy_speed < 0.0 {
                return FluidStep::Skip(FluidSkip::Unbreakable);
            }
            // `checkFluidTank`'s SIMULATE fill must take a whole bucket, and a
            // tank that already holds another fluid refuses this one.
            if facts.tank_amount + BUCKET_MB > FLUID_TANK_CAPACITY
                || facts.tank_fluid.is_some_and(|held| held != fluid)
            {
                return FluidStep::Wait(FluidWait::NoRoom);
            }
            FluidStep::PumpIn
        }
        CardKind::Liquid => {
            if !facts.replaceable {
                return FluidStep::Skip(FluidSkip::NotReplaceable);
            }
            if facts.tank_amount < BUCKET_MB || facts.tank_fluid.is_none() {
                return FluidStep::Wait(FluidWait::NoLiquid);
            }
            FluidStep::Place
        }
        CardKind::Shape | CardKind::Quarry(_) => FluidStep::Skip(FluidSkip::NotSource),
    }
}

/// The tank after one step: a pump adds a whole bucket, a liquid placement spends
/// one, and an empty tank becomes `None` (the jar's `FluidStack.EMPTY`).
#[must_use]
pub fn tank_after(step: FluidStep, fluid: Option<&str>, amount: u32) -> (Option<&str>, u32) {
    match step {
        FluidStep::PumpIn => (fluid, amount + BUCKET_MB),
        FluidStep::Place => (
            if amount <= BUCKET_MB { None } else { fluid },
            amount.saturating_sub(BUCKET_MB),
        ),
        FluidStep::Skip(_) | FluidStep::Wait(_) => (fluid, amount),
    }
}

/// `builderRfPerLiquid` per pumped/placed cell (the jar's pump cost supplier).
#[must_use]
pub fn fluid_cost() -> u32 {
    RF_PER_LIQUID
}

/// What `/rftoolsbuilder fluid <pos>` reports from the Builder's tank.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FluidStatus {
    /// The Builder's position.
    pub at: [i32; 3],
    /// The fluid id in the tank, or `None` when empty.
    pub fluid: Option<String>,
    /// The amount in millibuckets.
    pub amount: u32,
}

/// The parsed fluid readout. Byte-stable; pinned by
/// `the_fluid_readout_names_the_fluid_and_exact_millibuckets`.
#[must_use]
pub fn fluid_line(status: &FluidStatus) -> String {
    let [x, y, z] = status.at;
    format!(
        "Builder at {x} {y} {z}: fluid {} {} mB (capacity {} mB), bucket {} mB, {} FE/cell",
        status.fluid.as_deref().unwrap_or("none"),
        status.amount,
        FLUID_TANK_CAPACITY,
        BUCKET_MB,
        RF_PER_LIQUID,
    )
}

// ---------------------------------------------------------------------------
// The filter module (slice 7): filtered placement and the per-skip cost
// ---------------------------------------------------------------------------

/// The filter's mode, mirroring RFToolsBase's `FilterModuleData.blacklist`: an allow-list
/// (`false`) passes only the configured ids/tags, a deny-list (`true`) passes everything else.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FilterMode {
    /// `blacklist = false`: only configured blocks/tags pass; everything else is skipped.
    #[default]
    Allow,
    /// `blacklist = true`: configured blocks/tags are skipped; everything else passes.
    Deny,
}

impl FilterMode {
    /// The word `/rftoolsbuilder filter` reads and `/status` prints.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Allow => "allow",
            Self::Deny => "deny",
        }
    }

    /// Parse the jar's `blacklist` word, accepting the player-facing `allow`/`deny` too.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        match word {
            "allow" | "whitelist" | "false" => Some(Self::Allow),
            "deny" | "blacklist" | "true" => Some(Self::Deny),
            _ => None,
        }
    }
}

/// A filter configuration: one value (a block id such as `minecraft:stone`, or a `#tag`) and
/// a mode. The jar's `FilterModuleData` holds lists of item stacks and tags plus `blacklist`;
/// this port's `/rftoolsbuilder filter` authors one entry per card, which is enough to prove the
/// allow/deny and id/tag semantics (the multi-entry GUI is not carried — recorded in notes.md).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filter {
    /// `blacklist`: allow-list or deny-list.
    pub mode: FilterMode,
    /// The configured block id, or a `#`-prefixed block tag. Empty means no filter.
    pub value: String,
}

impl Filter {
    /// Whether the filter is absent: upstream's slot 1 being empty (`getCache` returns null),
    /// in which case no cell is filtered and the skip cost never fires.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.value.is_empty()
    }
}

/// Whether a cell's block passes the filter — the jar's `FilterModuleCache.test(cloneStack)`:
/// a `#tag` entry matches any block in that tag, a bare entry matches the block id, and the mode
/// inverts the match for a deny-list. An empty filter passes every block (no predicate in slot 1).
///
/// `in_tag` is supplied by the host: a pure closure here keeps this rule unit-testable without
/// the game (the tag table is the only game-dependent part).
#[must_use]
pub fn filter_match(filter: &Filter, block: &str, in_tag: impl Fn(&str, &str) -> bool) -> bool {
    if filter.is_empty() {
        return true;
    }
    let matched = match filter.value.strip_prefix('#') {
        Some(tag) => in_tag(block, tag),
        None => filter.value == block,
    };
    match filter.mode {
        FilterMode::Allow => matched,
        FilterMode::Deny => !matched,
    }
}

/// The charge for a cell the filter rejected: the jar's `builderRfPerSkipped` (50 FE), consumed
/// even though nothing was placed (`BuilderTileEntity` consumes it just before `skip(data)`).
#[must_use]
pub fn filter_skip_cost() -> u32 {
    cell_cost(CellCharge::Skipped)
}

// ---------------------------------------------------------------------------
// The movers (`modules/mover`, 0.2.10)
// ---------------------------------------------------------------------------

/// `MoverConfiguration.rfPerMove`, read from the jar's own constant pool
/// ("Amount of RF used for one movement", `sipush 1000`).
pub const RF_PER_MOVE: u32 = 1000;
/// `MoverConfiguration.moverControllerMaxRF` (`ldc 100000`).
pub const MOVER_CONTROLLER_MAX_RF: u32 = 100_000;
/// `MoverConfiguration.moverControllerRFPerTick` (`sipush 1000`).
pub const MOVER_CONTROLLER_RECEIVE: u32 = 1000;
/// The mover's one card slot (upstream's `MoverTileEntity` slot 0).
pub const MOVER_CARD_SLOT: u32 = 0;

/// Flag bits in a mover's saved data: a card in its slot, a move in flight, and
/// whether the move has grabbed its entities. The first two are what
/// `MoverTileEntity.isAvailable` reads; the third marks the jar's filled
/// `grabbedEntities` map, so the grab runs once even when it found nothing.
pub const MOVER_HAS_CARD: i32 = 1;
pub const MOVER_MOVING: i32 = 2;
pub const MOVER_GRABBED: i32 = 4;

/// The mover's menu data slots. Commands write them with
/// `BlockEntityRef::set_data_slots`; the BE tick reads them from `event.entity.data`.
pub const MOV_SLOT_FLAGS: usize = 0;
pub const MOV_SLOT_TOTAL: usize = 1;
pub const MOV_SLOT_DONE: usize = 2;
pub const MOV_SLOT_DEST: usize = 3;
pub const MOV_SLOT_DELIVERED: usize = 6;
/// The vehicle card's cell count, then three i32 per cell (`dx dy dz` relative
/// to the mover): `VehicleCard.getBlocks`' block list, whose box is the grab
/// AABB (`EntityMovementLogic.getVehicleAABB`).
pub const MOV_SLOT_VEHICLE: usize = 7;
/// The cap on one card's vehicle cells. The jar has none (a vehicle is a whole
/// multiblock), but the port's menu-data channel is 256 ints, shared with the
/// grabbed map below.
pub const MAX_VEHICLE_CELLS: usize = 8;
/// The grabbed entity count, then four i32 per entity uuid. The jar keys its
/// `grabbedEntities` map by numeric entity id; the port's stable id is the uuid
/// the pin exposes (`EntityRef::known_uuid`).
pub const MOV_SLOT_GRABBED: usize = MOV_SLOT_VEHICLE + 1 + 3 * MAX_VEHICLE_CELLS;
/// The cap on one move's grabbed entities (the jar has none).
pub const MAX_GRABBED: usize = 8;
pub const MOV_SLOT_COUNT: usize = MOV_SLOT_GRABBED + 1 + 4 * MAX_GRABBED;

/// `MoverControllerTileEntity.getPowerPerMove`:
/// `(int)(rfPerMove * (2 - infusedFactor) / 2)` at infusion factor 0 is 1000 FE.
#[must_use]
pub fn power_per_move(infused: f32) -> u32 {
    ((RF_PER_MOVE as f32 * (2.0 - infused) / 2.0) as i32).max(0) as u32
}

/// `EntityMovementLogic.getTotalTicks`: the float-truncated square root of
/// `BlockPos.distToCenterSqr` — the *centre* of the destination block against
/// the source block's corner — so a four-block span is four ticks, not five.
#[must_use]
pub fn total_ticks(source: [i32; 3], dest: [i32; 3]) -> i64 {
    let sq: f64 = (0..3)
        .map(|i| {
            let d = dest[i] as f64 + 0.5 - source[i] as f64;
            d * d
        })
        .sum();
    (sq.sqrt() as f32) as i64
}

/// `EntityMovementLogic.getMovingPosition`: a corner-to-corner lerp by
/// `tick / total`. The jar interpolates with `(gameTime - starttick + f)`, which
/// the port drives with an explicit tick counter (`ticks_done`).
#[must_use]
pub fn moving_position(source: [i32; 3], dest: [i32; 3], tick: i64, total: i64) -> [f64; 3] {
    if total <= 0 {
        return [source[0] as f64, source[1] as f64, source[2] as f64];
    }
    let t = (tick as f64 / total as f64).clamp(0.0, 1.0);
    std::array::from_fn(|i| source[i] as f64 + (dest[i] as f64 - source[i] as f64) * t)
}

/// The per-tick entity write: `getMovingPosition(gameTime + 1) - getMovingPosition(gameTime)`,
/// i.e. the straight-line step `(dest - source) / totalTicks`.
#[must_use]
pub fn step_delta(source: [i32; 3], dest: [i32; 3], total: i64) -> [f64; 3] {
    if total <= 0 {
        return [0.0; 3];
    }
    std::array::from_fn(|i| (dest[i] - source[i]) as f64 / total as f64)
}

/// `actualMoveServer` ends the move when `gameTime - starttick >= totalTicks`.
#[must_use]
pub fn arrived(done: i64, total: i64) -> bool {
    total <= 0 || done >= total
}

/// `MoverTileEntity.isAvailable`: an empty card slot and no pending source or
/// destination. The port keeps the two pending halves as one flag.
#[must_use]
pub fn mover_available(flags: i32) -> bool {
    flags & (MOVER_HAS_CARD | MOVER_MOVING) == 0
}

/// `arriveAtDestination`: the card moves into the destination's slot 0, the
/// source's card, pending move and grabbed map are cleared.
#[must_use]
pub fn arrival_flags(source: i32, dest: i32) -> (i32, i32) {
    (
        source & !MOVER_HAS_CARD & !MOVER_MOVING & !MOVER_GRABBED,
        dest | MOVER_HAS_CARD,
    )
}

/// The vehicle's cells a mover's card carries, relative to the mover.
#[must_use]
pub fn vehicle_cells(slots: &[i32]) -> Vec<[i32; 3]> {
    let count = slots
        .get(MOV_SLOT_VEHICLE)
        .copied()
        .unwrap_or(0)
        .clamp(0, MAX_VEHICLE_CELLS as i32) as usize;
    let rest = slots.get(MOV_SLOT_VEHICLE + 1..).unwrap_or(&[]);
    let (cells, _) = rest.as_chunks::<3>();
    cells
        .iter()
        .take(count)
        .map(|cell| [cell[0], cell[1], cell[2]])
        .collect()
}

/// Writes the vehicle's cells, dropping anything past the cap.
pub fn set_vehicle(slots: &mut [i32], cells: &[[i32; 3]]) {
    let kept = cells.len().min(MAX_VEHICLE_CELLS);
    slots[MOV_SLOT_VEHICLE] = kept as i32;
    for (i, cell) in cells.iter().take(kept).enumerate() {
        let base = MOV_SLOT_VEHICLE + 1 + 3 * i;
        slots[base..base + 3].copy_from_slice(cell);
    }
}

/// `EntityMovementLogic.getVehicleAABB`: the box over the vehicle's blocks,
/// `min` at the block and `max` at block + 1 (the exclusive bound the game's
/// `AABB` uses). An empty vehicle is the jar's inverted AABB, which intersects
/// nothing: `None`.
#[must_use]
pub fn grab_aabb(cells: &[[i32; 3]], at: [i32; 3]) -> Option<([f64; 3], [f64; 3])> {
    let mut min = [i32::MAX; 3];
    let mut max = [i32::MIN; 3];
    for cell in cells {
        for (axis, cell_axis) in cell.iter().enumerate() {
            let block = at[axis].saturating_add(*cell_axis);
            min[axis] = min[axis].min(block);
            max[axis] = max[axis].max(block.saturating_add(1));
        }
    }
    if (0..3).any(|axis| max[axis] <= min[axis]) {
        return None;
    }
    Some((
        [min[0] as f64, min[1] as f64, min[2] as f64],
        [max[0] as f64, max[1] as f64, max[2] as f64],
    ))
}

/// Strict box overlap (`AABB.intersects`): face-only contact on any axis is not
/// an intersection, matching the game's `Level.getEntities` test.
#[must_use]
pub fn entity_box_intersects(box_corners: [[f64; 3]; 2], min: [f64; 3], max: [f64; 3]) -> bool {
    let [lo, hi] = box_corners;
    (0..3).all(|axis| lo[axis] < max[axis] && hi[axis] > min[axis])
}

/// The entity ids the card-derived AABB grabs (`EntityMovementLogic.getVehicleAABB`
/// over `VehicleCard.getBlocks`, then `Level.getEntities`): only entities whose
/// box strictly overlaps the vehicle's own box, never a fixed 3x3 around the mover.
/// An empty vehicle intersects nothing.
#[must_use]
pub fn grab_in_aabb(
    cells: &[[i32; 3]],
    at: [i32; 3],
    candidates: &[([[f64; 3]; 2], u128)],
) -> Vec<u128> {
    let Some((min, max)) = grab_aabb(cells, at) else {
        return Vec::new();
    };
    candidates
        .iter()
        .filter(|(bounds, _)| entity_box_intersects(*bounds, min, max))
        .map(|(_, uuid)| *uuid)
        .collect()
}

/// Parses a `/movervehicle` cell list: whitespace-separated whole numbers in
/// triples, at most [`MAX_VEHICLE_CELLS`] cells.
pub fn parse_vehicle_cells(text: &str) -> Result<Vec<[i32; 3]>, String> {
    let mut numbers = Vec::new();
    for word in text.split_whitespace() {
        let number: i32 = word
            .parse()
            .map_err(|_| format!("vehicle cells: '{word}' is not a whole number"))?;
        numbers.push(number);
    }
    if numbers.len() % 3 != 0 {
        return Err(format!(
            "vehicle cells: {} numbers is not whole cells (three per cell)",
            numbers.len()
        ));
    }
    if numbers.len() / 3 > MAX_VEHICLE_CELLS {
        return Err(format!(
            "vehicle cells: {} cells is more than the {MAX_VEHICLE_CELLS} a card carries",
            numbers.len() / 3
        ));
    }
    let (cells, _) = numbers.as_chunks::<3>();
    Ok(cells.iter().map(|c| [c[0], c[1], c[2]]).collect())
}

/// Four menu slots per entity uuid (the pin's id type is `EntityUuid(u128)`).
#[must_use]
pub fn uuid_slots(uuid: u128) -> [i32; 4] {
    [
        (uuid >> 96) as u32 as i32,
        (uuid >> 64) as u32 as i32,
        (uuid >> 32) as u32 as i32,
        uuid as u32 as i32,
    ]
}

/// The uuid four menu slots carry at the start of `slots`.
#[must_use]
pub fn slots_uuid(slots: &[i32]) -> u128 {
    let part = |i: usize| u128::from(slots.get(i).copied().unwrap_or(0) as u32);
    (part(0) << 96) | (part(1) << 64) | (part(2) << 32) | part(3)
}

/// The entities one move grabbed: the jar's `grabbedEntities` keys.
#[must_use]
pub fn grabbed_ids(slots: &[i32]) -> Vec<u128> {
    let count = slots
        .get(MOV_SLOT_GRABBED)
        .copied()
        .unwrap_or(0)
        .clamp(0, MAX_GRABBED as i32) as usize;
    let rest = slots.get(MOV_SLOT_GRABBED + 1..).unwrap_or(&[]);
    let (ids, _) = rest.as_chunks::<4>();
    ids.iter().take(count).map(|id| slots_uuid(id)).collect()
}

/// Writes the grabbed entities, dropping anything past the cap.
pub fn set_grabbed(slots: &mut [i32], ids: &[u128]) {
    let kept = ids.len().min(MAX_GRABBED);
    slots[MOV_SLOT_GRABBED] = kept as i32;
    for (i, uuid) in ids.iter().take(kept).enumerate() {
        let base = MOV_SLOT_GRABBED + 1 + 4 * i;
        slots[base..base + 4].copy_from_slice(&uuid_slots(*uuid));
    }
}

/// On arrival the card - and the vehicle it carries (`VehicleCard`'s
/// `VehicleData` component) - goes to the destination; the source keeps none.
pub fn transfer_vehicle(source: &mut [i32], dest: &mut [i32]) {
    let cells = vehicle_cells(source);
    set_vehicle(dest, &cells);
    set_vehicle(source, &[]);
}

/// A mover's saved state, as the byte-stable `/moverstatus` line prints it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoverStatus {
    pub at: [i32; 3],
    pub flags: i32,
    pub total: i64,
    pub done: i64,
    pub dest: [i32; 3],
    pub delivered: i32,
    pub energy: u32,
    /// The vehicle card's cells (`VehicleCard.getBlocks`).
    pub vehicle: usize,
    /// The entities this move grabbed (`grabbedEntities`).
    pub grabbed: usize,
}

/// The byte-stable mover readout.
#[must_use]
pub fn mover_line(s: &MoverStatus) -> String {
    format!(
        "Mover at {} {} {}: {}/{} ticks to {} {} {}, delivered {}, {}/{} FE, vehicle {} cell(s), grabbed {}",
        s.at[0],
        s.at[1],
        s.at[2],
        s.done,
        s.total,
        s.dest[0],
        s.dest[1],
        s.dest[2],
        s.delivered,
        s.energy,
        MOVER_CONTROLLER_MAX_RF,
        s.vehicle,
        s.grabbed
    )
}

/// The byte-stable controller readout: the buffer, the FE a move costs at the
/// controller's own saved infused level, and the factor it read.
#[must_use]
pub fn controller_line(at: [i32; 3], energy: u32, infused: i32) -> String {
    let factor = infusion_factor(infused);
    format!(
        "Controller at {} {} {}: {}/{} FE, {} FE/move, infusion {}",
        at[0],
        at[1],
        at[2],
        energy,
        MOVER_CONTROLLER_MAX_RF,
        power_per_move(factor),
        factor
    )
}

// ---------------------------------------------------------------------------
// The shields (`modules/shield`, 0.2.11)
// ---------------------------------------------------------------------------

/// `ShieldConfiguration.shieldMaxRF` (`ldc 200000`).
pub const SHIELD_MAX_RF: u32 = 200_000;
/// `ShieldConfiguration.shieldRFPerTick` (`sipush 5000`).
pub const SHIELD_RECEIVE_PER_TICK: u32 = 5_000;
/// `ShieldConfiguration.maxShieldSize` (`sipush 256`).
pub const SHIELD_MAX_SIZE: u32 = 256;
/// `ShieldConfiguration.maxShieldOffset` (`sipush 128`).
pub const SHIELD_MAX_OFFSET: u32 = 128;
/// `ShieldConfiguration.maxShieldDimension` (`sipush 256`).
pub const SHIELD_MAX_DIMENSION: u32 = 256;
/// `ShieldConfiguration.maxDisjointShieldDistance` (`ldc 10000`).
pub const SHIELD_MAX_DISJOINT: u32 = 10_000;
/// `ShieldConfiguration.rfBase`: RF/tick for every 10 blocks of shield.
pub const SHIELD_RF_BASE: u32 = 8;
/// `ShieldConfiguration.rfShield`: extra RF/tick per 10 blocks in SHIELD mode.
pub const SHIELD_RF_SHIELD: u32 = 2;
/// `ShieldConfiguration.rfCamo`: extra RF/tick per 10 blocks in MIMIC mode.
pub const SHIELD_RF_CAMO: u32 = 2;
/// `ShieldConfiguration.rfDamage`: RF for one generic spike on one entity.
pub const SHIELD_RF_DAMAGE: u32 = 1_000;
/// `ShieldConfiguration.rfDamagePlayer`: RF for one player-type spike.
pub const SHIELD_RF_DAMAGE_PLAYER: u32 = 2_000;
/// `ShieldConfiguration.damage`: health taken by one spike at damage factor 1.
pub const SHIELD_DAMAGE: f32 = 5.0;

/// The jar's `DamageTypeMode`: two modes, generic and player. Each names a
/// vanilla damage type; the jar registers no custom `damage_type` data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShieldMode {
    Generic,
    Player,
}

impl ShieldMode {
    /// The mode's serialized name (`DamageTypeMode.getSerializedName`).
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Generic => "generic",
            Self::Player => "player",
        }
    }

    /// The vanilla damage type passed to `EntityRef::hurt`.
    #[must_use]
    pub fn damage_type(self) -> &'static str {
        match self {
            Self::Generic => "minecraft:generic",
            Self::Player => "minecraft:player",
        }
    }

    /// Parse a command's mode word; an unknown word means the jar's first
    /// constant (generic), as an enum's `fromName` lookup falls back.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "generic" => Some(Self::Generic),
            "player" => Some(Self::Player),
            _ => None,
        }
    }
}

/// `ShieldProjectorTileEntity.calculateRfPerTick`: 0 when the shield is off,
/// otherwise `rfBase * n / 10 + rfShield * n / 10` with
/// `n = max(blocks - 50, 10)` (SHIELD rendering; MIMIC uses `rfCamo`).
#[must_use]
pub fn shield_rf_per_tick(blocks: u32, active: bool) -> u32 {
    if !active {
        return 0;
    }
    let n = blocks.saturating_sub(50).max(10);
    SHIELD_RF_BASE * n / 10 + SHIELD_RF_SHIELD * n / 10
}

/// `applyDamageToEntity`'s RF cost before the energy check:
/// `(int)(rfPerSpike * costFactor * (4 - infused) / 4)`.
#[must_use]
pub fn shield_spike_rf(mode: ShieldMode, infused: f32, cost_factor: f32) -> u32 {
    let base = match mode {
        ShieldMode::Generic => SHIELD_RF_DAMAGE,
        ShieldMode::Player => SHIELD_RF_DAMAGE_PLAYER,
    };
    ((base as f32 * cost_factor * (4.0 - infused) / 4.0) as i32).max(0) as u32
}

/// `applyDamageToEntity`'s damage: `5.0 * damageFactor * (1 + infused / 2)`.
#[must_use]
pub fn shield_spike_damage(damage_factor: f32, infused: f32) -> f32 {
    SHIELD_DAMAGE * damage_factor * (1.0 + infused / 2.0)
}

/// The jar's tick refuses to act when the buffer cannot pay `rfPerTick`.
#[must_use]
pub fn shield_powered(energy: u32, rf_per_tick: u32) -> bool {
    rf_per_tick > 0 && energy >= rf_per_tick
}

/// The AABB of a composed cell box, passed to `LevelRef::entities_in`. The
/// upper bound is exclusive (the cell centre plus one), so a three-cell span
/// around the projector is the box `[c - r, c + r + 1]` on each axis.
#[must_use]
pub fn shield_volume(center: [i32; 3], radius: i32) -> ([f64; 3], [f64; 3]) {
    let r = radius.max(0);
    (
        std::array::from_fn(|i| (center[i] - r) as f64),
        std::array::from_fn(|i| (center[i] + r + 1) as f64),
    )
}

/// A projector's state, as the byte-stable `/shieldstatus` line prints it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShieldStatus {
    pub at: [i32; 3],
    pub mode: ShieldMode,
    pub cells: u32,
    pub active: bool,
    pub energy: u32,
    pub hits: u32,
    pub last_damage: f32,
    /// The projector's own infused level (the saved `infusable` int, 0..=256),
    /// printed as its factor so an infused rig's readout proves the level
    /// reached the spike path.
    pub infused: i32,
}

/// The byte-stable shield readout.
#[must_use]
pub fn shield_line(s: &ShieldStatus) -> String {
    format!(
        "Shield Projector at {} {} {}: composed {} cells, {}, {}, {} hits x {:.1}, {}/{} FE, infusion {}",
        s.at[0],
        s.at[1],
        s.at[2],
        s.cells,
        s.mode.as_str(),
        if s.active { "active" } else { "off" },
        s.hits,
        s.last_damage,
        s.energy,
        SHIELD_MAX_RF,
        infusion_factor(s.infused)
    )
}

// ---------------------------------------------------------------------------
// The space chamber (slice 12): copy / move / swap; collect / back (slice 41)
// ---------------------------------------------------------------------------

/// The jar's `BuilderMode` (`modules/builder/blocks/BuilderMode`): five modes,
/// with `getSerializedName()` returning the `name` field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChamberMode {
    Copy,
    Move,
    Swap,
    Back,
    Collect,
}

impl ChamberMode {
    /// Parse the jar's serialized names.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "Copy" | "copy" => Some(Self::Copy),
            "Move" | "move" => Some(Self::Move),
            "Swap" | "swap" => Some(Self::Swap),
            "Back" | "back" => Some(Self::Back),
            "Collect" | "collect" => Some(Self::Collect),
            _ => None,
        }
    }

    /// The jar's `getSerializedName()` / HUD word.
    pub fn name(self) -> &'static str {
        match self {
            Self::Copy => "Copy",
            Self::Move => "Move",
            Self::Swap => "Swap",
            Self::Back => "Back",
            Self::Collect => "Collect",
        }
    }

    /// The word the readout uses for its cell count: the modes that work the
    /// destination call it `acted`; Collect stores and Back restores.
    pub fn count_word(self) -> &'static str {
        match self {
            Self::Copy | Self::Move | Self::Swap => "acted",
            Self::Collect => "stored",
            Self::Back => "restored",
        }
    }
}

/// `BuilderConfiguration.builderRfPerOperation`, the chamber's per-cell base cost.
pub const CHAMBER_RF_PER_CELL: u32 = 500;

/// `copyBlock`'s cost: `(int)(builderRfPerOperation * dimensionCost *
/// (4 - infused) / 4)`. The same-dimension cost factor is 1 in this package, so
/// the cost is the jar's 500 FE a cell at infusion 0 and 437 at factor 0.5.
pub fn chamber_cost(infused: f32) -> u32 {
    (CHAMBER_RF_PER_CELL as f32 * (4.0 - infused) / 4.0) as u32
}

/// The jar's `sourceToDest`: rotate a cell about the projection's centre, then
/// offset it. This package carries the identity rotation (`ROTATE_0`), so the
/// rotation is a no-op and the offset is the projection the controller stores.
pub fn source_to_dest(pos: [i32; 3], offset: [i32; 3]) -> [i32; 3] {
    [pos[0] + offset[0], pos[1] + offset[1], pos[2] + offset[2]]
}

/// The jar's `SupportBlock.SupportStatus` (`ok` / `warn` / `error`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SupportStatus {
    Ok,
    Warn,
    Error,
}

impl SupportStatus {
    /// The block state's serialized value.
    pub fn serialized(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Warn => "warn",
            Self::Error => "error",
        }
    }

    /// The jar's `SupportStatus.max`: the worst of two observations wins.
    pub fn max(a: Self, b: Self) -> Self {
        a.max(b)
    }
}

/// What a chamber mode does to the source volume and its entities.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChamberPlan {
    /// Move/Swap clear the source cells to air; Copy leaves them, and Collect
    /// clears exactly the cells it stored.
    pub clear_source: bool,
    /// Move/Swap carry the entities in the volume when the entity mode is on
    /// (`chamber_entity_move`); Copy never does.
    pub move_entities: bool,
    /// Swap writes the destination's old blocks back into the source.
    pub swap: bool,
    /// Collect stores the source volume in the controller's repository.
    pub store: bool,
    /// Back writes the repository back into the source positions.
    pub restore: bool,
}

/// The jar's mode dispatch for the chamber. All five `BuilderMode` chamber
/// modes are carried: Copy/Move/Swap project the source volume onto the
/// destination, Collect stores the source in the controller's saved
/// repository and clears it, and Back restores that repository.
pub fn chamber_plan(mode: ChamberMode) -> ChamberPlan {
    match mode {
        ChamberMode::Copy => ChamberPlan {
            clear_source: false,
            move_entities: false,
            swap: false,
            store: false,
            restore: false,
        },
        ChamberMode::Move => ChamberPlan {
            clear_source: true,
            move_entities: true,
            swap: false,
            store: false,
            restore: false,
        },
        ChamberMode::Swap => ChamberPlan {
            clear_source: false,
            move_entities: true,
            swap: true,
            store: false,
            restore: false,
        },
        ChamberMode::Collect => ChamberPlan {
            clear_source: true,
            move_entities: false,
            swap: false,
            store: true,
            restore: false,
        },
        ChamberMode::Back => ChamberPlan {
            clear_source: false,
            move_entities: false,
            swap: false,
            store: false,
            restore: true,
        },
    }
}

/// What the entity half of a chamber pass does. The jar's `BuilderData.Flags`
/// `entityMode` (default off) gates `moveEntities`/`swapEntities`: Move carries the
/// source volume's entities to the destination, Swap exchanges both volumes', and
/// Copy and Collect never touch them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityMove {
    /// Nothing is carried: the entity mode is off, or the mode has no entity half.
    None,
    /// Move: the source volume's entities follow the blocks to the destination.
    Forward,
    /// Swap: each volume's entities trade places with the other's.
    Swap,
}

/// The jar's `handleBlock` entity dispatch under the saved entity-mode flag.
/// Back's `swapEntities` is not carried: this port's Back restores a store that
/// holds no entities (slice 41, difference 4).
pub fn chamber_entity_move(mode: ChamberMode, entity_mode: bool) -> EntityMove {
    if !entity_mode {
        return EntityMove::None;
    }
    match mode {
        ChamberMode::Move => EntityMove::Forward,
        ChamberMode::Swap => EntityMove::Swap,
        ChamberMode::Copy | ChamberMode::Back | ChamberMode::Collect => EntityMove::None,
    }
}

/// Parse a boolean flag command's word: the jar's flags are booleans; `on`/`off`
/// are the command's spellings and `true`/`false` the jar's own.
fn parse_flag(word: &str) -> Option<bool> {
    match word {
        "on" | "true" => Some(true),
        "off" | "false" => Some(false),
        _ => None,
    }
}

/// Parse the entity-mode command's word.
pub fn parse_entity_mode(word: &str) -> Option<bool> {
    parse_flag(word)
}

/// Parse the support-mode command's word.
pub fn parse_support_mode(word: &str) -> Option<bool> {
    parse_flag(word)
}

/// The jar's `SupportStatus` for one cell of a chamber volume (`isMovable` ->
/// `BlockInformation.getBlockLevel`): a machine this package owns is `error`
/// (the pass must not move it), and everything else - air (`FREE`) or an
/// ordinary block (`OK`) - is `ok`. The `warn` value exists in the enum and in
/// `max`, but the jar's classifier never answers it.
pub fn chamber_cell_support(own_machine: bool) -> SupportStatus {
    if own_machine {
        SupportStatus::Error
    } else {
        SupportStatus::Ok
    }
}

/// Which end of a chamber cell pair a support marker sits in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkerEnd {
    /// The source cell is empty and the destination holds a block.
    Source,
    /// The destination cell is empty and the source holds a block.
    Destination,
}

/// One support marker the chamber leaves for a cell pair: the empty end it
/// marks and the worse `isMovable` status of the two ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SupportMarker {
    pub end: MarkerEnd,
    pub status: SupportStatus,
}

/// The jar's `makeSupportBlocks` decision for one cell pair: when exactly one
/// end is empty, a marker goes into it carrying `SupportStatus.max` of the two
/// ends. Both empty (nothing will change) and both held place none.
pub fn chamber_support_marker(
    src_empty: bool,
    dst_empty: bool,
    src: SupportStatus,
    dst: SupportStatus,
) -> Option<SupportMarker> {
    if src_empty == dst_empty {
        return None;
    }
    Some(SupportMarker {
        end: if src_empty {
            MarkerEnd::Source
        } else {
            MarkerEnd::Destination
        },
        status: SupportStatus::max(src, dst),
    })
}

/// The jar's `SupportBlock.removeBlock` walk: the connected chain of support
/// blocks around `start`, reachable through the 26 neighbours of each cell, each
/// cell once (the jar clears a cell before scanning it, so it never walks one
/// twice; the order is not observable, every cell becomes air). `is_support`
/// answers whether a position holds a support block; empty when `start` is not
/// one.
pub fn support_chain(start: [i32; 3], is_support: impl Fn([i32; 3]) -> bool) -> Vec<[i32; 3]> {
    if !is_support(start) {
        return Vec::new();
    }
    let mut seen: std::collections::BTreeSet<[i32; 3]> = std::collections::BTreeSet::new();
    seen.insert(start);
    let mut pending = vec![start];
    let mut chain = Vec::new();
    while let Some(pos) = pending.pop() {
        chain.push(pos);
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let next = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
                    if next != pos && !seen.contains(&next) && is_support(next) {
                        seen.insert(next);
                        pending.push(next);
                    }
                }
            }
        }
    }
    chain
}

/// The byte-stable readout of the last chamber operation.
#[derive(Debug, Clone, Copy)]
pub struct ChamberStatus {
    pub at: [i32; 3],
    pub mode: ChamberMode,
    pub cells: u32,
    pub offset: [i32; 3],
    pub energy: u32,
    /// The cells the mode acted on: placed/copied (Copy/Move/Swap), stored
    /// (Collect) or restored (Back).
    pub acted: u32,
    /// The controller's own infused level (the saved `infusable` int, 0..=256),
    /// printed as its factor so an infused rig's readout proves the level
    /// reached the cost path.
    pub infused: i32,
}

/// Rewrite of the jar's chamber HUD line as one parseable status. Copy/Move/
/// Swap print the projection they worked; Collect/Back work the source alone,
/// so they print no offset and name their count `stored`/`restored`.
pub fn chamber_line(s: &ChamberStatus) -> String {
    let mut line = format!(
        "Space Chamber Controller at {} {} {}: {} mode, {} cells",
        s.at[0],
        s.at[1],
        s.at[2],
        s.mode.name(),
        s.cells
    );
    if !matches!(s.mode, ChamberMode::Collect | ChamberMode::Back) {
        line.push_str(&format!(
            ", offset {} {} {}",
            s.offset[0], s.offset[1], s.offset[2]
        ));
    }
    line.push_str(&format!(
        ", {} {}, {} FE, infusion {}",
        s.acted,
        s.mode.count_word(),
        s.energy,
        infusion_factor(s.infused)
    ));
    line
}

// --- the progress HUD (gap 13, 0.2.14) -------------------------------------
//
// The jar's `updateHilight` / `IHudSupport` / `BuilderRenderer` draw the
// Builder's progress as a world overlay. This package has no GUI or renderer of
// the jar's own; it draws one HUD layer with the SDK's stamped `native_text` /
// `native_fill` instead. The overlay is a bar with one segment per cell, filled
// for the cells the pass has acted on: every number here is the Builder's own
// saved progress, which `/rftoolsbuilder status` prints too, so the bar can be
// checked against that readout in game.

/// The layer registered with `register_gui_layers` (`<mod id>:<path>`).
pub const HUD_LAYER: &str = "rftoolsbuilder:progress";
/// The bar shows at most this many segments (a card holds up to 50,000,000 cells).
pub const HUD_MAX_SEGMENTS: usize = 64;
/// The fill colour: magenta, which the arena's stone/void scene never carries.
pub const HUD_FILL_ARGB: u32 = 0xFFFF_00FF;
/// The empty-track colour: dim blue-gray, distinct from the fill and the scene.
pub const HUD_TRACK_ARGB: u32 = 0xFF_20_20_40;
/// The HUD bar's box in GUI pixels: x, y, width, height.
pub const HUD_BAR: [f32; 4] = [20.0, 20.0, 256.0, 12.0];

/// The Builder progress the HUD paints, read from the block entity's update tag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HudProgress {
    pub cells: u64,
    pub placed: u64,
    pub skipped: u64,
    pub done: bool,
}

/// The filled fraction of the bar, for the text readout and the unit tests.
pub fn hud_fill(cells: u64, placed: u64) -> f32 {
    if cells == 0 {
        0.0
    } else {
        (placed.min(cells) as f32) / (cells as f32)
    }
}

/// The number of segments the bar draws: one per cell, capped at the budget.
pub fn hud_segments(cells: u64) -> usize {
    (cells as usize).min(HUD_MAX_SEGMENTS)
}

/// How many of the drawn segments are filled, scaled down for a capped bar.
pub fn hud_filled_segments(cells: u64, placed: u64) -> usize {
    if cells == 0 {
        0
    } else {
        let acted = placed.min(cells);
        let segments = hud_segments(cells) as u64;
        acted.saturating_mul(segments).div_ceil(cells) as usize
    }
}

/// The colour of segment `index`: fill for an acted cell, track otherwise.
pub fn hud_colour(index: usize, cells: u64, placed: u64) -> u32 {
    if index < hud_filled_segments(cells, placed) {
        HUD_FILL_ARGB
    } else {
        HUD_TRACK_ARGB
    }
}

/// The byte-stable words drawn above the bar, so the overlay names the numbers
/// the bar encodes rather than being an unreadable strip of colour.
pub fn hud_line(p: &HudProgress) -> String {
    let head = format!("Builder {}/{} cells", p.placed.min(p.cells), p.cells);
    if p.cells == 0 {
        return format!("{head}, no card");
    }
    if !p.done {
        return format!("{head}, building");
    }
    if p.skipped == 0 {
        format!("{head}, scan complete")
    } else {
        format!("{head}, {} skipped, scan complete", p.skipped)
    }
}

// --- the Builder GUI (slice 17, 0.2.17) ------------------------------------
//
// The jar's `GuiBuilder` is a container screen (the card and filter slots, an
// energy bar and the BuilderData flags/modes as McJtyLib widgets). The pin's
// block-menu surface (`screen`/`screen_draw`/`screen_click`/`menu_button`, the
// route `rftoolsstorage` and `bibliocraft` prove in game) carries the
// container half faithfully: the two container slots, the energy bar from the
// menu's data slot and the one button this port's saved state answers —
// `restart`, the jar's level button ("Press to restart!"), which starts the
// pass over. The flag/mode/rotate/anchor widgets name BuilderData modes this
// package does not carry (the chamber-copy modes live on the chamber
// controller), so no button is drawn for them; the card screen's text fields
// and shape preview have no item-scoped screen at the pin (see notes.md).

/// The Builder screen's width in GUI pixels (vanilla's container width).
pub const GUI_WIDTH: f32 = 176.0;
/// The Builder screen's height in GUI pixels (vanilla's container height).
pub const GUI_HEIGHT: f32 = 166.0;
/// The player inventory's first row, as vanilla lays it out.
pub const GUI_INVENTORY_Y: f32 = 84.0;
/// The player inventory's left column, as vanilla lays it out.
pub const GUI_INVENTORY_X: f32 = 8.0;
/// The container's slot count: the card slot (`SLOT_TAB`) and the filter slot
/// (`SLOT_FILTER`), the jar's two.
pub const GUI_SLOTS: usize = 2;
/// The menu button id the restart press answers (`screen_click` returns it,
/// the server's `menu_button` reads it).
pub const GUI_BUTTON_RESTART: i32 = 0;
/// The restart button's rect `[x, y, width, height]`, level with the slots and
/// above the player inventory.
pub const GUI_RESTART_RECT: [f32; 4] = [8.0, 58.0, 80.0, 18.0];
/// The energy bar's rect `[x, y, width, height]`, under the title.
pub const GUI_ENERGY_RECT: [f32; 4] = [8.0, 18.0, 160.0, 10.0];

/// Where the container's slots sit on the screen, card first then filter.
pub fn gui_slot_positions() -> Vec<[f32; 2]> {
    vec![[8.0, 34.0], [26.0, 34.0]]
}

/// The menu button under a press at `at`, if any: the restart button only.
pub fn gui_button_at(at: [f32; 2]) -> Option<i32> {
    let [x, y, w, h] = GUI_RESTART_RECT;
    ((x..x + w).contains(&at[0]) && (y..y + h).contains(&at[1])).then_some(GUI_BUTTON_RESTART)
}

/// The energy value the menu's one data slot carries: FE in thousands, so the
/// full 1,000,000 buffer reads 1000 and survives the data slot's 16-bit wire
/// form. An over-full buffer clamps to the bar's top.
pub fn gui_energy_data(energy: u32) -> i32 {
    i32::try_from((energy.min(ENERGY_CAPACITY as u32)) / 1_000).unwrap_or(1_000)
}

/// The pass state the GUI's restart button acts on: everything a fresh pass
/// resets, and nothing it keeps (the card, the cached cell count, the chunk
/// ticket and the lifetime FE totals stay with the block entity).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GuiState {
    /// How far the current pass has got.
    pub progress: Progress,
    /// Whether the pass finished.
    pub done: bool,
    /// Where and why it stopped.
    pub refusal: Option<Refusal>,
    /// Where the walk looks next.
    pub cursor: Option<[i32; 3]>,
}

/// The jar's `restartScan` for the GUI button: the pass starts over at the top
/// of the low corner with empty counters, so a finished or refused Builder
/// runs its card again.
pub fn gui_restart(_state: GuiState) -> GuiState {
    GuiState::default()
}

// --- the in-world hilight overlay boxes (slice 15, 0.2.15) -----------------
//
// The jar's `updateHilight` / advancing `BuilderRenderer` draw boxes in the
// world around the cells a pass is working on. This package has no jar
// renderer, so it draws one world-space wireframe box per acted cell through
// the SDK's stamped world-geometry hook (`render_level_stage` +
// `WorldDrawContext::lines`), above the Builder under the crosshair. The count
// is the same saved progress `/status` and the slice-14 HUD print: the boxes
// are a world-space view of that number, not a second source of truth.

/// The declared hilight colour: opaque cyan. The arena's stone/void scene and
/// the HUD's magenta bar carry none of it, so every cyan pixel in a captured
/// frame belongs to a hilight box.
pub const HILIGHT_ARGB: u32 = 0xFF00_FFFF;
/// At most this many boxes are drawn (a card holds up to 50,000,000 cells).
pub const HILIGHT_MAX_BOXES: usize = HUD_MAX_SEGMENTS;
/// Boxes per row of the grid above the Builder.
pub const HILIGHT_COLS: usize = 8;
/// World-space distance between neighbouring box centres, in blocks. A tight
/// grid keeps all 64 boxes on screen for a player standing at the machine, so
/// the submitted area grows exactly linearly with the acted-cell count.
pub const HILIGHT_STEP: f64 = 0.3;
/// Half-width of one box's square, in blocks.
pub const HILIGHT_HALF: f64 = 0.12;
/// How far above the crosshair Builder's lower corner the grid starts, in
/// blocks. One block puts the first row at the machine's own level, where a
/// player aiming at the Builder can see it.
pub const HILIGHT_LIFT: f64 = 0.5;

/// How many boxes to submit: one per acted cell, capped at the budget and
/// never more than the box itself holds.
pub fn hilight_box_count(cells: u64, placed: u64) -> usize {
    if cells == 0 {
        0
    } else {
        (placed.min(cells) as usize).min(HILIGHT_MAX_BOXES)
    }
}

/// The four edges (as eight endpoints, two per edge) of box `index`'s flat
/// square, in world space, floating above the Builder at `anchor`. Boxes sit
/// in rows of [`HILIGHT_COLS`] and never overlap, so the submitted area grows
/// linearly with the number of boxes and the pixel count can be compared with
/// the `/status` readout. All coordinates are finite and camera-independent.
pub fn hilight_box_edges(index: usize, anchor: [f64; 3]) -> [[f64; 3]; 8] {
    let col = (index % HILIGHT_COLS) as f64;
    let row = (index / HILIGHT_COLS) as f64;
    let cx = anchor[0] + 0.5 + (col - (HILIGHT_COLS as f64 - 1.0) / 2.0) * HILIGHT_STEP;
    let cy = anchor[1] + HILIGHT_LIFT - row * HILIGHT_STEP;
    let cz = anchor[2] + 0.5;
    let h = HILIGHT_HALF;
    let top_left = [cx - h, cy + h, cz];
    let bottom_left = [cx - h, cy - h, cz];
    let bottom_right = [cx + h, cy - h, cz];
    let top_right = [cx + h, cy + h, cz];
    [
        top_left,
        bottom_left,
        bottom_left,
        bottom_right,
        bottom_right,
        top_right,
        top_right,
        top_left,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Builder at the origin, so a cell reads as its own coordinates.
    const AT: [i32; 3] = [0, 0, 0];

    fn card(shape: Shape, solid: bool, dim: [i32; 3]) -> Card {
        Card {
            shape,
            solid,
            dimension: dim,
            offset: [0, 0, 0],
            modifier: Modifier::default(),
            kind: CardKind::Shape,
            voiding: Voiding::empty(),
            tag_matching: false,
        }
    }

    fn count(shape: Shape, solid: bool, dim: [i32; 3]) -> u64 {
        card(shape, solid, dim).count(u64::MAX).0
    }

    // --- the shapes' exact cell counts ------------------------------------

    /// The tick's walk, exactly as `support::tick` drives it: at most `BLOCKS_PER_TICK` placements
    /// and `LOOKUPS_PER_TICK` cells a tick, one tick at a time, with a fake world that holds the
    /// scenario's own blocks (the Builder, the chest above it, the pedestal) and everything an
    /// earlier pass built. Returns (cells visited in shape, placed, ticks).
    fn walk_pass(
        origin: [i32; 3],
        card: Card,
        occupied: &mut std::collections::BTreeSet<[i32; 3]>,
        ticks: u32,
    ) -> (u64, u64, u32) {
        let mut scan = Scan::start(origin, card);
        let mut visited = 0u64;
        let mut placed = 0u64;
        let mut used = 0u32;
        for _ in 0..ticks {
            used += 1;
            let mut this_tick = 0u32;
            let mut steps = 0u32;
            while this_tick < BLOCKS_PER_TICK && steps < LOOKUPS_PER_TICK {
                let Some(cursor) = scan.cursor else { break };
                steps += 1;
                if card.contains(origin, cursor) {
                    visited += 1;
                    if !occupied.contains(&cursor) {
                        occupied.insert(cursor);
                        placed += 1;
                        this_tick += 1;
                    }
                }
                if !scan.advance() {
                    return (visited, placed, used);
                }
            }
        }
        (visited, placed, used)
    }

    #[test]
    fn a_second_pass_over_a_hollow_box_visits_and_builds_every_cell() {
        // The harness's sequence: a solid 3x3x3 pass on a Builder that has a chest above it and a
        // pedestal under the box's corner, then a hollow 5x5x5 pass on the same Builder. Every cell
        // of the shell must be visited once and built: a walk that under-visits shows up here as
        // fewer placed cells than the shape holds.
        let at = [0, 0, 0];
        let mut occupied: std::collections::BTreeSet<[i32; 3]> = std::collections::BTreeSet::new();
        occupied.insert(at); // the Builder itself
        occupied.insert([0, 1, 0]); // the chest above it
        occupied.insert([0, 0, -1]); // the pedestal under the box's corner

        let solid = Card {
            shape: Shape::Box,
            solid: true,
            dimension: [3, 3, 3],
            ..Card::default()
        };
        let (visited, placed, _) = walk_pass(at, solid, &mut occupied, 200);
        assert_eq!(visited, 27, "every cell of a solid 3x3x3 box");
        assert_eq!(
            placed, 24,
            "the Builder, the chest above it and the pedestal cannot take a block"
        );

        let hollow = Card {
            shape: Shape::Box,
            solid: false,
            dimension: [5, 5, 5],
            ..Card::default()
        };
        let (visited, placed, ticks) = walk_pass(at, hollow, &mut occupied, 400);
        assert_eq!(visited, 98, "every shell cell is looked at exactly once");
        assert_eq!(
            placed, 98,
            "and every shell cell is built (none of them is the chest, the Builder or the pedestal)"
        );
        assert!(ticks < 400, "the pass finishes inside its ticks");
    }

    #[test]
    fn a_box_holds_exactly_its_dimensions() {
        assert_eq!(count(Shape::Box, true, [3, 3, 3]), 27);
        assert_eq!(count(Shape::Box, true, [5, 5, 5]), 125);
        assert_eq!(count(Shape::Box, true, [1, 1, 1]), 1);
        let box3 = card(Shape::Box, true, [3, 3, 3]);
        assert_eq!(box3.min_corner(AT), [-1, -1, -1]);
        assert_eq!(box3.max_corner(AT), [2, 2, 2]);
        assert!(box3.contains(AT, [-1, -1, -1]));
        assert!(!box3.contains(AT, [2, 2, 2]));
    }

    #[test]
    fn a_hollow_box_is_its_shell() {
        assert_eq!(count(Shape::Box, false, [3, 3, 3]), 26);
        assert_eq!(count(Shape::Box, false, [5, 5, 5]), 98);
        let hollow = card(Shape::Box, false, [3, 3, 3]);
        assert!(hollow.contains(AT, [-1, -1, -1]), "a corner is shell");
        assert!(
            !hollow.contains(AT, [0, 0, 0]),
            "the middle of a 3×3×3 box is not"
        );
    }

    #[test]
    fn the_sphere_is_eighty_one_cells_at_five() {
        assert_eq!(count(Shape::Sphere, true, [5, 5, 5]), 81);
        // A sphere is never a full cube: at 3 the ellipse test keeps only the
        // centre, the six face neighbours and the twelve edges (19), not 27.
        assert_eq!(count(Shape::Sphere, true, [3, 3, 3]), 19);
    }

    #[test]
    fn the_domes_are_the_spheres_halves() {
        assert_eq!(count(Shape::TopDome, true, [5, 5, 5]), 51);
        assert_eq!(count(Shape::BottomDome, true, [5, 5, 5]), 51);
        let top = card(Shape::TopDome, true, [5, 5, 5]);
        assert!(top.contains(AT, [0, 2, 0]));
        assert!(!top.contains(AT, [0, -2, 0]));
    }

    #[test]
    fn the_cylinder_ignores_its_height_and_the_capped_one_clips_it() {
        assert_eq!(count(Shape::Cylinder, true, [5, 5, 5]), 105);
        assert_eq!(count(Shape::CappedCylinder, true, [5, 5, 5]), 105);
        assert_eq!(count(Shape::Cone, true, [5, 5, 5]), 21);
        assert_eq!(count(Shape::Prism, true, [5, 5, 5]), 35);
        assert_eq!(count(Shape::Torus, true, [5, 5, 5]), 19);
    }

    #[test]
    fn hollow_cylinders_keep_the_jars_heightless_border_test() {
        // `isBorder` asks `isInside` of the six neighbours, and the cylinder's
        // `isInside` ignores y, so the vertical neighbours always read as
        // inside: a hollow cylinder has no cap at all, only its rim, whatever
        // its height.
        assert_eq!(count(Shape::Cylinder, false, [5, 1, 5]), 12);
        assert_eq!(count(Shape::Cylinder, false, [5, 3, 5]), 36);
        // The capped cylinder's `isInside` does look at y, so it does cap.
        assert_eq!(count(Shape::CappedCylinder, false, [5, 1, 5]), 21);
    }

    #[test]
    fn the_sphere_mirrors_on_every_axis() {
        let sphere = card(Shape::Sphere, true, [7, 7, 7]);
        let (cells, _) = sphere.cells(AT, u64::MAX);
        assert!(cells.len() > 100, "a 7×7×7 sphere is not tiny");
        for [x, y, z] in cells {
            for mirror in [[-x, y, z], [x, -y, z], [x, y, -z]] {
                assert!(
                    sphere.contains(AT, mirror),
                    "sphere loses {mirror:?} while holding {}, {y}, {z}",
                    x
                );
            }
        }
    }

    #[test]
    fn the_heart_keeps_the_jars_uneven_formula() {
        // The heart's three constants (`+ .1`, `+ .2`, `+ .1`) push its surface
        // off-centre, so it mirrors on no axis; a port that dropped one would
        // gain a mirror here.
        let heart = card(Shape::Heart, true, [9, 9, 9]);
        let (cells, _) = heart.cells(AT, u64::MAX);
        assert_eq!(cells.len(), 247);
        let broken = |mirror: fn([i32; 3]) -> [i32; 3]| {
            cells
                .iter()
                .filter(|pos| !heart.contains(AT, mirror(**pos)))
                .count()
        };
        assert!(broken(|[x, y, z]| [-x, y, z]) > 0, "x is nudged by +.1");
        assert!(broken(|[x, y, z]| [x, -y, z]) > 0, "y is nudged by +.2");
        assert!(broken(|[x, y, z]| [x, y, -z]) > 0, "z is nudged by +.1");
    }

    #[test]
    fn cells_come_in_the_jars_x_z_y_order() {
        let (cells, _) = card(Shape::Box, true, [2, 2, 2]).cells(AT, u64::MAX);
        assert_eq!(cells.len(), 8);
        assert_eq!(cells[0], [-1, -1, -1]);
        assert_eq!(cells[1], [-1, 0, -1], "y varies fastest, as composeFormula");
        assert_eq!(cells[2], [-1, -1, 0], "then z");
        assert_eq!(cells[4], [0, -1, -1], "then x");
    }

    // --- the offset, the clamps and the caps -------------------------------

    #[test]
    fn the_offset_moves_the_shape_and_not_the_builder() {
        let moved = Card {
            offset: [10, 0, 0],
            ..card(Shape::Box, true, [3, 3, 3])
        };
        assert_eq!(moved.min_corner(AT), [9, -1, -1]);
        let (cells, _) = moved.cells(AT, u64::MAX);
        assert!(cells.iter().all(|pos| (9..12).contains(&pos[0])));
        assert_eq!(cells.len(), 27);
    }

    #[test]
    fn an_offset_leaving_the_world_places_nothing() {
        let below = Card {
            offset: [0, -200, 0],
            ..card(Shape::Box, true, [3, 3, 3])
        };
        let (cells, _) = below.cells([0, 100, 0], u64::MAX);
        assert_eq!(cells.len(), 27);
        assert!(
            clip_to_height(&cells, -64, 320).is_empty(),
            "every cell is under the world"
        );
        assert!(!in_height(cells[0], -64, 320));
        // A shape half in and half out keeps only what the world holds.
        let straddling = Card {
            offset: [0, -4, 0],
            ..card(Shape::Box, true, [5, 5, 5])
        };
        let (cells, _) = straddling.cells([0, -62, 0], u64::MAX);
        let kept = clip_to_height(&cells, -64, 320);
        assert_eq!(cells.len(), 125);
        assert!(kept.len() < cells.len());
        assert!(kept.iter().all(|pos| pos[1] >= -64));
    }

    #[test]
    fn every_card_is_clamped_to_the_jars_numbers() {
        let huge = Card {
            dimension: [1000, 4, 4],
            offset: [900, -900, 0],
            ..card(Shape::Box, true, [1, 1, 1])
        }
        .clamped();
        assert_eq!(huge.dimension, [512, 4, 4]);
        assert_eq!(huge.offset, [260, -260, 0]);
        assert_eq!(MAX_DIMENSION, 512);
        assert_eq!(MAX_OFFSET, 260);
    }

    #[test]
    fn a_card_past_the_limit_is_refused_with_the_jars_numbers() {
        let too_big = Card {
            dimension: [1000, 1000, 1000],
            ..card(Shape::Box, true, [1, 1, 1])
        };
        let error = too_big.validate().expect_err("512³ is past 50M");
        assert_eq!(
            error,
            CardError::TooLarge {
                cells: 134_217_728,
                limit: 50_000_000
            }
        );
        assert_eq!(MAX_CARD_CELLS, 50_000_000);
        assert_eq!(
            error.to_string(),
            "shape of 134217728 cells past the 50000000-cell card limit"
        );
        assert!(card(Shape::Box, true, [100, 100, 100]).validate().is_ok());
        assert!(
            card(Shape::Box, true, [400, 400, 400]).validate().is_err(),
            "64M cells is past the card limit"
        );
    }

    #[test]
    fn a_pass_keeps_at_most_the_space_chambers_cell_cap() {
        let big = card(Shape::Box, true, [200, 200, 200]);
        assert_eq!(big.box_cells(), 8_000_000);
        let (kept, truncated) = big.count(MAX_PASS_CELLS);
        assert_eq!(kept, MAX_PASS_CELLS);
        assert!(truncated);
        assert_eq!(MAX_PASS_CELLS, 128 * 128 * 128);
        let (cells, truncated) = big.cells(AT, 10);
        assert_eq!(cells.len(), 10);
        assert!(truncated);
    }

    // --- the card's parsing ------------------------------------------------

    #[test]
    fn a_card_parses_the_jars_shape_names() {
        assert_eq!(Shape::parse("box"), Some(Shape::Box));
        assert_eq!(Shape::parse("SHAPE_BOX"), Some(Shape::Box));
        assert_eq!(Shape::parse("Box"), Some(Shape::Box));
        assert_eq!(Shape::parse("top dome"), Some(Shape::TopDome));
        assert_eq!(Shape::parse("SHAPE_TOPDOME"), Some(Shape::TopDome));
        assert_eq!(Shape::parse("cappedcylinder"), Some(Shape::CappedCylinder));
        assert_eq!(
            Shape::parse("SHAPE_CAPPEDCYLINDER"),
            Some(Shape::CappedCylinder)
        );
        assert_eq!(Shape::parse("sphere"), Some(Shape::Sphere));
        assert_eq!(Shape::parse("heart"), Some(Shape::Heart));
        assert_eq!(Shape::parse("nonsense"), None);
        assert_eq!(
            Shape::parse("SHAPE_COMPOSITION"),
            Some(Shape::Composition),
            "carried from 0.2.13"
        );
        assert_eq!(
            Shape::parse("SHAPE_SCAN"),
            Some(Shape::Scan),
            "carried from 0.2.13"
        );
        assert_eq!(Shape::Box.id(), "SHAPE_BOX");
        assert_eq!(Shape::Box.description(), "Box");
        assert_eq!(Rotation::parse("0"), Some(Rotation::None));
        assert_eq!(Rotation::parse("y"), Some(Rotation::Y));
        assert_eq!(Rotation::parse("Q"), None);
        assert_eq!(Rotation::Y.transform_dimension([7, 3, 5]), [5, 3, 7]);
    }

    // --- the walk ----------------------------------------------------------

    #[test]
    fn the_walk_steps_x_then_z_then_down() {
        let min = [0, 0, 0];
        let max = [3, 3, 3];
        // x first.
        assert_eq!(next_cursor([0, 2, 0], min, max), Some([1, 2, 0]));
        // The row done: z first, x back to the box's own low corner.
        assert_eq!(next_cursor([2, 2, 0], min, max), Some([0, 2, 1]));
        // The layer done: down, x and z back to the low corner.
        assert_eq!(next_cursor([2, 2, 2], min, max), Some([0, 1, 0]));
        // The box done: the pass is over.
        assert_eq!(next_cursor([2, 0, 2], min, max), None);
    }

    #[test]
    fn the_walk_looks_at_every_cell_of_a_straddling_box() {
        // The default 5×5×5 box for a Builder on a chunk boundary: the jar's
        // chunk-snapping walk reaches only 50 of these 125 cells, on every
        // pass (notes.md, the defect this walk fixes).
        let card = card(Shape::Box, true, [5, 5, 5]);
        let mut scan = Scan::start(AT, card);
        let mut seen = Vec::new();
        loop {
            seen.push(scan.cursor.expect("a running scan has a cursor"));
            if !scan.advance() {
                break;
            }
        }
        let (cells, _) = card.cells(AT, u64::MAX);
        seen.retain(|pos| card.contains(AT, *pos));
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(cells.len(), 125);
        assert_eq!(seen.len(), 125, "every cell is looked at in one pass");
        for cell in &cells {
            assert!(seen.contains(cell), "{cell:?} is never looked at");
        }
        let start = Scan::start(AT, card);
        assert_eq!(scan.cursor, start.cursor, "the pass restarts at the top");
    }

    #[test]
    fn a_scan_starts_on_the_top_cell_of_the_low_corner() {
        let scan = Scan::start([10, 64, 10], card(Shape::Box, true, [3, 3, 3]));
        assert_eq!(scan.min, [9, 63, 9]);
        assert_eq!(scan.max, [12, 66, 12]);
        assert_eq!(scan.cursor, Some([9, 65, 9]));
    }

    #[test]
    fn a_resumed_cursor_outside_the_box_starts_the_pass_again() {
        let card = card(Shape::Box, true, [3, 3, 3]);
        let inside = Scan::resume(AT, card, Some([0, 0, 0]));
        assert_eq!(inside.cursor, Some([0, 0, 0]));
        let outside = Scan::resume(AT, card, Some([40, 40, 40]));
        assert_eq!(outside.cursor, Scan::start(AT, card).cursor);
        let lower = Scan::resume(AT, card, Some([0, -40, 0]));
        assert_eq!(lower.cursor, Scan::start(AT, card).cursor);
    }

    #[test]
    fn a_scan_is_clipped_to_the_worlds_build_height() {
        // Under the world: nothing left to build.
        let mut under = Scan::start([0, -70, 0], card(Shape::Box, true, [5, 5, 5]));
        assert_eq!(under.min[1], -72);
        assert!(!under.clamp_y(-64, 320));
        // Half under: only the part the world holds is walked.
        let mut half = Scan::start([0, -64, 0], card(Shape::Box, true, [5, 5, 5]));
        assert!(half.clamp_y(-64, 320));
        assert_eq!(half.min, [-2, -64, -2]);
        assert_eq!(half.max, [3, -61, 3]);
        let mut seen = Vec::new();
        loop {
            seen.push(half.cursor.expect("a running scan has a cursor"));
            if !half.advance() {
                break;
            }
        }
        seen.retain(|pos| card(Shape::Box, true, [5, 5, 5]).contains([0, -64, 0], *pos));
        assert!(!seen.is_empty());
        assert!(seen.iter().all(|pos| pos[1] >= -64), "{seen:?}");
    }

    // --- the turn and the mirror -------------------------------------------

    #[test]
    fn the_mirror_turns_the_cone_up_side_down() {
        let cone = card(Shape::Cone, true, [5, 5, 5]);
        let flipped = Card {
            modifier: Modifier {
                rotation: Rotation::None,
                flip_y: true,
            },
            ..cone
        };
        assert!(
            cone.contains(AT, [1, -2, 0]),
            "the cone's base is three wide"
        );
        assert!(
            !flipped.contains(AT, [1, -2, 0]),
            "the mirror puts the wide end at the top"
        );
        assert_eq!(flipped.count(u64::MAX).0, cone.count(u64::MAX).0);
    }

    #[test]
    fn a_turn_keeps_a_box_and_turns_a_heart() {
        // `FormulaComposition` clips to the *turned* bounds; a box fills its
        // turned box (5 × 3 × 7), so turning it changes nothing.
        let turned = Card {
            modifier: Modifier {
                rotation: Rotation::Y,
                flip_y: false,
            },
            ..card(Shape::Box, true, [7, 3, 5])
        };
        assert_eq!(turned.min_corner(AT), [-2, -1, -3]);
        assert_eq!(turned.max_corner(AT), [3, 2, 4]);
        assert_eq!(turned.count(u64::MAX).0, 105);
        assert!(!turned.contains(AT, [-3, 0, 0]), "outside the turned box");
        // A shape that is not symmetric does change under the turn.
        let heart = card(Shape::Heart, true, [9, 9, 9]);
        let spun = Card {
            modifier: Modifier {
                rotation: Rotation::X,
                flip_y: false,
            },
            ..heart
        };
        let (plain, _) = heart.cells(AT, u64::MAX);
        let (rotated, _) = spun.cells(AT, u64::MAX);
        assert!(!plain.is_empty() && !rotated.is_empty());
        assert_ne!(plain, rotated, "a turn must turn an uneven shape");
        assert!(rotated.iter().all(|pos| {
            (0..3).all(|axis| {
                pos[axis] >= spun.min_corner(AT)[axis] && pos[axis] < spun.max_corner(AT)[axis]
            })
        }));
    }

    // --- the readout -------------------------------------------------------

    #[test]
    fn the_status_line_is_byte_stable() {
        let at = [10, 64, 10];
        assert_eq!(
            status_line(&Status {
                at,
                card: None,
                refused_card: None,
                progress: Progress::default(),
                refusal: None,
                complete: false,
                cells: None,
                replace: String::new(),
            }),
            "Builder at 10 64 10: no shape card"
        );
        let sphere = Card {
            shape: Shape::Sphere,
            ..Card::default()
        };
        assert_eq!(
            status_line(&Status {
                at,
                card: Some(sphere),
                refused_card: None,
                progress: Progress::default(),
                refusal: None,
                complete: false,
                cells: None,
                replace: String::new(),
            }),
            "Builder at 10 64 10: Sphere (Solid) 5x5x5 offset 0 0 0, 81 cells, not started"
        );
        assert_eq!(
            status_line(&Status {
                at,
                card: Some(sphere),
                refused_card: None,
                progress: Progress {
                    placed: 12,
                    skipped: 40,
                    voided: 0,
                },
                refusal: None,
                complete: false,
                cells: None,
                replace: String::new(),
            }),
            "Builder at 10 64 10: Sphere (Solid) 5x5x5 offset 0 0 0, 81 cells, 12 placed, 40 skipped"
        );
        assert_eq!(
            status_line(&Status {
                at,
                card: Some(sphere),
                refused_card: None,
                progress: Progress {
                    placed: 81,
                    skipped: 0,
                    voided: 0,
                },
                refusal: None,
                complete: true,
                cells: None,
                replace: String::new(),
            }),
            "Builder at 10 64 10: Sphere (Solid) 5x5x5 offset 0 0 0, 81 cells, 81 placed, scan complete"
        );
        assert_eq!(
            status_line(&Status {
                at,
                card: Some(sphere),
                refused_card: None,
                progress: Progress {
                    placed: 12,
                    skipped: 3,
                    voided: 0,
                },
                refusal: Some(Refusal {
                    at: [10, 68, 10],
                    reason: RefusalReason::NoMaterial,
                }),
                complete: false,
                cells: None,
                replace: String::new(),
            }),
            "Builder at 10 64 10: Sphere (Solid) 5x5x5 offset 0 0 0, 81 cells, 12 placed, \
             refused at 10 68 10: no block to place (put one above or below the builder)"
        );
        assert_eq!(
            status_line(&Status {
                at,
                card: None,
                refused_card: Some(CardError::TooLarge {
                    cells: 134_217_728,
                    limit: MAX_CARD_CELLS,
                }),
                progress: Progress::default(),
                refusal: None,
                complete: false,
                cells: None,
                replace: String::new(),
            }),
            "Builder at 10 64 10: card refused, shape of 134217728 cells past the 50000000-cell card limit"
        );
    }

    #[test]
    fn a_status_count_is_bounded_on_a_huge_sparse_shape() {
        // A 499x499x499 sphere is sparse enough that a shell of candidates is mostly outside the
        // shape. Counting all of them is ~124 million `contains` calls on the server thread, which
        // is what the review measured; the readout now stops after STATUS_CANDIDATES candidates.
        let sphere = card(Shape::Sphere, true, [499, 499, 499]);
        let (shown, more) = sphere.count_within(MAX_PASS_CELLS, STATUS_CANDIDATES);
        assert!(more, "the answer says the shape holds more");
        assert!(shown <= STATUS_CANDIDATES, "it counted {shown} cells");
        let small = card(Shape::Sphere, true, [199, 199, 199]);
        let (whole, _) = small.count(MAX_PASS_CELLS);
        let (small_shown, small_more) = small.count_within(MAX_PASS_CELLS, STATUS_CANDIDATES);
        assert!(
            small_more || small_shown <= whole,
            "never more than the whole shape"
        );
        // The work bound is what stops it: with a slightly larger budget the same shape counts
        // more cells, so the number is the budget's, not a constant.
        let (bigger, _) = sphere.count_within(MAX_PASS_CELLS, STATUS_CANDIDATES * 2);
        assert!(
            bigger > shown,
            "a bigger budget counts more: {bigger} vs {shown}"
        );
        // A box answers from its dimensions, exactly, and never inspects a cell: with no work
        // budget at all it still answers.
        let boxed = card(Shape::Box, true, [300, 300, 300]);
        let (cells, more) = boxed.count_within(MAX_PASS_CELLS, 0);
        assert_eq!(cells, MAX_PASS_CELLS);
        assert!(more);
    }

    #[test]
    fn the_readout_prints_the_count_it_was_given() {
        // A cached count (the pass computed it once) is printed as it stands, so a repeated
        // readout never re-walks the shape.
        let sphere = Card {
            shape: Shape::Sphere,
            ..Card::default()
        };
        let with_cache = |cells: u64, more: bool| {
            status_line(&Status {
                at: [10, 64, 10],
                card: Some(sphere),
                refused_card: None,
                progress: Progress::default(),
                refusal: None,
                complete: false,
                cells: Some(CellCount { cells, more }),
                replace: String::new(),
            })
        };
        assert_eq!(
            with_cache(81, false),
            "Builder at 10 64 10: Sphere (Solid) 5x5x5 offset 0 0 0, 81 cells, not started"
        );
        assert_eq!(
            with_cache(1000, true),
            "Builder at 10 64 10: Sphere (Solid) 5x5x5 offset 0 0 0, 1000 cells (first 1000 cells), \
             not started"
        );
    }

    #[test]
    fn a_protected_cell_has_words_a_player_reads() {
        assert_eq!(
            RefusalReason::Protected.text(),
            "protected (outside the world border)"
        );
    }

    #[test]
    fn the_refusal_reasons_are_the_words_a_player_reads() {
        assert_eq!(
            RefusalReason::NoMaterial.text(),
            "no block to place (put one above or below the builder)"
        );
        assert_eq!(
            RefusalReason::OutOfWorld.text(),
            "outside the world's build height"
        );
        assert_eq!(BLOCKS_PER_TICK, 8);
        assert_eq!(LOOKUPS_PER_TICK, 800);
    }

    #[test]
    fn a_truncated_shape_says_so_in_the_readout() {
        let big = Card {
            dimension: [300, 300, 300],
            ..Card::default()
        };
        assert_eq!(
            status_line(&Status {
                at: [0, 64, 0],
                card: Some(big),
                refused_card: None,
                progress: Progress::default(),
                refusal: None,
                complete: false,
                cells: None,
                replace: String::new(),
            }),
            "Builder at 0 64 0: Box (Solid) 300x300x300 offset 0 0 0, 2097152 cells \
             (first 2097152 cells), not started"
        );
    }

    // --- the quarry card type ----------------------------------------------

    /// The six `ShapeCardType.CARD_QUARRY*` constants and their four fields.
    const QUARRY_TYPES: [(&str, Quarry); 6] = [
        (
            "quarry",
            Quarry {
                silk: false,
                fortune: false,
                clearing: false,
                voids: false,
            },
        ),
        (
            "quarry_silk",
            Quarry {
                silk: true,
                fortune: false,
                clearing: false,
                voids: false,
            },
        ),
        (
            "quarry_fortune",
            Quarry {
                silk: false,
                fortune: true,
                clearing: false,
                voids: false,
            },
        ),
        (
            "quarry_clear",
            Quarry {
                silk: false,
                fortune: false,
                clearing: true,
                voids: false,
            },
        ),
        (
            "quarry_clear_silk",
            Quarry {
                silk: true,
                fortune: false,
                clearing: true,
                voids: false,
            },
        ),
        (
            "quarry_clear_fortune",
            Quarry {
                silk: false,
                fortune: true,
                clearing: true,
                voids: false,
            },
        ),
    ];

    #[test]
    fn the_quarry_card_types_are_the_jars_six_constants() {
        assert_eq!(QUARRY_TYPES.len(), 6);
        for (suffix, quarry) in QUARRY_TYPES {
            assert_eq!(quarry.suffix(), suffix, "{quarry:?} writes its suffix");
            assert_eq!(Quarry::parse(suffix), Some(quarry), "{suffix} reads back");
            assert_eq!(
                CardKind::parse(suffix),
                Some(CardKind::Quarry(quarry)),
                "{suffix} is a card type"
            );
            assert_eq!(CardKind::Quarry(quarry).suffix(), suffix);
        }
        assert_eq!(
            Quarry::parse("shape_card_quarry_silk"),
            Some(QUARRY_TYPES[1].1),
            "the jar's item id reads too"
        );
        assert_eq!(Quarry::parse("quarry_nonsense"), None);
        // The words the hudd log prints (`hudLogEntry`), and the clearing line.
        assert_eq!(QUARRY_TYPES[0].1.description(), "Normal quarry");
        assert_eq!(QUARRY_TYPES[1].1.description(), "Silktouch quarry");
        assert_eq!(QUARRY_TYPES[2].1.description(), "Fortune quarry");
        assert_eq!(QUARRY_TYPES[3].1.description(), "Normal quarry");
        // A quarry is a card TYPE, not a shape: the jar has no quarry shape.
        assert_eq!(Shape::parse("quarry"), None);
        assert_eq!(CardKind::parse("shape"), Some(CardKind::Shape));
        assert_eq!(CardKind::Shape.suffix(), "shape");
        assert_eq!(CardKind::default(), CardKind::Shape);
        assert_eq!(Card::default().kind, CardKind::Shape, "a bare card builds");
    }

    #[test]
    fn a_quarry_leaves_what_it_must_not_break() {
        let normal = QUARRY_TYPES[0].1;
        let clear = QUARRY_TYPES[3].1;
        let facts = |near_builder, air, destroy_speed, is_replacement, voided| CellFacts {
            near_builder,
            air,
            destroy_speed,
            is_replacement,
            voided,
            filter_passes: true,
            protected: false,
        };
        // The jar's order: the Builder's own 3x3x3, then air, then an unbreakable block,
        // then the replacement block (a non-clearing card only), then the void list.
        assert_eq!(
            quarry_step(normal, facts(true, false, 2.0, false, false)),
            QuarryStep::Skip(SkipReason::NearBuilder)
        );
        assert_eq!(
            quarry_step(normal, facts(false, true, 0.0, false, false)),
            QuarryStep::Skip(SkipReason::Empty)
        );
        assert_eq!(
            quarry_step(normal, facts(false, false, -1.0, false, true)),
            QuarryStep::Skip(SkipReason::Unbreakable),
            "a block that cannot be destroyed is skipped even when it is on the void list"
        );
        assert_eq!(
            quarry_step(normal, facts(false, false, 2.0, true, false)),
            QuarryStep::Skip(SkipReason::Replacement),
            "the quarry does not re-quarry its own replacement"
        );
        assert_eq!(
            quarry_step(clear, facts(false, false, 2.0, true, false)),
            QuarryStep::Harvest,
            "a clearing card takes the replacement block too"
        );
        assert_eq!(
            quarry_step(normal, facts(false, false, 2.0, false, true)),
            QuarryStep::Void
        );
        assert_eq!(
            quarry_step(clear, facts(false, false, 2.0, false, true)),
            QuarryStep::Void
        );
        assert_eq!(
            quarry_step(normal, facts(false, false, 0.6, false, false)),
            QuarryStep::Harvest
        );
        // Silk and fortune change the drops, never the decision.
        for (_, quarry) in QUARRY_TYPES {
            assert_eq!(
                quarry_step(quarry, facts(false, false, 1.5, false, false)),
                QuarryStep::Harvest,
                "{quarry:?}"
            );
        }
    }

    #[test]
    fn a_quarry_cell_the_filter_denies_is_skipped_before_any_drop() {
        let normal = QUARRY_TYPES[0].1;
        let facts = |filter_passes| CellFacts {
            near_builder: false,
            air: false,
            destroy_speed: 2.0,
            is_replacement: false,
            voided: false,
            filter_passes,
            protected: false,
        };
        // `commonQuarryBlock` tests `filterCache` on the clone stack after its own early
        // guards (bytecode 298..351); a rejected block is `skip(data)` — it stays in place
        // and no drops are rolled. An accepted one harvests as before.
        assert_eq!(
            quarry_step(normal, facts(false)),
            QuarryStep::Skip(SkipReason::Filtered)
        );
        assert_eq!(quarry_step(normal, facts(true)), QuarryStep::Harvest);
        // The Builder's own box is checked before the filter.
        assert_eq!(
            quarry_step(
                normal,
                CellFacts {
                    near_builder: true,
                    ..facts(false)
                }
            ),
            QuarryStep::Skip(SkipReason::NearBuilder)
        );
    }

    #[test]
    fn the_quarry_filter_runs_before_the_void_path_and_the_drops() {
        let normal = QUARRY_TYPES[0].1;
        let facts = CellFacts {
            near_builder: false,
            air: false,
            destroy_speed: 2.0,
            is_replacement: false,
            voided: true,
            filter_passes: false,
            protected: false,
        };
        // Bytecode order: filterCache.test at 298..351, cachedVoidableBlocks at 385, then the
        // drop roll. A denied block is skipped — never voided, and never handing out drops.
        assert_eq!(
            quarry_step(normal, facts),
            QuarryStep::Skip(SkipReason::Filtered)
        );
        assert_eq!(
            quarry_step(
                normal,
                CellFacts {
                    filter_passes: true,
                    ..facts
                }
            ),
            QuarryStep::Void,
            "the void list still applies once the filter accepts the block"
        );
    }

    #[test]
    fn a_protected_cell_is_skipped_before_any_drop_or_write() {
        let normal = QUARRY_TYPES[0].1;
        let base = CellFacts {
            near_builder: false,
            air: false,
            destroy_speed: 2.0,
            is_replacement: false,
            voided: false,
            filter_passes: true,
            protected: true,
        };
        // A protected cell (outside the world border, or outside the world's bounds: the
        // pin's `cell_protected` predicate) is inert for every card type: no drop is rolled
        // and no block is written, whoever asks.
        for quarry in [normal, Quarry::VOID] {
            assert_eq!(
                quarry_step(quarry, base),
                QuarryStep::Skip(SkipReason::Protected),
                "{quarry:?} over a protected cell"
            );
        }
        // Protection wins over the void list and over a filter rejection too, so a protected
        // cell is never charged the filter skip price either.
        assert_eq!(
            quarry_step(
                normal,
                CellFacts {
                    voided: true,
                    filter_passes: false,
                    ..base
                }
            ),
            QuarryStep::Skip(SkipReason::Protected)
        );
        // Unprotected, the same cell harvests as before.
        assert_eq!(
            quarry_step(
                normal,
                CellFacts {
                    protected: false,
                    ..base
                }
            ),
            QuarryStep::Harvest
        );
    }

    #[test]
    fn every_quarry_skip_is_inert_for_the_void_card_too() {
        // The void card shares the quarry's write path, so every `Skip` reason must stay a
        // skip for it as well: a void card over bedrock, its own replacement or its own
        // Builder's box writes nothing and collects nothing — it does not void the cell.
        let base = CellFacts {
            near_builder: false,
            air: false,
            destroy_speed: 2.0,
            is_replacement: false,
            voided: false,
            filter_passes: true,
            protected: false,
        };
        for (facts, want) in [
            (
                CellFacts {
                    near_builder: true,
                    ..base
                },
                QuarryStep::Skip(SkipReason::NearBuilder),
            ),
            (
                CellFacts { air: true, ..base },
                QuarryStep::Skip(SkipReason::Empty),
            ),
            (
                CellFacts {
                    destroy_speed: -1.0,
                    ..base
                },
                QuarryStep::Skip(SkipReason::Unbreakable),
            ),
            (
                CellFacts {
                    is_replacement: true,
                    ..base
                },
                QuarryStep::Skip(SkipReason::Replacement),
            ),
            (
                CellFacts {
                    filter_passes: false,
                    ..base
                },
                QuarryStep::Skip(SkipReason::Filtered),
            ),
            (
                CellFacts {
                    protected: true,
                    ..base
                },
                QuarryStep::Skip(SkipReason::Protected),
            ),
        ] {
            assert_eq!(quarry_step(Quarry::VOID, facts), want, "{facts:?}");
        }
        // And a breakable, unprotected cell still voids.
        assert_eq!(quarry_step(Quarry::VOID, base), QuarryStep::Void);
    }

    #[test]
    fn only_an_operator_may_set_the_replacement_block() {
        // `/rftoolsbuilder replace` rewrites what every quarry here leaves behind, at
        // coordinates the caller chooses: an administrative setter at gamemaster level, like
        // `/setblock`. The console (no player) may run it; a player needs level 2 or more.
        assert!(replace_permitted(None), "the console has no player");
        assert!(!replace_permitted(Some(0)), "a survival player");
        assert!(!replace_permitted(Some(1)), "below gamemasters");
        assert!(replace_permitted(Some(2)), "an operator");
        assert!(replace_permitted(Some(4)), "a server owner");
        assert_eq!(LEVEL_GAMEMASTERS, 2);
        assert!(
            REPLACE_DENIED.contains("permission level 2"),
            "the refusal names the level it needs: {REPLACE_DENIED}"
        );
    }

    #[test]
    fn only_an_operator_may_charge_or_read_a_builders_energy() {
        // `/rftoolsbuilder charge` conjures up to the buffer's capacity in FE
        // into any Builder at caller-chosen coordinates, and `/energy` is its
        // paired readout: both are administrative, at the same gamemaster
        // level as `/replace`. The console (no player) may run them.
        assert!(charge_permitted(None), "the console has no player");
        assert!(
            !charge_permitted(Some(0)),
            "a survival player conjures no FE"
        );
        assert!(!charge_permitted(Some(1)), "below gamemasters");
        assert!(charge_permitted(Some(2)), "an operator");
        assert!(charge_permitted(Some(4)), "a server owner");
        assert!(
            CHARGE_DENIED.contains("permission level 2"),
            "the refusal names the level it needs: {CHARGE_DENIED}"
        );
    }

    #[test]
    fn only_an_operator_may_conjure_fe_into_a_mover_shield_or_chamber() {
        // `/movercharge`, `/shieldcharge` and `/chambercharge` fill a remote
        // buffer at caller-chosen coordinates exactly like `/charge`, so
        // they take the same gamemaster gate and the same refusal.
        assert!(charge_permitted(None), "the console has no player");
        assert!(
            !charge_permitted(Some(0)),
            "a survival player conjures no FE into a mover, shield or chamber"
        );
        assert!(!charge_permitted(Some(1)), "below gamemasters");
        assert!(charge_permitted(Some(2)), "an operator");
        assert!(charge_permitted(Some(4)), "a server owner");
    }

    #[test]
    fn the_proved_filter_rule_decides_the_quarry_path_by_id_and_tag() {
        let deny_stone = Filter {
            mode: FilterMode::Deny,
            value: "minecraft:stone".to_owned(),
        };
        let base = CellFacts {
            near_builder: false,
            air: false,
            destroy_speed: 2.0,
            is_replacement: false,
            voided: false,
            filter_passes: true,
            protected: false,
        };
        let decide = |filter_passes| {
            quarry_step(
                QUARRY_TYPES[0].1,
                CellFacts {
                    filter_passes,
                    ..base
                },
            )
        };
        let id_passes = |block: &str| filter_match(&deny_stone, block, |_id, _tag| false);
        assert_eq!(
            decide(id_passes("minecraft:stone")),
            QuarryStep::Skip(SkipReason::Filtered)
        );
        assert_eq!(decide(id_passes("minecraft:dirt")), QuarryStep::Harvest);
        // A `#tag` value denies its members too: this needs a tag filter, not the id filter above.
        let deny_stones = Filter {
            mode: FilterMode::Deny,
            value: "#minecraft:stones".to_owned(),
        };
        let tag_passes = filter_match(&deny_stones, "minecraft:cobblestone", |_id, tag| {
            tag == "minecraft:stones"
        });
        assert_eq!(
            decide(tag_passes),
            QuarryStep::Skip(SkipReason::Filtered),
            "a denied tag rejects its members too"
        );
        assert_eq!(
            filter_skip_cost(),
            50,
            "the quarry skip charges the jar's builderRfPerSkipped, as the shaped path does"
        );
    }

    #[test]
    fn the_void_card_is_the_jars_seventh_card_type() {
        // `ShapeCardType.CARD_VOID` (branch 1.21_neo @ 409049466): resourceSuffix `void`,
        // quarry=false, clearing=false, fortune=false, SingleBlockHandler `voidBlock`, HUD
        // `"    Void mode"` (four leading spaces, stripped here as for every other hudLogEntry),
        // and BuilderConfiguration.voidShapeCardFactor = 0.5 (0..1,000,000).
        let void = Quarry::VOID;
        assert_eq!(void.suffix(), "void");
        assert_eq!(Quarry::parse("void"), Some(void));
        assert_eq!(
            Quarry::parse("shape_card_void"),
            Some(void),
            "the jar's item id reads too"
        );
        assert_eq!(CardKind::parse("void"), Some(CardKind::Quarry(void)));
        assert_eq!(CardKind::Quarry(void).suffix(), "void");
        assert_eq!(void.description(), "Void mode");
        assert_eq!(VOID_RF_FACTOR, 0.5, "builderRfPerQuarry x 0.5 = 150 RF");
        assert!(!void.clearing && !void.fortune && !void.silk);
        assert_eq!(Shape::parse("void"), None, "a card type, not a shape");
    }

    #[test]
    fn a_void_card_voids_every_breakable_cell() {
        let void = Quarry::VOID;
        let facts = |near_builder, air, destroy_speed, is_replacement| CellFacts {
            near_builder,
            air,
            destroy_speed,
            is_replacement,
            voided: false,
            filter_passes: true,
            protected: false,
        };
        // The jar's voidBlock keeps the same early guards as the quarry: its own 3x3x3, air,
        // an unbreakable block and the replacement it left on a previous pass.
        assert_eq!(
            quarry_step(void, facts(true, false, 2.0, false)),
            QuarryStep::Skip(SkipReason::NearBuilder)
        );
        assert_eq!(
            quarry_step(void, facts(false, true, 0.0, false)),
            QuarryStep::Skip(SkipReason::Empty)
        );
        assert_eq!(
            quarry_step(void, facts(false, false, -1.0, false)),
            QuarryStep::Skip(SkipReason::Unbreakable)
        );
        assert_eq!(
            quarry_step(void, facts(false, false, 2.0, true)),
            QuarryStep::Skip(SkipReason::Replacement),
            "a second pass over its own replacement does not void again"
        );
        // Every other cell is voided — no per-material list is consulted for this type.
        assert_eq!(
            quarry_step(void, facts(false, false, 2.0, false)),
            QuarryStep::Void
        );
        // A normal quarry on the same facts harvests: the card type, not the rig, changes it.
        assert_eq!(
            quarry_step(QUARRY_TYPES[0].1, facts(false, false, 2.0, false)),
            QuarryStep::Harvest
        );
    }

    #[test]
    fn the_void_list_is_the_jars_materials_and_their_tags() {
        // `ShapeCardItem.getVoidedBlocks`: exact blocks per material, and the tag each
        // material expands to when the card's tag matching is on.
        let material = |id: &str| material_of(id);
        assert_eq!(material("minecraft:stone"), Some("stone"));
        assert_eq!(material("minecraft:cobblestone"), Some("cobble"));
        assert_eq!(material("minecraft:dirt"), Some("dirt"));
        assert_eq!(
            material("minecraft:grass_block"),
            Some("dirt"),
            "dirt's material covers grass too"
        );
        assert_eq!(material("minecraft:sand"), Some("sand"));
        assert_eq!(material("minecraft:gravel"), Some("gravel"));
        assert_eq!(material("minecraft:netherrack"), Some("netherrack"));
        assert_eq!(material("minecraft:end_stone"), Some("endstone"));
        assert_eq!(material("minecraft:andesite"), None, "not a material key");
        assert_eq!(
            material("minecraft:coarse_dirt"),
            None,
            "a tag member, not an id"
        );
        assert_eq!(tag_of("stone"), "c:stones");
        assert_eq!(tag_of("cobble"), "c:cobblestones");
        assert_eq!(tag_of("dirt"), "minecraft:dirt");
        assert_eq!(tag_of("sand"), "c:sands");
        assert_eq!(tag_of("gravel"), "c:gravels");
        assert_eq!(tag_of("netherrack"), "c:netherracks");
        assert_eq!(tag_of("endstone"), "c:end_stones");
        assert_eq!(VOID_MATERIALS.len(), 7);

        let void = Voiding::empty();
        assert!(void.is_empty());
        assert_eq!(void.names(), "");
        let void = void.with("gravel").with("stone").with("nonsense");
        assert!(
            !void.is_empty(),
            "an unknown key is ignored, a known one is kept"
        );
        assert!(void.contains("stone") && void.contains("gravel"));
        assert!(!void.contains("dirt"));
        assert_eq!(
            void.names(),
            "stone, gravel",
            "the jar's own material order, not the insertion order"
        );
        assert_eq!(void.without("stone").names(), "gravel");
        assert_eq!(Voiding::from_names(["dirt", "sand"]).names(), "dirt, sand");
        assert_eq!(
            Voiding::from_names(["nonsense", "dirt"]).names(),
            "dirt",
            "a jar card's unknown key reads as nothing"
        );
    }

    /// A quarry card of `quarry` over a 3x3x3 box at offset 6, as the in-game rig has it.
    fn quarry_card(quarry: Quarry) -> Card {
        Card {
            kind: CardKind::Quarry(quarry),
            dimension: [3, 3, 3],
            offset: [6, 0, 0],
            ..Card::default()
        }
    }

    #[test]
    fn a_quarry_readout_names_its_type_replacement_and_void_list() {
        let at = [10, 64, 10];
        let quarry = Card {
            voiding: Voiding::empty().with("dirt").with("gravel"),
            tag_matching: true,
            ..quarry_card(QUARRY_TYPES[0].1)
        };
        let line = |status: Status| status_line(&status);
        assert_eq!(
            line(Status {
                at,
                card: Some(quarry),
                refused_card: None,
                progress: Progress::default(),
                refusal: None,
                complete: false,
                cells: None,
                replace: "minecraft:dirt".to_owned(),
            }),
            "Builder at 10 64 10: Box (Solid) 3x3x3 offset 6 0 0, 27 cells, \
             quarry (Normal quarry), replacing with minecraft:dirt, voiding dirt, gravel \
             (tags too), not started"
        );
        assert_eq!(
            line(Status {
                at,
                card: Some(quarry),
                refused_card: None,
                progress: Progress {
                    placed: 25,
                    skipped: 0,
                    voided: 2,
                },
                refusal: None,
                complete: true,
                cells: Some(CellCount {
                    cells: 27,
                    more: false
                }),
                replace: "minecraft:dirt".to_owned(),
            }),
            "Builder at 10 64 10: Box (Solid) 3x3x3 offset 6 0 0, 27 cells, \
             quarry (Normal quarry), replacing with minecraft:dirt, voiding dirt, gravel \
             (tags too), 25 quarried, 2 voided, scan complete"
        );
        // A clearing card replaces nothing, so the readout does not claim it does; the
        // clearing flag is the jar's own line beside the hud text.
        assert_eq!(
            line(Status {
                at,
                card: Some(quarry_card(QUARRY_TYPES[3].1)),
                refused_card: None,
                progress: Progress {
                    placed: 27,
                    skipped: 0,
                    voided: 0,
                },
                refusal: None,
                complete: true,
                cells: None,
                replace: "minecraft:cobblestone".to_owned(),
            }),
            "Builder at 10 64 10: Box (Solid) 3x3x3 offset 6 0 0, 27 cells, \
             quarry (Normal quarry, clearing), 27 quarried, scan complete"
        );
        // A shape card is untouched by any of this.
        assert_eq!(
            line(Status {
                at,
                card: Some(card(Shape::Box, true, [3, 3, 3])),
                refused_card: None,
                progress: Progress::default(),
                refusal: None,
                complete: false,
                cells: None,
                replace: "minecraft:cobblestone".to_owned(),
            }),
            "Builder at 10 64 10: Box (Solid) 3x3x3 offset 0 0 0, 27 cells, not started"
        );
        // A quarry waiting at a cell names it, with the quarry words.
        assert_eq!(
            line(Status {
                at,
                card: Some(quarry_card(QUARRY_TYPES[1].1)),
                refused_card: None,
                progress: Progress {
                    placed: 3,
                    skipped: 0,
                    voided: 0,
                },
                refusal: Some(Refusal {
                    at: [17, 64, 10],
                    reason: RefusalReason::NoRoom,
                }),
                complete: false,
                cells: None,
                replace: "minecraft:dirt".to_owned(),
            }),
            "Builder at 10 64 10: Box (Solid) 3x3x3 offset 6 0 0, 27 cells, \
             quarry (Silktouch quarry), replacing with minecraft:dirt, 3 quarried, \
             refused at 17 64 10: no room for the drops (put a container above or below the builder)"
        );
    }

    #[test]
    fn a_void_readout_names_the_void_mode_and_counts_every_cell_as_voided() {
        let line = status_line(&Status {
            at: [22, 102, -7],
            card: Some(quarry_card(Quarry::VOID)),
            refused_card: None,
            progress: Progress {
                placed: 27,
                skipped: 0,
                voided: 27,
            },
            refusal: None,
            complete: true,
            cells: Some(CellCount {
                cells: 27,
                more: false,
            }),
            replace: "minecraft:dirt".to_owned(),
        });
        assert_eq!(
            line,
            "Builder at 22 102 -7: Box (Solid) 3x3x3 offset 6 0 0, 27 cells, \
             quarry (Void mode), replacing with minecraft:dirt, 27 quarried, 27 voided, scan complete"
        );
    }

    #[test]
    fn the_readout_counts_what_a_pass_acted_on() {
        // The 8-a-tick budget is the jar's `quarryBaseSpeed`, and the walk is the same one
        // the shape path uses; a quarry pass over a full 3x3x3 box acts on 27 cells.
        let card = Card {
            voiding: Voiding::empty().with("gravel"),
            ..quarry_card(QUARRY_TYPES[0].1)
        };
        let mut occupied: std::collections::BTreeSet<[i32; 3]> = std::collections::BTreeSet::new();
        let at = [0, 0, 0];
        let mut scan = Scan::start(at, card);
        let mut acted = 0;
        let mut ticks = 0;
        loop {
            ticks += 1;
            let mut this_tick = 0;
            while this_tick < BLOCKS_PER_TICK {
                let Some(cursor) = scan.cursor else { break };
                assert!(card.contains(at, cursor), "{cursor:?} is not in the box");
                // Every cell of this volume is stone but one, which is on the void list.
                let voided = cursor == [7, 0, 0];
                if !occupied.contains(&cursor) {
                    occupied.insert(cursor);
                    acted += 1;
                    this_tick += 1;
                    let _ = voided;
                }
                if !scan.advance() {
                    assert_eq!(acted, 27);
                    assert!(
                        ticks <= 4,
                        "27 cells at 8 a tick take 4 ticks, took {ticks}"
                    );
                    return;
                }
            }
        }
    }

    #[test]
    fn the_air_blocks_are_the_jars_is_air() {
        assert!(is_air_block("minecraft:air"));
        assert!(is_air_block("minecraft:cave_air"));
        assert!(is_air_block("minecraft:void_air"));
        assert!(!is_air_block("minecraft:stone"));
        assert!(!is_air_block("minecraft:short_grass"));
        assert_eq!(QUARRY_REPLACE, "minecraft:dirt");
        assert_eq!(QUARRY_TOOL, "minecraft:netherite_pickaxe");
        assert_eq!(FORTUNE_LEVEL, 3);
        assert_eq!(DONT_REMOVE_ME, "rftoolsbuilder:dontremoveme");
        assert_eq!(BUILDER_CELLS, 1);
    }

    // --- chunk loading: the force-load branch of `BuilderTileEntity.chunkLoad` ---

    #[test]
    fn the_chunk_of_a_cell_is_a_java_arithmetic_shift() {
        assert_eq!(chunk_of([31, 100, -1]), [1, -1]);
        assert_eq!(chunk_of([32, 100, 0]), [2, 0]);
        assert_eq!(chunk_of([-1, 100, -17]), [-1, -2]);
        assert_eq!(chunk_of([200, 100, 176]), [12, 11]);
    }

    #[test]
    fn a_wait_at_an_unloaded_cell_forces_its_chunk_and_releases_the_old_one() {
        assert_eq!(
            ticket_step(Some([1, 2]), [40, 100, 33]),
            TicketPlan {
                release: Some([1, 2]),
                force: Some([2, 2]),
            }
        );
        assert_eq!(
            ticket_step(None, [40, 100, 33]),
            TicketPlan {
                release: None,
                force: Some([2, 2]),
            }
        );
    }

    #[test]
    fn waiting_again_in_the_same_chunk_does_not_repeat_the_ticket() {
        assert_eq!(
            ticket_step(Some([2, 2]), [47, 100, 36]),
            TicketPlan::default()
        );
    }

    #[test]
    fn finishing_the_pass_releases_the_held_chunk() {
        assert_eq!(
            ticket_release(Some([2, 2])),
            TicketPlan {
                release: Some([2, 2]),
                force: None,
            }
        );
        assert_eq!(ticket_release(None), TicketPlan::default());
    }

    #[test]
    fn a_builders_ticket_owner_is_stable_and_position_specific() {
        assert_eq!(ticket_owner([20, 102, 1]), ticket_owner([20, 102, 1]));
        assert_ne!(ticket_owner([20, 102, 1]), ticket_owner([21, 102, 1]));
        assert_ne!(ticket_owner([20, 102, 1]), ticket_owner([20, 102, 2]));
        assert_ne!(ticket_owner([-1, 102, 1]), ticket_owner([1, 102, 1]));
        assert_ne!(ticket_owner([20, 102, 1]), 0);
    }

    #[test]
    fn a_forced_readout_names_only_the_chunks_a_builder_holds() {
        assert_eq!(forced_line([1, 2, 3], &[]), "Forced chunks at 1 2 3: none");
        assert_eq!(
            forced_line([1, 2, 3], &[[12, 11], [13, 11]]),
            "Forced chunks at 1 2 3: [12,11], [13,11]"
        );
    }

    // --- Slice 6: energy (the numbers are read from the jar, never guessed) ---

    #[test]
    fn the_jars_energy_constants_are_read_not_guessed() {
        assert_eq!(ENERGY_CAPACITY, 1_000_000);
        assert_eq!(ENERGY_MAX_INSERT, 20_000);
        assert_eq!(RF_PER_OPERATION, 500);
        assert_eq!(RF_PER_QUARRY, 300);
        assert_eq!(RF_PER_SKIPPED, 50);
        assert_eq!(INFUSION_SPEED_FACTOR, 20);
        assert_eq!(VOID_RF_FACTOR, 0.5);
    }

    #[test]
    fn a_void_card_costs_half_of_builder_rf_per_operation() {
        assert_eq!(cell_cost(CellCharge::Build), 500);
        assert_eq!(cell_cost(CellCharge::Quarry), 300);
        assert_eq!(cell_cost(CellCharge::Void), 250);
        // The jar's config comment attaches VOID_RF_FACTOR to "RF per operation"
        // (500), not to builderRfPerQuarry (300), and its (int) cast of 0.5 would
        // truncate a nonzero cost to 0 — both artefacts are recorded in notes.md.
        assert_ne!(cell_cost(CellCharge::Void), 150);
        assert_ne!(cell_cost(CellCharge::Void), 0);
        assert_eq!(cell_cost(CellCharge::Skipped), 50);
    }

    #[test]
    fn twenty_seven_quarry_cells_cost_exactly_eight_thousand_one_hundred_fe() {
        assert_eq!(27 * cell_cost(CellCharge::Quarry), 8100);
        assert_eq!(27 * cell_cost(CellCharge::Void), 6750);
    }

    #[test]
    fn an_uninfused_builder_pays_the_full_cell_cost() {
        assert_eq!(INFUSION_FACTOR, 0.0);
        assert_eq!(infusion_multiplier(0.0), 1.0);
        assert_eq!(infusion_multiplier(3.0), 0.0);
        assert_eq!(
            adjusted_cost(cell_cost(CellCharge::Quarry), INFUSION_FACTOR),
            300
        );
    }

    #[test]
    fn the_energy_readout_prints_the_buffer_and_what_was_spent() {
        let status = EnergyStatus {
            at: [22, 102, -7],
            stored: 991_900,
            spent: 8_100,
            filter_skipped: 0,
            infused: 0,
        };
        assert_eq!(
            energy_line(&status),
            "Builder at 22 102 -7: energy 991900/1000000 FE, spent 8100 FE, build 500 FE/cell, \
             quarry 300 FE/cell, void 250 FE/cell, skip 50 FE/cell, infusion 0, filter skipped 0 FE"
        );
        // The readout prints the factor of the level, so an infused rig's line is provable.
        let infused = EnergyStatus {
            infused: 128,
            ..status
        };
        let line = energy_line(&infused);
        assert!(line.contains("infusion 0.5"), "{line}");
    }

    // --- Slice 37: the infusion factor (IInfusable.getInfusedFactor) ---

    #[test]
    fn the_infused_level_is_a_factor_of_the_jars_cap() {
        // `GeneralConfig.maxInfuse` default 256; the factor is the level over it.
        assert_eq!(MAX_INFUSE, 256);
        assert_eq!(infusion_factor(0), 0.0);
        assert_eq!(infusion_factor(128), 0.5);
        assert_eq!(infusion_factor(256), 1.0);
        // The component's range is 0..=maxInfuse: out-of-range reads clamp.
        assert_eq!(infusion_factor(300), 1.0);
        assert_eq!(infusion_factor(-5), 0.0);
    }

    #[test]
    fn the_walk_grows_by_twenty_cells_per_infusion_point() {
        // `checkStateServerShaped`: `for (i = 0; i < 8 + factor * 20; i++)`, a float bound, so
        // a fractional value admits the next whole i.
        assert_eq!(cells_per_tick(0), 8);
        assert_eq!(cells_per_tick(1), 9); // 8.078125
        assert_eq!(cells_per_tick(64), 13); // exactly 13
        assert_eq!(cells_per_tick(128), 18);
        assert_eq!(cells_per_tick(192), 23);
        assert_eq!(cells_per_tick(255), 28); // 27.921875
        assert_eq!(cells_per_tick(256), 28);
    }

    #[test]
    fn an_infused_builder_cell_costs_the_jars_float_order() {
        // Java: `rf = (int)(rf * (3.0f - infused) / 3.0f)`, multiply first. A factor-0.5
        // stone quarry cell is 1500 * 2.5 / 3 = 1250 exactly, not 1500 * (2.5/3) = 1249.
        assert_eq!(adjusted_cost(1500, 0.5), 1250);
        assert_eq!(adjusted_cost(1500, 1.5), 750);
        assert_eq!(hardened_cost(cell_cost(CellCharge::Quarry), 1.5, 0.5), 1250);
        assert_eq!(
            27 * hardened_cost(cell_cost(CellCharge::Quarry), 1.5, 0.5),
            33_750
        );
        // The shape card pays the same multiplier on its 500 base: 500 * 2.5 / 3 = 416.
        assert_eq!(adjusted_cost(cell_cost(CellCharge::Build), 0.5), 416);
    }

    // --- Slice 35: the per-block hardness multiplier (handleSingleBlock) ---

    #[test]
    fn the_jars_hardness_factor_is_read_not_guessed() {
        // `BuilderTileEntity.handleSingleBlock`: rf *= (int)((hardness + 1) * 2).
        assert_eq!(hardness_factor(1.5), 5); // stone
        assert_eq!(hardness_factor(50.0), 102); // obsidian
        assert_eq!(hardness_factor(0.5), 3); // dirt
        assert_eq!(hardness_factor(0.6), 3); // gravel: (1.6 * 2) = 3.2, the f2i truncation
        assert_eq!(hardness_factor(1.0), 4); // the jar's isFluidBlock hardness
        assert_eq!(hardness_factor(0.0), 2); // the bare formula
        assert_eq!(hardness_factor(2.25), 6); // (3.25 * 2) = 6.5 -> 6
        // A fluid block is charged hardness 1.0, not its state's destroy speed (water is 100).
        assert!(is_fluid_block("minecraft:water"));
        assert!(is_fluid_block("minecraft:lava"));
        assert!(!is_fluid_block("minecraft:stone"));
        assert_eq!(hardness_factor(1.0), 4);
        assert_ne!(hardness_factor(100.0), 4);
    }

    #[test]
    fn twenty_seven_stone_cells_cost_forty_thousand_five_hundred_fe() {
        let stone = hardened_cost(cell_cost(CellCharge::Quarry), 1.5, INFUSION_FACTOR);
        assert_eq!(stone, 1500);
        assert_eq!(27 * stone, 40_500);
        // Obsidian: (50 + 1) * 2 = 102, so 300 * 102 = 30600 a cell.
        let obsidian = hardened_cost(cell_cost(CellCharge::Quarry), 50.0, INFUSION_FACTOR);
        assert_eq!(obsidian, 30_600);
        assert_eq!(27 * obsidian, 826_200);
        // Not the flat cost: the multiplier is what these numbers prove.
        assert_ne!(stone, cell_cost(CellCharge::Quarry));
        assert_ne!(obsidian, cell_cost(CellCharge::Quarry));
    }

    #[test]
    fn a_void_card_cell_pays_the_hardness_multiplier_too() {
        let cell = hardened_cost(cell_cost(CellCharge::Void), 1.5, INFUSION_FACTOR);
        assert_eq!(cell, 1250);
        assert_eq!(27 * cell, 33_750);
    }

    #[test]
    fn the_hardness_multiplier_comes_before_the_infusion_multiplier() {
        // The jar multiplies rf by the hardness factor first, then by (3 - infused) / 3.
        assert_eq!(hardened_cost(300, 1.5, 0.0), 1500);
        assert_eq!(hardened_cost(300, 1.5, 1.5), 750);
        assert_eq!(hardened_cost(300, 1.5, 3.0), 0);
    }

    // --- Slice 36: the silk/fortune quarry cost factors (ShapeCardType.getRfNeeded) ---

    #[test]
    fn the_silk_and_fortune_cards_multiply_the_quarry_base() {
        // `BuilderConfiguration`'s defaults: silk 3.0, fortune 2.0.
        assert_eq!(SILK_QUARRY_FACTOR, 3.0);
        assert_eq!(FORTUNE_QUARRY_FACTOR, 2.0);
        let card = |suffix: &str| Quarry::parse(suffix).expect(suffix);
        assert_eq!(card("quarry").base_cost(), 300);
        assert_eq!(card("quarry_silk").base_cost(), 900);
        assert_eq!(card("quarry_fortune").base_cost(), 600);
        assert_eq!(card("quarry_clear").base_cost(), 300);
        assert_eq!(card("quarry_clear_silk").base_cost(), 900);
        assert_eq!(card("quarry_clear_fortune").base_cost(), 600);
        // The void card keeps the port's slice-6 ruling (250), not the jar's 150.
        assert_eq!(card("void").base_cost(), 250);
    }

    #[test]
    fn twenty_seven_silk_stone_cells_cost_one_hundred_twenty_one_thousand_five_hundred_fe() {
        let card = |suffix: &str| Quarry::parse(suffix).expect(suffix);
        let stone = |quarry: Quarry| 27 * hardened_cost(quarry.base_cost(), 1.5, INFUSION_FACTOR);
        assert_eq!(stone(card("quarry")), 40_500);
        assert_eq!(stone(card("quarry_silk")), 121_500);
        assert_eq!(stone(card("quarry_fortune")), 81_000);
        // The factors are before the hardness multiplier: 900 * 5, not 900 + 300 * 5.
        assert_ne!(stone(card("quarry_silk")), stone(card("quarry")) + 27 * 900);
    }

    // --- Slice 7: the filter module and filtered placement ---

    #[test]
    fn an_allow_filter_passes_only_the_configured_block() {
        let filter = Filter {
            mode: FilterMode::Allow,
            value: "minecraft:stone".to_owned(),
        };
        assert!(filter_match(&filter, "minecraft:stone", |_, _| false));
        assert!(!filter_match(&filter, "minecraft:dirt", |_, _| false));
        assert!(!filter_match(&filter, "minecraft:cobblestone", |_, _| {
            false
        }));
    }

    #[test]
    fn a_deny_filter_skips_only_the_configured_block() {
        let filter = Filter {
            mode: FilterMode::Deny,
            value: "minecraft:dirt".to_owned(),
        };
        assert!(!filter_match(&filter, "minecraft:dirt", |_, _| false));
        assert!(filter_match(&filter, "minecraft:stone", |_, _| false));
    }

    #[test]
    fn a_tag_filter_matches_only_blocks_in_the_tag() {
        let filter = Filter {
            mode: FilterMode::Allow,
            value: "#c:stones".to_owned(),
        };
        let in_stones = |block: &str, tag: &str| {
            tag == "c:stones" && matches!(block, "minecraft:stone" | "minecraft:cobblestone")
        };
        assert!(filter_match(&filter, "minecraft:stone", in_stones));
        assert!(filter_match(&filter, "minecraft:cobblestone", in_stones));
        assert!(!filter_match(&filter, "minecraft:dirt", in_stones));
        // A deny filter over the same tag rejects its members and keeps the rest.
        let deny = Filter {
            mode: FilterMode::Deny,
            value: "#c:stones".to_owned(),
        };
        assert!(!filter_match(&deny, "minecraft:stone", in_stones));
        assert!(filter_match(&deny, "minecraft:dirt", in_stones));
    }

    #[test]
    fn an_empty_filter_passes_every_block_in_both_modes() {
        for mode in [FilterMode::Allow, FilterMode::Deny] {
            let filter = Filter {
                mode,
                value: String::new(),
            };
            assert!(filter.is_empty());
            assert!(filter_match(&filter, "minecraft:stone", |_, _| false));
            assert!(filter_match(&filter, "minecraft:dirt", |_, _| false));
        }
    }

    #[test]
    fn a_filtered_out_cell_costs_the_jars_builder_rf_per_skipped() {
        assert_eq!(filter_skip_cost(), 50);
        assert_eq!(filter_skip_cost(), cell_cost(CellCharge::Skipped));
    }

    // ---- slice 9: the pump/liquid cards and the Builder's fluid tank ----

    #[test]
    fn the_pump_and_liquid_cards_are_the_jars_eight_and_ninth_card_types() {
        assert_eq!(BUCKET_MB, 1000); // checkFluidTank SIMULATE == 1000 / findAndConsumeLiquid 1000
        assert_eq!(RF_PER_LIQUID, 300); // BuilderConfiguration.builderRfPerLiquid
        assert_eq!(FLUID_TANK_CAPACITY, 64_000);
        assert_eq!(Pump::PUMP.suffix(), "pump");
        assert_eq!(Pump::PUMP_CLEAR.suffix(), "pump_clear");
        assert_eq!(Pump::PUMP.description(), "Pump");
        assert_eq!(Pump::PUMP_CLEAR.description(), "Pump");
        assert_eq!(CardKind::Liquid.suffix(), "liquid");
        assert_eq!(CardKind::Liquid.description(), "Place liquids");
        assert_eq!(CardKind::parse("pump"), Some(CardKind::Pump(Pump::PUMP)));
        assert_eq!(
            CardKind::parse("pump_clear"),
            Some(CardKind::Pump(Pump::PUMP_CLEAR))
        );
        assert_eq!(CardKind::parse("liquid"), Some(CardKind::Liquid));
        assert_eq!(fluid_cost(), 300);
    }

    #[test]
    fn twenty_seven_source_cells_fill_the_tank_with_exactly_one_bucket_each() {
        let mut amount = 0u32;
        let mut fluid = None;
        let mut pumped = 0u32;
        for _ in 0..27 {
            let facts = FluidFacts {
                near_builder: false,
                source: Some("minecraft:water"),
                destroy_speed: 1.0,
                replaceable: false,
                tank_fluid: fluid,
                tank_amount: amount,
            };
            assert_eq!(
                fluid_step(CardKind::Pump(Pump::PUMP), facts),
                FluidStep::PumpIn
            );
            // The glue writes the pumped fluid's id into the tank with the amount.
            (fluid, amount) = tank_after(FluidStep::PumpIn, Some("minecraft:water"), amount);
            pumped += 1;
        }
        assert_eq!(pumped, 27);
        assert_eq!(fluid, Some("minecraft:water"));
        assert_eq!(amount, 27_000); // the artefact's exact millibuckets for 27 source cells
    }

    #[test]
    fn a_pump_takes_a_whole_bucket_or_nothing_and_waits_when_the_tank_is_full() {
        let facts = FluidFacts {
            near_builder: false,
            source: Some("minecraft:water"),
            destroy_speed: 1.0,
            replaceable: false,
            tank_fluid: Some("minecraft:water"),
            tank_amount: 64_000 - 500,
        };
        assert_eq!(
            fluid_step(CardKind::Pump(Pump::PUMP), facts),
            FluidStep::Wait(FluidWait::NoRoom)
        );
        assert_eq!(
            tank_after(
                FluidStep::Wait(FluidWait::NoRoom),
                facts.tank_fluid,
                facts.tank_amount
            )
            .1,
            63_500
        );
        // A different fluid cannot go into a tank that already holds one.
        let other = FluidFacts {
            tank_fluid: Some("minecraft:lava"),
            ..facts
        };
        assert_eq!(
            fluid_step(CardKind::Pump(Pump::PUMP), other),
            FluidStep::Wait(FluidWait::NoRoom)
        );
        // The jar's early guards: own box and a non-source (flowing fluid or air).
        for skip in [
            FluidFacts {
                near_builder: true,
                ..facts
            },
            FluidFacts {
                source: None,
                ..facts
            },
        ] {
            assert!(matches!(
                fluid_step(CardKind::Pump(Pump::PUMP), skip),
                FluidStep::Skip(_)
            ));
        }
        // The jar's destroy-speed guard screens a block that cannot be broken.
        assert_eq!(
            fluid_step(
                CardKind::Pump(Pump::PUMP),
                FluidFacts {
                    destroy_speed: -1.0,
                    ..facts
                }
            ),
            FluidStep::Skip(FluidSkip::Unbreakable)
        );
    }

    #[test]
    fn a_liquid_card_spends_exactly_one_bucket_per_cell_and_waits_when_empty() {
        let facts = FluidFacts {
            near_builder: false,
            source: None,
            destroy_speed: 1.0,
            replaceable: true,
            tank_fluid: Some("minecraft:water"),
            tank_amount: 27_000,
        };
        let mut amount = facts.tank_amount;
        let mut placed = 0u32;
        for _ in 0..27 {
            assert_eq!(fluid_step(CardKind::Liquid, facts), FluidStep::Place);
            (_, amount) = tank_after(FluidStep::Place, facts.tank_fluid, amount);
            placed += 1;
        }
        assert_eq!(placed, 27);
        assert_eq!(amount, 0);
        assert_eq!(
            fluid_step(
                CardKind::Liquid,
                FluidFacts {
                    tank_amount: 0,
                    ..facts
                }
            ),
            FluidStep::Wait(FluidWait::NoLiquid)
        );
        assert!(matches!(
            fluid_step(
                CardKind::Liquid,
                FluidFacts {
                    replaceable: false,
                    ..facts
                }
            ),
            FluidStep::Skip(FluidSkip::NotReplaceable)
        ));
    }

    #[test]
    fn the_fluid_readout_names_the_fluid_and_exact_millibuckets() {
        assert_eq!(
            fluid_line(&FluidStatus {
                at: [42, 102, -18],
                fluid: Some("minecraft:water".to_owned()),
                amount: 27_000,
            }),
            "Builder at 42 102 -18: fluid minecraft:water 27000 mB (capacity 64000 mB), bucket 1000 mB, 300 FE/cell"
        );
        assert_eq!(
            fluid_line(&FluidStatus {
                at: [0, 0, 0],
                fluid: None,
                amount: 0,
            }),
            "Builder at 0 0 0: fluid none 0 mB (capacity 64000 mB), bucket 1000 mB, 300 FE/cell"
        );
    }

    // --- the movers (0.2.10) ---------------------------------------------

    #[test]
    fn the_movers_power_per_move_is_the_jars_thousand_fe_at_infusion_zero() {
        assert_eq!(RF_PER_MOVE, 1000);
        assert_eq!(power_per_move(INFUSION_FACTOR), 1000);
        assert_eq!(power_per_move(0.5), 750);
        assert_eq!(power_per_move(1.0), 500);
        assert_eq!(power_per_move(2.0), 0);
    }

    #[test]
    fn total_ticks_is_the_floored_centre_distance() {
        assert_eq!(total_ticks([10, 100, 10], [14, 100, 10]), 4);
        assert_eq!(total_ticks([0, 0, 0], [3, 4, 0]), 5);
        assert_eq!(total_ticks([0, 0, 0], [0, 0, 0]), 0);
    }

    #[test]
    fn the_per_tick_delta_is_the_straight_line_step_and_arrival_ends_it() {
        assert_eq!(moving_position([0, 0, 0], [4, 0, 0], 0, 4), [0.0, 0.0, 0.0]);
        assert_eq!(moving_position([0, 0, 0], [4, 0, 0], 4, 4), [4.0, 0.0, 0.0]);
        assert_eq!(step_delta([0, 0, 0], [4, 0, 0], 4), [1.0, 0.0, 0.0]);
        assert!(!arrived(3, 4));
        assert!(!arrived(2, 4));
        assert!(arrived(4, 4));
    }

    #[test]
    fn an_available_mover_has_no_card_and_no_pending_move() {
        assert!(mover_available(0));
        assert!(!mover_available(MOVER_HAS_CARD));
        assert!(!mover_available(MOVER_MOVING));
        assert!(!mover_available(MOVER_HAS_CARD | MOVER_MOVING));
    }

    #[test]
    fn arrival_moves_the_card_from_the_source_to_the_destination() {
        let (source, dest) = arrival_flags(MOVER_HAS_CARD | MOVER_MOVING, 0);
        assert_eq!(source, 0);
        assert_eq!(dest, MOVER_HAS_CARD);
        // The grabbed map ends with the move: a stale map must not survive the arrival.
        let (source, _) = arrival_flags(MOVER_HAS_CARD | MOVER_MOVING | MOVER_GRABBED, 0);
        assert_eq!(source, 0);
        // A second arrival over an already-loaded destination is a no-op on its card.
        let (source, dest) = arrival_flags(MOVER_HAS_CARD, MOVER_HAS_CARD);
        assert_eq!(source, 0);
        assert_eq!(dest, MOVER_HAS_CARD);
    }

    #[test]
    fn the_mover_readout_names_the_ticks_the_destination_and_the_fee() {
        assert_eq!(
            mover_line(&MoverStatus {
                at: [10, 100, 10],
                flags: MOVER_MOVING,
                total: 4,
                done: 2,
                dest: [14, 100, 10],
                delivered: 0,
                energy: 100_000,
                vehicle: 2,
                grabbed: 1,
            }),
            "Mover at 10 100 10: 2/4 ticks to 14 100 10, delivered 0, 100000/100000 FE, vehicle 2 cell(s), grabbed 1"
        );
        assert_eq!(
            controller_line([9, 100, 10], 100_000, 0),
            "Controller at 9 100 10: 100000/100000 FE, 1000 FE/move, infusion 0"
        );
    }

    #[test]
    fn the_mover_controllers_readout_names_its_infusion_factor() {
        // 128 of the jar's 256 is factor 0.5: the same move costs 750, not 1000.
        assert_eq!(
            controller_line([9, 100, 10], 99_250, 128),
            "Controller at 9 100 10: 99250/100000 FE, 750 FE/move, infusion 0.5"
        );
        assert_eq!(
            controller_line([9, 100, 10], 100_000, 0),
            "Controller at 9 100 10: 100000/100000 FE, 1000 FE/move, infusion 0"
        );
    }

    #[test]
    fn the_grab_aabb_is_the_box_of_the_cards_own_cells() {
        // The jar's `getVehicleAABB`: min over the vehicle's blocks, max = block + 1.
        // An empty vehicle is the jar's inverted AABB, which grabs nothing.
        assert_eq!(grab_aabb(&[], [10, 100, 10]), None);
        assert_eq!(
            grab_aabb(&[[0, 0, 0]], [10, 100, 10]),
            Some(([10.0, 100.0, 10.0], [11.0, 101.0, 11.0]))
        );
        // A two-cell vehicle is two blocks wide, not the old fixed 3x3 around the mover.
        assert_eq!(
            grab_aabb(&[[0, 0, 0], [0, 1, 0]], [10, 100, 10]),
            Some(([10.0, 100.0, 10.0], [11.0, 102.0, 11.0]))
        );
        assert_eq!(
            grab_aabb(&[[1, 0, 0], [0, 0, 0]], [10, 100, 10]),
            Some(([10.0, 100.0, 10.0], [12.0, 101.0, 11.0]))
        );
        // Cells below the mover extend the box down; the order of the cells does not matter.
        assert_eq!(
            grab_aabb(&[[0, -2, 0], [0, 0, 0]], [0, 0, 0]),
            Some(([0.0, -2.0, 0.0], [1.0, 1.0, 1.0]))
        );
    }

    #[test]
    fn the_grab_selects_only_entities_whose_box_overlaps_the_card_aabb() {
        // Mover at [20, 101, 24] with the two-cell vehicle [[0,0,0],[0,1,0]]:
        // AABB [20,101,24]..[21,103,25]. A NoAI cow teleported onto the east edge
        // (x=21, feet y=102, z=24.5) has box [20.55,102,24.05]..[21.45,103.4,24.95]
        // and straddles it. The cow west of the mover (x=19.5) has box
        // [19.05,102,24.05]..[19.95,103.4,24.95] - inside the old fixed 3x3,
        // outside the card's AABB. Face-only contact at y=103 is not an overlap.
        let candidates = [
            ([[20.55, 102.0, 24.05], [21.45, 103.4, 24.95]], 1112u128),
            ([[19.05, 102.0, 24.05], [19.95, 103.4, 24.95]], 1113u128),
            ([[20.0, 103.0, 24.0], [20.9, 104.0, 24.9]], 1114u128),
        ];
        assert_eq!(
            grab_in_aabb(&[[0, 0, 0], [0, 1, 0]], [20, 101, 24], &candidates),
            vec![1112]
        );
        // An empty vehicle grabs nothing, whatever stands at the mover.
        assert_eq!(
            grab_in_aabb(&[], [20, 101, 24], &candidates),
            Vec::<u128>::new()
        );
    }

    #[test]
    fn the_grabbed_map_is_frozen_once_for_the_whole_move() {
        // The jar keys its `grabbedEntities` map once on the first moving tick.
        // As the volume travels east a bystander enters its path, but the fixed
        // map never sweeps it up: only the ids recorded at the source are moved.
        let mut slots = vec![0i32; MOV_SLOT_COUNT];
        set_vehicle(&mut slots, &[[0, 0, 0], [0, 1, 0]]);
        set_grabbed(&mut slots, &[1112]);
        let delta = step_delta([20, 101, 24], [24, 101, 24], 4);
        assert_eq!(delta, [1.0, 0.0, 0.0]);
        let bystander = [([[22.05, 102.0, 24.05], [22.95, 103.4, 24.95]], 1113u128)];
        assert_eq!(
            grab_in_aabb(&[[0, 0, 0], [0, 1, 0]], [22, 101, 24], &bystander),
            vec![1113],
            "the bystander is in the moved volume at tick 2"
        );
        assert_eq!(
            grabbed_ids(&slots),
            vec![1112],
            "but the grabbed map recorded at the source still names only the edge cow"
        );
    }

    #[test]
    fn a_vehicle_card_round_trips_its_cells_through_the_movers_slots() {
        let mut slots = vec![0i32; MOV_SLOT_COUNT];
        assert_eq!(vehicle_cells(&slots), Vec::<[i32; 3]>::new());
        set_vehicle(&mut slots, &[[0, 0, 0], [0, 1, 0]]);
        assert_eq!(vehicle_cells(&slots), vec![[0, 0, 0], [0, 1, 0]]);
        // More cells than the cap are dropped, never written past it.
        let many = vec![[1, 2, 3]; MAX_VEHICLE_CELLS + 3];
        set_vehicle(&mut slots, &many);
        assert_eq!(vehicle_cells(&slots).len(), MAX_VEHICLE_CELLS);
        // On arrival the card travels to the destination, leaving the source empty.
        let mut dest = vec![0i32; MOV_SLOT_COUNT];
        transfer_vehicle(&mut slots, &mut dest);
        assert_eq!(vehicle_cells(&dest).len(), MAX_VEHICLE_CELLS);
        assert!(vehicle_cells(&slots).is_empty());
    }

    #[test]
    fn a_vehicle_card_is_parsed_from_its_cell_list() {
        assert_eq!(
            parse_vehicle_cells("0 0 0 0 1 0"),
            Ok(vec![[0, 0, 0], [0, 1, 0]])
        );
        assert_eq!(parse_vehicle_cells("-1 2 -3"), Ok(vec![[-1, 2, -3]]));
        assert!(
            parse_vehicle_cells("0 0").is_err(),
            "half a cell is refused"
        );
        assert!(parse_vehicle_cells("0 0 x").is_err(), "a word is refused");
        let too_many = "0 0 0 ".repeat(MAX_VEHICLE_CELLS + 1);
        assert!(
            parse_vehicle_cells(&too_many).is_err(),
            "the cap is enforced"
        );
    }

    #[test]
    fn the_grabbed_map_holds_entity_uuids() {
        let mut slots = vec![0i32; MOV_SLOT_COUNT];
        assert_eq!(grabbed_ids(&slots), Vec::<u128>::new());
        // A uuid with its high bit set survives the four i32 fields.
        let uuid = 0xf123_4567_89ab_cdef_0123_4567_89ab_cdefu128;
        set_grabbed(&mut slots, &[uuid, 1]);
        assert_eq!(grabbed_ids(&slots), vec![uuid, 1]);
        let more = vec![7u128; MAX_GRABBED + 2];
        set_grabbed(&mut slots, &more);
        assert_eq!(grabbed_ids(&slots).len(), MAX_GRABBED);
    }

    // --- the shields (0.2.11) ---------------------------------------------

    #[test]
    fn the_shields_config_numbers_are_the_jars_own() {
        assert_eq!(SHIELD_MAX_RF, 200_000);
        assert_eq!(SHIELD_RECEIVE_PER_TICK, 5_000);
        assert_eq!(SHIELD_MAX_SIZE, 256);
        assert_eq!(SHIELD_MAX_OFFSET, 128);
        assert_eq!(SHIELD_MAX_DIMENSION, 256);
        assert_eq!(SHIELD_MAX_DISJOINT, 10_000);
        assert_eq!(SHIELD_RF_BASE, 8);
        assert_eq!(SHIELD_RF_SHIELD, 2);
        assert_eq!(SHIELD_RF_CAMO, 2);
        assert_eq!(SHIELD_RF_DAMAGE, 1_000);
        assert_eq!(SHIELD_RF_DAMAGE_PLAYER, 2_000);
        assert_eq!(SHIELD_DAMAGE, 5.0);
    }

    #[test]
    fn rf_per_tick_is_ten_for_a_27_cell_shield_and_zero_when_inactive() {
        assert_eq!(shield_rf_per_tick(27, true), 10);
        assert_eq!(shield_rf_per_tick(27, false), 0);
        assert_eq!(shield_rf_per_tick(49, true), 10);
        assert_eq!(shield_rf_per_tick(50, true), 10);
        assert_eq!(shield_rf_per_tick(150, true), 100);
    }

    #[test]
    fn a_spike_costs_the_jars_rf_and_does_its_damage_at_infusion_zero() {
        assert_eq!(shield_spike_rf(ShieldMode::Generic, 0.0, 1.0), 1_000);
        assert_eq!(shield_spike_rf(ShieldMode::Player, 0.0, 1.0), 2_000);
        assert_eq!(shield_spike_rf(ShieldMode::Generic, 2.0, 1.0), 500);
        assert_eq!(shield_spike_damage(1.0, 0.0), 5.0);
        assert_eq!(shield_spike_damage(1.0, 2.0), 10.0);
    }

    #[test]
    fn an_unpowered_shield_damages_nothing() {
        assert!(!shield_powered(0, 10));
        assert!(!shield_powered(9, 10));
        assert!(shield_powered(10, 10));
        assert!(!shield_powered(100, 0));
    }

    #[test]
    fn the_shield_volume_covers_the_composed_cells() {
        assert_eq!(
            shield_volume([10, 100, 10], 1),
            ([9.0, 99.0, 9.0], [12.0, 102.0, 12.0])
        );
    }

    #[test]
    fn the_shield_readout_names_the_mode_cells_and_energy() {
        let line = shield_line(&ShieldStatus {
            at: [10, 100, 10],
            mode: ShieldMode::Generic,
            cells: 27,
            active: true,
            energy: 200_000,
            hits: 3,
            last_damage: 5.0,
            infused: 0,
        });
        assert_eq!(
            line,
            "Shield Projector at 10 100 10: composed 27 cells, generic, active, 3 hits x 5.0, \
             200000/200000 FE, infusion 0"
        );
    }

    #[test]
    fn the_shield_readout_names_its_infusion_factor() {
        // The projector's own saved level over the jar's 256 cap, in the
        // Builder's format: 128 is the half-infused factor the spike path reads.
        let line = shield_line(&ShieldStatus {
            at: [1, 2, 3],
            mode: ShieldMode::Generic,
            cells: 27,
            active: true,
            energy: 250,
            hits: 2,
            last_damage: 6.25,
            infused: 128,
        });
        assert!(line.ends_with(", infusion 0.5"), "line: {line}");
    }

    #[test]
    fn the_chamber_modes_are_the_jars_five_builder_modes() {
        assert_eq!(ChamberMode::parse("copy"), Some(ChamberMode::Copy));
        assert_eq!(ChamberMode::parse("Move"), Some(ChamberMode::Move));
        assert_eq!(ChamberMode::parse("swap"), Some(ChamberMode::Swap));
        assert_eq!(ChamberMode::parse("back"), Some(ChamberMode::Back));
        assert_eq!(ChamberMode::parse("collect"), Some(ChamberMode::Collect));
        assert_eq!(ChamberMode::parse("copies"), None);
        let names: Vec<&str> = [
            ChamberMode::Copy,
            ChamberMode::Move,
            ChamberMode::Swap,
            ChamberMode::Back,
            ChamberMode::Collect,
        ]
        .iter()
        .map(|m| m.name())
        .collect();
        assert_eq!(names, ["Copy", "Move", "Swap", "Back", "Collect"]);
    }

    #[test]
    fn the_chamber_cell_cost_is_the_jars_five_hundred_at_infusion_zero() {
        assert_eq!(CHAMBER_RF_PER_CELL, 500);
        assert_eq!(chamber_cost(0.0), 500);
        // The jar's `(4 - infused) / 4` factor, not the quarry's `(3 - infused) / 3`.
        assert_eq!(chamber_cost(1.0), 375);
        assert_eq!(chamber_cost(4.0), 0);
        assert_eq!(chamber_cost(0.0) * 27, 13_500);
    }

    #[test]
    fn a_half_infused_chamber_cell_costs_the_jars_four_thirty_seven() {
        // `(int)(500 x (4 - 0.5) / 4)` = 437, so one 27-cell pass is 11799 FE, not 13500.
        assert_eq!(chamber_cost(0.5), 437);
        assert_eq!(chamber_cost(0.5) * 27, 11_799);
        assert_eq!(chamber_cost(0.0) * 27, 13_500);
    }

    #[test]
    fn source_to_dest_is_the_jars_rotate_then_offset() {
        assert_eq!(source_to_dest([3, 4, 5], [6, 0, 0]), [9, 4, 5]);
        assert_eq!(source_to_dest([3, 4, 5], [0, -2, 7]), [3, 2, 12]);
        // The identity rotation leaves the source unchanged when the offset is zero.
        assert_eq!(source_to_dest([3, 4, 5], [0, 0, 0]), [3, 4, 5]);
    }

    #[test]
    fn the_support_status_max_is_error_over_warn_over_ok() {
        assert_eq!(SupportStatus::Ok.serialized(), "ok");
        assert_eq!(SupportStatus::Warn.serialized(), "warn");
        assert_eq!(SupportStatus::Error.serialized(), "error");
        assert_eq!(
            SupportStatus::max(SupportStatus::Ok, SupportStatus::Warn),
            SupportStatus::Warn
        );
        assert_eq!(
            SupportStatus::max(SupportStatus::Warn, SupportStatus::Error),
            SupportStatus::Error
        );
        assert_eq!(
            SupportStatus::max(SupportStatus::Error, SupportStatus::Ok),
            SupportStatus::Error
        );
    }

    #[test]
    fn a_support_marker_marks_the_empty_end_with_the_worst_status() {
        // The jar's `makeSupportBlocks`: a marker goes into the empty end of a
        // cell pair and carries the worse `isMovable` answer of the two ends.
        let ok = SupportStatus::Ok;
        let error = SupportStatus::Error;
        assert_eq!(
            chamber_support_marker(false, true, ok, ok),
            Some(SupportMarker {
                end: MarkerEnd::Destination,
                status: ok,
            })
        );
        assert_eq!(
            chamber_support_marker(true, false, ok, ok),
            Some(SupportMarker {
                end: MarkerEnd::Source,
                status: ok,
            })
        );
        // A machine on the held end makes the marker in the empty end an error.
        assert_eq!(
            chamber_support_marker(false, true, error, ok),
            Some(SupportMarker {
                end: MarkerEnd::Destination,
                status: error,
            })
        );
        assert_eq!(
            chamber_support_marker(true, false, ok, error),
            Some(SupportMarker {
                end: MarkerEnd::Source,
                status: error,
            })
        );
        // Both empty: nothing will change. Both held: neither end is the marker's.
        assert_eq!(chamber_support_marker(true, true, ok, ok), None);
        assert_eq!(chamber_support_marker(false, false, error, error), None);
    }

    #[test]
    fn the_support_chain_is_the_connected_component_through_all_26_neighbours() {
        let support = |p: [i32; 3]| {
            matches!(
                p,
                [0, 0, 0] | [1, 0, 0] | [2, 0, 0] | [2, 1, 0] | [0, 0, 5] | [1, 0, 5]
            )
        };
        let mut chain = support_chain([1, 0, 0], support);
        chain.sort_unstable();
        assert_eq!(chain, vec![[0, 0, 0], [1, 0, 0], [2, 0, 0], [2, 1, 0]]);
        // A corner (all three axes differ) connects as well as a face does.
        let mut corner = support_chain([0, 0, 0], |p| matches!(p, [0, 0, 0] | [1, 1, 1]));
        corner.sort_unstable();
        assert_eq!(corner, vec![[0, 0, 0], [1, 1, 1]]);
        // A chain two blocks away is a different component.
        assert_eq!(support_chain([0, 0, 5], support).len(), 2);
        // A position that is not a support block has no chain.
        assert!(support_chain([9, 9, 9], support).is_empty());
    }

    #[test]
    fn the_support_mode_words_are_the_jars_boolean() {
        assert_eq!(parse_support_mode("on"), Some(true));
        assert_eq!(parse_support_mode("off"), Some(false));
        assert_eq!(parse_support_mode("true"), Some(true));
        assert_eq!(parse_support_mode("false"), Some(false));
        assert_eq!(parse_support_mode("maybe"), None);
    }

    #[test]
    fn copy_keeps_the_source_while_move_clears_it_and_swap_exchanges() {
        let copy = chamber_plan(ChamberMode::Copy);
        assert!(!copy.clear_source);
        assert!(!copy.move_entities);
        assert!(!copy.swap);
        assert!(!copy.store);
        assert!(!copy.restore);
        let move_plan = chamber_plan(ChamberMode::Move);
        assert!(move_plan.clear_source);
        assert!(move_plan.move_entities);
        assert!(!move_plan.swap);
        let swap = chamber_plan(ChamberMode::Swap);
        assert!(!swap.clear_source);
        assert!(swap.move_entities);
        assert!(swap.swap);
    }

    #[test]
    fn collect_stores_the_source_and_back_restores_it() {
        // The two modes slice 12 refused: Collect stores the source volume in the
        // controller's repository and clears it; Back writes the repository back.
        let collect = chamber_plan(ChamberMode::Collect);
        assert!(collect.store, "collect stores the source");
        assert!(collect.clear_source, "collect clears what it stored");
        assert!(!collect.restore);
        assert!(!collect.swap);
        let back = chamber_plan(ChamberMode::Back);
        assert!(back.restore, "back restores the store");
        assert!(!back.store);
        assert!(!back.clear_source, "back does not clear the source");
        assert!(!back.swap);
    }

    #[test]
    fn the_chamber_readout_is_byte_stable() {
        let line = chamber_line(&ChamberStatus {
            at: [10, 101, 12],
            mode: ChamberMode::Move,
            cells: 27,
            offset: [6, 0, 0],
            energy: 986_500,
            acted: 27,
            infused: 0,
        });
        assert_eq!(
            line,
            "Space Chamber Controller at 10 101 12: Move mode, 27 cells, offset 6 0 0, \
             27 acted, 986500 FE, infusion 0"
        );
    }

    #[test]
    fn the_chamber_readout_names_its_infusion_factor() {
        let line = chamber_line(&ChamberStatus {
            at: [10, 101, 12],
            mode: ChamberMode::Move,
            cells: 27,
            offset: [6, 0, 0],
            energy: 986_500,
            acted: 27,
            infused: 128,
        });
        assert!(
            line.ends_with(", infusion 0.5"),
            "the infused chamber readout must name its factor: {line}"
        );
    }

    #[test]
    fn the_collect_and_back_readouts_name_their_counts() {
        // The readout the in-game assertion parses: Collect stores, Back restores,
        // and both name the count in the mode's own word instead of `acted`.
        let status = |mode| ChamberStatus {
            at: [10, 101, 12],
            mode,
            cells: 27,
            offset: [6, 0, 0],
            energy: 86_500,
            acted: 27,
            infused: 0,
        };
        let collect = chamber_line(&status(ChamberMode::Collect));
        assert!(
            collect.contains("Collect mode, 27 cells, 27 stored"),
            "collect line: {collect}"
        );
        let back = chamber_line(&status(ChamberMode::Back));
        assert!(
            back.contains("Back mode, 27 cells, 27 restored"),
            "back line: {back}"
        );
        assert_eq!(ChamberMode::Collect.count_word(), "stored");
        assert_eq!(ChamberMode::Back.count_word(), "restored");
        assert_eq!(ChamberMode::Move.count_word(), "acted");
    }

    #[test]
    fn the_entity_mode_gates_the_chambers_entity_move() {
        // The jar's default flag is off (`BuilderData.DEFAULT_FLAGS`: entityMode
        // false), so no mode carries an entity until the mode is turned on.
        let off = |mode: ChamberMode| chamber_entity_move(mode, false);
        let on = |mode: ChamberMode| chamber_entity_move(mode, true);
        for mode in [
            ChamberMode::Copy,
            ChamberMode::Move,
            ChamberMode::Swap,
            ChamberMode::Back,
            ChamberMode::Collect,
        ] {
            assert_eq!(
                off(mode),
                EntityMove::None,
                "{mode:?} carries an entity with the entity mode off"
            );
        }
        assert_eq!(on(ChamberMode::Move), EntityMove::Forward);
        assert_eq!(on(ChamberMode::Swap), EntityMove::Swap);
        // Copy has no entity call in its jar branch, and Back's `swapEntities` is not
        // carried: this port's Back restores a store that holds no entities.
        assert_eq!(on(ChamberMode::Copy), EntityMove::None);
        assert_eq!(on(ChamberMode::Back), EntityMove::None);
        assert_eq!(on(ChamberMode::Collect), EntityMove::None);
        assert_eq!(parse_entity_mode("on"), Some(true));
        assert_eq!(parse_entity_mode("off"), Some(false));
        assert_eq!(parse_entity_mode("true"), Some(true));
        assert_eq!(parse_entity_mode("false"), Some(false));
        assert_eq!(parse_entity_mode("maybe"), None);
    }

    #[test]
    fn a_chamber_cell_is_ok_or_unmovable() {
        // `isMovable` -> `BlockInformation.getBlockLevel`: the jar's default is OK
        // for an ordinary block (and for air), and only a machine the pass must
        // not move is an error. The classifier never answers `warn`, as the
        // jar's never does - the value exists for `max` and the blockstate.
        assert_eq!(chamber_cell_support(false), SupportStatus::Ok);
        assert_eq!(chamber_cell_support(true), SupportStatus::Error);
    }

    // --- composer / projector / scanner (0.2.13, gap 6) --------------------

    fn box_child(offset: [i32; 3], operation: ShapeOperation) -> CompositionChild {
        CompositionChild {
            card: Card {
                shape: Shape::Box,
                solid: true,
                dimension: [3, 3, 3],
                offset,
                ..Card::default()
            },
            operation,
            ghost: None,
        }
    }

    #[test]
    fn the_composition_union_overlaps_two_child_boxes() {
        // The jar's `FormulaComposition.isInside` combines children by UNION.
        // Two centred 3x3x3 boxes whose offsets differ by 2 share one 3x3 face
        // (9 cells): 27 + 27 - 9 = 45. Offsets 0 and 3 are disjoint (54), so the
        // 45-cell contract fixes the geometry the in-game rig must author.
        let union = composition_cells(&[
            box_child([0, 0, 0], ShapeOperation::Union),
            box_child([2, 0, 0], ShapeOperation::Union),
        ]);
        assert_eq!(union.len(), 45, "27 + 27 - 9 overlap");
        let shared = composition_shared(&[
            box_child([0, 0, 0], ShapeOperation::Union),
            box_child([2, 0, 0], ShapeOperation::Union),
        ]);
        assert_eq!(shared, 9, "the two boxes share one 3x3 face");
        assert_eq!(union.min(), Some([-1, -1, -1]));
        assert_eq!(union.max(), Some([4, 2, 2]), "exclusive high corner");
        let disjoint = composition_cells(&[
            box_child([0, 0, 0], ShapeOperation::Union),
            box_child([3, 0, 0], ShapeOperation::Union),
        ]);
        assert_eq!(disjoint.len(), 54, "offsets 0 and 3 are disjoint");
    }

    #[test]
    fn subtract_and_intersect_change_the_union() {
        let first = box_child([0, 0, 0], ShapeOperation::Union);
        let second = box_child([2, 0, 0], ShapeOperation::Subtract);
        assert_eq!(
            composition_cells(&[first, second]).len(),
            18,
            "the second child removes the shared 9 cells from the first"
        );
        let first = box_child([0, 0, 0], ShapeOperation::Union);
        let second = box_child([2, 0, 0], ShapeOperation::Intersect);
        assert_eq!(
            composition_cells(&[first, second]).len(),
            9,
            "an intersection keeps only the shared face"
        );
    }

    #[test]
    fn the_composition_shapes_are_named_and_byte_stable() {
        assert_eq!(Shape::parse("SHAPE_COMPOSITION"), Some(Shape::Composition));
        assert_eq!(Shape::parse("SHAPE_SCAN"), Some(Shape::Scan));
        assert_eq!(Shape::Composition.id(), "SHAPE_COMPOSITION");
        assert_eq!(Shape::Composition.description(), "Composition");
        assert_eq!(Shape::Scan.id(), "SHAPE_SCAN");
        assert_eq!(Shape::Scan.description(), "Scan");
        assert_eq!(
            composition_line([10, 101, 12], 45, 45, true),
            "Builder at 10 101 12: Composition, 45 cells, 45 placed, scan complete"
        );
        assert_eq!(
            scan_line([10, 101, 12], 27, 27, true),
            "Builder at 10 101 12: Scan, 27 cells, 27 placed, scan complete"
        );
    }

    #[test]
    fn a_scan_volume_replays_exactly_its_cells() {
        // A known 27-stone volume, written relative to the scanning Builder.
        let volume: Vec<ScanCell> = (0..3)
            .flat_map(|x| {
                (0..3).flat_map(move |y| {
                    (0..3).map(move |z| ScanCell {
                        relative: [x, y, z],
                        block: "minecraft:stone".to_owned(),
                    })
                })
            })
            .collect();
        let cells = scan_cells(&volume);
        assert_eq!(cells.len(), 27);
        assert_eq!(cells.min(), Some([0, 0, 0]));
        assert_eq!(cells.max(), Some([3, 3, 3]));
        assert!(cells.contains([1, 1, 1]));
        assert!(!cells.contains([3, 0, 0]), "the high corner is exclusive");
    }

    #[test]
    fn a_scan_cell_round_trips_through_its_saved_form() {
        let cell = ScanCell {
            relative: [-3, 2, 7],
            block: "minecraft:stone".to_owned(),
        };
        let saved = scan_cell_key(&cell);
        let read = scan_cell_from_key(&saved).expect("a saved scan cell reads back");
        assert_eq!(read, cell);
        assert_eq!(saved, "-3,2,7,minecraft:stone");
        assert_eq!(scan_cell_from_key("garbage"), None);
    }

    #[test]
    fn hud_fill_is_the_placed_fraction_of_the_cells() {
        assert!(
            (hud_fill(27, 24) - 24.0 / 27.0).abs() < 1e-6,
            "24 of 27 cells"
        );
        assert_eq!(hud_fill(27, 0), 0.0);
        assert_eq!(hud_fill(27, 27), 1.0);
        assert_eq!(
            hud_fill(27, 100),
            1.0,
            "a stalled count cannot exceed the box"
        );
        assert_eq!(hud_fill(0, 5), 0.0, "a cardless Builder has no bar");
    }

    #[test]
    fn hud_segments_are_one_per_cell_capped_at_the_bar_budget() {
        assert_eq!(hud_segments(0), 0);
        assert_eq!(hud_segments(1), 1);
        assert_eq!(hud_segments(27), 27);
        assert_eq!(hud_segments(200), HUD_MAX_SEGMENTS);
    }

    #[test]
    fn hud_segment_colours_follow_the_pass_progress() {
        // A 3x3x3 pass with 24 acted cells fills segments 0..24 and leaves the
        // other three as track; the magenta count is exactly the placed count.
        let filled: Vec<u32> = (0..27).map(|i| hud_colour(i, 27, 24)).collect();
        assert_eq!(filled.iter().filter(|&&c| c == HUD_FILL_ARGB).count(), 24);
        assert_eq!(filled.iter().filter(|&&c| c == HUD_TRACK_ARGB).count(), 3);
        assert_eq!(hud_colour(23, 27, 24), HUD_FILL_ARGB);
        assert_eq!(hud_colour(24, 27, 24), HUD_TRACK_ARGB);
        // A capped bar scales the same 100-of-200 progress to 32 of 64 cells.
        assert_eq!(hud_filled_segments(200, 100), 32);
        assert_eq!(hud_colour(31, 200, 100), HUD_FILL_ARGB);
        assert_eq!(hud_colour(32, 200, 100), HUD_TRACK_ARGB);
        assert_eq!(hud_filled_segments(0, 5), 0);
    }

    #[test]
    fn hud_line_names_the_same_numbers_the_status_readout_prints() {
        assert_eq!(
            hud_line(&HudProgress {
                cells: 27,
                placed: 24,
                skipped: 3,
                done: true
            }),
            "Builder 24/27 cells, 3 skipped, scan complete"
        );
        assert_eq!(
            hud_line(&HudProgress {
                cells: 27,
                placed: 0,
                skipped: 0,
                done: false
            }),
            "Builder 0/27 cells, building"
        );
        assert_eq!(
            hud_line(&HudProgress {
                cells: 0,
                placed: 0,
                skipped: 0,
                done: false
            }),
            "Builder 0/0 cells, no card"
        );
    }

    #[test]
    fn the_hilight_colour_is_a_declared_cyan_absent_from_the_arena() {
        assert_eq!(HILIGHT_ARGB, 0xFF00_FFFF);
        assert_ne!(HILIGHT_ARGB, HUD_FILL_ARGB, "distinct from the HUD bar");
    }

    #[test]
    fn one_hilight_box_is_drawn_per_acted_cell_capped_at_the_budget() {
        assert_eq!(
            hilight_box_count(0, 5),
            0,
            "a cardless Builder has no boxes"
        );
        assert_eq!(hilight_box_count(27, 9), 9);
        assert_eq!(hilight_box_count(27, 27), 27);
        assert_eq!(hilight_box_count(27, 100), 27, "no more boxes than cells");
        assert_eq!(hilight_box_count(200, 50), 50, "under the budget");
        assert_eq!(
            hilight_box_count(200, 100),
            HILIGHT_MAX_BOXES,
            "capped at 64"
        );
        assert_eq!(hilight_box_count(200, 200), HILIGHT_MAX_BOXES);
    }

    #[test]
    fn hilight_boxes_are_distinct_coplanar_squares_above_the_builder() {
        let anchor = [10.0, 64.0, -7.0];
        let a = hilight_box_edges(0, anchor);
        let b = hilight_box_edges(1, anchor);
        assert_eq!(a.len(), 8, "four edges, two endpoints each");
        assert!(a.iter().all(|p| p[2] == anchor[2] + 0.5), "a flat square");
        assert!(
            (((a[0][0] - b[0][0]).abs() - HILIGHT_STEP).abs() < 1e-9),
            "consecutive boxes are one step apart"
        );
        assert!(
            ((a[3][0] - a[0][0] - 2.0 * HILIGHT_HALF).abs() < 1e-9),
            "the square's width is twice its half-extent"
        );
        let second_row = hilight_box_edges(HILIGHT_COLS, anchor);
        assert!(
            second_row[0][1] < a[0][1],
            "the ninth box starts a row below"
        );
        assert!(a.iter().all(|p| p.iter().all(|v| v.is_finite())));
    }

    #[test]
    fn gui_restart_clears_progress_done_refusal_and_cursor() {
        let before = GuiState {
            progress: Progress {
                placed: 24,
                skipped: 3,
                voided: 2,
            },
            done: true,
            refusal: Some(Refusal {
                at: [1, 2, 3],
                reason: RefusalReason::NoPower,
            }),
            cursor: Some([4, 5, 6]),
        };
        let after = gui_restart(before);
        assert_eq!(after.progress, Progress::default());
        assert!(!after.done, "a restarted pass is not finished");
        assert_eq!(after.refusal, None);
        assert_eq!(after.cursor, None, "the walk starts at the top again");
    }

    #[test]
    fn gui_restart_on_a_fresh_builder_stays_fresh() {
        let fresh = GuiState::default();
        assert_eq!(gui_restart(fresh), GuiState::default());
    }

    #[test]
    fn gui_button_hit_test_names_only_the_restart_button() {
        let [x, y, w, h] = GUI_RESTART_RECT;
        assert_eq!(gui_button_at([x, y]), Some(GUI_BUTTON_RESTART));
        assert_eq!(
            gui_button_at([x + w - 0.5, y + h - 0.5]),
            Some(GUI_BUTTON_RESTART)
        );
        assert_eq!(gui_button_at([x + w, y]), None);
        assert_eq!(gui_button_at([0.0, 0.0]), None);
        assert_eq!(gui_button_at([x - 1.0, y + 2.0]), None);
    }

    #[test]
    fn gui_energy_data_scales_into_the_data_slot_range() {
        assert_eq!(gui_energy_data(0), 0);
        assert_eq!(gui_energy_data(999), 0);
        assert_eq!(gui_energy_data(1_000), 1);
        assert_eq!(gui_energy_data(500_000), 500);
        assert_eq!(gui_energy_data(ENERGY_CAPACITY as u32), 1_000);
        assert_eq!(
            gui_energy_data(u32::MAX),
            1_000,
            "an over-full buffer clamps to the bar's top"
        );
    }

    #[test]
    fn gui_layout_has_the_jars_two_slots_and_the_button_inside_the_screen() {
        assert_eq!(GUI_SLOTS, 2, "the card slot and the filter slot");
        assert_eq!(gui_slot_positions().len(), GUI_SLOTS);
        for [x, y] in gui_slot_positions() {
            assert!(
                x >= 0.0 && x + 18.0 <= GUI_WIDTH && y >= 0.0 && y + 18.0 <= GUI_HEIGHT,
                "slot {x},{y} fits the {GUI_WIDTH}x{GUI_HEIGHT} screen"
            );
        }
        let [x, y, w, h] = GUI_RESTART_RECT;
        assert!(x >= 0.0 && y >= 0.0 && x + w <= GUI_WIDTH && y + h <= GUI_HEIGHT);
        assert!(
            y + h <= GUI_INVENTORY_Y,
            "the button sits above the player inventory"
        );
        for [sx, sy] in gui_slot_positions() {
            assert!(
                sy + 18.0 <= y || sy >= y + h,
                "no slot hides under the button"
            );
            let _ = sx;
        }
    }

    // --- scanner / composer / projector blocks (0.2.18, gap 6) -------------

    #[test]
    fn the_scanner_clamps_to_the_jars_scanner_limits() {
        // `ScannerConfiguration.maxScannerDimension` = 512, `maxScannerOffset` = 2048;
        // `ShapeCardItem.clampDimension` clamps to [0, limit], `clampOffset` to ±limit.
        assert_eq!(scanner_clamp_dimension([513, -5, 512]), [512, 0, 512]);
        assert_eq!(scanner_clamp_dimension([3, 3, 3]), [3, 3, 3]);
        assert_eq!(scanner_clamp_offset([2049, -2049, 6]), [2048, -2048, 6]);
        assert_eq!(SCANNER_MAX_DIMENSION, 512);
        assert_eq!(SCANNER_MAX_OFFSET, 2048);
        assert_eq!(SCANNER_SURFACE_PER_TICK, 262_144);
    }

    #[test]
    fn the_scanner_progress_is_the_jars_percent_and_minus_one_when_idle() {
        // `ScannerTileEntity.getScanProgress`: progressBusy, -1 while no scan runs,
        // else (x - tl.x) * 100 / max(1, dimX).
        assert_eq!(scanner_progress(None, 10, 3), -1);
        assert_eq!(scanner_progress(Some(10), 10, 3), 0);
        assert_eq!(scanner_progress(Some(11), 10, 3), 33);
        assert_eq!(scanner_progress(Some(13), 10, 3), 100);
        assert_eq!(
            scanner_progress(Some(10), 10, 0),
            0,
            "dimX 0 divides by max(1, dimX)"
        );
    }

    fn composer_box(offset: [i32; 3]) -> Card {
        Card {
            shape: Shape::Box,
            solid: true,
            dimension: [3, 3, 3],
            offset,
            ..Card::default()
        }
    }

    #[test]
    fn the_composer_collects_nonempty_tabs_in_order_with_their_modifiers() {
        // `ComposerTileEntity.updateOutput`: slots 1..=9 in order, empties skipped,
        // each non-empty card copied with its slot's modifier set into it.
        let inputs = [
            Some(ComposerInput {
                card: composer_box([0, 0, 0]),
                operation: ShapeOperation::Union,
                modifier: Modifier::default(),
                ghost: None,
            }),
            None,
            Some(ComposerInput {
                card: composer_box([2, 0, 0]),
                operation: ShapeOperation::Subtract,
                modifier: Modifier {
                    rotation: Rotation::Y,
                    flip_y: true,
                },
                ghost: None,
            }),
        ];
        let children = composer_children(&inputs);
        assert_eq!(children.len(), 2, "the empty tab contributes no child");
        assert_eq!(children[0].card.offset, [0, 0, 0]);
        assert_eq!(children[0].operation, ShapeOperation::Union);
        assert_eq!(children[1].card.offset, [2, 0, 0]);
        assert_eq!(children[1].operation, ShapeOperation::Subtract);
        assert_eq!(
            children[1].card.modifier,
            Modifier {
                rotation: Rotation::Y,
                flip_y: true,
            },
            "the slot modifier is set into the child card copy"
        );
        assert_eq!(composition_cells(&children).len(), 18, "27 - 9 shared face");
    }

    #[test]
    fn the_projector_int_readouts_are_the_jars() {
        // Defaults: verticalOffset 0.2f -> offsetInt round(0.2 * 20) = 4;
        // scale 0.01f -> scaleInt round(20 * ln(1 + (0.01-0.001)/0.1 * 147.4131)) = 53.
        assert_eq!(projector_offset_int(0.2), 4);
        assert_eq!(projector_scale_int(0.01), 53);
        assert_eq!(PROJECTOR_DEFAULT_OFFSET_INT, 4);
        assert_eq!(PROJECTOR_DEFAULT_SCALE_INT, 53);
        // The inverse mapping the GUI slider uses (`setScaleInt`): int 53 reads back ~0.01.
        let back = projector_scale_of_int(53);
        assert!((back - 0.01).abs() < 0.002, "scale of int 53 is {back}");
        assert_eq!(projector_scale_int(back), 53, "the int mapping round-trips");
    }

    #[test]
    fn a_projector_step_moves_one_int_toward_its_destination() {
        // `handleOpcode` OFFSET/ROT/SCALE: one step of ±1 toward the destination
        // value per tick, holding still once reached.
        assert_eq!(projector_step(4, 10), 5);
        assert_eq!(projector_step(10, 4), 9);
        assert_eq!(projector_step(7, 7), 7);
        assert_eq!(projector_step(53, 146), 54);
    }

    #[test]
    fn auto_rotate_advances_the_angle_one_degree_a_tick_and_wraps_at_360() {
        // `ProjectorTileEntity.tickClient`: while on, angle += 1.0 and
        // angle >= 360 resets to 0 (not a modulo).
        assert_eq!(projector_angle_tick(0, 0, true), 1);
        assert_eq!(projector_angle_tick(41, 0, true), 42);
        assert_eq!(projector_angle_tick(358, 0, true), 359);
        assert_eq!(projector_angle_tick(359, 0, true), 0);
        assert_eq!(projector_angle_tick(-1, 0, true), 0);
    }

    #[test]
    fn auto_rotate_off_holds_the_angle_and_chases_the_destination() {
        assert_eq!(projector_angle_tick(359, 359, false), 359);
        assert_eq!(projector_angle_tick(0, 0, false), 0);
        assert_eq!(projector_angle_tick(0, 90, false), 1);
        assert_eq!(projector_angle_tick(90, 0, false), 89);
    }

    #[test]
    fn auto_rotate_on_does_not_chase_the_manual_destination() {
        // While on, the advance replaces the destination chase (chase-then-
        // advance would net to a standstill at the destination); the manual
        // destination resumes when the toggle goes off.
        assert_eq!(projector_angle_tick(10, 350, true), 11);
        assert_eq!(projector_angle_tick(350, 10, true), 351);
        assert_eq!(projector_angle_tick(11, 350, false), 12);
    }

    #[test]
    fn the_three_machine_readouts_are_byte_stable() {
        assert_eq!(
            scanner_line([10, 101, 12], [3, 3, 3], [6, 2, 0], 100, 27, true, true),
            "Scanner at 10 101 12: dim 3x3x3 offset 6 2 0 centre 16 103 12, \
             progress 100, 27 cells, scan complete, output card ready"
        );
        assert_eq!(
            composer_line([10, 101, 12], 2, Some(45)),
            "Composer at 10 101 12: 2 children, 45 cells"
        );
        assert_eq!(
            composer_line([10, 101, 12], 0, None),
            "Composer at 10 101 12: 0 children, no output card"
        );
        assert_eq!(
            projector_line(
                [10, 101, 12],
                &ProjectorStatus {
                    active: true,
                    projecting: true,
                    cells: 27,
                    offset_int: 4,
                    scale_int: 53,
                    angle_int: 0,
                }
            ),
            "Projector at 10 101 12: projecting 27 cells, offset 4, scale 53, angle 0"
        );
        assert_eq!(
            projector_line(
                [10, 101, 12],
                &ProjectorStatus {
                    active: false,
                    projecting: false,
                    cells: 0,
                    offset_int: 4,
                    scale_int: 53,
                    angle_int: 0,
                }
            ),
            "Projector at 10 101 12: idle, no shape card, offset 4, scale 53, angle 0"
        );
    }

    #[test]
    fn projector_planes_for_a_plain_solid_box_are_its_centred_shell() {
        // The jar's `getRenderPositions` with `optimizeRenderShell` (a solid
        // card) emits a cell only when it is on the box boundary or
        // `isVisible` (a neighbour is clear); a plain formula's last state is
        // null, so its palette value is 0, which the client decodes to the
        // SUPPORT block and `COL_DEFAULT`. The card's own offset centres the
        // shape at the projector, it does not shift the planes.
        let mut plain = card(Shape::Box, true, [3, 3, 3]);
        plain.offset = [6, 0, 0];
        let cells = projector_plane_cells(plain, &[], &[], 8192);
        assert_eq!(cells.len(), 26, "27 cells minus the one interior cell");
        assert!(
            cells.iter().all(|cell| cell.block.is_none()),
            "a plain formula carries no palette block: every plane is COL_DEFAULT"
        );
        assert!(
            cells
                .iter()
                .all(|cell| cell.relative.iter().all(|axis| (-1..=1).contains(axis))),
            "the planes are centred on the projector, not shifted by the card offset"
        );
        assert!(
            !cells.iter().any(|cell| cell.relative == [0, 0, 0]),
            "the centre cell has no clear neighbour and is culled"
        );
        assert_eq!(
            projector_plane_cells(plain, &[], &[], 10).len(),
            10,
            "the submit budget caps the emitted planes"
        );
    }

    #[test]
    fn projector_planes_for_a_hollow_box_keep_every_shell_cell() {
        // A hollow card's ShapeID is not solid, so the jar sends every cell
        // of the corrected (border-only) formula: 98 for a hollow 5x5x5.
        let cells = projector_plane_cells(card(Shape::Box, false, [5, 5, 5]), &[], &[], 8192);
        assert_eq!(cells.len(), 98);
        assert!(cells.iter().all(|cell| cell.block.is_none()));
    }

    #[test]
    fn projector_planes_for_a_composition_cull_only_interior_cells() {
        // Two unioned 3x3x3 children (offsets 0 and 2) cover 45 cells; the
        // two box centres and the shared face's centre have every neighbour
        // inside the union, so the jar's visibility test culls exactly those
        // three. Ghost-less plain children carry no palette block.
        let mut parent = card(Shape::Composition, true, [3, 3, 3]);
        parent.offset = [6, 2, 0];
        let children = [
            box_child([0, 0, 0], ShapeOperation::Union),
            box_child([2, 0, 0], ShapeOperation::Union),
        ];
        let cells = projector_plane_cells(parent, &children, &[], 8192);
        assert_eq!(cells.len(), 42, "45 union cells minus 3 interior cells");
        assert!(cells.iter().all(|cell| cell.block.is_none()));
        for culled in [[0, 0, 0], [1, 0, 0], [2, 0, 0]] {
            assert!(
                !cells.iter().any(|cell| cell.relative == culled),
                "interior cell {culled:?} is culled"
            );
        }
        assert!(
            cells.iter().all(|cell| cell
                .relative
                .iter()
                .zip([(-1..=3), (-1..=1), (-1..=1)])
                .all(|(axis, range)| range.contains(axis))),
            "the parent offset is subtracted: planes centre on the projector"
        );
    }

    #[test]
    fn projector_planes_for_a_scan_carry_the_scanned_blocks() {
        // A scan formula's last state is the scanned block, so its palette
        // value names that block instead of the default.
        let volume = [
            ScanCell {
                relative: [0, 0, 0],
                block: "minecraft:stone".to_owned(),
            },
            ScanCell {
                relative: [1, 0, 0],
                block: "minecraft:dirt".to_owned(),
            },
        ];
        let cells = projector_plane_cells(card(Shape::Scan, true, [3, 3, 3]), &[], &volume, 8192);
        assert_eq!(cells.len(), 2);
        assert_eq!(cells[0].block.as_deref(), Some("minecraft:stone"));
        assert_eq!(cells[1].block.as_deref(), Some("minecraft:dirt"));
    }

    #[test]
    fn the_composer_stamps_the_ghost_material_from_the_ghost_slot() {
        // `ComposerTileEntity.updateOutput` copies each tab card, sets its
        // modifier and stamps the ghost slot's material onto the child
        // (`ShapeCardItem.setGhostMaterial`); an empty ghost slot leaves the
        // child's `ghostBlock` empty.
        let ghosted = composer_children(&[Some(ComposerInput {
            card: Card::default(),
            operation: ShapeOperation::Union,
            modifier: Modifier::default(),
            ghost: Some("minecraft:stone".to_owned()),
        })]);
        assert_eq!(ghosted.len(), 1);
        assert_eq!(ghosted[0].ghost.as_deref(), Some("minecraft:stone"));
        let plain = composer_children(&[Some(ComposerInput {
            card: Card::default(),
            operation: ShapeOperation::Union,
            modifier: Modifier::default(),
            ghost: None,
        })]);
        assert_eq!(plain[0].ghost, None, "no ghost slot, no ghost material");
    }

    #[test]
    fn projector_planes_wear_the_winning_childs_ghost_block() {
        // Two disjoint 3x3x3 union children; the second wears stone. Each
        // solid box emits its 26-cell shell: the plain child's planes stay
        // palette 0 (None), the ghost child's name the stone block.
        let parent = card(Shape::Composition, true, [3, 3, 3]);
        let mut ghost_child = box_child([3, 0, 0], ShapeOperation::Union);
        ghost_child.ghost = Some("minecraft:stone".to_owned());
        let children = [box_child([-3, 0, 0], ShapeOperation::Union), ghost_child];
        let cells = projector_plane_cells(parent, &children, &[], 8192);
        assert_eq!(cells.len(), 52, "two 26-cell shells");
        let stone: Vec<_> = cells
            .iter()
            .filter(|cell| cell.block.as_deref() == Some("minecraft:stone"))
            .collect();
        assert_eq!(stone.len(), 26, "the ghost child's whole shell wears stone");
        assert!(
            stone.iter().all(|cell| cell.relative[0] >= 2),
            "stone planes sit on the ghost child (x 2..=4 centred)"
        );
        assert!(
            cells
                .iter()
                .filter(|cell| cell.relative[0] < 0)
                .all(|cell| cell.block.is_none()),
            "the plain child's planes carry no palette block"
        );
    }

    #[test]
    fn a_later_union_child_overwrites_the_ghost_winner() {
        // `FormulaComposition.isInside` UNION: a hit assigns that child's
        // ghost state (or its last state when it has none) over any earlier
        // winner. The ghosted first child's dirt therefore survives only on
        // cells the plain second child does not also cover.
        let parent = card(Shape::Composition, true, [3, 3, 3]);
        let mut first = box_child([0, 0, 0], ShapeOperation::Union);
        first.ghost = Some("minecraft:dirt".to_owned());
        let children = [first, box_child([2, 0, 0], ShapeOperation::Union)];
        let cells = projector_plane_cells(parent, &children, &[], 8192);
        let at = |pos: [i32; 3]| {
            cells
                .iter()
                .find(|cell| cell.relative == pos)
                .map(|cell| cell.block.as_deref())
        };
        assert_eq!(
            at([1, 1, 0]),
            Some(None),
            "the shared face wears the later (plain) child's null state"
        );
        assert_eq!(
            at([-1, 0, 0]),
            Some(Some("minecraft:dirt")),
            "a first-child-only cell keeps its ghost dirt"
        );
        assert_eq!(
            at([3, 0, 0]),
            Some(None),
            "a second-child-only cell is plain"
        );
    }

    #[test]
    fn an_intersect_child_keeps_the_first_winners_ghost() {
        // INTERSECT assigns a state only while `blockState` is still null, so
        // the first child's ghost (stone) wins the shared face over the
        // intersecting child's dirt, and the composition is the 9-cell face.
        let parent = card(Shape::Composition, true, [3, 3, 3]);
        let mut first = box_child([0, 0, 0], ShapeOperation::Union);
        first.ghost = Some("minecraft:stone".to_owned());
        let mut second = box_child([2, 0, 0], ShapeOperation::Intersect);
        second.ghost = Some("minecraft:dirt".to_owned());
        let children = [first, second];
        assert_eq!(
            composition_cells_at(&children, [0, 0, 0]).len(),
            9,
            "the intersect is the shared 3x3 face"
        );
        let cells = projector_plane_cells(parent, &children, &[], 8192);
        assert_eq!(cells.len(), 9, "a flat face has no interior cell to cull");
        assert!(
            cells
                .iter()
                .all(|cell| cell.block.as_deref() == Some("minecraft:stone")),
            "every plane of the face wears the first child's ghost stone"
        );
    }

    #[test]
    fn the_projector_default_colour_is_the_jars_col_default() {
        // `ShapeBlockInfo.COL_DEFAULT` (0.5, 0.3, 0.5) is the colour of the
        // SUPPORT state a palette value of 0 decodes to; packed 0xRRGGBB it
        // is 0x7F4C7F.
        assert_eq!(PROJECTOR_DEFAULT_COLOUR, [0.5, 0.3, 0.5]);
        assert_eq!(PROJECTOR_DEFAULT_TINT, 0x007F_4C7F);
    }

    #[test]
    fn the_jars_grayscale_luminance_weights_are_021_072_007() {
        // `ShapeRenderer.renderPlaneImmediate`: when the projector's
        // `grayscale` flag is on, a plane's colour becomes
        // lum = 0.21*r + 0.72*g + 0.07*b (f32, that order), then r = g = b = lum.
        assert_eq!(projector_grey_colour([1.0, 0.0, 0.0]), [0.21, 0.21, 0.21]);
        assert_eq!(projector_grey_colour([0.0, 1.0, 0.0]), [0.72, 0.72, 0.72]);
        assert_eq!(projector_grey_colour([0.0, 0.0, 1.0]), [0.07, 0.07, 0.07]);
        assert_eq!(projector_grey_colour([0.0, 0.0, 0.0]), [0.0, 0.0, 0.0]);
        let white = projector_grey_colour([1.0, 1.0, 1.0]);
        assert!(
            white.iter().all(|channel| (channel - 1.0).abs() < 1e-6),
            "white stays white under the jar weights: {white:?}"
        );
    }

    #[test]
    fn grayscale_maps_col_default_to_the_jars_grey() {
        // 0.21*0.5 + 0.72*0.3 + 0.07*0.5 = 0.356: the plain formula card's
        // purple planes draw grey when the toggle is on.
        let grey = projector_grey_colour(PROJECTOR_DEFAULT_COLOUR);
        assert_eq!(grey[0], grey[1], "grey channels are equal: {grey:?}");
        assert_eq!(grey[1], grey[2], "grey channels are equal: {grey:?}");
        assert!(
            (grey[0] - 0.356).abs() < 0.001,
            "COL_DEFAULT greys to 0.356, got {}",
            grey[0]
        );
        assert_eq!(projector_tint(grey), PROJECTOR_GREY_TINT);
        assert_eq!(PROJECTOR_GREY_TINT, 0x005A_5A5A);
    }

    #[test]
    fn the_tint_packing_matches_the_jars_col_default() {
        // The packing slice 19 uses (channel*255 truncated) reproduces the
        // hand-packed COL_DEFAULT tint, so the grey tint packed the same way
        // is the jar's grey.
        assert_eq!(
            projector_tint(PROJECTOR_DEFAULT_COLOUR),
            PROJECTOR_DEFAULT_TINT
        );
    }

    #[test]
    fn the_tint_selector_honours_the_grayscale_toggle() {
        // Default off (the jar constructor's `grayscale = false`): COL_DEFAULT.
        // On (GRAYON): the grey of COL_DEFAULT.
        assert_eq!(projector_plane_tint(false), PROJECTOR_DEFAULT_TINT);
        assert_eq!(projector_plane_tint(true), PROJECTOR_GREY_TINT);
        assert_ne!(
            projector_plane_tint(true),
            projector_plane_tint(false),
            "the toggle must change the drawn tint"
        );
    }

    #[test]
    fn the_projector_sound_volume_is_the_jars_config_default_gated_by_the_toggle() {
        // The jar's `ScannerConfiguration.baseProjectorVolume` default is 0.4
        // ("The volume for the projector sound (0.0 is off)"), and the
        // projector's `sound` toggle defaults on: on plays at that volume,
        // off is silent.
        assert_eq!(PROJECTOR_SOUND_VOLUME, 0.4);
        assert_eq!(projector_sound_volume(true), PROJECTOR_SOUND_VOLUME);
        assert_eq!(projector_sound_volume(false), 0.0);
        assert_ne!(
            projector_sound_volume(true),
            projector_sound_volume(false),
            "the toggle must select between the jar volume and silence"
        );
    }

    #[test]
    fn the_cell_draw_selector_follows_the_jars_render_block_models_branch() {
        // The jar's renderShapeInWorld branch: renderBlockModels on draws the
        // block model for every cell (a ghost/scan cell's own block, else the
        // dummy SUPPORT state every palette-0 cell decodes to); off draws
        // every cell's tinted plane (the MapColor colour since the id-to-RGB
        // read landed, COL_DEFAULT for palette 0).
        assert_eq!(
            projector_cell_draw(false),
            ProjectorCellDraw::Plane,
            "off: tinted planes, plain and ghost cells alike"
        );
        assert_eq!(
            projector_cell_draw(true),
            ProjectorCellDraw::Model,
            "on: every cell's block model"
        );
    }

    #[test]
    fn a_map_pixel_packs_the_colour_id_and_its_shade() {
        // `MapColor.getColorFromPackedId` reads the upper 6 bits as the
        // palette id and the lower 2 as the shade index.
        assert_eq!(map_pixel(0, 0), 0);
        assert_eq!(map_pixel(1, 2), 6, "grass base shade: (1 << 2) | 2");
        assert_eq!(
            map_pixel(11, MAP_COLOUR_BASE_SHADE),
            46,
            "stone: (11 << 2) | 2"
        );
        assert_eq!(map_pixel(61, 3), 247, "the last id, the darkest shade");
        assert_eq!(map_pixel(4, 6), 18, "a shade above 3 wraps in its two bits");
    }

    #[test]
    fn a_map_colour_decodes_its_rgba_bytes_over_255() {
        // The id-to-RGB read: `MapColor.col` bytes over 255, the float
        // `ShapeBlockInfo.getColor` tints a plane with.
        assert_eq!(
            projector_map_colour([127, 178, 56, 255]),
            [127.0 / 255.0, 178.0 / 255.0, 56.0 / 255.0],
            "grass 0x7FB238"
        );
        assert_eq!(projector_map_colour([0, 0, 0, 0]), [0.0, 0.0, 0.0]);
        assert_eq!(
            projector_map_colour([112, 112, 112, 255]),
            [112.0 / 255.0; 3],
            "stone 0x707070"
        );
    }

    #[test]
    fn the_jars_clamp_replaces_only_channels_that_overshoot() {
        // `ShapeBlockInfo.getColor`: per channel, `c * 1.2 > 1.0` -> 0.825.
        assert_eq!(
            projector_colour_clamp([1.0, 0.5, 0.9]),
            [0.825, 0.5, 0.825],
            "0.9 * 1.2 = 1.08 overshoots; 0.5 * 1.2 = 0.6 does not"
        );
        assert_eq!(
            projector_colour_clamp(PROJECTOR_COLOUR_LAVA),
            PROJECTOR_COLOUR_LAVA,
            "lava's 0.831 * 1.2 = 0.998 stays"
        );
        assert_eq!(
            projector_colour_clamp(PROJECTOR_DEFAULT_COLOUR),
            PROJECTOR_DEFAULT_COLOUR,
            "COL_DEFAULT passes unchanged"
        );
    }

    #[test]
    fn the_block_colour_rule_is_the_jars_identity_overrides_then_map_colour() {
        // Block identity overrides first: lava, the three nether-brick
        // blocks, then this package's support block back to COL_DEFAULT.
        assert_eq!(
            projector_block_colour(Some("minecraft:lava"), Some([1, 2, 3, 255])),
            PROJECTOR_COLOUR_LAVA
        );
        for id in [
            "minecraft:nether_bricks",
            "minecraft:nether_brick_fence",
            "minecraft:nether_brick_stairs",
        ] {
            assert_eq!(
                projector_block_colour(Some(id), Some([1, 2, 3, 255])),
                PROJECTOR_COLOUR_NETHERBRICK,
                "{id} keeps the jar's nether-brick constant"
            );
        }
        assert_eq!(
            projector_block_colour(Some("rftoolsbuilder:support"), Some([255, 0, 0, 255])),
            PROJECTOR_DEFAULT_COLOUR,
            "the jar special-cases its SUPPORT block"
        );
        // Everything else is the block's MapColor, clamped.
        assert_eq!(
            projector_block_colour(Some("minecraft:grass_block"), Some([127, 178, 56, 255])),
            [127.0 / 255.0, 178.0 / 255.0, 56.0 / 255.0]
        );
        // A palette-0 cell (no block) is COL_DEFAULT, and so is an
        // unresolvable state: the jar's setup path leaves it palette 0.
        assert_eq!(projector_block_colour(None, None), PROJECTOR_DEFAULT_COLOUR);
        assert_eq!(
            projector_block_colour(Some("minecraft:stone"), None),
            PROJECTOR_DEFAULT_COLOUR
        );
        // Pure red is the clamp's visible case: 1.0 -> 0.825 -> 0xD20000.
        let red = projector_block_colour(Some("minecraft:redstone_block"), Some([255, 0, 0, 255]));
        assert_eq!(red, [0.825, 0.0, 0.0]);
        assert_eq!(projector_tint(red), 0x00D2_0000);
    }

    #[test]
    fn a_plane_greyscales_its_map_colour_when_the_toggle_is_on() {
        let grass = Some("minecraft:grass_block");
        let rgba = Some([127, 178, 56, 255]);
        let colour = projector_plane_colour(grass, rgba, false);
        assert_eq!(colour, [127.0 / 255.0, 178.0 / 255.0, 56.0 / 255.0]);
        let grey = projector_plane_colour(grass, rgba, true);
        let lum = 0.21 * (127.0 / 255.0) + 0.72 * (178.0 / 255.0) + 0.07 * (56.0 / 255.0);
        assert_eq!(grey, [lum; 3], "the jar's luminance on every channel");
        assert!(
            (grey[0] - 0.622_5).abs() < 0.001,
            "grass greys to 0.6225, got {}",
            grey[0]
        );
        assert_eq!(
            projector_plane_colour(None, None, false),
            PROJECTOR_DEFAULT_COLOUR
        );
        assert_eq!(
            projector_plane_tint_for(None, None, false),
            PROJECTOR_DEFAULT_TINT
        );
    }

    #[test]
    fn the_rgb_readout_names_the_state_id_rgba_and_clamped_tint() {
        assert_eq!(
            map_colour_line("minecraft:grass_block", 1, [127, 178, 56, 255]),
            "minecraft:grass_block: map colour 1, rgba 7fb238ff, tint 7fb238"
        );
        assert_eq!(
            map_colour_line("minecraft:redstone_block", 4, [255, 0, 0, 255]),
            "minecraft:redstone_block: map colour 4, rgba ff0000ff, tint d20000"
        );
    }

    #[test]
    fn the_card_screen_cycles_every_shape_in_order_and_wraps() {
        let mut edit = CardEdit::of(Card::default());
        assert_eq!(edit.shape, Shape::Box, "a fresh card starts on the box");
        let mut seen = vec![edit.shape];
        for _ in 1..Shape::ALL.len() {
            seen.push(edit.next_shape());
        }
        assert_eq!(seen, Shape::ALL.to_vec(), "every shape, in order");
        assert_eq!(edit.next_shape(), Shape::Box, "the cycle wraps");
    }

    #[test]
    fn the_card_screen_toggles_between_solid_and_hollow() {
        let mut edit = CardEdit::of(Card::default());
        assert!(edit.solid, "the jar's default is solid");
        assert!(!edit.toggle_solid());
        assert!(!edit.solid);
        assert!(edit.toggle_solid());
        assert!(edit.solid);
    }

    #[test]
    fn a_card_edit_round_trips_through_its_wire_text() {
        let edit = CardEdit {
            shape: Shape::Torus,
            solid: false,
            dimension: [7, 3, 11],
            offset: [-4, 2, 9],
        };
        assert_eq!(CardEdit::decode(&edit.encode()), Some(edit));
        assert_eq!(CardEdit::decode("not a card"), None);
        let solid = CardEdit {
            solid: true,
            ..edit
        };
        assert_eq!(CardEdit::decode("Torus|1|7 3 11|-4 2 9"), Some(solid));
        // The solid flag is exactly 0 or 1, and a vector is exactly three numbers.
        assert_eq!(CardEdit::decode("Torus|2|7 3 11|-4 2 9"), None);
        assert_eq!(CardEdit::decode("Torus|0|7 3|-4 2 9"), None);
    }

    #[test]
    fn a_card_edit_keeps_the_type_void_list_and_turn() {
        let mut card = Card {
            kind: CardKind::Quarry(Quarry::ALL[1]),
            tag_matching: true,
            ..Card::default()
        };
        card.modifier = Modifier {
            rotation: Rotation::Y,
            flip_y: true,
        };
        let kind = card.kind;
        let modifier = card.modifier;
        let edit = CardEdit {
            shape: Shape::Sphere,
            solid: false,
            dimension: [3, 3, 3],
            offset: [1, 2, 3],
        };
        edit.apply_to(&mut card)
            .expect("a 3x3x3 sphere is a valid card");
        assert_eq!(card.shape, Shape::Sphere);
        assert!(!card.solid);
        assert_eq!(card.dimension, [3, 3, 3]);
        assert_eq!(card.offset, [1, 2, 3]);
        assert_eq!(card.kind, kind);
        assert!(card.tag_matching);
        assert_eq!(card.modifier, modifier);
    }

    #[test]
    fn a_card_edit_refuses_a_box_over_the_cards_limit() {
        let mut card = Card::default();
        let edit = CardEdit {
            shape: Shape::Box,
            solid: true,
            dimension: [512, 512, 512],
            offset: [0, 0, 0],
        };
        assert_eq!(
            edit.apply_to(&mut card),
            Err(CardError::TooLarge {
                cells: 134_217_728,
                limit: MAX_CARD_CELLS,
            })
        );
        assert_eq!(card, Card::default(), "a refused edit writes nothing");
    }

    #[test]
    fn the_card_screen_parses_and_clamps_its_fields() {
        assert_eq!(parse_dimension(" 5 7 9 "), Some([5, 7, 9]));
        assert_eq!(parse_dimension("999 0 -3"), Some([MAX_DIMENSION, 0, 0]));
        assert_eq!(parse_dimension("5 5"), None, "two numbers");
        assert_eq!(parse_dimension("5 5 5 5"), None, "four numbers");
        assert_eq!(parse_dimension("5 x 5"), None, "a word");
        assert_eq!(parse_dimension(""), None);
        assert_eq!(parse_offset("-999 0 0"), Some([-MAX_OFFSET, 0, 0]));
        assert_eq!(parse_offset("999 0 0"), Some([MAX_OFFSET, 0, 0]));
        assert_eq!(parse_offset("1 2"), None, "two numbers");
        assert_eq!(parse_offset(""), None);
    }

    #[test]
    fn the_card_screen_summary_names_shape_solidity_size_and_offset() {
        let edit = CardEdit {
            shape: Shape::Sphere,
            solid: false,
            dimension: [3, 5, 7],
            offset: [1, -2, 3],
        };
        assert_eq!(edit.summary(), "Sphere (Hollow) 3x5x7 offset 1 -2 3");
    }

    // --- fake-player placement (slice 33) --------------------------------

    #[test]
    fn the_fake_actors_uuid_is_stable_and_differs_from_the_ticket_owner() {
        assert_eq!(fake_actor_uuid([1, 2, 3]), fake_actor_uuid([1, 2, 3]));
        assert_ne!(fake_actor_uuid([1, 2, 3]), fake_actor_uuid([1, 2, 4]));
        assert_ne!(
            fake_actor_uuid([1, 2, 3]),
            ticket_owner([1, 2, 3]),
            "the actor and the chunk ticket are different owners"
        );
        assert!((1..=16).contains(&FAKE_ACTOR_NAME.len()));
        assert!(FAKE_ACTOR_NAME.chars().all(|c| c.is_ascii_graphic()));
    }

    #[test]
    fn a_player_turn_write_is_charged_and_a_refusal_falls_back() {
        assert_eq!(place_result(PlayerPlace::Written), PlaceResult::Placed);
        assert_eq!(place_result(PlayerPlace::Refused), PlaceResult::Fallback);
    }

    #[test]
    fn an_unchanged_cell_gives_the_item_back() {
        assert_eq!(
            place_result(PlayerPlace::Unchanged),
            PlaceResult::Lost,
            "the cell already held the state: the extracted item goes back"
        );
    }
}

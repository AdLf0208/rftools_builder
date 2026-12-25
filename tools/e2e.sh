#!/usr/bin/env bash
# In-game check for RFTools Builder slice 1: the Builder and its shape card.
#
# Default run (offscreen, creative, a stone platform in the Overworld):
#   1. `rftoolsbuilder:builder` places, faces a side, and answers
#      `/rftoolsbuilder status` with `no shape card`;
#   2. CONTROL A — with no card, 60 ticks place nothing: the readout still says
#      `no shape card`.
#   3. `/rftoolsbuilder shape box 3 3 3` on a held card writes the card, and a
#      right click with it installs it into the Builder;
#   4. a chest above the Builder holds 64 stone; the Builder takes them from
#      there and fills its own 3×3×3 box — 24 cells are built, because the
#      Builder itself, the chest above it and the pedestal under the box cannot
#      take a block;
#   5. the status line reads `Box (Solid) 3x3x3 offset 0 0 0, 27 cells,
#      24 placed, scan complete`;
#   6. the chest lost exactly 24 stone (64 -> 40);
#   7. CONTROL B — a 5×5×5 HOLLOW box: a corner cell is stone and the middle of
#      an edge is air; the readout says `Box (Hollow) 5x5x5 ... 98 cells`;
#   8. sneaking with an empty hand takes the card back, and the status returns
#      to `no shape card`;
#   9. quitting and relaunching the same world keeps the placed blocks;
#   10. the carried recipes: the shape card and the Builder are crafted in a real
#       crafting table (`tools/craft_check.py`), each with its declared id and
#       count, its distinctive ingredient consumed, the grid emptied, and a
#       wrong-ingredient control that leaves the result empty; the game log must
#       carry no `recipes: invalid ingredient` line (a rejected recipe prints one
#       and is dropped, so no craft can see it);
#   11. a box outside the world border builds 0 cells and the chest keeps every
#       block (the protected-cell rule);
#   12. the QUARRY card type: a card set to `quarry` over a 3x3x3 volume of 25 stone,
#       one gravel and one coarse dirt breaks it and leaves `minecraft:dirt` behind,
#       collecting 25 cobblestone and neither of the two voided blocks (`gravel` by
#       id, `coarse_dirt` through the `minecraft:dirt` block tag); the card keeps its
#       type and void list when it is taken out and put back; with tag matching off
#       the coarse dirt is collected again; `/rftoolsbuilder replace` changes what the
#       quarry leaves behind; and a box card on the same rig collects nothing;
#   13. the VOID card type: over the same rig with 27 stone it leaves 27 dirt and
#       collects nothing (status `27 quarried, 27 voided`), and a normal quarry
#       card on the same rig still collects all 27 — the card type is the only
#       difference between the two outcomes;
#   14. the Builder's loot table drops it when broken with an iron pickaxe;
#   15. `/rftoolsbuilder reset` returns the held card to the jar's default solid
#       5x5x5 box, read back with `status` as 125 cells;
#   16. the FILTER module: `/rftoolsbuilder filter minecraft:stone deny` on a shape
#       card over a 27-cell mixed stone/air box skips the 18 stone cells and charges the
#       jar's builderRfPerSkipped 50 FE each (900 FE), status reads `9 placed, 18 skipped`,
#       while the same box with `filter none` spends 0 skip FE;
#   17. the quarry's FILTER path: the same deny filter on a quarry card over a 27-cell
#       mixed stone/dirt box skips the 18 denied stone cells (charged 50 FE each), the
#       9 allowed dirt cells are quarried, the chest holds only their 9 dirt drops and
#       never the denied stone's cobblestone, while a filterless quarry on the same rig
#       collects all 27.
#   18. the progress HUD: an offscreen screenshot counts the magenta fill pixels of a
#       Builder's 27-segment bar at a 9-of-27 partial pass and at a 27-of-27 full pass,
#       and the area ratio equals the placed-cell count the /status readout printed;
#       looking away at the floor leaves zero magenta pixels.
#   19. the SCANNER MODULE blocks (slice 18): the scanner captures the 3x3x3 stone
#       volume its input card names into an output scan card, the projector projects
#       that card (parsed status at scale 146, screenshot read by eye), a charged
#       Builder replays the scan card for exactly 27 x 500 FE, and the composer
#       block writes the two-tab 45-cell union onto its output card for a charged
#       Builder to build for exactly 45 x 500 FE; idle refusals are parsed.
#   20. the fake-player placement (gap 11): a Builder with a bed in the chest above
#       it places BOTH cells of the bed - the foot where the card aimed and the head
#       on an adjacent cell with `part=head`, which only the game's own `setPlacedBy`
#       writes - and the chest loses exactly one bed. SELFTEST=placedby expects the
#       head cell to be air and fails.
#   21. the per-block hardness multiplier: a 27-cell quarry over stone spends
#       27 x 300 x (int)((1.5+1)x2) = 40500 FE (not the flat 8100), the same volume
#       of obsidian spends 27 x 300 x 102 = 826200 FE, and the void card pays the
#       multiplier on its own base (27 x 250 x 5 = 33750 FE). SELFTEST=hardness
#       expects the flat 8100 for the stone pass and fails.
#   22. the Builder's own infused level (`DefaultInfusable`): a Builder whose saved
#       `infusable` int is 128 (factor 0.5) reads `infusion 0.5` and spends
#       27 x 1500 x (3-0.5)/3 = 33750 FE on the same 27 stone cells the un-infused
#       rig pays 40500 for. SELFTEST=infusion expects the un-infused 40500 and
#       fails. The walk speed is a same-game differential: a fully infused
#       125-cell quarry finishes within the card install's six-tick wait (28 cells
#       a tick), the un-infused one (8) has not.
#   23. the shield projector's own infused level: the same saved `infusable` int
#       (128) makes one spike cost 875 FE and deal 6.25 damage where the plain rig
#       pays 1000 and deals 5.0, and the status line reads `infusion 0.5`. The
#       buffer bounds each rig to one spike per charge, so two charges leave the
#       infused 125 FE (1875 inserted, 1750 spent) and the plain 0 (2000).
#       SELFTEST=shieldinfusion
#       expects the plain figures from the infused rig and fails.
#   24. the mover controller's own infused level: the same saved `infusable`
#       int (128) on the controller makes a 4-tick move cost 750 FE where the
#       plain controller pays 1000, and /moverstatus reads `750 FE/move,
#       infusion 0.5`. SELFTEST=moverinfusion expects the plain 1000 and fails.
#   25. the space chamber controller's own infused level: the same saved
#       `infusable` int (128) makes one 27-cell pass cost 11799 FE
#       ((int)(500 x 3.5 / 4) x 27 = 437 x 27) where the plain rig pays 13500,
#       and /chamberstatus reads `infusion 0.5`. The jar has no infusable on the
#       controller (its chamber cost runs in the Builder); this port runs the
#       operation from the controller, so the controller's compound is read.
#       SELFTEST=chamberinfusion expects the plain 13500 and fails.
#
# COUNTERFACTUAL=1 puts a vanilla furnace where the Builder goes: the card's
# `/rftoolsbuilder shape` still writes, but `status` says `not a builder` and
# the click installs nothing, so no cell is ever built. That is the control
# that shows the placed volume is the port's own code.
#
# SELFTEST=1 keeps the scenario and asserts 26 SOLID cells for the 3×3×3 box
# (the box has 27), so the run MUST end in `FAIL:`: the count is not vacuous.
# SELFTEST=quarry flips the quarry's replacement assertion (it expects cobblestone
# where the pass writes dirt), so that run MUST end in `FAIL:` too. SELFTEST=void
# flips the void card's "chest unchanged" assertion to "one cobblestone collected",
# so that run MUST end in `FAIL:` too. SELFTEST=energy expects 40501 rather than 40500
# FE spent by a 27-cell stone quarry, so that run MUST end in `FAIL:` too.
# SELFTEST=hardness expects the flat 8100 (the pre-slice cost) for that pass, so that
# run MUST end in `FAIL:` too. SELFTEST=silk expects the plain 40500 for the silk
# card's 27-cell pass (the factors are 3.0 silk / 2.0 fortune), so that run MUST end
# in `FAIL:` too. SELFTEST=infusion expects the un-infused 40500 for the infused
# Builder's 27-cell pass, so that run MUST end in `FAIL:` too. SELFTEST=shieldinfusion
# expects the plain 0 FE left / 5.0 damage from the half-infused shield rig, so that
# run MUST end in `FAIL:` too. SELFTEST=moverinfusion expects the plain 1000 FE per
# move from the infused mover controller, so that run MUST end in `FAIL:` too.
# SELFTEST=chamberinfusion expects the plain 13500 FE per 27-cell chamber pass from
# the infused controller, so that run MUST end in `FAIL:` too. SELFTEST=chamberback
# expects 0 restored cells after a real 27-cell collect, so that run MUST end in
# `FAIL:` too. SELFTEST=filter
# expects 17 skipped cells where the filter skips 18, so that run MUST end in `FAIL:`.
# SELFTEST=filterquarry expects 17 skipped quarry cells where the pass skips 18, so that
# run MUST end in `FAIL:` too. SELFTEST=pump expects 27001 mB where the rig holds 27000,
# so that run MUST end in `FAIL:` too. SELFTEST=mover expects two cows at the
# destination mover (the old fixed 3x3 grab volume), so that run MUST end in
# `FAIL:` too. SELFTEST=shield
# expects the cow inside the composed shield to stay at full health, so that
# run MUST end in `FAIL:` too. SELFTEST=compose expects 46 placed cells where the
# composer's 45-cell union is built, so that run MUST end in `FAIL:` too. SELFTEST=hud
# expects one more painted cell than the status readout printed, so that run MUST
# end in `FAIL:` too. SELFTEST=hilight expects three more world-space hilight boxes
# than the status readout's placed count (outside the one-cell pixel tolerance), so that
# run MUST end in `FAIL:` too.
# SELFTEST=protected flips the unbreakable-cell expectation to the replacement block, so
# that run MUST end in `FAIL:` too. SELFTEST=gui expects three container slots where the
# Builder menu declares the jar's two, so that run MUST end in `FAIL:` too. SELFTEST=composer
# expects 46 composed cells where the composer block writes the 45-cell union, so that run
# MUST end in `FAIL:` too. SELFTEST=projector-formula expects 28 cells where the plain
# formula card projects 27, so that run MUST end in `FAIL:` too. SELFTEST=ghost expects
# the composer's ghost stamp to name dirt where it stamps stone, so that run MUST end
# in `FAIL:` too. SELFTEST=chargeauthz expects the level-0 guest's /charge to succeed
# (the ungated behaviour), so that run MUST end in `FAIL:` too. SELFTEST=chargegate
# expects the level-0 guest's /movercharge to succeed (the ungated behaviour), so
# that run MUST end in `FAIL:` too. SELFTEST=grayscale expects the purple
# COL_DEFAULT planes to survive grayscale on, so that run MUST end in `FAIL:` too.
# SELFTEST=autorotate expects the parsed angle NOT to advance with auto-rotate
# on, so that run MUST end in `FAIL:` too. SELFTEST=sound expects the
# soundoff reply to still read on, so that run MUST end in `FAIL:` too.
# SELFTEST=rendermodels expects the purple planes to survive rendermodelson,
# so that run MUST end in `FAIL:` too. SELFTEST=cardscreen expects the shape
# card's own screen to leave the card on the default box, so a working shape
# button makes that run MUST end in `FAIL:` too. SELFTEST=placedby expects the
# bed's head cell to be air (the pre-slice one-cell write), so the fake-player
# placement having written it makes that run MUST end in `FAIL:` too.
# SELFTEST=chamberentity expects the entity-mode-off chamber pass to have moved
# its cow (the pre-slice behaviour, where every pass carried entities), so a
# working port makes that run MUST end in `FAIL:` too. SELFTEST=support expects
# the clicked support chain to survive the click (the pre-slice behaviour, where
# a click did nothing), so a working chain walk makes that run MUST end in
# `FAIL:` too. SELFTEST=rgb inverts the red channel of the grass block's map
# colour expectation (0x7FB238 -> 0x80B238), so that run MUST end in `FAIL:` too.
#
# The mod is one flat `.hmod` the launcher compiles into the game, so GAME must
# name a game the launcher built with it. The Builder's recipe needs
# `rftoolsbase:machine_frame`, so a game carrying the `rftoolsbase` package
# beside this one (upstream declares it a required dependency) crafts every
# carried recipe:
#   horizon-launcher native-build <folder holding both ports> --instance <i> --trust-native-code
# then `GAME=<that horizon-client> tools/e2e.sh`. On a single-package game (the
# hosted pipeline builds only this package) no sibling declares the frame, and
# at c666da0 an unknown item in a carried recipe is a fatal load error, so this
# harness writes a load-only `rftoolsbase` content shim declaring
# `machine_frame` and passes it as a `--dev-mod`: the game boots, and the frame
# recipes craft against the shim (which proves nothing about the parent); every
# other phase is the same.
set -euo pipefail

CLONE=${CLONE:-$PWD}
PORT=${PORT:-$CLONE}
EVIDENCE=$CLONE/ports/_shared/evidence/rftoolsbuilder-e2e
# The hosted runner checks out only the package, so the evidence tree does not
# exist there yet; every screenshot and log below is written into it.
mkdir -p "$EVIDENCE"
SHARED=$CLONE/ports/_shared/bin/horizon-ee172b7
# A launcher-built `horizon-ctl` from the same build as GAME is the safe choice;
# the shared one speaks the same control protocol at this pin.
CTL=${CTL:-$SHARED/horizon-ctl}
GAME=${GAME:-$PORT/target/horizon-cargo/fast/horizon-client}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.4.1}}
SOCK=${SOCK:-/tmp/opencode/rftoolsbuilder-e2e.sock}
# `ctl launch` writes the game's log beside the socket, with the socket's own
# name and a `.log` suffix (not `.sock.log`): the loader's rejected-recipe lines
# live there, and a wrong path silently made the old check a no-op.
GAMELOG=${GAMELOG:-${SOCK%.sock}.log}
# Where the frames land: the hosted workflow exports e2e-shots/ so they ride the
# e2e-shots artifact; a local run keeps them beside the logs in the evidence tree.
SHOT_DIR=${SHOT_DIR:-$EVIDENCE}
mkdir -p "$SHOT_DIR"
COUNTERFACTUAL=${COUNTERFACTUAL:-0}
SELFTEST=${SELFTEST:-0}

BUILDER=rftoolsbuilder:builder
CARD=rftoolsbuilder:shape_card_def

[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL" >&2; exit 1; }
[ -x "$GAME" ] || { echo "missing horizon-client: $GAME (build it with horizon-launcher native-build)" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }

SCRATCH=$(mktemp -d "${E2E_TMP:-/tmp/opencode}"/rftoolsbuilder-home.XXXXXX)
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
# The hosted single-repo workspace carries no sibling ports, and at c666da0 an
# unknown item in a carried recipe is a fatal load error
# (crafting::Ingredient::validate_recipe): the Builder's and Composer's recipes
# name rftoolsbase:machine_frame. A harness-only content shim declaring that one
# item keeps the game bootable; it proves nothing about the parent, and the
# craft leg's frame recipes then run against the shim (recorded as such).
PARENT_HMOD=$SCRATCH/rftoolsbase-content.hmod
python3 - "$PARENT_HMOD" <<'PY'
import json, sys, zipfile
dst = sys.argv[1]
manifest = """id = "rftoolsbase"
name = "RFTools Base (load-only shim)"
version = "0.0.0"
description = \"\"\"A harness-only shim: the one parent item rftoolsbuilder's carried
recipes name, so a single-repo workspace boots at c666da0 where an unknown recipe
item is fatal.\"\"\"
authors = ["harness"]
api = "0.2"
side = "both"
capabilities = ["registries"]
"""
item = {"model": {"type": "minecraft:model", "model": "rftoolsbase:item/machine_frame"}}
model = {"parent": "minecraft:item/generated", "textures": {"layer0": "minecraft:item/iron_ingot"}}
entry = {"template": "minecraft:stick"}
with zipfile.ZipFile(dst, "w", zipfile.ZIP_DEFLATED) as zout:
    zout.writestr("horizon-mod.toml", manifest)
    zout.writestr("assets/rftoolsbase/items/machine_frame.json", json.dumps(item))
    zout.writestr("assets/rftoolsbase/models/item/machine_frame.json", json.dumps(model))
    zout.writestr("data/rftoolsbase/horizon/item/machine_frame.json", json.dumps(entry))
PY
echo "parent load-only shim: $PARENT_HMOD ($(stat -c%s "$PARENT_HMOD") bytes) declares rftoolsbase:machine_frame so the carried recipes load; it proves nothing about the parent"
mkdir -p "$(dirname "$SOCK")"
rm -f "$SOCK"
cd "$SCRATCH"

ctl() { "$CTL" --socket "$SOCK" "$@"; }
fail() { echo "FAIL: $*" >&2; exit 1; }
# The inverted-assertion failure the hosted SELFTEST leg greps for: the generic
# inversion says "(selftest, must fail)", a family inversion "(selftest: must fail)".
# A plain run keeps the plain message.
fail_selftest() {
    [ "$SELFTEST" = 0 ] && fail "$*"
    if [ "$SELFTEST" = 1 ]; then fail "$* (selftest, must fail)"; fi
    fail "$* (selftest: must fail)"
}
say() { echo "== $* =="; }
block_name() { ctl block "$1" "$2" "$3" | jq -r '.block // "unknown"' 2>/dev/null || echo unknown; }
block_state() { ctl block "$1" "$2" "$3" | jq -r '.state // "unknown"' 2>/dev/null || echo unknown; }
block_facing() { block_state "$1" "$2" "$3" | sed -n 's/.*facing=\([a-z]*\).*/\1/p' || true; }
count_item() { ctl inventory | jq -r --arg i "$1" '.counts[$i] // 0' 2>/dev/null || echo 0; }
action_bar() { ctl messages 20 | jq -r '.actionbar // ""' 2>/dev/null || echo ""; }
# A native command goes through player chat (`perform_command`), not `command`.
mod() { ctl chat "/rftoolsbuilder $*" >/dev/null; ctl wait 8 >/dev/null; }
# Fill a Builder's FE buffer through its energy capability (a cable stand-in).
charge() { # charge X Y Z [amount]
    local amount=${4:-1000000} i out=""
    for i in 1 2 3 4 5; do
        mod charge "$1" "$2" "$3" "$amount"
        out=$(ctl messages 20 | jq -r '.chat[]?' \
            | grep -E "^charged Builder at $1 $2 $3:|^not a builder" | head -1 || true)
        [ -n "$out" ] && { echo "$out"; return 0; }
        ctl wait 5 >/dev/null
    done
    echo "$out"
}
# The parsed energy readout, asked again until it lands (a chat reply can trail the wait).
energy() { # energy X Y Z
    local i out=""
    for i in 1 2 3 4 5; do
        mod energy "$1" "$2" "$3"
        out=$(ctl messages 20 | jq -r '.chat[]?' \
            | grep -E "^Builder at $1 $2 $3: energy " | head -1 || true)
        [ -n "$out" ] && { echo "$out"; return 0; }
        ctl wait 5 >/dev/null
    done
    echo "$out"
}
# The parsed fluid readout, asked again until it lands (a chat reply can trail the wait).
fluid() {
    local i out=""
    for i in 1 2 3 4 5; do
        mod fluid "$1" "$2" "$3"
        out=$(ctl messages 20 | jq -r '.chat[]?' \
            | grep -E "^Builder at $1 $2 $3: fluid " | head -1 || true)
        [ -n "$out" ] && { echo "$out"; return 0; }
        ctl wait 5 >/dev/null
    done
    echo "$out"
}
fluid_mb_of() { sed -nE 's/.*fluid [^ ]+ ([0-9]+) mB.*/\1/p' <<<"$1"; }
energy_of() { sed -nE 's/.*energy ([0-9]+)\/[0-9]+ FE.*/\1/p' <<<"$1"; }
spent_of() { sed -nE 's/.*spent ([0-9]+) FE.*/\1/p' <<<"$1"; }
filter_spent_of() { sed -nE 's/.*filter skipped ([0-9]+) FE.*/\1/p' <<<"$1"; }
# The FE a chamber status reply names (`..., 27 acted, 986500 FE, ...`).
chamber_fe() { sed -nE 's/.* acted, ([0-9]+) FE.*/\1/p' <<<"$1"; }
# The command's answer, from chat, without the colour prefix.
# The command's own answer: the newest chat line that reads as one (the buffer also holds the
# scenario's earlier replies, so the *last* match is the answer to this command).
reply() { mod "$@"; ctl messages 20 | jq -r '.chat[]?' | grep -E '^(Builder|Card set to|Offset set to|Card reset|not a builder|Hold a shape card|Unknown|usage:|the last argument|[a-z0-9_.-]+:[a-z0-9_./-]+:)' | head -1 || true; }
# `ctl messages` lists the newest chat line first, so the **first** match is the newest. A readout
# can trail the tick the wait counts, so the command is repeated until a line newer than the one the
# buffer held when the call began appears: an earlier phase's readout can never be mistaken for this
# one's answer, and a readout that genuinely did not change is still returned.
status() {
    local i before now=""
    before=$(ctl messages 20 | jq -r '.chat[]?' | grep -E "^Builder at $1 $2 $3:" | head -1 || true)
    for i in 1 2 3 4 5 6; do
        mod status "$1" "$2" "$3"
        ctl wait 10 >/dev/null
        now=$(ctl messages 20 | jq -r '.chat[]?' | grep -E "^Builder at $1 $2 $3:" | head -1 || true)
        if [ -n "$now" ] && [ "$now" != "$before" ]; then
            echo "$now"
            return 0
        fi
    done
    echo "$now"
}
# A command's own answer, never a status readout, and asked again until it lands: a chat reply can
# trail the tick the wait counts (the readout lines start with "Builder", a card answer does not).
answer() {
    local i out=""
    for i in 1 2 3 4 5; do
        mod "$@"
        out=$(ctl messages 20 | jq -r '.chat[]?' | grep -E '^(Card set to|Card offset set to|Card type set to|Card voids|Card void list cleared|Card tag matching|Card filters|Card filter cleared|Builder replacement set to|Card reset|Hold a shape card|Unknown|unknown card type|unknown filter mode|unknown material|usage:|the last argument|not a builder)' | head -1 || true)
        if [ -n "$out" ]; then
            echo "$out"
            return 0
        fi
        ctl wait 5 >/dev/null
    done
    echo "$out"
}
# Stand south of the Builder with a clear line to it: a finished pass has built stone in every cell
# around it, so the two layers the click looks through are cleared and the player is put outside the
# box (a Builder inside its own wall is only reachable through its GUI, which this slice has not).
clear_south() {
    ctl command "fill $((X - 2)) $((Y - 1)) $((Z1 + 1)) $((X + 2)) $((Y + 2)) $((Z1 + 3)) minecraft:air" >/dev/null 2>&1 || true
    ctl tp "$X.5" "$Y" "$((Z1 + 3)).5" >/dev/null 2>&1 || true
    ctl wait 10 >/dev/null
    ctl look 180 0 >/dev/null 2>&1 || true
    ctl wait 6 >/dev/null
}

# A fresh Builder at (X, Y, Z) with a chest above it and a card of the given shape installed by the
# click (the path the port supports: a card into an empty slot). Prints the facing.
new_builder() { # new_builder X Y Z SHAPE ARGS…
    local bx=$1 by=$2 bz=$3
    local card=$CARD
    shift 3
    # A clear site: the builder, its approach from the south and the box it will fill.
    ctl command "fill $((bx - 4)) $((by - 3)) $((bz - 4)) $((bx + 4)) $((by + 4)) $((bz + 4)) minecraft:air" >/dev/null 2>&1 || true
    ctl wait 6
    ctl setblock "$bx" $((by - 1)) "$bz" minecraft:stone >/dev/null
    ctl give "$BUILDER" 1 >/dev/null || fail "cannot give $BUILDER"
    ctl wait 6
    ctl select "$BUILDER" >/dev/null || fail "cannot select $BUILDER"
    ctl wait 6
    ctl place "$bx" "$by" "$bz" --item "$BUILDER" >/dev/null || fail "cannot place the Builder"
    ctl wait 6
    ctl setblock "$bx" $((by + 1)) "$bz" minecraft:chest >/dev/null
    # A chest holds 27 stacks, which is what a 98-cell shell needs.
    for _ in $(seq 1 27); do ctl container "$bx" $((by + 1)) "$bz" minecraft:stone 64 >/dev/null 2>&1 || true; done
    ctl wait 6
    ctl command "clear @a" >/dev/null
    ctl wait 4
    ctl give "$card" 1 >/dev/null || fail "cannot give the card"
    ctl wait 6
    ctl select "$card" >/dev/null || fail "cannot select the card"
    ctl wait 6
    local line
    line=$(answer shape "$@")
    echo "shape command: $line" >&2
    echo "$line" | grep -q "Card set to" || fail "the card was not written: $line"
    local facing
    facing=$(block_facing "$bx" "$by" "$bz")
    [ -n "$facing" ] || facing=south
    ctl look-at block "$bx" "$by" "$bz" "$facing" >/dev/null
    ctl wait 6
    echo "click reply: $(ctl interact "$bx" "$by" "$bz" "$facing" 2>&1 | head -2)" >&2
    ctl wait 10 >/dev/null
    ctl messages 20 | jq -r '.actionbar // ""'
}

# A click: the assertions after each one read the result, so a click the game reports as a failed
# interaction is not fatal here (the readout, the slot and the volume decide).
use() { ctl interact "$1" "$2" "$3" "$4" 2>&1 | head -2 >&2 || true; ctl wait 6 >/dev/null; }
# Sneak-right-click with an empty hand: takes the installed card back out.
take_out() {
    ctl command "clear @s" >/dev/null
    ctl wait 6 >/dev/null
    ctl key shift down >/dev/null
    ctl wait 2 >/dev/null
    use "$1" "$2" "$3" "$4"
    ctl key shift up >/dev/null
    ctl wait 6 >/dev/null
}
# The number of `material` blocks in the cube between two corners.
volume() {
    local x1=$1 y1=$2 z1=$3 x2=$4 y2=$5 z2=$6 material=$7 n=0 x y z
    for ((x = x1; x <= x2; x++)); do
        for ((y = y1; y <= y2; y++)); do
            for ((z = z1; z <= z2; z++)); do
                [ "$(block_name "$x" "$y" "$z")" = "$material" ] && n=$((n + 1))
            done
        done
    done
    echo "$n"
}

# A support marker's own word: `support` when the cell holds one, `air` when it is
# empty, else the block id that is there.
support_state() { # x y z
    case "$(block_name "$1" "$2" "$3")" in
        rftoolsbuilder:support_block) echo support ;;
        minecraft:air) echo air ;;
        *) block_name "$1" "$2" "$3" ;;
    esac
}
# How many of the `n` cells along one axis (x by default, z with the fifth word)
# hold a support marker.
support_count() { # x0 y z0 n [axis]
    local x0=$1 y=$2 z0=$3 n=$4 axis=${5:-x} i c=0
    for ((i = 0; i < n; i++)); do
        if [ "$axis" = z ]; then
            [ "$(support_state "$x0" "$y" "$((z0 + i))")" = support ] && c=$((c + 1))
        else
            [ "$(support_state "$((x0 + i))" "$y" "$z0")" = support ] && c=$((c + 1))
        fi
    done
    echo "$c"
}

# The stone in the chest above the Builder (`ctl container` lists slots, not a counts map).
chest_stone() {
    ctl container "$X" $((Y + 1)) "$Z1" \
        | jq -r '[.slots[]? | select(.item == "minecraft:stone") | .count] | add // 0'
}

# The amount of `item` in the container at a position.
chest_count() { # x y z item
    ctl container "$1" "$2" "$3" \
        | jq -r --arg i "$4" '[.slots[]? | select(.item == $i) | .count] | add // 0'
}

# The stone in the 3x3x3 box around the Builder that the *port* placed: the scenario's own
# pedestal block sits inside that box, so it is subtracted.
built_in_shape() {
    local n
    n=$(volume $((X - 1)) $((Y - 1)) $((Z1 - 1)) $((X + 1)) $((Y + 1)) $((Z1 + 1)) minecraft:stone)
    if [ "$(block_name "$X" "$Y" $((Z1 - 1)))" = minecraft:stone ]; then
        n=$((n - 1))
    fi
    echo "$n"
}

cleanup() {
    local status=$?
    [ -n "${GSOCK:-}" ] && "$CTL" --socket "$GSOCK" quit >/dev/null 2>&1 || true
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    rm -rf "$SCRATCH" 2>/dev/null || true
    echo "EXIT:$status"
}
trap cleanup EXIT

launch() {
    local out code=0
    out=$("$CTL" --socket "$SOCK" launch \
        --game "$GAME" --world RFToolsBuilderE2E --seed 20261105 --creative --offscreen --wait \
        --game-dir "$SCRATCH/game" --resources "$RES" --dev-mod "$PARENT_HMOD" 2>&1) || code=$?
    if [ "$code" -ne 0 ]; then
        echo "launch failed (EXIT:$code): $out" >&2
        if [ -f "$GAMELOG" ]; then tail -80 "$GAMELOG" >&2; fi
        fail "the game did not launch"
    fi
    code=0
    out=$(ctl wait-ready 180 2>&1) || code=$?
    if [ "$code" -ne 0 ]; then
        echo "wait-ready failed (EXIT:$code): $out" >&2
        if [ -f "$GAMELOG" ]; then tail -80 "$GAMELOG" >&2; fi
        fail "the game did not become ready"
    fi
    if grep -q "content mods not loaded" "${GAMELOG}" 2>/dev/null; then
        grep "content mods not loaded" "${GAMELOG}" >&2
        fail "the content mod did not load"
    fi
}

say "launch (offscreen renderer, creative)"
launch

say "an Overworld platform at y=100, away from the terrain"
PX=$(ctl state | jq -r '.player.position[0]' | cut -d. -f1)
PZ=$(ctl state | jq -r '.player.position[2]' | cut -d. -f1)
ctl command "fill $((PX-12)) 100 $((PZ-12)) $((PX+12)) 100 $((PZ+12)) minecraft:stone" >/dev/null
ctl command "fill $((PX-12)) 101 $((PZ-12)) $((PX+12)) 118 $((PZ+12)) minecraft:air" >/dev/null
ctl tp "$PX.5" 101 "$((PZ+4)).5" >/dev/null
ctl wait 20
ctl command "gamerule spawn_mobs false" >/dev/null
ctl command "kill @e[type=!minecraft:player]" >/dev/null
ctl wait 20
X=$PX
Y=102
Z1=$((PZ + 1))
ctl close >/dev/null 2>&1 || true
ctl look 180 0
ctl wait 6

if [ "$COUNTERFACTUAL" = 1 ]; then
    PLACE=minecraft:furnace
else
    PLACE=$BUILDER
fi

say "place $PLACE at $X $Y $Z1"
ctl setblock "$X" "$Y" $((Z1 - 1)) minecraft:stone >/dev/null
ctl give "$PLACE" 1 >/dev/null || fail "cannot give $PLACE: this game does not carry the package"
ctl wait 6
ctl select 1 >/dev/null || true
ctl wait 6
ctl place "$X" "$Y" "$Z1" --item "$PLACE" >/dev/null || fail "cannot place $PLACE"
ctl wait 6
[ "$(block_name "$X" "$Y" "$Z1")" = "$PLACE" ] || fail "the placed block is $(block_name "$X" "$Y" "$Z1"), expected $PLACE"
facing=$(block_facing "$X" "$Y" "$Z1")
echo "placed: $(block_state "$X" "$Y" "$Z1")"
[ -n "$facing" ] || fail "the Builder has no facing property"
ctl look-at block "$X" "$Y" "$Z1" "$facing" >/dev/null || fail "cannot aim at the block"
ctl wait 6
# The Builder now needs FE for every cell it acts on; fill the buffer before any pass.
echo "main charge: $(charge "$X" "$Y" "$Z1")" >&2

if [ "$COUNTERFACTUAL" = 1 ]; then
    say "counterfactual: a vanilla furnace is not a builder"
    ctl give "$CARD" 1 >/dev/null
    ctl wait 6
    ctl select "$CARD" >/dev/null
    ctl wait 6
    mod shape box 3 3 3
    line=$(status "$X" "$Y" "$Z1")
    echo "status: $line"
    echo "$line" | grep -q 'not a builder' || fail "a furnace answered as a Builder: $line"
    echo "$line" | grep -q 'minecraft:furnace' && fail "the refusal names the block there: $line"
    ctl setblock "$X" $((Y + 1)) "$Z1" minecraft:chest >/dev/null
    ctl container "$X" $((Y + 1)) "$Z1" minecraft:stone 64 >/dev/null
    ctl wait 40
    built=$(volume $((X - 1)) $((Y - 1)) $((Z1 - 1)) $((X + 1)) $((Y + 1)) $((Z1 + 1)) minecraft:stone)
    echo "stone cells around the furnace: $built"
    [ "$built" -eq 0 ] || fail "a furnace built $built cells"
    echo "PASS: the same commands build nothing on a furnace; the volume is the port's own code"
    exit 0
fi

say "the carried recipes craft in a real crafting table"
CX=$((PX + 8))
CY=101
CZ=$((PZ - 8))
python3 "$PORT/tools/craft_check.py" "$SOCK" "$CTL" "$CX" "$CY" "$CZ" || fail "a carried recipe did not craft"
# The loader's own verdict: a recipe it rejects prints this line and is dropped,
# so a green craft alone would not see the other recipe. Zero lines is the claim.
if grep -q "recipes: invalid ingredient" "${GAMELOG}" 2>/dev/null; then
    grep "recipes: invalid ingredient" "${GAMELOG}" | head -5 >&2
    fail "the game rejected a carried recipe ingredient"
fi
echo "recipe log: no 'invalid ingredient' line"
# Back to the arena beside the Builder for the clicks that follow.
ctl tp "$PX.5" 101 "$((PZ + 4)).5" >/dev/null
ctl wait 10 >/dev/null

say "a fresh Builder has no card"
line=$(status "$X" "$Y" "$Z1")
echo "status: $line"
echo "$line" | grep -q "Builder at $X $Y $Z1: no shape card" || fail "unexpected empty readout: $line"

say "CONTROL A: with no card nothing is built"
ctl setblock "$X" $((Y + 1)) "$Z1" minecraft:chest >/dev/null
ctl container "$X" $((Y + 1)) "$Z1" minecraft:stone 64 >/dev/null
ctl wait 60
built=$(built_in_shape)
echo "stone cells built without a card: $built"
[ "$built" -eq 0 ] || fail "the Builder built $built cells with no card"

say "a card is written by /rftoolsbuilder shape and installed by a click"
ctl command "clear @s" >/dev/null
ctl give "$CARD" 1 >/dev/null || fail "cannot give the card"
ctl wait 6
ctl select "$CARD" >/dev/null || fail "cannot select the card"
ctl wait 6
line=$(answer shape box 3 3 3)
echo "shape command: $line"
echo "$line" | grep -q "Box (Solid) 3x3x3" || fail "the card was not written: $line"
use "$X" "$Y" "$Z1" "$facing"
bar=$(action_bar)
line=$(status "$X" "$Y" "$Z1")
echo "action bar: '$bar'; status: $line"
if ! echo "$line" | grep -q "Box (Solid) 3x3x3 offset 0 0 0, 27 cells"; then
    echo "chat buffer: $(ctl messages 20 | jq -c '.chat')" >&2
    echo "card slot: $(ctl container "$X" "$Y" "$Z1" | jq -c '[.slots[]? | .item]')" >&2
    fail "the card is not in the Builder: $line"
fi
[ "$(count_item "$CARD")" = 0 ] || fail "the card was not taken from the hand"

say "the Builder fills its 3×3×3 box from the chest above it"
ctl wait 80
built=$(built_in_shape)
line=$(status "$X" "$Y" "$Z1")
echo "status: $line; stone cells: $built"
# The 3x3x3 box holds 27 cells. Three of them cannot take a block: the Builder itself, the chest
# above it and the scenario's own pedestal under the box's corner. So 24 are stone, 3 are skipped,
# and the three numbers must add up to the shape — the invariant, not just the three values.
expected=24
[ "$SELFTEST" = 1 ] && expected=25
# The finished readout prints the placed count, the nonzero skipped count and "scan complete", so
# the world count and the chest are what pin the three cells.
echo "$line" | grep -q "27 cells, 24 placed, 3 skipped, scan complete" || fail "unexpected progress: $line"
[ "$built" -eq "$expected" ] || fail_selftest "built $built cells, expected $expected"
[ "$((built + 3))" -eq 27 ] || fail "the box's 27 cells are not 24 stone + 3 that cannot take one"
left=$(chest_stone)
echo "stone left in the chest: $left"
[ "$left" -eq 40 ] || fail "the chest holds $left stone, expected 40 (64 - 24)"

say "CONTROL B: a hollow 5×5×5 box is its shell"
# The same Builder, a second card (the slot swaps): a hollow 5x5x5 is a 98-cell shell.
# A full chest, so the whole 98-cell shell can be paid for (the solid pass left 40).
for _ in $(seq 1 27); do ctl container "$X" $((Y + 1)) "$Z1" minecraft:stone 64 >/dev/null 2>&1 || true; done
chest_full=$(chest_stone)
ctl command "clear @s" >/dev/null
ctl give "$CARD" 1 >/dev/null || fail "cannot give the hollow card"
ctl wait 6
ctl select "$CARD" >/dev/null || fail "cannot select the hollow card"
ctl wait 6
line=$(answer shape box 5 5 5 hollow)
echo "shape command: $line"
echo "$line" | grep -q "Box (Hollow) 5x5x5" || fail "the hollow card was not written: $line"
# Lift the box off the arena floor: the platform at y=100 would be the shell's bottom face (25
# stone cells, already there, correctly skipped), and the proof below needs all 98 placeable.
line=$(answer offset 0 2 0)
echo "offset command: $line"
echo "$line" | grep -q "Card offset set to 0 2 0" || fail "the offset was not written: $line"
clear_south
ctl look-at block "$X" "$Y" "$Z1" "$facing" >/dev/null 2>&1 || true
ctl wait 6
use "$X" "$Y" "$Z1" "$facing"
bar=$(action_bar)
ctl wait 200
line=$(status "$X" "$Y" "$Z1")
echo "action bar: '$bar'; status: $line"
echo "$line" | grep -q "Box (Hollow) 5x5x5 offset 0 2 0, 98 cells" || fail "unexpected hollow readout: $line"
# The shape is 98 cells where a solid 5x5x5 would be 125. Six of the shell's cells are the *first*
# pass's own stone, at the bottom layer of the lifted box — a Builder never replaces what is already
# there, so 92 are built and the chest must lose exactly 92. (Measured with the box NOT lifted: 73 =
# 98 - 25, the arena platform's 25 stone cells forming the shell's bottom face.) A walk that
# under-visits lands below 92 and fails here.
echo "$line" | grep -q "98 cells, 92 placed, 6 skipped, scan complete" || fail "the shell is not complete: $line"
chest_after=$(chest_stone)
[ "$((chest_full - chest_after))" -eq 92 ] \
    || fail "the shell took $((chest_full - chest_after)) blocks, expected 92"
corner=$(block_name $((X - 2)) $((Y + 4)) $((Z1 - 2)))
edge=$(block_name $((X + 2)) $((Y + 4)) "$Z1")
echo "corner: $corner; edge: $edge; chest $chest_full -> $chest_after"
[ "$corner" = minecraft:stone ] || fail "the hollow box's corner is $corner"
[ "$edge" = minecraft:stone ] || fail "the hollow box left its shell open ($edge)"

say "sneaking with an empty hand takes the card back"
# An empty hand (the whole inventory), a clear line to the Builder and a sneak right-click.
ctl command "clear @a" >/dev/null
ctl wait 6 >/dev/null
clear_south
ctl key shift down >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
use "$X" "$Y" "$Z1" "$facing"
ctl key shift up >/dev/null 2>&1 || true
ctl wait 10 >/dev/null
taken=$(count_item "$CARD")
line=$(status "$X" "$Y" "$Z1")
echo "status: $line; cards in the inventory: $taken"
echo "$line" | grep -q "no shape card" || fail "the card was not taken out: $line"
[ "$taken" -eq 1 ] || fail "the card did not come back ($taken)"

say "quit and relaunch the same world: the placed blocks stay"
before=$(built_in_shape)
ctl quit >/dev/null 2>&1 || true
sleep 2
launch
after=$(built_in_shape)
echo "before: $before; after: $after"
[ "$before" -eq "$after" ] || fail "the relaunch changed the built volume: $before -> $after"

say "a cell outside the world border is skipped and costs nothing"
# A second Builder on the platform, a fresh card whose 3x3x3 box sits eight blocks away, and a world
# border that encloses the Builder, its chest and the player but not that box: every cell is
# protected, so the pass places nothing and the chest keeps every block it held.
BX=$((X + 6)); BY=102; BZ=$((Z1 + 6))
ctl command "fill $((BX - 4)) 101 $((BZ - 4)) $((BX + 4)) $((BY + 4)) $((BZ + 4)) minecraft:air" >/dev/null
ctl wait 6
ctl setblock "$BX" $((BY - 1)) "$BZ" minecraft:stone >/dev/null
ctl give "$BUILDER" 1 >/dev/null || fail "cannot give a second Builder"
ctl wait 6
ctl select "$BUILDER" >/dev/null
ctl wait 4
ctl tp "$((BX - 2)).5" "$BY" "$((BZ + 1)).5" >/dev/null
ctl wait 10
ctl place "$BX" "$BY" "$BZ" --item "$BUILDER" >/dev/null || fail "cannot place the second Builder"
[ "$(block_name "$BX" "$BY" "$BZ")" = "$BUILDER" ] || fail "the second Builder is not there"
ctl setblock "$BX" $((BY + 1)) "$BZ" minecraft:chest >/dev/null
echo "guarded charge: $(charge "$BX" "$BY" "$BZ")" >&2
for _ in $(seq 1 4); do ctl container "$BX" $((BY + 1)) "$BZ" minecraft:stone 64 >/dev/null 2>&1 || true; done
guarded=$(chest_count "$BX" $((BY + 1)) "$BZ" minecraft:stone)
ctl command "clear @s" >/dev/null
ctl wait 4
ctl give "$CARD" 1 >/dev/null || fail "cannot give the guarded card"
ctl wait 6
ctl select "$CARD" >/dev/null
ctl wait 4
answer shape box 3 3 3 >/dev/null
answer offset 8 0 0 >/dev/null
ctl command "worldborder center $BX $BZ" >/dev/null
ctl command "worldborder set 8" >/dev/null
ctl wait 20
ctl tp "$((BX + 1)).5" "$BY" "$((BZ + 1)).5" >/dev/null
ctl wait 10
bf=$(block_facing "$BX" "$BY" "$BZ"); [ -n "$bf" ] || bf=south
ctl look-at block "$BX" "$BY" "$BZ" "$bf" >/dev/null 2>&1 || true
ctl wait 6
use "$BX" "$BY" "$BZ" "$bf"
ctl wait 120
guarded_line=$(status "$BX" "$BY" "$BZ")
guarded_after=$(chest_count "$BX" $((BY + 1)) "$BZ" minecraft:stone)
echo "status: $guarded_line; chest $guarded -> $guarded_after"
echo "$guarded_line" | grep -q "27 cells, 0 placed" || fail "the guarded box was not held at 0 placed: $guarded_line"
[ "$guarded" -eq "$guarded_after" ] || fail "the guarded pass took $((guarded - guarded_after)) blocks"
ctl command "worldborder center 0 0" >/dev/null
ctl command "worldborder set 29999984" >/dev/null   # vanilla's maximum size; a larger one is refused
ctl wait 10

# --- the quarry card type --------------------------------------------------
# A second rig: a Builder whose card is a QUARRY, not a shape. The card's own dimension and
# offset put a 3x3x3 volume six blocks east of it (the Builder's own 3x3x3 is never quarried,
# so the chest above it is safe), the volume holds 25 stone, one gravel and one coarse dirt,
# and the card voids `gravel` by id and `dirt` through its block tag.
QY=102
QX=$X
QZ=$((Z1 - 8))
VX1=$((QX + 5)); VX2=$((QX + 7))
VZ1=$((QZ - 1)); VZ2=$((QZ + 1))
VY1=$((QY - 1)); VY2=$((QY + 1))

# The amount of `item` in the container at a position.
chest_total() { ctl container "$1" "$2" "$3" | jq -r '[.slots[]? | .count] | add // 0'; }
# Every cell of the volume, as "x y z name" lines.
volume_cells() {
    local x y z
    for ((x = VX1; x <= VX2; x++)); do
        for ((y = VY1; y <= VY2; y++)); do
            for ((z = VZ1; z <= VZ2; z++)); do
                echo "$x $y $z $(block_name "$x" "$y" "$z")"
            done
        done
    done
}
# Whether every cell of the volume is `material`.
volume_all() {
    local wrong
    wrong=$(volume_cells | awk -v want="$1" '$4 != want' | head -3)
    [ -z "$wrong" ] || { echo "$wrong" >&2; return 1; }
}
# Fills the volume: `stone` cells plus the one gravel and one coarse dirt.
fill_volume() { # [gravel] [coarse_dirt]
    local gravel=${1:-1} coarse=${2:-1}
    ctl command "fill $VX1 $VY1 $VZ1 $VX2 $VY2 $VZ2 minecraft:stone" >/dev/null
    [ "$gravel" = 1 ] && ctl setblock "$VX2" "$VY2" "$VZ2" minecraft:gravel >/dev/null
    [ "$coarse" = 1 ] && ctl setblock "$VX1" "$VY1" "$VZ1" minecraft:coarse_dirt >/dev/null
    ctl wait 6 >/dev/null
}
# A fresh quarry rig: the site cleared, a Builder placed, a chest above it.
quarry_rig() {
    # From the pedestal's own layer up: the arena floor under the player stays, so the click's
    # reach and the place command's visible face are the same as the first rig's.
    ctl command "fill $((QX - 4)) $((QY - 1)) $((QZ - 4)) $((VX2 + 2)) $((QY + 4)) $((VZ2 + 2)) minecraft:air" >/dev/null 2>&1 || true
    ctl wait 6 >/dev/null
    ctl setblock "$QX" $((QY - 1)) "$QZ" minecraft:stone >/dev/null
    # A standing pad under the click position: rigs placed beyond the arena platform have
    # terrain 40 blocks below, so a player teleported to y=102 would fall out of interact reach.
    # (two z cells: a negative `z.5` teleport floors to the block below, not the one named).
    ctl setblock "$QX" $((QY - 2)) "$((QZ + 2))" minecraft:stone >/dev/null
    ctl setblock "$QX" $((QY - 2)) "$((QZ + 3))" minecraft:stone >/dev/null
    # At a negative X the `QX.5` teleport floors into block QX-1 (the block spans QX-1..QX),
    # so the pad needs the western cell too or the player falls out of click reach.
    ctl setblock "$((QX - 1))" $((QY - 2)) "$((QZ + 2))" minecraft:stone >/dev/null
    ctl setblock "$((QX - 1))" $((QY - 2)) "$((QZ + 3))" minecraft:stone >/dev/null
    ctl tp "$QX.5" "$QY" "$((QZ + 3)).5" >/dev/null
    ctl wait 8 >/dev/null
    # The Builder is set in place, as the loot phase does: the item-placement path is the
    # first rig's proof, and this rig's own subject is the card type.
    ctl command "setblock $QX $QY $QZ $BUILDER" >/dev/null 2>&1 || true
    ctl wait 6 >/dev/null
    [ "$(block_name "$QX" "$QY" "$QZ")" = "$BUILDER" ] || fail "the quarry Builder is not at $QX $QY $QZ"
    if [ -n "${RIG_INFUSED_LEVEL:-}" ]; then
        # The infused level is the block entity's own saved int (`DefaultInfusable.load`),
        # set here by a command: the hosted e2e carries only this package, so the sibling's
        # `rftoolsbase:infused` item component the infuser writes is not registered in it
        # (notes.md records the infuser as blocked).
        ctl command "data merge block $QX $QY $QZ {infusable:$RIG_INFUSED_LEVEL}" >/dev/null
        ctl wait 6 >/dev/null
    fi
    ctl setblock "$QX" $((QY + 1)) "$QZ" minecraft:chest >/dev/null
    # RIG_NO_CHARGE=1 builds the uncharged control: a fresh block entity starts at 0 FE.
    if [ "${RIG_NO_CHARGE:-0}" != 1 ]; then
        echo "quarry charge: $(charge "$QX" "$QY" "$QZ")" >&2
    fi
    ctl command "clear @a" >/dev/null
    ctl wait 6 >/dev/null
    echo "quarry Builder: $(block_state "$QX" "$QY" "$QZ")" >&2
    # The player stands south of the Builder, so the face to aim at and click is its south one
    # (the block's own `facing` property is the machine's front and may point anywhere).
    qface=south
    ctl look-at block "$QX" "$QY" "$QZ" "$qface" >/dev/null 2>&1 || true
    ctl wait 6 >/dev/null
}
# Writes the held card and installs it by a click on the quarry Builder.
install_quarry_card() { # type tags(on|off) [material…]
    local type=$1 tags=${2:-off}
    shift 2
    ctl command "clear @a" >/dev/null
    ctl wait 4 >/dev/null
    ctl give "$CARD" 1 >/dev/null || fail "cannot give a quarry card"
    ctl wait 6 >/dev/null
    ctl select "$CARD" >/dev/null || fail "cannot select the quarry card"
    ctl wait 6 >/dev/null
    local line
    line=$(answer shape box 3 3 3)
    echo "$line" | grep -q "Box (Solid) 3x3x3" || fail "the quarry card was not written: $line"
    line=$(answer offset 6 0 0)
    echo "$line" | grep -q "Card offset set to 6 0 0" || fail "the quarry card's offset: $line"
    line=$(answer type "$type")
    echo "$line" | grep -q "Card type set to $type" || fail "the card type was not written: $line"
    local material
    for material in "$@"; do
        line=$(answer void "$material")
        echo "$line" | grep -q "Card voids $material" || fail "the void list: $line"
    done
    line=$(answer tagmatching "$tags")
    echo "$line" | grep -q "Card tag matching $tags" || fail "the tag toggle: $line"
    install_held_card "Box (Solid) 3x3x3 offset 6 0 0"
}
# Installs the card the player already holds and reads the Builder back.
install_held_card() { # expected readout fragment
    ctl look-at block "$QX" "$QY" "$QZ" "$qface" >/dev/null 2>&1 || true
    ctl wait 6 >/dev/null
    use "$QX" "$QY" "$QZ" "$qface"
    echo "click: bar '$(action_bar)'; cards held $(count_item "$CARD"); $(ctl state | jq -c '{pos: .player.position, held: (.held // .selected // null)}')" >&2
    local line
    line=$(status "$QX" "$QY" "$QZ")
    echo "quarry card: $line"
    echo "$line" | grep -q "$1" || fail "the card is not in the Builder: $line"
}

# Takes the card back out of the quarry Builder (sneak-click with an empty hand).
take_quarry_card() {
    ctl command "clear @a" >/dev/null
    ctl wait 6 >/dev/null
    ctl tp "$QX.5" "$QY" "$((QZ + 3)).5" >/dev/null
    ctl wait 8 >/dev/null
    ctl look-at block "$QX" "$QY" "$QZ" "$qface" >/dev/null 2>&1 || true
    ctl key shift down >/dev/null 2>&1 || true
    ctl wait 4 >/dev/null
    use "$QX" "$QY" "$QZ" "$qface"
    ctl key shift up >/dev/null 2>&1 || true
    ctl wait 10 >/dev/null
}

say "QUARRY: a quarry card breaks the box beside the Builder and collects its drops"
quarry_rig
fill_volume 1 1
install_quarry_card quarry on gravel dirt
# The readout names the type, the replacement block and the void list before anything runs.
line=$(status "$QX" "$QY" "$QZ")
echo "quarry status: $line"
echo "$line" | grep -q "27 cells, quarry (Normal quarry), replacing with minecraft:dirt, voiding dirt, gravel (tags too)" \
    || fail "the quarry readout does not name its type, replacement and void list: $line"
ctl wait 120 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
echo "quarry status: $line"
echo "$line" | grep -q "27 cells, quarry (Normal quarry), replacing with minecraft:dirt, voiding dirt, gravel (tags too), 27 quarried, 2 voided, scan complete" \
    || fail "the quarry pass did not finish over 27 cells: $line"
# The replacement assertion: what the pass left behind. SELFTEST=quarry flips it.
q_expected=minecraft:dirt
if [ "$SELFTEST" = quarry ]; then q_expected=minecraft:cobblestone; fi
if ! volume_all "$q_expected"; then
    fail "the quarry did not replace the 27 cells with $q_expected ($(volume_cells | awk -v want="$q_expected" '$4 != want' | wc -l) cells differ)"
fi
q_cobble=$(chest_count "$QX" $((QY + 1)) "$QZ" minecraft:cobblestone)
q_gravel=$(chest_count "$QX" $((QY + 1)) "$QZ" minecraft:gravel)
q_coarse=$(chest_count "$QX" $((QY + 1)) "$QZ" minecraft:coarse_dirt)
q_total=$(chest_total "$QX" $((QY + 1)) "$QZ")
echo "collected: $q_cobble cobblestone, $q_gravel gravel, $q_coarse coarse_dirt (total $q_total)"
# 25 stone cells drop cobblestone; the gravel is voided by id and the coarse dirt through the
# `minecraft:dirt` tag, so neither is collected — a quarry that ignored its void list would
# hold 27 stacks here (flint or gravel for the gravel cell).
[ "$q_cobble" -eq 25 ] || fail "the quarry collected $q_cobble cobblestone, expected 25"
[ "$q_gravel" -eq 0 ] || fail "the void list's gravel was collected ($q_gravel)"
[ "$q_coarse" -eq 0 ] || fail "tag matching did not void the coarse dirt ($q_coarse)"
[ "$q_total" -eq 25 ] || fail "the chest holds $q_total items, expected 25"

say "QUARRY: the card keeps its type and void list when it is taken out and put back"
take_quarry_card
cards=$(count_item "$CARD")
echo "cards in the inventory: $cards"
[ "$cards" -eq 1 ] || fail "the quarry card did not come back ($cards)"
line=$(status "$QX" "$QY" "$QZ")
echo "status after the take-out: $line"
echo "$line" | grep -q "no shape card" || fail "the Builder still holds a card: $line"
ctl select "$CARD" >/dev/null || fail "cannot hold the quarry card again"
install_held_card "quarry (Normal quarry)"
line=$(status "$QX" "$QY" "$QZ")
echo "status after the put-back: $line"
echo "$line" | grep -q "quarry (Normal quarry), replacing with minecraft:dirt, voiding dirt, gravel (tags too)" \
    || fail "the card lost its quarry settings when it was moved: $line"
# The second pass walks the same 27 cells, and every one of them is the replacement block: the
# non-clearing quarry leaves them alone and collects nothing.
echo "$line" | grep -q "27 cells, quarry (Normal quarry), replacing with minecraft:dirt, voiding dirt, gravel (tags too), 0 quarried, 27 skipped, scan complete" \
    || fail "a quarry over its own replacement block worked: $line"
[ "$(chest_total "$QX" $((QY + 1)) "$QZ")" -eq 25 ] || fail "the second pass collected something"

say "QUARRY: tag matching off collects the tag's blocks again"
take_quarry_card
ctl select "$CARD" >/dev/null || fail "cannot hold the quarry card"
line=$(answer tagmatching off)
echo "$line" | grep -q "Card tag matching off" || fail "the tag toggle: $line"
fill_volume 1 1
install_held_card "quarry (Normal quarry)"
ctl wait 120 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
echo "quarry status: $line"
echo "$line" | grep -q "27 cells, quarry (Normal quarry), replacing with minecraft:dirt, voiding dirt, gravel, 27 quarried, 1 voided, scan complete" \
    || fail "the second quarry pass: $line"
q_cobble2=$(chest_count "$QX" $((QY + 1)) "$QZ" minecraft:cobblestone)
q_gravel2=$(chest_count "$QX" $((QY + 1)) "$QZ" minecraft:gravel)
q_coarse2=$(chest_count "$QX" $((QY + 1)) "$QZ" minecraft:coarse_dirt)
echo "collected: $q_cobble2 cobblestone, $q_gravel2 gravel, $q_coarse2 coarse_dirt"
[ "$q_cobble2" -eq 50 ] || fail "the second pass collected $q_cobble2 cobblestone, expected 50"
[ "$q_gravel2" -eq 0 ] || fail "the void list's gravel was collected on the second pass"
[ "$q_coarse2" -eq 1 ] || fail "with tag matching off the coarse dirt is not voided ($q_coarse2)"
volume_all minecraft:dirt || fail "the second pass did not replace every cell"

say "QUARRY: /rftoolsbuilder replace sets what a quarry leaves behind"
take_quarry_card
ctl select "$CARD" >/dev/null || fail "cannot hold the quarry card"
line=$(answer replace "$QX" "$QY" "$QZ" minecraft:cobblestone)
echo "replace: $line"
echo "$line" | grep -q "Builder replacement set to minecraft:cobblestone" || fail "the replacement: $line"
fill_volume 0 0
install_held_card "replacing with minecraft:cobblestone"
ctl wait 120 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
echo "quarry status: $line"
echo "$line" | grep -q "replacing with minecraft:cobblestone" || fail "the readout: $line"
echo "$line" | grep -q "27 quarried, scan complete" || fail "the third quarry pass: $line"
volume_all minecraft:cobblestone || fail "the quarry left $(volume_cells | awk '$4 != "minecraft:cobblestone"' | head -1) behind, not cobblestone"

say "QUARRY: a clearing card leaves air, not the replacement block"
fill_volume 0 0
install_quarry_card quarry_clear off
ctl wait 120 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
clear_cobble=$(chest_count "$QX" $((QY + 1)) "$QZ" minecraft:cobblestone)
echo "clearing status: $line; collected $clear_cobble cobblestone"
echo "$line" | grep -q "quarry (Normal quarry, clearing), 27 quarried, scan complete" \
    || fail "the clearing readout: $line"
volume_all minecraft:air || fail "a clearing card left $(volume_cells | awk '$4 != "minecraft:air"' | head -1) behind"
[ "$clear_cobble" -eq 104 ] || fail "the clearing pass collected $clear_cobble cobblestone, expected 104"

say "QUARRY: a silk card collects the block itself, where the plain one collects its drop"
fill_volume 0 0
install_quarry_card quarry_silk off
ctl wait 120 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
silk_stone=$(chest_count "$QX" $((QY + 1)) "$QZ" minecraft:stone)
silk_cobble=$(chest_count "$QX" $((QY + 1)) "$QZ" minecraft:cobblestone)
echo "silk status: $line; collected $silk_stone stone and $silk_cobble cobblestone"
echo "$line" | grep -q "quarry (Silktouch quarry), replacing with minecraft:cobblestone, 27 quarried, scan complete" \
    || fail "the silk readout: $line"
[ "$silk_stone" -eq 27 ] || fail "the silk quarry collected $silk_stone stone, expected 27"
[ "$silk_cobble" -eq 104 ] || fail "the silk quarry collected cobblestone ($silk_cobble): it did not use silk touch"

say "QUARRY: a fortune card turns gravel into flint (fortune III makes the table's roll certain)"
fill_volume 1 0
install_quarry_card quarry_fortune off
ctl wait 120 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
fortune_flint=$(chest_count "$QX" $((QY + 1)) "$QZ" minecraft:flint)
fortune_gravel=$(chest_count "$QX" $((QY + 1)) "$QZ" minecraft:gravel)
fortune_cobble=$(chest_count "$QX" $((QY + 1)) "$QZ" minecraft:cobblestone)
echo "fortune status: $line; collected $fortune_flint flint, $fortune_gravel gravel, $fortune_cobble cobblestone"
echo "$line" | grep -q "quarry (Fortune quarry), replacing with minecraft:cobblestone, 27 quarried, scan complete" \
    || fail "the fortune readout: $line"
[ "$fortune_flint" -eq 1 ] || fail "the fortune quarry collected $fortune_flint flint, expected 1"
[ "$fortune_gravel" -eq 0 ] || fail "the fortune quarry left gravel instead of flint ($fortune_gravel)"
[ "$fortune_cobble" -eq 130 ] || fail "the fortune pass collected $fortune_cobble cobblestone, expected 130"

say "VOID: a void card voids all 27 cells and collects nothing"
# The /replace phase set this Builder's replacement to cobblestone; restore the jar's default so
# the readout and the cells name minecraft:dirt. The volume is 27 stone (no gravel or coarse dirt).
take_quarry_card
line=$(answer replace "$QX" "$QY" "$QZ" minecraft:dirt)
echo "replace: $line"
echo "$line" | grep -q "Builder replacement set to minecraft:dirt" || fail "the replacement: $line"
fill_volume 0 0
void_before=$(chest_total "$QX" $((QY + 1)) "$QZ")
install_quarry_card void off
line=$(status "$QX" "$QY" "$QZ")
echo "void status: $line"
echo "$line" | grep -q "quarry (Void mode), replacing with minecraft:dirt" \
    || fail "the void readout does not name its type and replacement: $line"
ctl wait 120 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
echo "void status: $line"
echo "$line" | grep -q "27 cells, quarry (Void mode), replacing with minecraft:dirt, 27 quarried, 27 voided, scan complete" \
    || fail "the void pass did not finish over 27 cells: $line"
if ! volume_all minecraft:dirt; then
    fail "the void card did not replace the 27 cells with minecraft:dirt ($(volume_cells | awk '$4 != "minecraft:dirt"' | wc -l) cells differ)"
fi
void_after=$(chest_total "$QX" $((QY + 1)) "$QZ")
# The chest the Builder reads is untouched: the void path writes the replacement but rolls no
# drops. SELFTEST=void expects one cobblestone, so the unchanged chest makes that leg exit 1.
void_expected=$void_before
[ "$SELFTEST" = void ] && void_expected=$((void_before + 1))
echo "void: chest total $void_before -> $void_after (expected $void_expected)"
[ "$void_after" -eq "$void_expected" ] \
    || fail "the void card moved $((void_after - void_before)) items; expected $((void_expected - void_before))"

say "PROTECTED: a quarry skips an unbreakable (Skip) cell instead of writing over it"
# The reviewer blocker (PR round 2): `quarry_cell` returned only on the Empty and Filtered
# skips, so NearBuilder/Unbreakable/Replacement skips fell through to `clear_or_replace` and
# were counted as voided — a bedrock cell came back as the replacement block. One bedrock
# cell in the volume is the in-game proof: the 26 stone neighbours quarry normally, the
# bedrock stays bedrock, collects nothing and is counted skipped. SELFTEST=protected flips
# the bedrock expectation to dirt, so that run MUST end in FAIL.
take_quarry_card
fill_volume 0 0
ctl setblock "$VX2" "$VY2" "$VZ2" minecraft:bedrock >/dev/null
ctl wait 6 >/dev/null
protected_before=$(chest_total "$QX" $((QY + 1)) "$QZ")
install_quarry_card quarry off
ctl wait 120 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
echo "protected status: $line"
echo "$line" | grep -q "quarry (Normal quarry), replacing with minecraft:dirt, 26 quarried, 1 skipped, scan complete" \
    || fail "the quarry did not skip exactly the unbreakable cell: $line"
protected_after=$(chest_total "$QX" $((QY + 1)) "$QZ")
echo "protected: chest total $protected_before -> $protected_after; bedrock cell: $(block_name "$VX2" "$VY2" "$VZ2")"
[ "$protected_after" -eq $((protected_before + 26)) ] \
    || fail "the quarry collected $((protected_after - protected_before)) items, expected 26"
protected_want=minecraft:bedrock
[ "$SELFTEST" = protected ] && protected_want=minecraft:dirt
[ "$(block_name "$VX2" "$VY2" "$VZ2")" = "$protected_want" ] \
    || fail "the quarry changed the unbreakable cell to $(block_name "$VX2" "$VY2" "$VZ2"), expected $protected_want"

say "PROTECTED (border): a quarry outside the world border is inert while its inside neighbours mine"
# The pin-equivalent protected cell: `cell_protected` (world border / world bounds) is the
# part of `ServerLevel.mayInteract` pin 11cd443 can answer — it exposes no spawn-protection
# query (recorded in notes.md). A border centred on this Builder with size 11 covers the
# volume's x=QX+5 plane (cell centres QX+5.5) and leaves the QX+6/QX+7 planes outside.
take_quarry_card
fill_volume 0 0
ctl command "worldborder center $QX $QZ" >/dev/null
ctl command "worldborder set 11" >/dev/null
ctl wait 20 >/dev/null
protected_b_before=$(chest_total "$QX" $((QY + 1)) "$QZ")
install_quarry_card quarry off
ctl wait 120 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
echo "protected-border status: $line"
echo "$line" | grep -q "9 quarried, 18 skipped, scan complete" \
    || fail "the border did not hold the outside planes of the quarry: $line"
protected_b_after=$(chest_total "$QX" $((QY + 1)) "$QZ")
echo "protected-border: chest total $protected_b_before -> $protected_b_after"
[ "$protected_b_after" -eq $((protected_b_before + 9)) ] \
    || fail "the border quarry collected $((protected_b_after - protected_b_before)) items, expected 9"
in_plane=$(for y in $VY1 $QY $VY2; do for z in $VZ1 $QZ $VZ2; do block_name "$VX1" "$y" "$z"; done; done | sort -u)
out_cell=$(block_name "$VX2" "$QY" "$QZ")
echo "protected-border: inside plane: $in_plane; outside cell: $out_cell"
[ "$in_plane" = "minecraft:dirt" ] || fail "the inside plane was not quarried to dirt: $in_plane"
[ "$out_cell" = "minecraft:stone" ] || fail "the outside plane was changed: $out_cell"
ctl command "worldborder center 0 0" >/dev/null
ctl command "worldborder set 29999984" >/dev/null
ctl wait 10 >/dev/null

say "REPLACE + CHARGE PERMISSION: a level-0 LAN guest is refused /replace, /charge and /energy; the owner is not"
# `/rftoolsbuilder replace` is registered at gamemaster level (`Command::op`) and refused
# again in the handler, server-side. `op`/`deop` cannot make a non-operator on an integrated
# server (the owner stays level 4 whatever `/deop` says), so the non-operator is a LAN guest
# at level 0 — with the differential that the same guest CAN run the level-0 `/status`, so
# its refusal of `/replace` proves the gate and not a dead guest. The refusal arrives as the
# dispatcher's `Incorrect argument for command` — the level-2 usage is not offered to a
# level-0 player at all — and the handler's own refusal line is defence in depth behind it.
# The owner's own replace is asserted before and after: the guest's attempt must leave the
# configuration unchanged.
take_quarry_card
ctl select "$CARD" >/dev/null || fail "cannot hold the card for the owner replace"
line=$(answer replace "$QX" "$QY" "$QZ" minecraft:dirt)
echo "replace (owner): $line"
echo "$line" | grep -q "Builder replacement set to minecraft:dirt" \
    || fail "the owner's replace was refused: $line"
# The same gate covers /charge and /energy (PR #1827 items 1/5 remainder): both are
# op-registered and refused again in their handlers. The owner's parsed /energy
# readout is captured before the guest so the guest's attempts can be proved inert
# (the card is out of the Builder here, so nothing spends FE in between).
charge_before_line=$(energy "$QX" "$QY" "$QZ")
echo "energy (owner, before the guest): $charge_before_line"
[ -n "$(energy_of "$charge_before_line")" ] \
    || fail "the owner's /energy readout did not parse before the guest: $charge_before_line"
LAN_PORT=$(ctl lan open 0 2>&1) || { echo "lan open failed: $LAN_PORT"; tail -n 80 "$GAMELOG" 2>/dev/null || true; fail "the host did not open its world to LAN"; }
LAN_PORT=$(jq -r '.port' <<<"$LAN_PORT")
[ "$LAN_PORT" != "null" ] && [ -n "$LAN_PORT" ] || fail "the host did not open its world to LAN"
GSOCK=$SCRATCH/guest.sock
gctl() { "$CTL" --socket "$GSOCK" "$@"; }
guest_code=0
guest_out=$(HORIZON_HOME=$SCRATCH/guest-home HORIZON_LAUNCHER_HOME=$SCRATCH/guest-launcher \
    XDG_DATA_HOME=$SCRATCH/guest-data XDG_CONFIG_HOME=$SCRATCH/guest-config \
    "$CTL" --socket "$GSOCK" launch --game "$GAME" --headless --resources "$RES" --no-pause \
    --dev-mod "$PARENT_HMOD" 2>&1) || guest_code=$?
if [ "$guest_code" -ne 0 ]; then
    echo "guest launch failed (EXIT:$guest_code): $guest_out" >&2
    if [ -f "$SCRATCH/guest.log" ]; then tail -80 "$SCRATCH/guest.log" >&2; fi
    fail "the guest game did not launch"
fi
sleep 3
CONNECT=$(gctl connect "127.0.0.1:$LAN_PORT" Guest 2>&1 || true)
echo "guest connect: $CONNECT"
JOINED=false
for _ in $(seq 1 30); do
    if [ "$(gctl status 2>/dev/null | jq -r '.server.joined // false')" = true ] \
        && [ "$(gctl status 2>/dev/null | jq -r '.server.loaded // false')" = true ]; then
        JOINED=true
        break
    fi
    sleep 2
done
[ "$JOINED" = true ] || fail "the guest never joined the LAN world"
gctl chat "/rftoolsbuilder status $QX $QY $QZ" >/dev/null
GUEST_STATUS=""
for _ in $(seq 1 20); do
    GUEST_STATUS=$(gctl messages 12 | jq -r '.chat[]?' | grep -m1 -E "^Builder at $QX $QY $QZ:" || true)
    [ -n "$GUEST_STATUS" ] && break
    sleep 1
done
echo "guest /status (level 0): ${GUEST_STATUS:-<none>}"
[ -n "$GUEST_STATUS" ] \
    || fail "the level-0 guest cannot run /status, so a refusal below would prove nothing"
# The three target chargers (0.2.22): /movercharge, /shieldcharge and
# /chambercharge conjure FE into a remote buffer exactly like /charge, so
# they take the same gamemaster gate (Command::op + handler re-check). Fresh
# targets west of the quarry rig, on stone; the owner's parsed readouts are
# captured before the guest and must be byte-identical after its attempts,
# then the owner's own charges land at the exact parsed deltas.
CGY=102; CGX=$((QX - 12)); CGZ=$QZ
CG_MOV=$CGX; CG_SH=$((CGX + 3)); CG_CH=$((CGX + 6))
for cgx in $CG_MOV $CG_SH $CG_CH; do
    ctl setblock "$cgx" $((CGY - 1)) "$CGZ" minecraft:stone >/dev/null
done
ctl setblock "$CG_MOV" "$CGY" "$CGZ" rftoolsbuilder:mover_controller >/dev/null
ctl setblock "$CG_SH" "$CGY" "$CGZ" rftoolsbuilder:shield_projector >/dev/null
ctl setblock "$CG_CH" "$CGY" "$CGZ" rftoolsbuilder:space_chamber_controller >/dev/null
ctl wait 12 >/dev/null
[ "$(block_name "$CG_MOV" "$CGY" "$CGZ")" = "rftoolsbuilder:mover_controller" ] \
    || fail "the chargegate mover controller did not load"
[ "$(block_name "$CG_SH" "$CGY" "$CGZ")" = "rftoolsbuilder:shield_projector" ] \
    || fail "the chargegate shield projector did not load"
[ "$(block_name "$CG_CH" "$CGY" "$CGZ")" = "rftoolsbuilder:space_chamber_controller" ] \
    || fail "the chargegate chamber controller did not load"
cg_read() { # cg_read <subcommand> <x> <pattern> [amount]
    local i out=""
    for i in 1 2 3 4 5; do
        if [ $# -ge 4 ]; then mod "$1" "$2" "$CGY" "$CGZ" "$4"; else mod "$1" "$2" "$CGY" "$CGZ"; fi
        out=$(ctl messages 20 | jq -r '.chat[]?' | grep -E "$3" | head -1 || true)
        [ -n "$out" ] && { echo "$out"; return 0; }
        ctl wait 5 >/dev/null
    done
    echo "$out"
}
cg_mov_before=$(cg_read moverstatus "$CG_MOV" "^Controller at $CG_MOV $CGY $CGZ:")
cg_sh_before=$(cg_read shieldstatus "$CG_SH" "^Shield Projector at $CG_SH $CGY $CGZ:")
cg_ch_before=$(cg_read chamberstatus "$CG_CH" "^Space Chamber Controller at $CG_CH $CGY $CGZ:")
echo "chargegate before (owner): mover '$cg_mov_before'; shield '$cg_sh_before'; chamber '$cg_ch_before'"
echo "$cg_mov_before" | grep -q ": 0/100000 FE," || fail "the mover controller did not read back at 0 FE: $cg_mov_before"
echo "$cg_sh_before" | grep -q "0/200000 FE" || fail "the shield projector did not read back at 0 FE: $cg_sh_before"
echo "$cg_ch_before" | grep -qE ", 0 FE, infusion 0$" || fail "the chamber controller did not read back at 0 FE: $cg_ch_before"
for cg_cmd in "movercharge $CG_MOV" "shieldcharge $CG_SH" "chambercharge $CG_CH"; do
    # shellcheck disable=SC2086
    gctl chat "/rftoolsbuilder $cg_cmd $CGY $CGZ 100000" >/dev/null
    cg_window=""
    for _ in $(seq 1 20); do
        cg_window=$(gctl messages 6 | jq -r '.chat[]?' || true)
        grep -qiE 'unknown or incomplete command|incorrect argument|permission level 2|needs permission|charged (Mover|Shield|Space)' <<<"$cg_window" && break
        sleep 1
    done
    echo "guest /$cg_cmd window: $(tr '\n' ' ' <<<"$cg_window")"
    case "$cg_cmd" in
        movercharge*)
            if [ "$SELFTEST" = chargegate ]; then
                grep -q "charged Mover Controller at" <<<"$cg_window" \
                    || fail "the level-0 guest did not charge the mover controller (SELFTEST=chargegate expects the ungated behaviour): $cg_window"
                continue
            fi
            grep -q "charged Mover Controller at" <<<"$cg_window" \
                && fail "a level-0 guest charged the mover controller: $cg_window"
            ;;
        shieldcharge*)
            grep -q "charged Shield Projector at" <<<"$cg_window" \
                && fail "a level-0 guest charged the shield projector: $cg_window"
            ;;
        chambercharge*)
            grep -q "charged Space Chamber Controller at" <<<"$cg_window" \
                && fail "a level-0 guest charged the chamber controller: $cg_window"
            ;;
    esac
    grep -qiE 'unknown or incomplete command|incorrect argument|permission level 2|needs permission' <<<"$cg_window" \
        || fail "a level-0 guest was not refused /$cg_cmd: $cg_window"
done
cg_mov_after=$(cg_read moverstatus "$CG_MOV" "^Controller at $CG_MOV $CGY $CGZ:")
cg_sh_after=$(cg_read shieldstatus "$CG_SH" "^Shield Projector at $CG_SH $CGY $CGZ:")
cg_ch_after=$(cg_read chamberstatus "$CG_CH" "^Space Chamber Controller at $CG_CH $CGY $CGZ:")
echo "chargegate after guest (owner): mover '$cg_mov_after'; shield '$cg_sh_after'; chamber '$cg_ch_after'"
[ "$cg_mov_after" = "$cg_mov_before" ] || fail "the guest's /movercharge changed the controller buffer: before '$cg_mov_before' after '$cg_mov_after'"
[ "$cg_sh_after" = "$cg_sh_before" ] || fail "the guest's /shieldcharge changed the projector buffer: before '$cg_sh_before' after '$cg_sh_after'"
[ "$cg_ch_after" = "$cg_ch_before" ] || fail "the guest's /chambercharge changed the chamber buffer: before '$cg_ch_before' after '$cg_ch_after'"
cg_mov_owner=$(cg_read movercharge "$CG_MOV" "^charged Mover Controller at $CG_MOV $CGY $CGZ:" 100000)
echo "chargegate movercharge (owner): $cg_mov_owner"
echo "$cg_mov_owner" | grep -q ": 0 -> 100000 FE (inserted 100000)" || fail "the owner's movercharge did not land exactly 100000 FE: $cg_mov_owner"
cg_sh_owner=$(cg_read shieldcharge "$CG_SH" "^charged Shield Projector at $CG_SH $CGY $CGZ:" 100000)
echo "chargegate shieldcharge (owner): $cg_sh_owner"
echo "$cg_sh_owner" | grep -q ": 0 -> 100000 FE (inserted 100000)" || fail "the owner's shieldcharge did not land exactly 100000 FE: $cg_sh_owner"
cg_ch_owner=$(cg_read chambercharge "$CG_CH" "^charged Space Chamber Controller at $CG_CH $CGY $CGZ:" 100000)
echo "chargegate chambercharge (owner): $cg_ch_owner"
echo "$cg_ch_owner" | grep -q ": 0 -> 100000 FE (inserted 100000)" || fail "the owner's chambercharge did not land exactly 100000 FE: $cg_ch_owner"
for cgx in $CG_MOV $CG_SH $CG_CH; do
    ctl setblock "$cgx" "$CGY" "$CGZ" minecraft:air >/dev/null
done
ctl wait 6 >/dev/null
gctl chat "/rftoolsbuilder replace $QX $QY $QZ minecraft:stone" >/dev/null
GUEST_WINDOW=""
for _ in $(seq 1 20); do
    GUEST_WINDOW=$(gctl messages 6 | jq -r '.chat[]?' || true)
    grep -qiE 'unknown or incomplete command|incorrect argument|permission level 2|needs permission' <<<"$GUEST_WINDOW" && break
    sleep 1
done
echo "guest /replace window: $(tr '\n' ' ' <<<"$GUEST_WINDOW")"
if grep -q "Builder replacement set to" <<<"$GUEST_WINDOW"; then
    fail "a level-0 guest set the replacement block: $GUEST_WINDOW"
fi
grep -qiE 'unknown or incomplete command|incorrect argument|permission level 2|needs permission' <<<"$GUEST_WINDOW" \
    || fail "a level-0 guest was not refused /replace: $GUEST_WINDOW"
gctl chat "/rftoolsbuilder charge $QX $QY $QZ 1000000" >/dev/null
GUEST_CHARGE_WINDOW=""
for _ in $(seq 1 20); do
    GUEST_CHARGE_WINDOW=$(gctl messages 6 | jq -r '.chat[]?' || true)
    grep -qiE 'unknown or incomplete command|incorrect argument|permission level 2|needs permission' <<<"$GUEST_CHARGE_WINDOW" && break
    sleep 1
done
echo "guest /charge window: $(tr '\n' ' ' <<<"$GUEST_CHARGE_WINDOW")"
gctl chat "/rftoolsbuilder energy $QX $QY $QZ" >/dev/null
GUEST_ENERGY_WINDOW=""
for _ in $(seq 1 20); do
    GUEST_ENERGY_WINDOW=$(gctl messages 6 | jq -r '.chat[]?' || true)
    grep -qiE 'unknown or incomplete command|incorrect argument|permission level 2|needs permission' <<<"$GUEST_ENERGY_WINDOW" && break
    sleep 1
done
echo "guest /energy window: $(tr '\n' ' ' <<<"$GUEST_ENERGY_WINDOW")"
if [ "$SELFTEST" = chargeauthz ]; then
    grep -q "charged Builder at" <<<"$GUEST_CHARGE_WINDOW" \
        || fail "the level-0 guest did not charge the Builder (SELFTEST=chargeauthz expects the ungated behaviour): $GUEST_CHARGE_WINDOW"
else
    if grep -q "charged Builder at" <<<"$GUEST_CHARGE_WINDOW"; then
        fail "a level-0 guest charged a Builder: $GUEST_CHARGE_WINDOW"
    fi
    grep -qiE 'unknown or incomplete command|incorrect argument|permission level 2|needs permission' <<<"$GUEST_CHARGE_WINDOW" \
        || fail "a level-0 guest was not refused /charge: $GUEST_CHARGE_WINDOW"
    if grep -qE 'energy [0-9]+/1000000 FE' <<<"$GUEST_ENERGY_WINDOW"; then
        fail "a level-0 guest read the energy buffer: $GUEST_ENERGY_WINDOW"
    fi
    grep -qiE 'unknown or incomplete command|incorrect argument|permission level 2|needs permission' <<<"$GUEST_ENERGY_WINDOW" \
        || fail "a level-0 guest was not refused /energy: $GUEST_ENERGY_WINDOW"
fi
gctl quit >/dev/null 2>&1 || true
sleep 1
ctl lan close >/dev/null 2>&1 || true
charge_after_line=$(energy "$QX" "$QY" "$QZ")
echo "energy (owner, after the guest): $charge_after_line"
[ "$charge_after_line" = "$charge_before_line" ] \
    || fail "the guest's /charge or /energy changed the buffer: before '$charge_before_line' after '$charge_after_line'"
charge_owner_line=$(charge "$QX" "$QY" "$QZ" 1000000)
echo "charge (owner): $charge_owner_line"
echo "$charge_owner_line" | grep -q "charged Builder at $QX $QY $QZ: .* -> 1000000 FE" \
    || fail "the owner's charge was refused: $charge_owner_line"
install_quarry_card quarry off
line=$(status "$QX" "$QY" "$QZ")
echo "owner status after the guest: $line"
echo "$line" | grep -q "replacing with minecraft:dirt" \
    || fail "the guest's replace changed the configuration: $line"

say "VOID CONTROL: a normal quarry card on the same rig still collects all 27"
take_quarry_card
fill_volume 0 0
normal_before=$(chest_total "$QX" $((QY + 1)) "$QZ")
install_quarry_card quarry off
ctl wait 120 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
echo "quarry status: $line"
echo "$line" | grep -q "27 cells, quarry (Normal quarry), replacing with minecraft:dirt, 27 quarried, scan complete" \
    || fail "the normal quarry on the void rig did not finish: $line"
normal_after=$(chest_total "$QX" $((QY + 1)) "$QZ")
echo "quarry: chest total $normal_before -> $normal_after"
[ "$normal_after" -eq $((normal_before + 27)) ] \
    || fail "the quarry collected $((normal_after - normal_before)) items, expected 27"
volume_all minecraft:dirt || fail "the quarry did not replace the 27 cells"

say "CONTROL: the same rig with a box card collects nothing"
take_quarry_card
ctl command "clear @a" >/dev/null
# A full volume under the same card geometry (no cell a shape card can replace, so it places
# nothing) and a chest that is not touched: a card that collected anything would move its total.
ctl command "fill $VX1 $VY1 $VZ1 $VX2 $VY2 $VZ2 minecraft:cobblestone" >/dev/null
ctl wait 6 >/dev/null
control_before=$(chest_total "$QX" $((QY + 1)) "$QZ")
echo "chest total before the control: $control_before"
ctl give "$CARD" 1 >/dev/null || fail "cannot give the control card"
ctl wait 6 >/dev/null
ctl select "$CARD" >/dev/null || fail "cannot select the control card"
ctl wait 6 >/dev/null
line=$(answer shape box 3 3 3)
echo "$line" | grep -q "Box (Solid) 3x3x3" || fail "the control card: $line"
line=$(answer offset 6 0 0)
echo "$line" | grep -q "Card offset set to 6 0 0" || fail "the control card's offset: $line"
ctl tp "$QX.5" "$QY" "$((QZ + 3)).5" >/dev/null
ctl wait 6 >/dev/null
ctl look-at block "$QX" "$QY" "$QZ" "$qface" >/dev/null 2>&1 || true
use "$QX" "$QY" "$QZ" "$qface"
ctl wait 60 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
bar=$(chest_total "$QX" $((QY + 1)) "$QZ")
echo "control status: $line; chest total: $control_before -> $bar"
echo "$line" | grep -q "Box (Solid) 3x3x3 offset 6 0 0, 27 cells, 0 placed" \
    || fail "a box card did not stop at 0 placed: $line"
[ "$bar" -eq "$control_before" ] || fail "the box card moved the chest to $bar items"
volume_all minecraft:cobblestone || fail "the box card changed a cell of its volume"

# --- energy (slice 6) ------------------------------------------------------
# The jar's builderMaxRF/builderRFPerTick/builderRfPer* numbers and the 0.5 void factor are read
# from BuilderConfiguration's own bytecode (notes.md). Every rig here is a FRESH Builder, so
# `spent` starts at zero and the charge-and-pass assertion is exact, not a delta of earlier work.
say "== ENERGY: a charged Builder spends the jar's exact per-cell FE =="
o_QX=$QX; o_QZ=$QZ; o_VX1=$VX1; o_VX2=$VX2; o_VZ1=$VZ1; o_VZ2=$VZ2
energy_rig() { # dx dz — a fresh Builder and a 27-stone volume at a distinct site
    QX=$((o_QX + $1)); QZ=$((o_QZ + $2))
    VX1=$((QX + 5)); VX2=$((QX + 7)); VZ1=$((QZ - 1)); VZ2=$((QZ + 1))
    quarry_rig
    fill_volume 0 0
}

# A 27-cell quarry pass over stone charges 27 × 300 × (int)((1.5+1)×2) = 27 × 300 × 5 = 40500 FE:
# the jar's per-block hardness multiplier, not the flat 8100. `quarry_rig` fills the fresh buffer
# to the jar's builderMaxRF; spent is still zero.
energy_rig -10 -10
line=$(energy "$QX" "$QY" "$QZ")
echo "energy before: $line"
[ "$(energy_of "$line")" = 1000000 ] || fail "the buffer did not hold 1000000 FE: $line"
[ "$(spent_of "$line")" = 0 ] || fail "a fresh Builder already spent FE: $line"
install_quarry_card quarry off
ctl wait 120 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
echo "energy quarry status: $line"
echo "$line" | grep -q "27 quarried, scan complete" \
    || fail "the charged quarry did not finish 27 cells: $line"
line=$(energy "$QX" "$QY" "$QZ")
echo "energy after quarry: $line"
spent=$(spent_of "$line")
expected=40500
# SELFTEST=energy and SELFTEST=hardness are deliberately tested only here: every earlier phase is
# byte-identical to the package leg, so the run reaches this exact assertion before it inverts (the
# other selftests flip earlier phases and exit before the energy rig). `energy` expects one more
# than the measured spend; `hardness` expects the flat pre-slice 8100.
[ "$SELFTEST" = energy ] && expected=$((expected + 1))
[ "$SELFTEST" = hardness ] && expected=8100
echo "quarry consumption: $spent FE (expected $expected = 27 x 300 x 5)"
[ "$spent" = "$expected" ] \
    || fail_selftest "the quarry spent $spent FE; expected $expected"
[ "$(energy_of "$line")" = $((1000000 - 40500)) ] \
    || fail "the buffer did not fall by 40500 FE: $line"

# A void card over the same 27 stone cells charges 27 × 250 × 5 = 33750 FE (the same hardness
# multiplier on the port's slice-6 void base of builderRfPerOperation × 0.5 = 250).
energy_rig -14 -14
line=$(energy "$QX" "$QY" "$QZ")
echo "void energy before: $line"
[ "$(energy_of "$line")" = 1000000 ] || fail "the void rig did not hold 1000000 FE: $line"
install_quarry_card void off
ctl wait 120 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
echo "energy void status: $line"
echo "$line" | grep -q "27 quarried, 27 voided, scan complete" \
    || fail "the charged void card did not finish 27 cells: $line"
line=$(energy "$QX" "$QY" "$QZ")
echo "energy after void: $line"
[ "$(spent_of "$line")" = 33750 ] \
    || fail "the void card spent $(spent_of "$line") FE; expected 33750 = 27 x 250 x 5"

# Obsidian (hardness 50) multiplies the quarry cost by (int)((50 + 1) × 2) = 102:
# 27 × 300 × 102 = 826200 FE, not the flat 8100 and not stone's 40500.
energy_rig -22 -22
ctl command "fill $VX1 $VY1 $VZ1 $VX2 $VY2 $VZ2 minecraft:obsidian" >/dev/null
ctl wait 6 >/dev/null
line=$(energy "$QX" "$QY" "$QZ")
echo "obsidian energy before: $line"
[ "$(energy_of "$line")" = 1000000 ] || fail "the obsidian rig did not hold 1000000 FE: $line"
install_quarry_card quarry off
ctl wait 120 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
echo "obsidian quarry status: $line"
echo "$line" | grep -q "27 quarried, scan complete" \
    || fail "the charged quarry did not finish the obsidian cells: $line"
line=$(energy "$QX" "$QY" "$QZ")
echo "energy after obsidian: $line"
[ "$(spent_of "$line")" = 826200 ] \
    || fail "the obsidian quarry spent $(spent_of "$line") FE; expected 826200 = 27 x 300 x 102"
[ "$(energy_of "$line")" = $((1000000 - 826200)) ] \
    || fail "the buffer did not fall by 826200 FE: $line"

# The silk/fortune shape-card factors (`ShapeCardType.getRfNeeded`): the silk card's base is
# (int)(300 × 3.0) = 900 and the fortune card's (int)(300 × 2.0) = 600, then the same stone
# hardness ×5: 27 × 900 × 5 = 121500 FE and 27 × 600 × 5 = 81000 FE.
energy_rig -26 -26
line=$(energy "$QX" "$QY" "$QZ")
echo "silk energy before: $line"
[ "$(energy_of "$line")" = 1000000 ] || fail "the silk rig did not hold 1000000 FE: $line"
install_quarry_card quarry_silk off
ctl wait 120 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
echo "silk quarry status: $line"
echo "$line" | grep -q "27 quarried, scan complete" \
    || fail "the silk quarry did not finish 27 cells: $line"
line=$(energy "$QX" "$QY" "$QZ")
echo "energy after silk: $line"
expected=121500
# SELFTEST=silk expects the plain card's 40500, so the run MUST fail at the measured 121500.
[ "$SELFTEST" = silk ] && expected=40500
[ "$(spent_of "$line")" = "$expected" ] \
    || fail_selftest "the silk quarry spent $(spent_of "$line") FE; expected $expected"
[ "$(energy_of "$line")" = $((1000000 - 121500)) ] \
    || fail "the buffer did not fall by 121500 FE: $line"

energy_rig -30 -30
line=$(energy "$QX" "$QY" "$QZ")
echo "fortune energy before: $line"
[ "$(energy_of "$line")" = 1000000 ] || fail "the fortune rig did not hold 1000000 FE: $line"
install_quarry_card quarry_fortune off
ctl wait 120 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
echo "fortune quarry status: $line"
echo "$line" | grep -q "27 quarried, scan complete" \
    || fail "the fortune quarry did not finish 27 cells: $line"
line=$(energy "$QX" "$QY" "$QZ")
echo "energy after fortune: $line"
[ "$(spent_of "$line")" = 81000 ] \
    || fail "the fortune quarry spent $(spent_of "$line") FE; expected 81000 = 27 x 600 x 5"
[ "$(energy_of "$line")" = $((1000000 - 81000)) ] \
    || fail "the buffer did not fall by 81000 FE: $line"

# The Builder's own infused level (`DefaultInfusable`): a Builder whose saved `infusable` int
# is 128 is factor 0.5, so a stone quarry cell is 1500 x (3 - 0.5) / 3 = 1250 FE and 27 are
# 33750, where the un-infused rig above paid 40500. The level is set by a command here; the
# infuser that would set it through the item component cannot target this item (notes.md).
RIG_INFUSED_LEVEL=128 energy_rig -34 -34
line=$(energy "$QX" "$QY" "$QZ")
echo "infusion energy before: $line"
echo "$line" | grep -q 'infusion 0.5' \
    || fail "the placed Builder did not read the item's infused level: $line"
[ "$(energy_of "$line")" = 1000000 ] || fail "the infused rig did not hold 1000000 FE: $line"
install_quarry_card quarry off
ctl wait 120 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
echo "infusion quarry status: $line"
echo "$line" | grep -q "27 quarried, scan complete" \
    || fail "the infused quarry did not finish 27 cells: $line"
line=$(energy "$QX" "$QY" "$QZ")
echo "energy after infusion: $line"
expected=33750
# SELFTEST=infusion expects the un-infused 40500, so the run MUST fail at the measured 33750.
[ "$SELFTEST" = infusion ] && expected=40500
[ "$(spent_of "$line")" = "$expected" ] \
    || fail_selftest "the infused quarry spent $(spent_of "$line") FE; expected $expected"
[ "$(energy_of "$line")" = $((1000000 - 33750)) ] \
    || fail "the buffer did not fall by 33750 FE: $line"

# The walk speed (`checkStateServerShaped`): 8 + factor x 20 cells a tick. A fully infused
# 125-cell quarry walks 28 a tick and finishes inside the card install's six-tick wait; the
# same rig un-infused (8 a tick, 16 ticks for 125) has not. Both run in this one game, so the
# pair is a differential, not a timing guess.
say "== INFUSION SPEED: the walk is 8 + factor x 20 cells a tick =="
install_quarry_card_fast() { # size
    local size=$1 line
    ctl command "clear @a" >/dev/null
    ctl wait 4 >/dev/null
    ctl give "$CARD" 1 >/dev/null || fail "cannot give a quarry card"
    ctl wait 6 >/dev/null
    ctl select "$CARD" >/dev/null || fail "cannot select the quarry card"
    ctl wait 6 >/dev/null
    line=$(answer shape box "$size" "$size" "$size")
    echo "$line" | grep -q "Box (Solid) ${size}x${size}x${size}" || fail "the quarry card was not written: $line"
    line=$(answer offset 6 0 0)
    echo "$line" | grep -q "Card offset set to 6 0 0" || fail "the quarry card's offset: $line"
    line=$(answer type quarry)
    echo "$line" | grep -q "Card type set to quarry" || fail "the card type was not written: $line"
    ctl look-at block "$QX" "$QY" "$QZ" "$qface" >/dev/null 2>&1 || true
    ctl wait 6 >/dev/null
    use "$QX" "$QY" "$QZ" "$qface"
}
quick_status() { # X Y Z — a status read one tick after the command, no ten-tick helper wait
    local i out=""
    for i in 1 2 3; do
        mod status "$1" "$2" "$3"
        ctl wait 1 >/dev/null
        out=$(ctl messages 20 | jq -r '.chat[]?' | grep -E "^Builder at $1 $2 $3:" | head -1 || true)
        [ -n "$out" ] && { echo "$out"; return 0; }
    done
    echo "$out"
}
speed_rig() { # dx dz infused(0|1) — a fresh 125-cell stone quarry
    local vy1=$VY1 vy2=$VY2
    QX=$((o_QX + $1)); QZ=$((o_QZ + $2))
    VX1=$((QX + 4)); VX2=$((QX + 8)); VY1=$((QY - 2)); VY2=$((QY + 2)); VZ1=$((QZ - 2)); VZ2=$((QZ + 2))
    if [ "$3" = 1 ]; then
        RIG_INFUSED_LEVEL=256 quarry_rig
    else
        quarry_rig
    fi
    fill_volume 0 0
    # Every other rig keeps the three-layer VY the first box set; hand it back so the later
    # phases (the CONTROL rig, the filter's 9-air-layer rig) read their own volume.
    VY1=$vy1; VY2=$vy2
}
speed_rig -38 -38 1
install_quarry_card_fast 5
line=$(quick_status "$QX" "$QY" "$QZ")
echo "speed infused status: $line"
echo "$line" | grep -q "125 quarried, scan complete" \
    || fail "the fully infused quarry did not finish 125 cells in the install wait: $line"
speed_rig -38 -46 0
install_quarry_card_fast 5
line=$(quick_status "$QX" "$QY" "$QZ")
echo "speed plain status: $line"
if echo "$line" | grep -q "scan complete"; then
    fail "the un-infused 125-cell pass finished in the same short read; the speed differential proves nothing: $line"
fi
echo "$line" | grep -qE "[0-9]+ quarried" || fail "the un-infused pass did not run: $line"

# CONTROL: the same card geometry on an UNCHARGED Builder stalls at 0 quarried and says why.
RIG_NO_CHARGE=1 energy_rig -18 -18
line=$(energy "$QX" "$QY" "$QZ")
echo "empty buffer: $line"
[ "$(energy_of "$line")" = 0 ] || fail "a fresh Builder was not empty: $line"
install_quarry_card quarry off
ctl wait 120 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
echo "empty-buffer status: $line"
echo "$line" | grep -q "0 quarried" || fail "the uncharged quarry still worked: $line"
echo "$line" | grep -q "not enough power" || fail "the stall did not name the missing power: $line"
volume_all minecraft:stone || fail "the uncharged quarry changed a cell of its volume"

QX=$o_QX; QZ=$o_QZ; VX1=$o_VX1; VX2=$o_VX2; VZ1=$o_VZ1; VZ2=$o_VZ2

# --- the filter module (slice 7) -------------------------------------------
# The jar's filter is tested on the block at each scan cell; a non-match consumes
# `builderRfPerSkipped` (50 FE) and calls `skip(data)` without placing anything. A shaped pass only
# *places* into replaceable cells, so this rig's 27-cell box is a mix of `minecraft:stone` (the
# denied cells, skipped and charged) and `minecraft:air` (the allowed, placeable ones). The filter
# is authored with `/rftoolsbuilder filter <block|tag> <allow|deny>`.
say "== FILTER: a deny filter skips its block and charges builderRfPerSkipped (50 FE) =="
o2_QX=$QX; o2_QZ=$QZ
filter_rig() { # dx dz — a fresh charged Builder and a 27-cell stone/air box
    QX=$((o2_QX + $1)); QZ=$((o2_QZ + $2))
    VX1=$((QX + 5)); VX2=$((QX + 7)); VZ1=$((QZ - 1)); VZ2=$((QZ + 1))
    quarry_rig
    # A shaped pass needs a supply: the quarry rigs do not fill their chest, so fill this one.
    for _ in $(seq 1 27); do
        ctl container "$QX" $((QY + 1)) "$QZ" minecraft:stone 64 >/dev/null 2>&1 || true
    done
    # 18 stone cells (the three upper layers, denied by the filter) and 9 air cells (the bottom
    # layer, allowed and placeable). Both ids are guaranteed at this pin; a `tall_grass` fill
    # popped to air before the pass, which is why it is not used here.
    ctl command "fill $VX1 $VY1 $VZ1 $VX2 $VY2 $VZ2 minecraft:stone" >/dev/null
    ctl command "fill $VX1 $VY1 $VZ1 $VX2 $VY1 $VZ2 minecraft:air" >/dev/null
    ctl wait 8 >/dev/null
}
install_filter_card() { # value mode (value 'none' clears the filter)
    local value=$1 mode=$2 line
    ctl command "clear @a" >/dev/null
    ctl wait 4 >/dev/null
    ctl give "$CARD" 1 >/dev/null || fail "cannot give a filter card"
    ctl wait 6 >/dev/null
    ctl select "$CARD" >/dev/null || fail "cannot select the filter card"
    ctl wait 6 >/dev/null
    line=$(answer shape box 3 3 3)
    echo "$line" | grep -q "Card set to" || fail "the filter card's shape: $line"
    line=$(answer offset 6 0 0)
    echo "$line" | grep -q "Card offset set to 6 0 0" || fail "the filter card's offset: $line"
    if [ "$value" = none ]; then
        line=$(answer filter none)
    else
        line=$(answer filter "$value" "$mode")
    fi
    echo "filter command: $line"
    if [ "$value" = none ]; then
        echo "$line" | grep -q "Card filter cleared" || fail "the filter was not cleared: $line"
    else
        echo "$line" | grep -q "Card filters $value blocks ($mode)" || fail "the filter command: $line"
    fi
    install_held_card "Box (Solid) 3x3x3 offset 6 0 0"
}

filter_rig 12 -12
line=$(energy "$QX" "$QY" "$QZ")
echo "filter energy before: $line"
[ "$(energy_of "$line")" = 1000000 ] || fail "the filter rig did not hold 1000000 FE: $line"
install_filter_card minecraft:stone deny
ctl wait 160 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
echo "filter status: $line"
# 9 air cells are allowed and placed; the 18 stone cells are denied, skipped and charged. The
# SELFTEST inverts only this skip count, so the run MUST fail if the assertion is vacuous.
expected_skip=18
[ "$SELFTEST" = filter ] && expected_skip=17
echo "$line" | grep -q "27 cells, 9 placed, ${expected_skip} skipped, scan complete" \
    || fail "the filter skipped $(echo "$line" | sed -nE 's/.* ([0-9]+) skipped.*/\1/p') cells; expected $expected_skip"
line=$(energy "$QX" "$QY" "$QZ")
echo "filter energy after: $line"
[ "$(filter_spent_of "$line")" = 900 ] \
    || fail "the 18 skipped stone cells spent $(filter_spent_of "$line") FE; expected 900 = 18 x 50"

# --- progress HUD (gap 13, slice 14) ----------------------------------------
# The jar's `updateHilight`/`IHudSupport`/`BuilderRenderer` show a Builder's
# progress. This package draws one stamped HUD layer: a bar with a segment per
# cell, filled for the cells the pass acted on, using the same saved progress
# the `/status` readout prints. The pixel count is compared to that readout at
# the end of the leg (against a full-bar frame on the filterless quarry rig).
say "== HUD: a partial pass paints a partly filled bar, and it follows the crosshair =="
hud_status=$(status "$QX" "$QY" "$QZ")
hud_placed=$(echo "$hud_status" | sed -nE 's/.* ([0-9]+) placed.*/\1/p')
hud_cells=$(echo "$hud_status" | sed -nE 's/.* ([0-9]+) cells.*/\1/p')
echo "HUD status: $hud_status"
ctl look-at-block "$QX" "$QY" "$QZ" >/dev/null 2>&1 || true
ctl wait 20 >/dev/null
hud_shot_partial=$EVIDENCE/e2e-hud-partial.png
hud_shot_reply=$(ctl screenshot "$hud_shot_partial" 2>&1) || fail "cannot capture the HUD partial frame: $hud_shot_reply"
hud_partial_json=$(python3 "$PORT/tools/hud_pixels.py" "$hud_shot_partial")
hud_partial=$(echo "$hud_partial_json" | jq -r '.magenta')
echo "HUD partial: $hud_partial_json (status says $hud_placed of $hud_cells placed)"
[ "$hud_placed" -gt 0 ] && [ "$hud_placed" -lt "$hud_cells" ] \
    || fail "the HUD rig is not a partial pass: $hud_status"
[ "$hud_partial" -gt 0 ] || fail "the HUD drew no fill pixels for $hud_placed placed cells"
# The overlay is tied to the Builder under the crosshair: looking away removes
# every magenta pixel, so a constant overlay cannot satisfy this assertion.
ctl look 0 -90 >/dev/null 2>&1 || true
ctl wait 20 >/dev/null
hud_shot_away=$EVIDENCE/e2e-hud-away.png
ctl screenshot "$hud_shot_away" >/dev/null 2>&1 || fail "cannot capture the HUD away frame"
hud_away=$(python3 "$PORT/tools/hud_pixels.py" "$hud_shot_away" | jq -r '.magenta')
echo "HUD away: magenta $hud_away"
[ "$hud_away" -eq 0 ] || fail "the HUD still drew $hud_away pixels with no Builder targeted"

# CONTROL: the same stone/air box with no filter spends nothing on skips.
filter_rig 16 -16
install_filter_card none allow
ctl wait 160 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
echo "filter-control status: $line"
echo "$line" | grep -q "27 cells, .*scan complete" || fail "the control did not finish: $line"
line=$(energy "$QX" "$QY" "$QZ")
echo "filter-control energy: $line"
[ "$(filter_spent_of "$line")" = 0 ] \
    || fail "the empty filter spent $(filter_spent_of "$line") FE on skips; expected 0"

QX=$o_QX; QZ=$o_QZ; VX1=$o_VX1; VX2=$o_VX2; VZ1=$o_VZ1; VZ2=$o_VZ2

# --- the quarry's filter path (slice 8) -------------------------------------
# `commonQuarryBlock` consults the same FilterModuleCache as the shaped path (bytecode 298..351):
# on a rejected clone stack it consumes min(energy, builderRfPerSkipped) and calls skip(data) —
# the block is NOT broken and NO drops are collected. A fresh 27-cell box of 18 stone (denied)
# and 9 dirt (allowed) proves both halves: the readout's skip count and 50 FE per skip, and the
# chest holding only the allowed cells' dirt, never the denied stone's cobblestone. The
# filterless differential on the same rig collects all 27.
say "== QUARRY FILTER: a deny filter skips its stone cells without collecting their drops =="
o3_QX=$QX; o3_QZ=$QZ
fill_quarry_filter_volume() { # 18 stone cells above 9 dirt cells
    ctl command "fill $VX1 $VY1 $VZ1 $VX2 $VY2 $VZ2 minecraft:dirt" >/dev/null
    ctl command "fill $VX1 $((VY1 + 1)) $VZ1 $VX2 $VY2 $VZ2 minecraft:stone" >/dev/null
    ctl wait 8 >/dev/null
}
quarry_filter_rig() { # dx dz — a fresh charged Builder over the mixed box
    QX=$((o3_QX + $1)); QZ=$((o3_QZ + $2))
    VX1=$((QX + 5)); VX2=$((QX + 7)); VZ1=$((QZ - 1)); VZ2=$((QZ + 1))
    quarry_rig
    fill_quarry_filter_volume
}
# A quarry card whose filter is authored before the click that installs it.
install_filtered_quarry_card() { # value mode
    local value=$1 mode=$2 line
    ctl command "clear @a" >/dev/null; ctl wait 4 >/dev/null
    ctl give "$CARD" 1 >/dev/null || fail "cannot give a filtered quarry card"
    ctl wait 6 >/dev/null
    ctl select "$CARD" >/dev/null || fail "cannot select the filtered quarry card"
    ctl wait 6 >/dev/null
    line=$(answer shape box 3 3 3)
    echo "$line" | grep -q "Box (Solid) 3x3x3" || fail "the filtered quarry card's shape: $line"
    line=$(answer offset 6 0 0)
    echo "$line" | grep -q "Card offset set to 6 0 0" || fail "the filtered quarry card's offset: $line"
    line=$(answer type quarry)
    echo "$line" | grep -q "Card type set to quarry" || fail "the filtered quarry card's type: $line"
    line=$(answer tagmatching off)
    echo "$line" | grep -q "Card tag matching off" || fail "the filtered quarry card's tag toggle: $line"
    line=$(answer filter "$value" "$mode")
    echo "quarry filter command: $line"
    echo "$line" | grep -q "Card filters $value blocks ($mode)" || fail "the quarry filter command: $line"
    install_held_card "Box (Solid) 3x3x3 offset 6 0 0"
}

quarry_filter_rig 20 -20
line=$(energy "$QX" "$QY" "$QZ")
echo "quarry-filter energy before: $line"
[ "$(energy_of "$line")" = 1000000 ] || fail "the quarry-filter rig did not hold 1000000 FE: $line"
# The replacement is cobblestone so a quarried dirt cell is distinguishable from a skipped
# stone cell (the jar's default dirt would be the same id as the allowed cells' block).
line=$(answer replace "$QX" "$QY" "$QZ" minecraft:cobblestone)
echo "quarry-filter replace: $line"
echo "$line" | grep -q "Builder replacement set to minecraft:cobblestone" || fail "the replacement: $line"
install_filtered_quarry_card minecraft:stone deny
ctl wait 160 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
echo "quarry-filter status: $line"
# 27 cells total: 9 allowed dirt cells are quarried, 18 denied stone cells are skipped. The
# SELFTEST inverts only this skip count, so the assertion cannot pass vacuously.
qf_expected_skip=18
[ "$SELFTEST" = filterquarry ] && qf_expected_skip=17
echo "$line" | grep -q "27 cells, quarry (Normal quarry), replacing with minecraft:cobblestone, 9 quarried, ${qf_expected_skip} skipped, scan complete" \
    || fail "the quarry filter skipped $(echo "$line" | sed -nE 's/.* ([0-9]+) skipped.*/\1/p') cells; expected $qf_expected_skip"
line=$(energy "$QX" "$QY" "$QZ")
echo "quarry-filter energy after: $line"
[ "$(filter_spent_of "$line")" = $((qf_expected_skip * 50)) ] \
    || fail "the skipped quarry cells spent $(filter_spent_of "$line") FE; expected $((qf_expected_skip * 50)) = $qf_expected_skip x 50"
qf_dirt=$(chest_count "$QX" $((QY + 1)) "$QZ" minecraft:dirt)
qf_cobble=$(chest_count "$QX" $((QY + 1)) "$QZ" minecraft:cobblestone)
qf_total=$(chest_total "$QX" $((QY + 1)) "$QZ")
echo "quarry-filter chest: $qf_dirt dirt, $qf_cobble cobblestone (total $qf_total)"
# Only the 9 allowed cells' drops were collected; the denied stone yielded no cobblestone.
[ "$qf_dirt" -eq 9 ] || fail "the quarry filter collected $qf_dirt dirt; expected 9"
[ "$qf_cobble" -eq 0 ] || fail "a denied stone cell handed out $qf_cobble cobblestone"
[ "$qf_total" -eq 9 ] || fail "the quarry-filter chest holds $qf_total items; expected 9"
# The denied cells are still stone; the allowed ones became the replacement block.
qf_stone=$(volume_cells | awk '$4 == "minecraft:stone"' | wc -l)
qf_replaced=$(volume_cells | awk '$4 == "minecraft:cobblestone"' | wc -l)
echo "quarry-filter volume: $qf_stone stone kept, $qf_replaced replacement"
[ "$qf_stone" -eq 18 ] || fail "$qf_stone denied stone cells were broken; expected 18 left in place"
[ "$qf_replaced" -eq 9 ] || fail "$qf_replaced allowed cells were quarried; expected 9"

# CONTROL: the identical mixed rig with no filter — every cell is quarried and collected.
quarry_filter_rig 24 -24
line=$(answer replace "$QX" "$QY" "$QZ" minecraft:cobblestone)
echo "quarry-filter-control replace: $line"
install_quarry_card quarry off
ctl wait 160 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
echo "quarry-filter-control status: $line"
echo "$line" | grep -q "27 cells, quarry (Normal quarry), replacing with minecraft:cobblestone, 27 quarried, scan complete" \
    || fail "the filterless quarry did not finish all 27 cells: $line"

# HUD, part 2: the same bar completely filled on this 27/27 rig. The magenta
# area is proportional to the bar's filled fraction, so the partial frame's
# area over this full frame's area is the placed fraction the status printed.
ctl look-at-block "$QX" "$QY" "$QZ" >/dev/null 2>&1 || true
ctl wait 20 >/dev/null
hud_shot_full=$EVIDENCE/e2e-hud-full.png
ctl screenshot "$hud_shot_full" >/dev/null 2>&1 || fail "cannot capture the HUD full frame"
hud_full_json=$(python3 "$PORT/tools/hud_pixels.py" "$hud_shot_full")
hud_full=$(echo "$hud_full_json" | jq -r '.magenta')
echo "HUD full: $hud_full_json"
[ "$hud_full" -gt "$hud_partial" ] \
    || fail "the full bar ($hud_full px) is not larger than the partial one ($hud_partial px)"
hud_observed=$(((hud_partial * hud_cells + hud_full / 2) / hud_full))
hud_expect=$hud_placed
[ "$SELFTEST" = hud ] && hud_expect=$((hud_placed + 1))
echo "HUD pixels: $hud_partial / $hud_full of the bar -> $hud_observed of $hud_cells cells (status says $hud_placed)"
[ "$hud_observed" -eq "$hud_expect" ] \
    || fail "the HUD painted $hud_observed cells' worth; expected $hud_expect (status says $hud_placed)"

line=$(energy "$QX" "$QY" "$QZ")
echo "quarry-filter-control energy: $line"
[ "$(filter_spent_of "$line")" = 0 ] || fail "a filterless quarry spent $(filter_spent_of "$line") FE on skips"
qfc_dirt=$(chest_count "$QX" $((QY + 1)) "$QZ" minecraft:dirt)
qfc_cobble=$(chest_count "$QX" $((QY + 1)) "$QZ" minecraft:cobblestone)
qfc_total=$(chest_total "$QX" $((QY + 1)) "$QZ")
echo "quarry-filter-control chest: $qfc_dirt dirt, $qfc_cobble cobblestone (total $qfc_total)"
[ "$qfc_dirt" -eq 9 ] && [ "$qfc_cobble" -eq 18 ] && [ "$qfc_total" -eq 27 ] \
    || fail "the filterless quarry did not collect everything ($qfc_dirt dirt, $qfc_cobble cobble, total $qfc_total)"

QX=$o_QX; QZ=$o_QZ; VX1=$o_VX1; VX2=$o_VX2; VZ1=$o_VZ1; VZ2=$o_VZ2

say "the Builder's loot table drops the Builder"
# `ctl break` mines the way a player does: survival (creative's instant break is not on that path)
# and far from the world spawn, whose protection refuses a non-op player's break. So the block is
# set in The End, where the campaign's item-count scenarios go because it has no ambient drops, and
# the drop needs the correct tool (`needs_iron_tool`) — an iron pickaxe.
ctl command "execute in minecraft:the_end run tp @s 3.5 100 5.5" >/dev/null
ctl wait 20
echo "fill reply: $(ctl command "execute in minecraft:the_end run fill 0 63 0 6 63 6 minecraft:stone" 2>&1)"
echo "setblock reply: $(ctl command "execute in minecraft:the_end run setblock 3 64 3 $BUILDER" 2>&1)"
echo "tp reply: $(ctl command "execute in minecraft:the_end run tp @s 3.5 64 5.5" 2>&1)"
ctl command "gamemode survival @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 20
echo "dimension: $(ctl state | jq -c '{dimension: (.dimension // .world.dimension // "?"), pos: .player.position}')"
echo "end block: $(block_name 3 64 3)"
[ "$(block_name 3 64 3)" = "$BUILDER" ] || fail "the Builder to break is not in The End"
ctl give minecraft:iron_pickaxe 1 >/dev/null || fail "cannot give the iron pickaxe"
ctl wait 6
ctl select minecraft:iron_pickaxe >/dev/null || fail "cannot hold the iron pickaxe"
ctl wait 4
ctl look-at block 3 64 3 >/dev/null 2>&1 || true
ctl wait 6
if ! loot_break=$(ctl break 3 64 3 --timeout 150 2>&1); then
    echo "break reply: $loot_break; state: $(ctl state | jq -c '{pos: .player.position, target: .crosshair}')"
    fail "cannot break the Builder"
fi
echo "break reply: $loot_break"
# The break reply is the loot table's own verdict (`drops`); then the drop is picked up by walking
# onto it, so the item's presence in the inventory is asserted too.
loot_drop=$(jq -r --arg i "$BUILDER" '.drops[$i] // 0' <<<"$loot_break" 2>/dev/null || echo 0)
echo "loot table drops: $loot_drop"
[ "$loot_drop" -ge 1 ] || fail "the Builder's loot table dropped $loot_drop of it: $loot_break"
ctl tp 3.5 64 3.5 >/dev/null
ctl wait 30
loot_block=$(block_name 3 64 3)
loot=$(count_item "$BUILDER")
echo "after the break: $loot_block at 3 64 3; builders in the inventory: $loot"
[ "$loot_block" = minecraft:air ] || fail "the broken Builder is still $loot_block"
[ "$loot" -eq 1 ] || fail "the Builder's loot table dropped $loot of it, expected 1"
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:overworld run tp @s $((X + 0)).5 $Y $((Z1 + 3)).5" >/dev/null
ctl wait 20

say "/rftoolsbuilder reset returns the held card to the default solid 5x5x5 box"
ctl command "clear @s" >/dev/null
ctl wait 6
ctl give "$CARD" 1 >/dev/null || fail "cannot give the card for reset"
ctl wait 6
ctl select "$CARD" >/dev/null
ctl wait 4
reset_line=$(answer reset)
echo "reset: $reset_line"
# The reply is the command's readout of the card it just wrote: `ShapeCardData.DEFAULT`, a solid
# 5x5x5 box at offset 0 0 0 (125 cells). The install path itself is proven by the 3x3x3 phase above.
echo "$reset_line" | grep -q "Card reset to the jar's default: Box (Solid) 5x5x5 offset 0 0 0" \
    || fail "reset did not write the jar's default card: $reset_line"
cards=$(count_item "$CARD")
echo "cards in the inventory after reset: $cards"
[ "$cards" -eq 1 ] || fail "the reset consumed the card ($cards left)"

# --- the pump/liquid cards and the Builder's fluid tank (slice 9) ------------
# The jar moves one whole 1000 mB bucket per source cell (checkFluidTank's SIMULATE
# fill == 1000; findAndConsumeLiquid drains 1000). The Builder's own 64-bucket tank
# stands in for the external tank above/below the Builder (no tank block here), and
# /rftoolsbuilder fluid reads the saved fluids compound the capability reads too.
say "PUMP: a pump card moves 27 water sources into the tank, a whole bucket each"
o3_QX=$QX; o3_QZ=$QZ
pump_rig() { # dx dz
    QX=$((o3_QX + $1)); QZ=$((o3_QZ + $2))
    VX1=$((QX + 5)); VX2=$((QX + 7)); VZ1=$((QZ - 1)); VZ2=$((QZ + 1))
    quarry_rig
}
water_volume() {
    # A stone shell holds the sources in place while the pump walks the 27 cells.
    echo "shell fill: $(ctl command "fill $((VX1 - 1)) $((VY1 - 1)) $((VZ1 - 1)) $((VX2 + 1)) $((VY2 + 1)) $((VZ2 + 1)) minecraft:stone" 2>&1 | head -1)"
    echo "water fill: $(ctl command "fill $VX1 $VY1 $VZ1 $VX2 $VY2 $VZ2 minecraft:water" 2>&1 | head -1)"
    ctl wait 10 >/dev/null
}
pump_rig -22 -22
water_volume
line=$(fluid "$QX" "$QY" "$QZ")
echo "fluid before: $line"
[ "$(fluid_mb_of "$line")" = 0 ] || fail "a fresh Builder already held fluid: $line"
echo "water before: $(volume "$VX1" "$VY1" "$VZ1" "$VX2" "$VY2" "$VZ2" minecraft:water)"
echo "cell samples before: $(block_name "$VX1" "$VY1" "$VZ1") $(block_name "$((VX1 + 1))" "$VY2" "$VZ2") $(ctl block "$VX1" "$VY1" "$VZ1" 2>&1 | head -1)"
[ "$(volume "$VX1" "$VY1" "$VZ1" "$VX2" "$VY2" "$VZ2" minecraft:water)" = 27 ] \
    || fail "the rig did not hold 27 water sources"
install_quarry_card pump off
line=$(status "$QX" "$QY" "$QZ")
echo "pump status: $line"
echo "$line" | grep -q "pump (Pump)" || fail "the pump card was not in the Builder: $line"
ctl wait 120 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
echo "pump status: $line"
echo "$line" | grep -q "27 pumped, scan complete" || fail "the pump pass did not finish: $line"
line=$(fluid "$QX" "$QY" "$QZ")
echo "fluid after pump: $line"
mb=$(fluid_mb_of "$line")
pump_expected=27000
# SELFTEST=pump inverts the exact-millibucket assertion, so it must end EXIT:1.
[ "$SELFTEST" = pump ] && pump_expected=27001
echo "pump tank: $mb mB (expected $pump_expected = 27 x 1000)"
[ "$mb" = "$pump_expected" ] || fail "the pump moved $mb mB; expected $pump_expected"
echo "water after pump: $(volume "$VX1" "$VY1" "$VZ1" "$VX2" "$VY2" "$VZ2" minecraft:water)"
[ "$(volume "$VX1" "$VY1" "$VZ1" "$VX2" "$VY2" "$VZ2" minecraft:water)" = 0 ] \
    || fail "the pump left a source block in the volume"
volume_all minecraft:air || fail "the pump did not leave the 27 source cells as air"

say "LIQUID: a liquid card places the 27 buckets back, one per replaceable cell"
install_quarry_card liquid off
line=$(status "$QX" "$QY" "$QZ")
echo "liquid status: $line"
echo "$line" | grep -q "liquid (Place liquids)" || fail "the liquid card was not installed: $line"
ctl wait 120 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
echo "liquid status: $line"
echo "$line" | grep -q "27 placed, scan complete" || fail "the liquid pass did not finish: $line"
line=$(fluid "$QX" "$QY" "$QZ")
echo "fluid after liquid: $line"
[ "$(fluid_mb_of "$line")" = 0 ] || fail "the liquid card did not drain the 27 buckets: $line"
echo "water after liquid: $(volume "$VX1" "$VY1" "$VZ1" "$VX2" "$VY2" "$VZ2" minecraft:water)"
[ "$(volume "$VX1" "$VY1" "$VZ1" "$VX2" "$VY2" "$VZ2" minecraft:water)" = 27 ] \
    || fail "the liquid card did not place 27 source cells"

say "CONTROL: a quarry card over the same water rig collects no fluid"
pump_rig -26 -26
water_volume
install_quarry_card quarry off
ctl wait 120 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
echo "quarry-water status: $line"
line=$(fluid "$QX" "$QY" "$QZ")
echo "quarry-water fluid: $line"
[ "$(fluid_mb_of "$line")" = 0 ] || fail "a quarry card collected fluid: $line"

QX=$o3_QX; QZ=$o3_QZ; VX1=$o_VX1; VX2=$o_VX2; VZ1=$o_VZ1; VZ2=$o_VZ2

# --- the movers (slice 10) ---------------------------------------------------
# The jar moves ENTITIES by interpolated per-tick position writes and writes
# invisible marker/platform blocks; it does not teleport a block placed on the
# source. The primary assertion is therefore the moved entity. A cow with NoAI
# stands still on the source mover, the controller's `move` sends it to an
# available destination mover over floor(distance) ticks, and the card transfers
# on arrival. The block read at the destination is the mover MARKER block that
# was placed there (not a block carried by the move — that would be an extension).
MOVER=rftoolsbuilder:mover
CONTROLLER=rftoolsbuilder:mover_controller
manswer() { # a mover command through player chat; `ctl chat` does not carry a
             # native command's reply, `ctl messages` does. Take only NEW lines
             # so an earlier command's words cannot answer this assertion.
    local prev out="" i
    # `messages` is NEWEST FIRST, so the new reply is the head once it differs.
    prev=$(ctl messages 20 2>/dev/null | jq -r '.chat[0] // empty' 2>/dev/null || true)
    for i in 1 2 3 4 5; do
        ctl chat "/rftoolsbuilder $*" >/dev/null 2>&1
        ctl wait 5 >/dev/null
        out=$(ctl messages 20 2>/dev/null | jq -r '.chat[0] // empty' 2>/dev/null || true)
        [ -n "$out" ] && [ "$out" != "$prev" ] && { echo "$out"; return 0; }
        ctl wait 3 >/dev/null
    done
    echo "$out"
}
cows_near() { # x z radius — type-filtered `ctl entities`, not an error-free reply
    ctl entities 40 cow 2>/dev/null | jq -r --argjson x "$1" --argjson z "$2" --argjson r "$3" \
        '[.entities[] | select(.type == "minecraft:cow")
          | select(((.pos[0]-$x)*(.pos[0]-$x)) + ((.pos[2]-$z)*(.pos[2]-$z)) <= $r*$r)] | length' 2>/dev/null || echo 0
}
cow_list() { ctl entities 40 cow 2>/dev/null | jq -c '[.entities[] | select(.type == "minecraft:cow") | .pos]' 2>/dev/null || echo '[]'; }

say "MOVER: a controller sends the cow on a source mover to an available destination"
# The quarry phases teleported the player to the last rig, so anchor this rig to
# the player's CURRENT position — `ctl entities` measures radius from the player.
PXM=$(ctl state | jq -r '.player.position[0]' | cut -d. -f1)
PZM=$(ctl state | jq -r '.player.position[2]' | cut -d. -f1)
MX=$((PXM - 6)); MZ=$((PZM + 6)); DX=$((MX + 4)); CX=$MX; CZ=$((MZ + 3))
ctl command "fill $((MX - 2)) 101 $((MZ - 2)) $((DX + 2)) 104 $((MZ + 2)) minecraft:air" >/dev/null 2>&1 || true
ctl command "fill $((MX - 2)) 100 $((MZ - 2)) $((DX + 2)) 100 $((MZ + 2)) minecraft:stone" >/dev/null
ctl wait 8 >/dev/null
ctl setblock "$MX" 101 "$MZ" "$MOVER" >/dev/null
ctl setblock "$DX" 101 "$MZ" "$MOVER" >/dev/null
ctl setblock "$CX" 101 "$CZ" "$CONTROLLER" >/dev/null
ctl wait 12 >/dev/null
echo "source marker: $(block_name "$MX" 101 "$MZ"); destination marker: $(block_name "$DX" 101 "$MZ"); controller: $(block_name "$CX" 101 "$CZ")"
[ "$(block_name "$MX" 101 "$MZ")" = "$MOVER" ] || fail "the source mover block did not load"
[ "$(block_name "$DX" 101 "$MZ")" = "$MOVER" ] || fail "the destination mover block did not load"
[ "$(block_name "$CX" 101 "$CZ")" = "$CONTROLLER" ] || fail "the mover controller block did not load"
echo "controller charge: $(manswer movercharge "$CX" 101 "$CZ" 100000)"
echo "source card: $(manswer movercard "$MX" 101 "$MZ" load)"
# The vehicle card carries its own block list and the grab AABB is that list's
# box (`EntityMovementLogic.getVehicleAABB`), not a fixed 3x3 around the mover.
# Two cells: the mover's own and the one above it, so a cow standing on the
# mover is inside.
ctl setblock $((MX - 1)) 101 "$MZ" minecraft:stone >/dev/null
ctl setblock $((MX + 1)) 101 "$MZ" minecraft:stone >/dev/null
echo "source vehicle: $(manswer movervehicle "$MX" 101 "$MZ" 0 0 0 0 1 0)"
echo "source status: $(manswer moverstatus "$MX" 101 "$MZ")"
# One cow straddles the AABB's east edge (x = MX+1, its 0.9-wide body
# [MX+0.55, MX+1.45] crossing the exclusive max MX+1), one sits west of the box
# (x = MX-0.5, box [MX-0.95, MX-0.05]: inside the old fixed 3x3, strictly outside
# the card's AABB). Both share the AABB's z centre MZ+0.5. The grabbed map is
# what keeps the west cow out for the whole move: the per-tick re-read used to
# sweep it up as the volume travelled east. A summon/tp at an integer x lands
# the mob at the block centre (x+0.5), which is 0.05 outside the AABB, so the
# exact half-block coordinates are necessary for a genuine edge straddle.
MXC=$(awk -v x="$MX" 'BEGIN{printf "%.1f", x+0.5}')
MZC=$(awk -v z="$MZ" 'BEGIN{printf "%.1f", z+0.5}')
EDGEX=$(awk -v x="$MX" 'BEGIN{printf "%.1f", x+1.0}')
OUTX=$(awk -v x="$MX" 'BEGIN{printf "%.1f", x-0.5}')
echo "grab AABB [$MX,101,$MZ]..[$((MX+1)),103,$((MZ+1))]; edge cow x=$EDGEX z=$MZC; outside cow x=$OUTX z=$MZC"
ctl command "summon minecraft:cow $EDGEX 102 $MZC {NoAI:1b,Silent:1b,PersistenceRequired:1b,Tags:[\"grabedge\"]}" >/dev/null
ctl wait 2 >/dev/null
echo "edge tp: $(ctl command "tp @e[tag=grabedge] $EDGEX 102 $MZC" 2>&1)"
ctl command "summon minecraft:cow $OUTX 102 $MZC {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
ctl wait 12 >/dev/null
echo "cow entities raw: $(ctl entities 40 cow 2>&1)"
echo "cow before: $(cow_list)"
cows_before_source=$(cows_near "$MX" "$MZ" 2)
cows_before_dest=$(cows_near "$DX" "$MZ" 2)
echo "cows before: source $cows_before_source, destination $cows_before_dest"
[ "$cows_before_source" -eq 2 ] || fail "the two cows are not beside the source mover: $cows_before_source"
[ "$cows_before_dest" -eq 0 ] || fail "a cow is already at the destination mover: $cows_before_dest"
move_reply=$(manswer move "$CX" 101 "$CZ" "$MX" 101 "$MZ" "$DX" 101 "$MZ")
echo "move: $move_reply"
echo "$move_reply" | grep -q "4 ticks, 1000 FE" || fail "the controller did not charge the jar's 1000 FE for a 4-tick move: $move_reply"
ctl wait 80 >/dev/null
echo "cow after: $(cow_list)"
echo "source status after: $(manswer moverstatus "$MX" 101 "$MZ")"
echo "destination status after: $(manswer moverstatus "$DX" 101 "$MZ")"
cows_after_dest=$(cows_near "$DX" "$MZ" 2)
cows_after_source=$(cows_near "$MX" "$MZ" 2)
echo "cows after: destination $cows_after_dest, source $cows_after_source"
# The card's AABB grabs only the straddling cow; the fixed 3x3 grabbed both.
expect_dest=1
[ "$SELFTEST" = mover ] && expect_dest=2
[ "$cows_after_dest" -eq "$expect_dest" ] || fail_selftest "the destination mover counted $cows_after_dest cow(s); expected $expect_dest"
[ "$cows_after_source" -eq 1 ] || fail "the source mover counted $cows_after_source cow(s); expected the 1 outside the AABB"
echo "destination block: $(block_name "$DX" 101 "$MZ")"
[ "$(block_name "$DX" 101 "$MZ")" = "$MOVER" ] || fail "the destination marker block is missing"
# Idempotence control: the card left with the arrival, so a second move on the
# same source is refused and the destination is unchanged.
second=$(manswer move "$CX" 101 "$CZ" "$MX" 101 "$MZ" "$DX" 101 "$MZ")
echo "second move: $second"
echo "$second" | grep -q "no vehicle card" || fail "a second move was allowed on a source whose card left: $second"
[ "$(cows_near "$DX" "$MZ" 2)" -eq "$expect_dest" ] || fail "the refused second move changed the destination count"
ctl look-at-block "$DX" 101 "$MZ" >/dev/null 2>&1 || true
ctl wait 20 >/dev/null
mover_shot=$SHOT_DIR/e2e-mover-grab.png
ctl screenshot "$mover_shot" >/dev/null 2>&1 || fail "cannot capture the mover frame"
echo "mover frame: $mover_shot"

say "MOVER CONTROL: with no vehicle card the cow stays on the source mover"
SX2=$((DX + 6)); D2X=$((SX2 + 4))
ctl command "fill $((SX2 - 2)) 101 $((MZ - 2)) $((D2X + 2)) 104 $((MZ + 2)) minecraft:air" >/dev/null 2>&1 || true
ctl command "fill $((SX2 - 2)) 100 $((MZ - 2)) $((D2X + 2)) 100 $((MZ + 2)) minecraft:stone" >/dev/null
ctl setblock "$SX2" 101 "$MZ" "$MOVER" >/dev/null
ctl setblock "$D2X" 101 "$MZ" "$MOVER" >/dev/null
ctl wait 10 >/dev/null
ctl command "summon minecraft:cow $((SX2)).5 102 $((MZ)).5 {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
ctl wait 10 >/dev/null
echo "control cow before: $(cow_list)"
refusal=$(manswer move "$CX" 101 "$CZ" "$SX2" 101 "$MZ" "$D2X" 101 "$MZ")
echo "control move: $refusal"
echo "$refusal" | grep -q "no vehicle card" || fail "a cardless mover was allowed to move: $refusal"
ctl wait 40 >/dev/null
control_source=$(cows_near "$SX2" "$MZ" 2)
control_dest=$(cows_near "$D2X" "$MZ" 2)
echo "control cow at source: $control_source, at destination: $control_dest"
[ "$control_source" -ge 1 ] || fail "the cardless control cow left its source"
[ "$control_dest" -eq 0 ] || fail "the cardless control cow reached the destination"

# --- the mover controller's own infused level -------------------------------
# MoverControllerTileEntity carries its own DefaultInfusable, saved as the int
# `infusable` (the same key the Builder and the shield projector write) and read
# in getPowerPerMove as (int)(RF_PER_MOVE * (2 - factor) / 2). At 128 of 256
# (factor 0.5) the same 4-tick move costs 750 FE, not the plain 1000, and the
# /moverstatus controller line prints the fee and the factor it read.
if [ "$SELFTEST" = 0 ] || [ "$SELFTEST" = moverinfusion ]; then
say "MOVER INFUSION: the controller's own saved level scales its FE per move"
IMZ=$((MZ + 8))
IMX=$MX; IDX=$DX; ICX=$CX; ICZ=$((IMZ + 3))
ctl command "fill $((IMX - 2)) 101 $((IMZ - 2)) $((IDX + 2)) 104 $((IMZ + 2)) minecraft:air" >/dev/null 2>&1 || true
ctl command "fill $((IMX - 2)) 100 $((IMZ - 2)) $((IDX + 2)) 100 $((IMZ + 2)) minecraft:stone" >/dev/null
ctl wait 8 >/dev/null
ctl setblock "$IMX" 101 "$IMZ" "$MOVER" >/dev/null
ctl setblock "$IDX" 101 "$IMZ" "$MOVER" >/dev/null
ctl setblock "$ICX" 101 "$ICZ" "$CONTROLLER" >/dev/null
ctl wait 12 >/dev/null
[ "$(block_name "$IMX" 101 "$IMZ")" = "$MOVER" ] || fail "the infusion source mover did not load"
[ "$(block_name "$IDX" 101 "$IMZ")" = "$MOVER" ] || fail "the infusion destination mover did not load"
[ "$(block_name "$ICX" 101 "$ICZ")" = "$CONTROLLER" ] || fail "the infusion controller did not load"
echo "infusion controller charge: $(manswer movercharge "$ICX" 101 "$ICZ" 100000)"
ctl command "data merge block $ICX 101 $ICZ {infusable:128}" >/dev/null
ctl wait 4 >/dev/null
echo "infusion source card: $(manswer movercard "$IMX" 101 "$IMZ" load)"
echo "infusion source vehicle: $(manswer movervehicle "$IMX" 101 "$IMZ" 0 0 0 0 1 0)"
# The cow must stand inside the card AABB [IMX,101,IMZ]..[IMX+1,103,IMZ+1]:
# `$((IMX)).5` for a negative IMX is IMX-0.5, 0.05 outside on both x and z.
IMXC=$(awk -v x="$IMX" 'BEGIN{printf "%.1f", x+0.5}')
IMZC=$(awk -v z="$IMZ" 'BEGIN{printf "%.1f", z+0.5}')
ctl command "summon minecraft:cow $IMXC 102 $IMZC {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
ctl wait 12 >/dev/null
[ "$(cows_near "$IMX" "$IMZ" 2)" -ge 1 ] || fail "no cow was standing on the infusion source mover"
ctrl_before=$(manswer moverstatus "$ICX" 101 "$ICZ")
echo "infusion controller before: $ctrl_before"
mov_fe() { sed -nE 's/.*: ([0-9]+)\/[0-9]+ FE.*/\1/p' <<<"$1"; }
before_fe=$(mov_fe "$ctrl_before")
[ -n "$before_fe" ] || fail "the controller readout has no FE: $ctrl_before"
imove_reply=$(manswer move "$ICX" 101 "$ICZ" "$IMX" 101 "$IMZ" "$IDX" 101 "$IMZ")
echo "infusion move: $imove_reply"
echo "$imove_reply" | grep -q "4 ticks" || fail "the infusion move was not the 4-tick span: $imove_reply"
ctl wait 80 >/dev/null
ctrl_after=$(manswer moverstatus "$ICX" 101 "$ICZ")
echo "infusion controller after: $ctrl_after"
after_fe=$(mov_fe "$ctrl_after")
[ -n "$after_fe" ] || fail "the controller readout has no FE after: $ctrl_after"
spent=$((before_fe - after_fe))
echo "infusion controller spent: $spent FE (before $before_fe, after $after_fe)"
echo "$ctrl_after" | grep -q "infusion 0.5" || fail "the controller readout did not print the factor: $ctrl_after"
if [ "$SELFTEST" = moverinfusion ]; then
    [ "$spent" = 1000 ] || fail_selftest "the infused mover controller spent $spent FE; expected the plain 1000"
else
    [ "$spent" = 750 ] || fail "the infused mover controller spent $spent FE; expected 750"
    [ "$(cows_near "$IDX" "$IMZ" 2)" -ge 1 ] || fail "the infusion cow did not arrive at the destination mover"
    echo "$ctrl_after" | grep -q "750 FE/move" || fail "the controller readout did not print the infused fee: $ctrl_after"
fi
fi

# --- the shields (slice 11) -------------------------------------------------
# The jar damages entities inside a composed shield with `entity.hurt(source,
# damage)` on their block's `entityInside`; this port applies the same hurt from
# the projector's tick over the composed AABB. A NoAI cow inside the volume must
# lose health while an identical cow outside is untouched; an uncharged
# projector is the counterfactual and `SELFTEST=shield` flips the expectation.
SH_PROJ=rftoolsbuilder:shield_projector
SH_BLOCK=rftoolsbuilder:shield_block
SH_TEMPLATE=rftoolsbuilder:shield_template_block

cow_health() { # x z radius -> the first cow's health there, 0 when none
    ctl entities 40 cow 2>/dev/null | jq -r --argjson x "$1" --argjson z "$2" --argjson r "$3" \
        '[.entities[] | select(.type == "minecraft:cow")
          | select(((.pos[0]-$x)*(.pos[0]-$x)) + ((.pos[2]-$z)*(.pos[2]-$z)) <= $r*$r)
          | .health] | (if length == 0 then 0 else (.[0] | floor) end)' 2>/dev/null || echo 0
}
cow_health_exact() { # x z radius -> the first cow's exact (unfloored) health there, 0 when none
    ctl entities 40 cow 2>/dev/null | jq -r --argjson x "$1" --argjson z "$2" --argjson r "$3" \
        '[.entities[] | select(.type == "minecraft:cow")
          | select(((.pos[0]-$x)*(.pos[0]-$x)) + ((.pos[2]-$z)*(.pos[2]-$z)) <= $r*$r)
          | .health] | (if length == 0 then 0 else .[0] end)' 2>/dev/null || echo 0
}

say "SHIELD: a charged projector hurts a cow inside its composed volume, not one outside"
PXS=$(ctl state | jq -r '.player.position[0]' | cut -d. -f1)
PZS=$(ctl state | jq -r '.player.position[2]' | cut -d. -f1)
SX0=$((PXS - 12)); SZ0=$((PZS - 12)); OUTX=$((SX0 + 6))
ctl command "fill $((SX0-5)) 101 $((SZ0-3)) $((OUTX+3)) 104 $((SZ0+3)) minecraft:air" >/dev/null 2>&1 || true
ctl command "fill $((SX0-5)) 100 $((SZ0-3)) $((OUTX+3)) 100 $((SZ0+3)) minecraft:stone" >/dev/null
ctl wait 8 >/dev/null
ctl setblock "$SX0" 101 "$SZ0" "$SH_PROJ" >/dev/null
ctl wait 10 >/dev/null
echo "projector block: $(block_name "$SX0" 101 "$SZ0")"
[ "$(block_name "$SX0" 101 "$SZ0")" = "$SH_PROJ" ] || fail "the shield projector block did not load"
echo "projector charge: $(manswer shieldcharge "$SX0" 101 "$SZ0" 200000)"
mode_reply=$(manswer shieldmode "$SX0" 101 "$SZ0" generic)
echo "damage mode: $mode_reply"
echo "$mode_reply" | grep -q "shield damage mode at .*: generic" || fail "the damage mode reply was not parsed: $mode_reply"
# The shielding and template blocks ship with this slice: place and read both back.
BX=$((SX0 - 4)); BZ=$((SZ0))
ctl setblock "$BX" 101 "$BZ" "$SH_BLOCK" >/dev/null
ctl setblock "$((BX+2))" 101 "$BZ" "$SH_TEMPLATE" >/dev/null
ctl wait 10 >/dev/null
echo "shield block: $(block_name "$BX" 101 "$BZ"); template: $(block_name "$((BX+2))" 101 "$BZ")"
[ "$(block_name "$BX" 101 "$BZ")" = "$SH_BLOCK" ] || fail "the shield block did not load"
[ "$(block_name "$((BX+2))" 101 "$BZ")" = "$SH_TEMPLATE" ] || fail "the shield template block did not load"
ctl command "summon minecraft:cow $((SX0)).5 102 $((SZ0)).5 {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
ctl command "summon minecraft:cow $((OUTX)).5 102 $((SZ0)).5 {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
ctl wait 8 >/dev/null
in_health=$(cow_health "$SX0" "$SZ0" 1)
out_health=$(cow_health "$OUTX" "$SZ0" 1)
echo "cow health before compose: inside=$in_health outside=$out_health"
[ "$in_health" = 10 ] || fail "the inside cow was not at full health before the shield was composed"
[ "$out_health" = 10 ] || fail "the outside cow was not at full health before the shield was composed"
compose_reply=$(manswer shield "$SX0" 101 "$SZ0" compose "$SX0" 102 "$SZ0" 1)
echo "compose: $compose_reply"
echo "$compose_reply" | grep -q "composed 27 cells" || fail "the shield did not compose a 27-cell volume: $compose_reply"
status_reply=$(manswer shieldstatus "$SX0" 101 "$SZ0")
echo "shield status: $status_reply"
echo "$status_reply" | grep -q "composed 27 cells, generic, active" || fail "the shield status did not read back: $status_reply"
ctl wait 12 >/dev/null
in_health=$(cow_health "$SX0" "$SZ0" 1)
out_health=$(cow_health "$OUTX" "$SZ0" 1)
status_reply=$(manswer shieldstatus "$SX0" 101 "$SZ0")
echo "cow health after compose: inside=$in_health outside=$out_health"
echo "shield status after: $status_reply"
echo "$status_reply" | grep -Eq '[1-9][0-9]* hits x 5\.0' || fail "the projector counted no damage spikes: $status_reply"
[ "$out_health" = 10 ] || fail "the shield hurt a cow outside its volume: $out_health"
if [ "$SELFTEST" = shield ]; then
    [ "$in_health" = 10 ] || fail "the shield left the inside cow at full health: $in_health"
else
    [ "$in_health" -lt 10 ] || fail "the shield did not hurt the cow inside its volume: $in_health"
fi

say "SHIELD CONTROL: an unpowered projector leaves its cow at full health"
UX=$((OUTX + 6)); UZ=$((SZ0))
ctl command "fill $((UX-2)) 101 $((UZ-2)) $((UX+2)) 104 $((UZ+2)) minecraft:air" >/dev/null 2>&1 || true
ctl command "fill $((UX-2)) 100 $((UZ-2)) $((UX+2)) 100 $((UZ+2)) minecraft:stone" >/dev/null
ctl setblock "$UX" 101 "$UZ" "$SH_PROJ" >/dev/null
ctl wait 10 >/dev/null
ctl command "summon minecraft:cow $((UX)).5 102 $((UZ)).5 {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
ctl wait 8 >/dev/null
unpowered_reply=$(manswer shield "$UX" 101 "$UZ" compose "$UX" 102 "$UZ" 1)
echo "unpowered compose: $unpowered_reply"
ctl wait 20 >/dev/null
unpowered_health=$(cow_health "$UX" "$UZ" 1)
echo "unpowered cow health: $unpowered_health"
[ "$unpowered_health" = 10 ] || fail "an uncharged shield hurt the cow inside it: $unpowered_health"

# --- the shield's own infused level -----------------------------------------
# The jar's ShieldProjectorTileEntity has its own DefaultInfusable, saved as the
# int `infusable` (the same key the Builder writes) and read in
# applyDamageToEntity as (int)(rfPerSpike*costFactor*(4-infused)/4) FE and
# 5.0*damageFactor*(1+infused/2) damage. The buffer makes the count
# deterministic, not timing: one spike is charged at a time, and after it the
# energy left cannot pay another. At level 128 (factor 0.5) a spike costs 875
# and deals 6.25; the plain rig pays 1000 and deals 5.0.
if [ "$SELFTEST" = 0 ] || [ "$SELFTEST" = shieldinfusion ]; then
say "SHIELD INFUSION: the projector's own saved level scales its spike cost and damage"
PXI=$(ctl state | jq -r '.player.position[0]' | cut -d. -f1)
PZI=$(ctl state | jq -r '.player.position[2]' | cut -d. -f1)
IY=121
IX=$((PXI - 16)); IZ=$((PZI - 16)); CX=$((IX + 10))
ctl command "fill $((IX - 3)) 120 $((IZ - 3)) $((CX + 3)) 123 $((IZ + 3)) minecraft:air" >/dev/null 2>&1 || true
ctl command "fill $((IX - 3)) 120 $((IZ - 3)) $((CX + 3)) 120 $((IZ + 3)) minecraft:stone" >/dev/null
ctl wait 8 >/dev/null
ctl setblock "$IX" "$IY" "$IZ" "$SH_PROJ" >/dev/null
ctl setblock "$CX" "$IY" "$IZ" "$SH_PROJ" >/dev/null
ctl wait 10 >/dev/null
[ "$(block_name "$IX" "$IY" "$IZ")" = "$SH_PROJ" ] || fail "the infusion projector did not load"
[ "$(block_name "$CX" "$IY" "$IZ")" = "$SH_PROJ" ] || fail "the plain projector did not load"
ctl command "data merge block $IX $IY $IZ {infusable:128}" >/dev/null
ctl wait 4 >/dev/null
ctl command "summon minecraft:cow $((IX)).5 122 $((IZ)).5 {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
ctl command "summon minecraft:cow $((CX)).5 122 $((IZ)).5 {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
ctl wait 8 >/dev/null
[ "$(cow_health "$IX" "$IZ" 1)" = 10 ] || fail "the infusion cow was not at full health"
[ "$(cow_health "$CX" "$IZ" 1)" = 10 ] || fail "the plain cow was not at full health"
echo "infused compose: $(manswer shield "$IX" "$IY" "$IZ" compose "$IX" 122 "$IZ" 1)"
echo "plain compose: $(manswer shield "$CX" "$IY" "$IZ" compose "$CX" 122 "$IZ" 1)"
shield_fe() { sed -nE 's/.*, ([0-9]+)\/200000 FE.*/\1/p' <<<"$1"; }
shield_hits() { sed -nE 's/.*, ([0-9]+) hits x .*/\1/p' <<<"$1"; }
# One spike's worth on each rig: the infused one keeps 125 FE, the plain one 0.
inf_charge1=$(manswer shieldcharge "$IX" "$IY" "$IZ" 1000)
plain_charge1=$(manswer shieldcharge "$CX" "$IY" "$IZ" 1000)
echo "infused charge: $inf_charge1"
echo "plain charge: $plain_charge1"
ctl wait 20 >/dev/null
inf_status=$(manswer shieldstatus "$IX" "$IY" "$IZ")
plain_status=$(manswer shieldstatus "$CX" "$IY" "$IZ")
inf_h=$(cow_health_exact "$IX" "$IZ" 1)
plain_h=$(cow_health_exact "$CX" "$IZ" 1)
echo "infused status: $inf_status (cow $inf_h)"
echo "plain status: $plain_status (cow $plain_h)"
echo "$inf_status" | grep -q 'infusion 0.5$' || fail "the infused readout did not print the factor: $inf_status"
echo "$plain_status" | grep -q 'infusion 0$' || fail "the plain readout did not print factor 0: $plain_status"
# A second spike on each rig: shieldcharge tops the buffer up TO the amount, so
# the infused rig takes 875 more (125 -> 1000) and the plain one 1000 (0 -> 1000).
inf_charge2=$(manswer shieldcharge "$IX" "$IY" "$IZ" 1000)
plain_charge2=$(manswer shieldcharge "$CX" "$IY" "$IZ" 1000)
echo "infused charge 2: $inf_charge2"
echo "plain charge 2: $plain_charge2"
echo "$inf_charge2" | grep -q 'inserted 875' || fail "the second infused charge did not insert 875 FE: $inf_charge2"
echo "$plain_charge2" | grep -q 'inserted 1000' || fail "the second plain charge did not insert 1000 FE: $plain_charge2"
ctl wait 20 >/dev/null
inf_status=$(manswer shieldstatus "$IX" "$IY" "$IZ")
plain_status=$(manswer shieldstatus "$CX" "$IY" "$IZ")
echo "infused status after two spikes: $inf_status"
echo "plain status after two spikes: $plain_status"
near() { awk -v a="$1" -v b="$2" 'BEGIN{d=a-b; if (d<0) d=-d; exit !(d<0.001)}'; }
# What two spikes actually cost: inserted minus what is left.
inf_spent=$((1000 + 875 - $(shield_fe "$inf_status")))
plain_spent=$((1000 + 1000 - $(shield_fe "$plain_status")))
echo "spent on two spikes: infused $inf_spent FE, plain $plain_spent FE"
if [ "$SELFTEST" = shieldinfusion ]; then
    # The inversion: the plain rig's figures are expected from the infused one.
    [ "$inf_spent" = 2000 ] \
        || fail_selftest "the infused shield spent $inf_spent FE; expected the plain 2000"
    near "$inf_h" 5.0 || fail_selftest "the infused spike dealt 6.25 (cow $inf_h); expected the plain 5.0"
else
    [ "$(shield_hits "$inf_status")" = 2 ] || fail "the infused shield did not land two spikes: $inf_status"
    [ "$inf_spent" = 1750 ] || fail "two infused spikes spent $inf_spent FE; expected 1750"
    [ "$(shield_hits "$plain_status")" = 2 ] || fail "the plain shield did not land two spikes: $plain_status"
    [ "$plain_spent" = 2000 ] || fail "two plain spikes spent $plain_spent FE; expected 2000"
    near "$inf_h" 3.75 || fail "the half-infused spike left the cow at $inf_h; expected 3.75 (6.25 damage)"
    near "$plain_h" 5.0 || fail "the plain spike left the cow at $plain_h; expected 5.0"
fi
fi

# --- the space chamber (slice 12) -------------------------------------------
# The jar's chamber copies a card-sized volume's blocks AND their block entities'
# saved compounds, and its entity modes carry the living entities in the volume.
# A NoAI cow on a 3x3 stone source is the primary assertion: MOVE lands it on the
# destination and removes it from the source; COPY keeps it on the source (the
# differential). A charged Builder inside the source is the block-entity proof:
# its saved `energy` compound must appear on the destination Builder after COPY.
# SELFTEST=chamber flips the destination X so both destination assertions fail.
CHAMBER=rftoolsbuilder:space_chamber_controller
say "SPACE CHAMBER: MOVE carries a source cow and its block entity to the destination; COPY keeps both"
PXC=$(ctl state | jq -r '.player.position[0]' | cut -d. -f1)
PZC=$(ctl state | jq -r '.player.position[2]' | cut -d. -f1)
SX=$((PXC - 8)); SZ=$((PZC + 8)); DX2=$((SX + 6)); CZ2=$((SZ + 4))
ctl command "fill $((SX - 2)) 100 $((SZ - 2)) $((DX2 + 4)) 105 $((SZ + 5)) minecraft:air" >/dev/null 2>&1 || true
ctl command "fill $((SX - 2)) 100 $((SZ - 2)) $((DX2 + 4)) 100 $((SZ + 5)) minecraft:stone" >/dev/null
ctl wait 8 >/dev/null
ctl setblock "$SX" 101 "$CZ2" "$CHAMBER" >/dev/null
ctl command "fill $SX 101 $SZ $((SX + 2)) 101 $((SZ + 2)) minecraft:stone" >/dev/null
ctl setblock "$((SX + 2))" 101 "$((SZ + 2))" "$BUILDER" >/dev/null
ctl wait 12 >/dev/null
echo "chamber controller: $(block_name "$SX" 101 "$CZ2"); source builder: $(block_name "$((SX+2))" 101 "$((SZ+2))")"
[ "$(block_name "$SX" 101 "$CZ2")" = "$CHAMBER" ] || fail "the space chamber controller block did not load"
[ "$(block_name "$((SX+2))" 101 "$((SZ+2))")" = "$BUILDER" ] || fail "the source Builder block did not load"
echo "source Builder charge: $(manswer charge "$((SX+2))" 101 "$((SZ+2))" 5000)"
echo "chamber charge: $(manswer chambercharge "$SX" 101 "$CZ2" 100000)"
summon_reply=$(ctl command "summon minecraft:cow $((SX+1)).5 102 $((SZ+1)).5 {NoAI:1b,Silent:1b,PersistenceRequired:1b}" 2>&1)
echo "cow summon: $summon_reply"
ctl wait 12 >/dev/null
[ "$(cows_near "$((SX+1))" "$((SZ+1))" 2)" -ge 1 ] || fail "no cow was standing in the chamber source"
ch_entity=$(manswer chamberentity "$SX" 101 "$CZ2" on)
echo "chamber entity mode: $ch_entity"
echo "$ch_entity" | grep -q "entity mode on" || fail "the chamber entity mode did not turn on: $ch_entity"
move_reply=$(manswer chamber "$SX" 101 "$CZ2" "$SX" 101 "$SZ" "$DX2" 101 "$SZ" move)
echo "chamber move: $move_reply"
echo "$move_reply" | grep -q "Move mode, 27 cells, offset 6 0 0, 9 acted" || fail "the chamber move reply was not parsed: $move_reply"
ctl wait 20 >/dev/null
expect_x=$DX2
[ "$SELFTEST" = chamber ] && expect_x=$((DX2 + 3))
at_dest=$(cows_near "$expect_x" "$((SZ+1))" 2)
at_source=$(cows_near "$((SX+1))" "$((SZ+1))" 2)
echo "MOVE cow at destination $expect_x $((SZ+1)): $at_dest; at source: $at_source"
[ "$at_dest" -ge 1 ] || fail "the chamber MOVE did not put the cow at the destination (expected x=$expect_x)"
[ "$at_source" -eq 0 ] || fail "the chamber MOVE left the cow in the source"
[ "$(block_name "$DX2" 101 "$SZ")" = minecraft:stone ] || fail "the chamber MOVE did not copy the source block to the destination"
[ "$(block_name "$SX" 101 "$SZ")" = minecraft:air ] || fail "the chamber MOVE did not clear the source block"
status_reply=$(manswer chamberstatus "$SX" 101 "$CZ2")
echo "chamber status after MOVE: $status_reply"
echo "$status_reply" | grep -q "Move mode, 27 cells, offset 6 0 0, 9 acted" || fail "the chamber status did not read back: $status_reply"

say "SPACE CHAMBER CONTROL: COPY keeps the source cow and clones the Builder's saved compound"
# A fresh source with the same charged Builder, and a cleared destination.
ctl command "fill $DX2 101 $SZ $((DX2+2)) 103 $((SZ+2)) minecraft:air" >/dev/null
ctl command "kill @e[type=minecraft:cow,distance=..40]" >/dev/null 2>&1 || true
ctl command "fill $SX 101 $SZ $((SX+2)) 101 $((SZ+2)) minecraft:stone" >/dev/null
ctl setblock "$((SX+2))" 101 "$((SZ+2))" "$BUILDER" >/dev/null
ctl wait 12 >/dev/null
echo "source Builder re-charge: $(manswer charge "$((SX+2))" 101 "$((SZ+2))" 5000)"
ctl command "summon minecraft:cow $((SX+1)).5 102 $((SZ+1)).5 {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
ctl wait 10 >/dev/null
copy_reply=$(manswer chamber "$SX" 101 "$CZ2" "$SX" 101 "$SZ" "$DX2" 101 "$SZ" copy)
echo "chamber copy: $copy_reply"
echo "$copy_reply" | grep -q "Copy mode, 27 cells, offset 6 0 0, 9 acted" || fail "the chamber copy reply was not parsed: $copy_reply"
ctl wait 20 >/dev/null
copy_source=$(cows_near "$((SX+1))" "$((SZ+1))" 2)
copy_dest=$(cows_near "$expect_x" "$((SZ+1))" 2)
echo "COPY cow at source: $copy_source; at destination $expect_x: $copy_dest"
[ "$copy_source" -ge 1 ] || fail "the chamber COPY moved the source cow instead of keeping it"
[ "$copy_dest" -eq 0 ] || fail "the chamber COPY put a cow at the destination"
[ "$(block_name "$SX" 101 "$SZ")" = minecraft:stone ] || fail "the chamber COPY changed the source block"
[ "$(block_name "$DX2" 101 "$SZ")" = minecraft:stone ] || fail "the chamber COPY did not copy the block to the destination"
echo "destination Builder energy: $(manswer energy "$((DX2+2))" 101 "$((SZ+2))")"
echo "$(manswer energy "$((DX2+2))" 101 "$((SZ+2))")" | grep -q "energy 5000/1000000 FE" || fail "the chamber COPY did not clone the block entity's saved compound"

# --- the space chamber controller's own infused level -----------------------
# The jar's chamber cost runs in BuilderTileEntity.copyBlock, which reads the
# executing Builder's DefaultInfusable (the saved int `infusable`):
# (int)(builderRfPerOperation * dimensionCost * (4 - factor) / 4) per cell.
# SpaceChamberControllerTileEntity carries no infusable of its own, but this port
# runs the operation from the controller's command and pays from the controller's
# buffer (slice 12's recorded simplification), so the controller's saved compound
# is the executor stand-in the factor is read from. At 128 of 256 (factor 0.5)
# one 27-cell pass is (int)(500 x 3.5 / 4) x 27 = 437 x 27 = 11799 FE, not 13500.
if [ "$SELFTEST" = 0 ] || [ "$SELFTEST" = chamberinfusion ]; then
say "CHAMBER INFUSION: the controller's saved level scales one 3x3x3 pass"
echo "chamber infusion charge: $(manswer chambercharge "$SX" 101 "$CZ2" 100000)"
ctl command "data merge block $SX 101 $CZ2 {infusable:128}" >/dev/null
ctl wait 4 >/dev/null
ci_before=$(manswer chamberstatus "$SX" 101 "$CZ2")
echo "chamber infusion before: $ci_before"
echo "$ci_before" | grep -q "infusion 0.5" || fail "the chamber status did not print the merged factor: $ci_before"
before_fe=$(chamber_fe "$ci_before")
[ "$before_fe" = 100000 ] || fail "the chamber controller did not hold 100000 FE: $ci_before"
ci_move=$(manswer chamber "$SX" 101 "$CZ2" "$SX" 101 "$SZ" "$DX2" 101 "$SZ" move)
echo "chamber infusion move: $ci_move"
ci_after=$(manswer chamberstatus "$SX" 101 "$CZ2")
echo "chamber infusion after: $ci_after"
after_fe=$(chamber_fe "$ci_after")
spent=$((before_fe - after_fe))
echo "chamber infusion spent: $spent FE (before $before_fe, after $after_fe)"
if [ "$SELFTEST" = chamberinfusion ]; then
    # The inversion: the plain 13500 is expected from the infused rig.
    [ "$spent" = 13500 ] || fail_selftest "the infused chamber spent $spent FE; expected the plain 13500"
else
    [ "$spent" = 11799 ] || fail "the infused chamber spent $spent FE; expected 11799 = 437 x 27"
    echo "$ci_after" | grep -q "infusion 0.5" || fail "the chamber readout did not keep the factor: $ci_after"
fi
fi

# --- the space chamber's Collect / Back (slice 41) -------------------------
# The two modes slice 12 refused. The jar's Collect gathers a chamber's contents
# (items and XP in its tick) and Back reverses the last operation; this package
# keeps the collected cells - the canonical block state string plus the block
# entity's saved compound - in the controller's saved compound, the
# destination-side repository the old refusal named, clears the source, and
# writes the store back on Back. A Back with an empty store restores nothing
# (the control), and SELFTEST=chamberback expects that 0 after a real 27-cell
# collect, so a working restore makes it exit 1.
say "SPACE CHAMBER COLLECT/BACK: collect stores the source volume and clears it; back restores it"
ctl command "fill $SX 101 $SZ $((SX+2)) 103 $((SZ+2)) minecraft:air" >/dev/null 2>&1 || true
ctl command "fill $SX 101 $SZ $((SX+2)) 103 $((SZ+2)) minecraft:stone" >/dev/null
ctl setblock "$SX" 101 "$SZ" "$BUILDER" >/dev/null || fail "cannot set the collect Builder"
ctl wait 12 >/dev/null
[ "$(block_name "$SX" 101 "$SZ")" = "$BUILDER" ] || fail "the collect source Builder did not load"
echo "collect Builder charge: $(manswer charge "$SX" 101 "$SZ" 5000)"
echo "collect chamber charge: $(manswer chambercharge "$SX" 101 "$CZ2" 100000)"
back_empty=$(manswer chamber "$SX" 101 "$CZ2" "$SX" 101 "$SZ" "$DX2" 101 "$SZ" back)
echo "chamber back (nothing collected): $back_empty"
echo "$back_empty" | grep -q "Back mode, 27 cells, 0 restored" \
    || fail "a Back with an empty store did not report 0 restored: $back_empty"
[ "$(block_name "$SX" 101 "$SZ")" = "$BUILDER" ] || fail "a Back with an empty store changed the source"
collect_reply=$(manswer chamber "$SX" 101 "$CZ2" "$SX" 101 "$SZ" "$DX2" 101 "$SZ" collect)
echo "chamber collect: $collect_reply"
echo "$collect_reply" | grep -q "Collect mode, 27 cells, 27 stored" \
    || fail "the chamber collect reply was not parsed: $collect_reply"
cleared=$(volume $SX 101 $SZ $((SX+2)) 103 $((SZ+2)) minecraft:air)
echo "collect cleared to air: $cleared of 27"
[ "$cleared" -eq 27 ] || fail "the chamber collect left $cleared air cells of 27"
back_reply=$(manswer chamber "$SX" 101 "$CZ2" "$SX" 101 "$SZ" "$DX2" 101 "$SZ" back)
echo "chamber back: $back_reply"
if [ "$SELFTEST" = chamberback ]; then
    echo "$back_reply" | grep -q "Back mode, 27 cells, 0 restored" \
        || fail_selftest "the chamber restored 27 stored cells; expected the empty store's 0"
else
    echo "$back_reply" | grep -q "Back mode, 27 cells, 27 restored" \
        || fail "the chamber back reply was not parsed: $back_reply"
    restored=$(volume $SX 101 $SZ $((SX+2)) 103 $((SZ+2)) minecraft:stone)
    echo "back restored stone cells: $restored of 26 (one cell is the Builder)"
    [ "$restored" -eq 26 ] || fail "the chamber back restored $restored stone cells, expected 26"
    [ "$(block_name "$SX" 101 "$SZ")" = "$BUILDER" ] || fail "the chamber back did not restore the Builder"
    restored_energy=$(manswer energy "$SX" 101 "$SZ")
    echo "restored Builder: $restored_energy"
    echo "$restored_energy" | grep -q "energy 5000/1000000 FE" \
        || fail "the chamber back did not restore the Builder's saved 5000 FE compound: $restored_energy"
fi

# --- the space chamber's entity mode and isMovable (slice 42) ---------------
# The jar's Builder flag `entityMode` (BuilderData.DEFAULT_FLAGS: off) gates its
# moveEntities/swapEntities calls, and `isMovable` (BlockInformation.getBlockLevel
# == STATUS_ERROR) refuses a cell holding an unmovable machine before that cell is
# paid for. The primary assertion is the off pass: the cow stays while the blocks
# move. Turning the mode on and repeating carries it. A chamber controller put
# inside the source is then refused with both ends and the buffer unchanged.
# SELFTEST=chamberentity expects the off pass to have moved the cow (the
# pre-slice behaviour), so a working port makes that run MUST end in `FAIL:` too.
say "SPACE CHAMBER ENTITY: the entity mode gates the cow; an unmovable machine refuses the pass"
ctl command "kill @e[type=minecraft:cow,distance=..40]" >/dev/null 2>&1 || true
ctl command "fill $DX2 101 $SZ $((DX2+2)) 103 $((SZ+2)) minecraft:air" >/dev/null 2>&1 || true
# Clear the whole source volume first: the Back phase restored its upper layers,
# and a leftover cell would make the `9 acted` count nondeterministic.
ctl command "fill $SX 101 $SZ $((SX+2)) 103 $((SZ+2)) minecraft:air" >/dev/null 2>&1 || true
ctl command "fill $SX 101 $SZ $((SX+2)) 101 $((SZ+2)) minecraft:stone" >/dev/null
ctl setblock "$((SX+2))" 101 "$((SZ+2))" "$BUILDER" >/dev/null || fail "cannot set the entity source Builder"
ctl wait 12 >/dev/null
echo "entity source Builder charge: $(manswer charge "$((SX+2))" 101 "$((SZ+2))" 5000)"
echo "entity chamber charge: $(manswer chambercharge "$SX" 101 "$CZ2" 100000)"
entity_off_reply=$(manswer chamberentity "$SX" 101 "$CZ2" off)
echo "entity mode (off): $entity_off_reply"
echo "$entity_off_reply" | grep -q "entity mode off" || fail "the entity mode did not read back off: $entity_off_reply"
ctl command "summon minecraft:cow $((SX+1)).5 102 $((SZ+1)).5 {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
ctl wait 12 >/dev/null
[ "$(cows_near "$((SX+1))" "$((SZ+1))" 2)" -ge 1 ] || fail "no cow was standing in the entity source"
off_move=$(manswer chamber "$SX" 101 "$CZ2" "$SX" 101 "$SZ" "$DX2" 101 "$SZ" move)
echo "entity-off move: $off_move"
echo "$off_move" | grep -q "Move mode, 27 cells, offset 6 0 0, 9 acted" || fail "the entity-off move reply was not parsed: $off_move"
ctl wait 20 >/dev/null
off_src=$(cows_near "$((SX+1))" "$((SZ+1))" 2)
off_dst=$(cows_near "$DX2" "$((SZ+1))" 2)
echo "entity-off cow at source: $off_src; at destination: $off_dst"
if [ "$SELFTEST" = chamberentity ]; then
    [ "$off_dst" -ge 1 ] && [ "$off_src" -eq 0 ] \
        || fail_selftest "the chamber kept the cow with the entity mode off; expected it moved"
else
    [ "$off_src" -ge 1 ] || fail "the entity-mode-off pass moved the cow out of the source"
    [ "$off_dst" -eq 0 ] || fail "the entity-mode-off pass put a cow at the destination"
fi
[ "$(block_name "$DX2" 101 "$SZ")" = minecraft:stone ] || fail "the entity-mode-off pass did not move the blocks"
[ "$(block_name "$SX" 101 "$SZ")" = minecraft:air ] || fail "the entity-mode-off pass did not clear the source blocks"

# The same source with the mode on: the cow follows the blocks.
ctl command "fill $DX2 101 $SZ $((DX2+2)) 103 $((SZ+2)) minecraft:air" >/dev/null 2>&1 || true
ctl command "fill $SX 101 $SZ $((SX+2)) 101 $((SZ+2)) minecraft:stone" >/dev/null
ctl setblock "$((SX+2))" 101 "$((SZ+2))" "$BUILDER" >/dev/null
ctl command "kill @e[type=minecraft:cow,distance=..40]" >/dev/null 2>&1 || true
ctl wait 12 >/dev/null
echo "entity source Builder re-charge: $(manswer charge "$((SX+2))" 101 "$((SZ+2))" 5000)"
entity_on_reply=$(manswer chamberentity "$SX" 101 "$CZ2" on)
echo "entity mode (on): $entity_on_reply"
echo "$entity_on_reply" | grep -q "entity mode on" || fail "the entity mode did not read back on: $entity_on_reply"
ctl command "summon minecraft:cow $((SX+1)).5 102 $((SZ+1)).5 {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
ctl wait 12 >/dev/null
on_move=$(manswer chamber "$SX" 101 "$CZ2" "$SX" 101 "$SZ" "$DX2" 101 "$SZ" move)
echo "entity-on move: $on_move"
echo "$on_move" | grep -q "Move mode, 27 cells, offset 6 0 0, 9 acted" || fail "the entity-on move reply was not parsed: $on_move"
ctl wait 20 >/dev/null
on_src=$(cows_near "$((SX+1))" "$((SZ+1))" 2)
on_dst=$(cows_near "$DX2" "$((SZ+1))" 2)
echo "entity-on cow at source: $on_src; at destination: $on_dst"
[ "$on_dst" -ge 1 ] || fail "the entity-mode-on pass did not move the cow to the destination"
[ "$on_src" -eq 0 ] || fail "the entity-mode-on pass left the cow in the source"

# isMovable: a machine this package owns inside the source refuses the pass, and
# nothing changes - not the blocks, not the controller's FE.
ctl command "fill $DX2 101 $SZ $((DX2+2)) 103 $((SZ+2)) minecraft:air" >/dev/null 2>&1 || true
ctl command "fill $SX 101 $SZ $((SX+2)) 103 $((SZ+2)) minecraft:stone" >/dev/null
ctl setblock "$((SX+2))" 101 "$((SZ+2))" "$BUILDER" >/dev/null
ctl setblock "$((SX+1))" 101 "$((SZ+1))" "$CHAMBER" >/dev/null || fail "cannot place the unmovable controller"
ctl wait 12 >/dev/null
[ "$(block_name "$((SX+1))" 101 "$((SZ+1))")" = "$CHAMBER" ] || fail "the unmovable controller did not load"
u_src_before=$(volume $SX 101 $SZ $((SX+2)) 103 $((SZ+2)) minecraft:stone)
u_dst_before=$(volume $DX2 101 $SZ $((DX2+2)) 103 $((SZ+2)) minecraft:air)
u_fe_before=$(chamber_fe "$(manswer chamberstatus "$SX" 101 "$CZ2")")
unmovable=$(manswer chamber "$SX" 101 "$CZ2" "$SX" 101 "$SZ" "$DX2" 101 "$SZ" move)
echo "unmovable move: $unmovable"
echo "$unmovable" | grep -q "the chamber contains an unmovable machine" || fail "the unmovable machine was not refused: $unmovable"
u_src_after=$(volume $SX 101 $SZ $((SX+2)) 103 $((SZ+2)) minecraft:stone)
u_dst_after=$(volume $DX2 101 $SZ $((DX2+2)) 103 $((SZ+2)) minecraft:air)
u_fe_after=$(chamber_fe "$(manswer chamberstatus "$SX" 101 "$CZ2")")
echo "unmovable source stone: $u_src_before -> $u_src_after; destination air: $u_dst_before -> $u_dst_after; FE: $u_fe_before -> $u_fe_after"
[ "$u_src_before" = "$u_src_after" ] || fail "the refused pass changed the source ($u_src_before -> $u_src_after)"
[ "$u_dst_before" = "$u_dst_after" ] || fail "the refused pass changed the destination ($u_dst_before -> $u_dst_after)"
[ "$u_fe_before" = "$u_fe_after" ] || fail "the refused pass spent FE ($u_fe_before -> $u_fe_after)"
[ -n "$u_fe_before" ] || fail "the chamber status FE was not parsed before the refused pass"
[ "$(block_name "$((SX+1))" 101 "$((SZ+1))")" = "$CHAMBER" ] || fail "the refused pass removed the unmovable controller"

# --- the support block (gap 5's last line) ----------------------------------
# The support block is the chamber's plan marker: `makeSupportBlocks` leaves one
# in each empty end of a cell pair, carrying the worse `isMovable` status of the
# two ends (ok for an ordinary block, error for a machine it must not move), and
# `SupportBlock.useWithoutItem` clears the whole connected chain on a click.
# Two separate chains on the floor prove the click's flood walk (the clicked
# chain goes, the other stays); an offset-1 chamber pass whose source holds a
# controller proves the status word (error in the controller's mirror, ok in a
# stone cell's). SELFTEST=support expects the clicked chain to survive, so a
# working click makes that run MUST end in `FAIL:` too.
say "SUPPORT BLOCK: a click clears the connected chain; the chamber's markers carry isMovable"
SKX=$((SX - 1)); SKY=101; SKZ=$((SZ - 1))
ctl command "fill $((SKX - 1)) 100 $((SKZ - 2)) $((SKX + 9)) 100 $((SKZ + 2)) minecraft:stone" >/dev/null
ctl command "fill $((SKX - 1)) 101 $((SKZ - 2)) $((SKX + 9)) 103 $((SKZ + 2)) minecraft:air" >/dev/null 2>&1 || true
for dx in 0 1 2 5 6 7; do
    ctl setblock $((SKX + dx)) "$SKY" "$SKZ" rftoolsbuilder:support_block >/dev/null
done
ctl wait 8 >/dev/null
[ "$(support_count "$SKX" "$SKY" "$SKZ" 3)" = 3 ] || fail "the first support chain did not load"
[ "$(support_count "$((SKX + 5))" "$SKY" "$SKZ" 3)" = 3 ] || fail "the second support chain did not load"
ctl tp "$((SKX + 1)).5" 101 "$((SKZ + 2)).5" >/dev/null
ctl look 180 0 >/dev/null
ctl command "clear @a" >/dev/null
ctl wait 8 >/dev/null
ctl screenshot "$EVIDENCE/e2e-support-chain-before.png" >/dev/null 2>&1 || fail "cannot capture the support chain frame"
echo "support click reply: $(ctl interact "$SKX" "$SKY" "$SKZ" 2>&1 | head -2)"
ctl wait 8 >/dev/null
chain_a=$(support_count "$SKX" "$SKY" "$SKZ" 3)
chain_b=$(support_count "$((SKX + 5))" "$SKY" "$SKZ" 3)
echo "support chain after click: clicked $chain_a of 3, other $chain_b of 3"
if [ "$SELFTEST" = support ]; then
    [ "$chain_a" = 3 ] || fail_selftest "the clicked support chain was removed ($chain_a of 3 remain); expected it to survive"
else
    [ "$chain_a" = 0 ] || fail "right-clicking a support block left $chain_a of its 3 chain cells"
    [ "$chain_b" = 3 ] || fail "right-clicking one chain removed the other ($chain_b of 3 remain)"
fi

# The status word: an offset-1 pass over a 3x3 stone floor whose east face
# holds a controller. Source and destination overlap, so the markers land on
# the source's east face - the middle one beside the controller. The controller
# inside the source refuses the pass (slice 42) before it is paid, and the
# markers it planned stay to be read.
ctl tp "$((SX + 6)).5" 101 "$((SZ + 1)).5" >/dev/null
ctl look 90 0 >/dev/null
ctl wait 4 >/dev/null
ctl command "fill $SX 101 $SZ $((SX + 3)) 103 $((SZ + 2)) minecraft:air" >/dev/null 2>&1 || true
ctl command "fill $SX 101 $SZ $((SX + 2)) 101 $((SZ + 2)) minecraft:stone" >/dev/null
ctl setblock $((SX + 2)) 101 $((SZ + 1)) "$CHAMBER" >/dev/null || fail "cannot set the unmovable support controller"
ctl wait 10 >/dev/null
[ "$(block_name $((SX + 2)) 101 $((SZ + 1)))" = "$CHAMBER" ] || fail "the unmovable support controller did not load"
echo "support mode (on): $(manswer chambersupport "$SX" 101 "$CZ2" on)"
echo "support chamber charge: $(manswer chambercharge "$SX" 101 "$CZ2" 100000)"
su_fe_before=$(chamber_fe "$(manswer chamberstatus "$SX" 101 "$CZ2")")
su_move=$(manswer chamber "$SX" 101 "$CZ2" "$SX" 101 "$SZ" "$((SX + 1))" 101 "$SZ" move)
echo "support move: $su_move"
echo "$su_move" | grep -q "the chamber contains an unmovable machine" || fail "the support pass was not refused: $su_move"
su_fe_after=$(chamber_fe "$(manswer chamberstatus "$SX" 101 "$CZ2")")
echo "support marker pass FE: $su_fe_before -> $su_fe_after"
[ "$su_fe_before" = "$su_fe_after" ] || fail "the refused support pass spent FE ($su_fe_before -> $su_fe_after)"
u_err=$(block_state $((SX + 3)) 101 $((SZ + 1)))
u_ok=$(block_state $((SX + 3)) 101 "$SZ")
echo "support marker at the controller mirror: $u_err; at a stone mirror: $u_ok"
echo "$u_err" | grep -q "status=error" || fail "the marker beside the controller is not an error: $u_err"
echo "$u_ok" | grep -q "status=ok" || fail "the marker beside an ordinary block is not ok: $u_ok"
ctl screenshot "$EVIDENCE/e2e-support-status.png" >/dev/null 2>&1 || fail "cannot capture the support status frame"
echo "support marker click reply: $(ctl interact $((SX + 3)) 101 $((SZ + 1)) 2>&1 | head -2)"
ctl wait 8 >/dev/null
markers_left=$(support_count $((SX + 3)) 101 "$SZ" 3 z)
echo "support markers left after the click: $markers_left of 3"
[ "$markers_left" = 0 ] || fail "the click left $markers_left of the 3 connected markers"

# Support mode off clears the markers a pass works over (the jar's
# `clearSupportBlocks` runs when the flag changes; this package runs it at the
# next pass over the same volumes).
echo "support mode (off): $(manswer chambersupport "$SX" 101 "$CZ2" off)"
ctl command "fill $SX 101 $SZ $((SX + 2)) 103 $((SZ + 2)) minecraft:air" >/dev/null 2>&1 || true
ctl command "fill $SX 101 $SZ $((SX + 2)) 101 $((SZ + 2)) minecraft:stone" >/dev/null
ctl setblock "$SX" 103 "$SZ" rftoolsbuilder:support_block >/dev/null
ctl wait 6 >/dev/null
[ "$(block_name "$SX" 103 "$SZ")" = rftoolsbuilder:support_block ] || fail "the stray support marker did not load"
echo "support chamber recharge: $(manswer chambercharge "$SX" 101 "$CZ2" 100000)"
su_off=$(manswer chamber "$SX" 101 "$CZ2" "$SX" 101 "$SZ" "$DX2" 101 "$SZ" move)
echo "support-off move: $su_off"
echo "$su_off" | grep -q "Move mode, 27 cells, offset 6 0 0" || fail "the support-off move reply was not parsed: $su_off"
[ "$(block_name "$SX" 103 "$SZ")" = minecraft:air ] || fail "a pass with the support mode off did not clear the marker in its volume"

# --- composer / projector / scanner (slice 13, gap 6) -----------------------
# The jar's `FormulaComposition` is a union/subtract/intersect of child cards;
# a scan card stores a world volume and a Builder re-plays it. Both are pure
# geometry over saved card data, so the assertion is the same 45-cell union the
# unit test proves: two centred 3x3x3 boxes whose offsets differ by 2 share one
# 3x3 face (27 + 27 - 9 = 45). The rig's own offset (6 2 0) projects the volume
# above and east of the Builder so none of its 45 cells is the Builder or the
# chest that pays for them; the chest loses exactly 45 stone.
say "COMPOSER: two child boxes compose into one 45-cell union built by a charged Builder"
PXC=$(ctl state | jq -r '.player.position[0]' | cut -d. -f1)
PZC=$(ctl state | jq -r '.player.position[2]' | cut -d. -f1)
QX=$((PXC + 12)); QY=101; QZ=$((PZC - 12)); qface=south
ctl command "clear @a" >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
ctl command "fill $((QX - 6)) 99 $((QZ - 6)) $((QX + 9)) 106 $((QZ + 6)) minecraft:air" >/dev/null 2>&1 || true
ctl command "fill $((QX - 6)) 100 $((QZ - 6)) $((QX + 9)) 100 $((QZ + 6)) minecraft:stone" >/dev/null
ctl setblock "$QX" $((QY - 2)) "$((QZ + 2))" minecraft:stone >/dev/null
ctl setblock "$QX" $((QY - 2)) "$((QZ + 3))" minecraft:stone >/dev/null
ctl setblock "$((QX - 1))" $((QY - 2)) "$((QZ + 2))" minecraft:stone >/dev/null
ctl setblock "$((QX - 1))" $((QY - 2)) "$((QZ + 3))" minecraft:stone >/dev/null
ctl setblock "$QX" "$QY" "$QZ" "$BUILDER" >/dev/null || fail "cannot set the composition Builder"
ctl setblock "$QX" $((QY + 1)) "$QZ" minecraft:chest >/dev/null
for _ in $(seq 1 27); do ctl container "$QX" $((QY + 1)) "$QZ" minecraft:stone 64 >/dev/null 2>&1 || true; done
ctl wait 8 >/dev/null
echo "composition Builder charge: $(manswer charge "$QX" "$QY" "$QZ" 1000000)"
ctl tp "$QX.5" "$QY" "$((QZ + 3)).5" >/dev/null
ctl wait 8 >/dev/null
ctl command "clear @a" >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
ctl give "$CARD" 1 >/dev/null || fail "cannot give the card"
ctl wait 6 >/dev/null
ctl select "$CARD" >/dev/null || fail "cannot select the card"
ctl wait 6 >/dev/null
c_reply=$(manswer compose box 3 3 3 0 0 0)
echo "compose child 1: $c_reply"
echo "$c_reply" | grep -q "Composer child 1: Box 3x3x3 offset 0 0 0 (union)" || fail "the first child was not authored: $c_reply"
c_reply=$(manswer compose box 3 3 3 2 0 0)
echo "compose child 2: $c_reply"
echo "$c_reply" | grep -q "Composer child 2: Box 3x3x3 offset 2 0 0 (union)" || fail "the second child was not authored: $c_reply"
c_reply=$(answer offset 6 2 0)
echo "composition offset: $c_reply"
echo "$c_reply" | grep -q "Card offset set to 6 2 0" || fail "the composition offset: $c_reply"
install_held_card "Composition"
ctl wait 120 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
echo "composition status: $line"
echo "$line" | grep -q "Composition, 45 cells" || fail "the composition union is not 45 cells: $line"
expect_placed=45
[ "$SELFTEST" = compose ] && expect_placed=46
echo "$line" | grep -q "$expect_placed placed" || fail "the composition pass did not place $expect_placed cells: $line"
stone_left=$(chest_count "$QX" $((QY + 1)) "$QZ" minecraft:stone)
echo "composition chest stone: $stone_left (expected 1683)"
[ "$stone_left" -eq 1683 ] || fail "the composition chest holds $stone_left stone, expected 1683 (1728 - 45)"

say "SCANNER: a scan card re-plays its 27-stone volume around a Builder"
SX3=$((QX - 16)); SZ3=$((QZ + 16)); SY3=102
ctl command "fill $((SX3 - 2)) $((SY3 - 2)) $((SZ3 - 2)) $((SX3 + 2)) $((SY3 + 2)) $((SZ3 + 2)) minecraft:air" >/dev/null 2>&1 || true
ctl command "fill $((SX3 - 1)) $((SY3 - 1)) $((SZ3 - 1)) $((SX3 + 1)) $((SY3 + 1)) $((SZ3 + 1)) minecraft:stone" >/dev/null
ctl command "clear @a" >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
ctl give "$CARD" 1 >/dev/null || fail "cannot give the card"
ctl wait 6 >/dev/null
ctl select "$CARD" >/dev/null || fail "cannot select the card"
ctl wait 6 >/dev/null
s_reply=$(manswer scan "$SX3" "$SY3" "$SZ3" 3 3 3)
echo "scan command: $s_reply"
echo "$s_reply" | grep -q "Card scanned 27 cells" || fail "the volume was not scanned: $s_reply"
s_reply=$(answer offset 6 2 0)
echo "scan offset: $s_reply"
echo "$s_reply" | grep -q "Card offset set to 6 2 0" || fail "the scan offset: $s_reply"
QX=$((PXC - 12)); QY=101; QZ=$((PZC + 12)); qface=south
ctl command "fill $((QX - 6)) 99 $((QZ - 6)) $((QX + 9)) 106 $((QZ + 6)) minecraft:air" >/dev/null 2>&1 || true
ctl command "fill $((QX - 6)) 100 $((QZ - 6)) $((QX + 9)) 100 $((QZ + 6)) minecraft:stone" >/dev/null
ctl setblock "$QX" $((QY - 2)) "$((QZ + 2))" minecraft:stone >/dev/null
ctl setblock "$QX" $((QY - 2)) "$((QZ + 3))" minecraft:stone >/dev/null
ctl setblock "$((QX - 1))" $((QY - 2)) "$((QZ + 2))" minecraft:stone >/dev/null
ctl setblock "$((QX - 1))" $((QY - 2)) "$((QZ + 3))" minecraft:stone >/dev/null
ctl setblock "$QX" "$QY" "$QZ" "$BUILDER" >/dev/null || fail "cannot set the projector Builder"
ctl setblock "$QX" $((QY + 1)) "$QZ" minecraft:chest >/dev/null
for _ in $(seq 1 27); do ctl container "$QX" $((QY + 1)) "$QZ" minecraft:stone 64 >/dev/null 2>&1 || true; done
ctl wait 8 >/dev/null
echo "projector Builder charge: $(manswer charge "$QX" "$QY" "$QZ" 1000000)"
ctl tp "$QX.5" "$QY" "$((QZ + 3)).5" >/dev/null
ctl wait 8 >/dev/null
install_held_card "Scan"
ctl wait 120 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
echo "scan status: $line"
echo "$line" | grep -q "Scan, 27 cells, 27 placed, scan complete" || fail "the scan card did not replay 27 cells: $line"
replayed=$(volume $((QX + 5)) $((QY + 1)) $((QZ - 1)) $((QX + 7)) $((QY + 3)) $((QZ + 1)) minecraft:stone)
echo "replayed stone cells: $replayed (expected 27)"
[ "$replayed" -eq 27 ] || fail "the scan card replayed $replayed stone cells, expected 27"

# --- in-world hilight overlay boxes (gap 13, slice 15) ----------------------
# The jar's `updateHilight`/`BuilderRenderer` draw boxes in the world around
# the cells a pass works on. This package submits one world-space wireframe box
# per acted cell through the stamped `render_level_stage` hook, above the
# crosshair Builder, from the same saved progress `/status` prints. A partial
# pass (9 acted cells) and a full pass (27) are captured offscreen from the same
# relative camera offset; the cyan area ratio is the acted-cell count the status
# readout printed. The boxes are world geometry, not the slice-14 HUD layer.
say "== HILIGHT: cyan world-space boxes track the builder's acted-cell count =="
hilight_aim() { # builder x y z — the same relative camera for both frames
    ctl tp "$1.5" "$2" "$(($3 + 3)).5" >/dev/null || fail "cannot place the hilight camera"
    # Aim one block above the machine so the box grid (around the Builder's
    # own level) sits inside the frame rather than at its top edge. The render
    # hook finds the nearest synced Builder itself, not by crosshair.
    ctl look-at-block "$1" "$(($2 + 1))" "$3" >/dev/null 2>&1 || true
    # Chat lines are opaque for 180 ticks and fade out by 200 (chat.rs:345-348).
    # The status replies above sit right over the lower rows of cyan boxes; at
    # ee172b7 (26.4.1) that overlay hid part of the full frame's 4th row and
    # skewed the partial/full pixel ratio. Waiting out the fade leaves the
    # world-space boxes unobstructed in both frames.
    ctl wait 220 >/dev/null
}

# Partial: a deny filter rejects the 18 stone cells, so exactly 9 are acted.
filter_rig 40 -40
install_filter_card minecraft:stone deny
ctl wait 160 >/dev/null
hl_status=$(status "$QX" "$QY" "$QZ")
hl_placed=$(echo "$hl_status" | sed -nE 's/.* ([0-9]+) placed.*/\1/p')
hl_cells=$(echo "$hl_status" | sed -nE 's/.* ([0-9]+) cells.*/\1/p')
echo "hilight partial status: $hl_status"
[ "$hl_placed" -gt 0 ] && [ "$hl_placed" -lt "$hl_cells" ] \
    || fail "the hilight rig is not a partial pass: $hl_status"
hilight_aim "$QX" "$QY" "$QZ"
hl_shot_partial=$EVIDENCE/e2e-hilight-partial.png
ctl screenshot "$hl_shot_partial" >/dev/null 2>&1 || fail "cannot capture the hilight partial frame"
hl_partial_json=$(python3 "$PORT/tools/hilight_pixels.py" "$hl_shot_partial")
hl_partial=$(echo "$hl_partial_json" | jq -r '.cyan')
echo "hilight partial: $hl_partial_json (status says $hl_placed of $hl_cells placed)"
[ "$hl_partial" -gt 0 ] || fail "the world drew no hilight boxes for $hl_placed acted cells"
# No crosshair Builder means no boxes, so a constant overlay cannot pass.
ctl look 0 -90 >/dev/null 2>&1 || true
ctl wait 20 >/dev/null
hl_shot_away=$EVIDENCE/e2e-hilight-away.png
ctl screenshot "$hl_shot_away" >/dev/null 2>&1 || fail "cannot capture the hilight away frame"
hl_away=$(python3 "$PORT/tools/hilight_pixels.py" "$hl_shot_away" | jq -r '.cyan')
echo "hilight away: cyan $hl_away"
[ "$hl_away" -eq 0 ] || fail "the hilight boxes persisted with no Builder targeted: $hl_away"

# Full: the same 27-cell box with every cell air and a supplied shape card, so
# a charged Builder places all 27 and the readout says 27 placed.
QX=$((o2_QX + 48)); QZ=$((o2_QZ - 48)); quarry_rig
VX1=$((QX + 5)); VX2=$((QX + 7)); VZ1=$((QZ - 1)); VZ2=$((QZ + 1))
VY1=$QY; VY2=$((QY + 2))
ctl command "fill $VX1 $VY1 $VZ1 $VX2 $VY2 $VZ2 minecraft:air" >/dev/null
for _ in $(seq 1 27); do
    ctl container "$QX" $((QY + 1)) "$QZ" minecraft:stone 64 >/dev/null 2>&1 || true
done
install_filter_card none allow
ctl wait 160 >/dev/null
hl_full_status=$(status "$QX" "$QY" "$QZ")
echo "hilight full status: $hl_full_status"
echo "$hl_full_status" | grep -q "27 cells, 27 placed, scan complete" \
    || fail "the full hilight rig did not finish: $hl_full_status"
hilight_aim "$QX" "$QY" "$QZ"
hl_shot_full=$EVIDENCE/e2e-hilight-full.png
ctl screenshot "$hl_shot_full" >/dev/null 2>&1 || fail "cannot capture the hilight full frame"
hl_full_json=$(python3 "$PORT/tools/hilight_pixels.py" "$hl_shot_full")
hl_full=$(echo "$hl_full_json" | jq -r '.cyan')
echo "hilight full: $hl_full_json"
[ "$hl_full" -gt "$hl_partial" ] \
    || fail "the full frame ($hl_full px) is not larger than the partial one ($hl_partial px)"
hl_observed=$(((hl_partial * hl_cells + hl_full / 2) / hl_full))
hl_expect=$hl_placed
[ "$SELFTEST" = hilight ] && hl_expect=$((hl_placed + 3))
echo "hilight pixels: $hl_partial / $hl_full of the world overlay -> $hl_observed of $hl_cells cells (status says $hl_placed)"
# One cell of tolerance: at pin 11cd443 the world-line rasteriser's anti-aliasing makes the
# covered area per box differ by a few percent between the two frames (measured 5569/8027 ->
# 19 cells where the status says 18), so the rounded ratio is exact only to one cell. The
# look-away frame above stays exact at 0 and SELFTEST=hilight flips by three cells (past
# the measured one-cell bias plus the tolerance), so the leg still fails when the count is
# wrong.
hl_diff=$((hl_observed - hl_expect)); [ "$hl_diff" -lt 0 ] && hl_diff=$((-hl_diff))
[ "$hl_diff" -le 1 ] \
    || fail "the hilight drew $hl_observed boxes' worth; expected $hl_expect (status says $hl_placed)"

say "== GUI: the Builder menu opens, its slots move the card and its restart button re-runs the pass =="
# Gap 7's container half (`GuiBuilder`): `/rftoolsbuilder gui <pos>` opens the Builder menu
# (the card and filter slots, the energy bar, the restart button). The parsed `ctl screen`
# reply names the container and its two slots with the card in the first; a `click-slot`
# takes the card out (the Builder then reads `no shape card`) and puts it back; the restart
# button re-runs a finished pass, replacing a cell broken since. SELFTEST=gui expects three
# container slots, so that run MUST end in FAIL.
QX=$((o2_QX + 56)); QZ=$((o2_QZ - 56)); quarry_rig
VX1=$((QX + 5)); VX2=$((QX + 7)); VZ1=$((QZ - 1)); VZ2=$((QZ + 1))
VY1=$QY; VY2=$((QY + 2))
ctl command "fill $VX1 $VY1 $VZ1 $VX2 $VY2 $VZ2 minecraft:air" >/dev/null
for _ in $(seq 1 27); do
    ctl container "$QX" $((QY + 1)) "$QZ" minecraft:stone 64 >/dev/null 2>&1 || true
done
install_filter_card none allow
ctl wait 160 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
echo "gui rig status: $line"
echo "$line" | grep -q "27 cells, 27 placed, scan complete" \
    || fail "the GUI rig did not finish its pass: $line"
gui_expect_slots=2
[ "$SELFTEST" = gui ] && gui_expect_slots=3
ctl tp "$QX.5" "$QY" "$((QZ + 3)).5" >/dev/null
ctl wait 8 >/dev/null
mod gui "$QX" "$QY" "$QZ"
ctl wait 12 >/dev/null
gui_line=$(ctl messages 20 | jq -r '.chat[]?' | grep -m1 '^Builder GUI opened' || true)
echo "gui open: $gui_line"
[ -n "$gui_line" ] || fail "the gui command did not answer that it opened the Builder menu"
menu=$(ctl screen)
echo "gui screen json: $(jq -c '{screen, title, slots: [.slots[]? | select(.slot >= 300)]}' <<<"$menu")"
gui_screen=$(jq -r '.screen // "unknown"' <<<"$menu")
[ "$gui_screen" = container ] || fail "the Builder menu did not open as a container screen: $gui_screen"
gui_slots=$(jq '[.slots[]? | select(.slot >= 300)] | length' <<<"$menu")
[ "$gui_slots" -eq "$gui_expect_slots" ] \
    || fail "the Builder menu showed $gui_slots container slots, expected $gui_expect_slots"
card_slot=$(jq -r --arg i "$CARD" '[.slots[]? | select(.slot >= 300 and .item == $i) | .slot] | first // ""' <<<"$menu")
echo "gui card slot: $card_slot"
[ -n "$card_slot" ] || fail "the card is not in the Builder menu's slots: $menu"
gui_shot=$EVIDENCE/e2e-gui-menu.png
ctl screenshot "$gui_shot" >/dev/null 2>&1 || fail "cannot capture the Builder menu frame"
echo "gui menu screenshot: $gui_shot"
# The restart button: break the volume's centre cell, press Restart (the button's centre
# from `ctl ui`'s gui size, the panel origin being ((w-176)/2, (h-166)/2) for this screen),
# and the finished pass runs again — the broken cell is replaced, the rest count skipped.
GX=$((QX + 6)); GY=$QY; GZ=$QZ
ctl setblock "$GX" "$GY" "$GZ" minecraft:air >/dev/null
ctl wait 6 >/dev/null
[ "$(block_name "$GX" "$GY" "$GZ")" = minecraft:air ] \
    || fail "could not break the GUI rig's centre cell before the restart press"
gui_ui=$(ctl ui)
gui_w=$(jq -r '.gui_size[0] | floor' <<<"$gui_ui")
gui_h=$(jq -r '.gui_size[1] | floor' <<<"$gui_ui")
gui_bx=$(( (gui_w - 176) / 2 + 48 ))
gui_by=$(( (gui_h - 166) / 2 + 67 ))
echo "gui restart press at $gui_bx,$gui_by (gui size ${gui_w}x${gui_h})"
ctl click-at "$gui_bx" "$gui_by" >/dev/null || fail "the restart press did not send"
ctl wait 12 >/dev/null
restart_bar=$(action_bar)
echo "gui restart action bar: $restart_bar"
case "$restart_bar" in
    *"scan restarted"*) ;;
    *) fail "the restart button did not answer: $restart_bar" ;;
esac
ctl close >/dev/null 2>&1 || true
ctl wait 120 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
echo "gui after restart status: $line"
echo "$line" | grep -q "27 cells, 1 placed, 26 skipped, scan complete" \
    || fail "the restart button did not re-run the finished pass: $line"
[ "$(block_name "$GX" "$GY" "$GZ")" = minecraft:stone ] \
    || fail "the restart press did not replace the broken centre cell: $(block_name "$GX" "$GY" "$GZ")"
# Click-slot out: taking the card from the menu's slot into the inventory clears the Builder.
ctl tp "$QX.5" "$QY" "$((QZ + 3)).5" >/dev/null
ctl wait 8 >/dev/null
mod gui "$QX" "$QY" "$QZ"
ctl wait 12 >/dev/null
menu=$(ctl screen)
card_slot=$(jq -r --arg i "$CARD" '[.slots[]? | select(.slot >= 300 and .item == $i) | .slot] | first // ""' <<<"$menu")
[ -n "$card_slot" ] || fail "the reopened Builder menu does not hold the card: $menu"
free_slot=$(jq -r '[.slots[]? | select(.slot >= 9 and .slot < 36) | select(.item == null) | .slot] | first // ""' <<<"$menu")
[ -n "$free_slot" ] || fail "no free inventory slot to take the card out to: $menu"
echo "gui take-out: card slot $card_slot -> inventory slot $free_slot"
ctl click-slot "$card_slot" >/dev/null || fail "cannot pick the card up out of the Builder menu"
ctl wait 8 >/dev/null
ctl click-slot "$free_slot" >/dev/null || fail "cannot stow the card in the inventory"
ctl wait 8 >/dev/null
ctl close >/dev/null 2>&1 || true
ctl wait 20 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
echo "gui after take-out status: $line"
echo "$line" | grep -q "no shape card" \
    || fail "taking the card out through the menu did not clear the Builder: $line"
# Click-slot back in: the same card from the inventory into the menu's slot installs it again.
mod gui "$QX" "$QY" "$QZ"
ctl wait 12 >/dev/null
menu=$(ctl screen)
src_slot=$(jq -r --arg i "$CARD" '[.slots[]? | select(.slot < 36 and .item == $i) | .slot] | first // ""' <<<"$menu")
dst_slot=$(jq -r '[.slots[]? | select(.slot >= 300)] | .[0].slot // ""' <<<"$menu")
[ -n "$src_slot" ] && [ -n "$dst_slot" ] || fail "the card is not in the inventory to put back: $menu"
echo "gui put-back: inventory slot $src_slot -> menu slot $dst_slot"
ctl click-slot "$src_slot" >/dev/null || fail "cannot pick the card up out of the inventory"
ctl wait 8 >/dev/null
ctl click-slot "$dst_slot" >/dev/null || fail "cannot put the card into the Builder menu"
ctl wait 8 >/dev/null
ctl close >/dev/null 2>&1 || true
ctl wait 20 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
echo "gui after put-back status: $line"
echo "$line" | grep -q "Box (Solid) 3x3x3 offset 6 0 0" \
    || fail "putting the card back through the menu did not install it: $line"

say "== SCANNER MODULE: the scanner captures a volume, the projector shows it, a Builder replays it =="
# Slice 18 (gap 6): the jar's three scanner-module blocks. The scanner walks
# the box its IN card names (dim from the card, centre = scanner + card
# offset) and stamps the OUT card; the projector holds that scan card and
# submits its cells' block models; a charged Builder then replays the same
# card for the jar's 500 FE a cell. The composer block writes the same union
# slice 13 authored by command onto its OUT card. SELFTEST=composer expects
# 46 composed cells, so that run MUST end in FAIL.
SCANNER=rftoolsbuilder:scanner
COMPOSER=rftoolsbuilder:composer
PROJECTOR=rftoolsbuilder:projector
# Anchor to the player's current position, as the mover phase does. Stand the
# player back on the GUI rig's platform first: after that phase's waits the
# player can have drifted off the anchor spot, and a setblock into an
# unloaded chunk fails silently (measured: 'the scanner block is not
# registered' with no game-log error).
ctl tp "$QX.5" "$QY" "$((QZ + 3)).5" >/dev/null
ctl wait 12 >/dev/null
PX18=$(ctl state | jq -r '.player.position[0]' | cut -d. -f1)
PZ18=$(ctl state | jq -r '.player.position[2]' | cut -d. -f1)
SCX=$((PX18 - 10)); SCY=102; SCZ=$((PZ18 - 10))
echo "scanner anchor: player $(ctl state | jq -c '.player.position') dimension $(ctl state | jq -r '.dimension') -> scanner at $SCX $SCY $SCZ"
ctl command "fill $((SCX - 3)) $((SCY - 2)) $((SCZ - 3)) $((SCX + 20)) $((SCY + 5)) $((SCZ + 6)) minecraft:air" >/dev/null 2>&1 || true
ctl command "fill $((SCX - 3)) $((SCY - 2)) $((SCZ - 3)) $((SCX + 20)) $((SCY - 2)) $((SCZ + 6)) minecraft:stone" >/dev/null
echo "scanner setblock: $(ctl setblock "$SCX" "$SCY" "$SCZ" "$SCANNER")"
# The readback must not race the placement tick (measured under load: the
# setblock reply already names the scanner while an immediate readback still
# answers the old cell).
ctl wait 5 >/dev/null
[ "$(block_name "$SCX" "$SCY" "$SCZ")" = "$SCANNER" ] || fail "the scanner block is not registered: $(ctl block "$SCX" "$SCY" "$SCZ")"
ctl setblock "$((SCX + 12))" "$SCY" "$SCZ" "$COMPOSER" >/dev/null
ctl wait 5 >/dev/null
[ "$(block_name "$((SCX + 12))" "$SCY" "$SCZ")" = "$COMPOSER" ] || fail "the composer block is not registered"
ctl setblock "$((SCX + 16))" "$SCY" "$SCZ" "$PROJECTOR" >/dev/null
ctl wait 5 >/dev/null
[ "$(block_name "$((SCX + 16))" "$SCY" "$SCZ")" = "$PROJECTOR" ] || fail "the projector block is not registered"
for item in "$SCANNER" "$COMPOSER" "$PROJECTOR"; do
    ctl give "$item" 1 >/dev/null || fail "cannot give $item"
done
ctl wait 10 >/dev/null
echo "scanner/composer/projector blocks: $(block_name "$SCX" "$SCY" "$SCZ"), $(block_name "$((SCX + 12))" "$SCY" "$SCZ"), $(block_name "$((SCX + 16))" "$SCY" "$SCZ")"
# Refusals, parsed: an idle scanner and an empty composer/projector say so.
sline=$(manswer scannerstatus "$SCX" "$SCY" "$SCZ")
echo "scanner idle status: $sline"
echo "$sline" | grep -q "no input card" || fail "the idle scanner did not refuse its readout: $sline"
sline=$(manswer composerstatus "$((SCX + 12))" "$SCY" "$SCZ")
echo "composer idle status: $sline"
echo "$sline" | grep -q "0 children, no output card" || fail "the idle composer readout: $sline"
sline=$(manswer composer "$((SCX + 12))" "$SCY" "$SCZ" take)
echo "composer take refusal: $sline"
echo "$sline" | grep -q "no output card in the composer" || fail "the composer take did not refuse: $sline"
sline=$(manswer projectorstatus "$((SCX + 16))" "$SCY" "$SCZ")
echo "projector idle status: $sline"
echo "$sline" | grep -q "idle, no shape card, offset 4, scale 53, angle 0" || fail "the idle projector readout: $sline"
# The scanned volume: 3x3x3 stone centred at scanner + offset (6,2,0).
VCX=$((SCX + 6)); VCY=$((SCY + 2)); VCZ=$SCZ
ctl command "fill $((VCX - 1)) $((VCY - 1)) $((VCZ - 1)) $((VCX + 1)) $((VCY + 1)) $((VCZ + 1)) minecraft:stone" >/dev/null
ctl command "clear @a" >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
ctl give "$CARD" 1 >/dev/null || fail "cannot give the scan input card"
ctl wait 6 >/dev/null
ctl select "$CARD" >/dev/null || fail "cannot select the scan input card"
ctl wait 6 >/dev/null
sline=$(answer shape box 3 3 3)
echo "$sline" | grep -q "Card set to Box (Solid) 3x3x3" || fail "the scan input card was not written: $sline"
sline=$(answer offset 6 2 0)
echo "$sline" | grep -q "Card offset set to 6 2 0" || fail "the scan input offset: $sline"
sline=$(manswer scanner "$SCX" "$SCY" "$SCZ" load)
echo "scanner load: $sline"
echo "$sline" | grep -q "Scanner input card loaded: Box 3x3x3 offset 6 2 0" || fail "the scanner did not load the input card: $sline"
[ "$(count_item "$CARD")" = 0 ] || fail "the scanner load did not take the card from the hand"
ctl wait 40 >/dev/null
sline=$(manswer scannerstatus "$SCX" "$SCY" "$SCZ")
echo "scanner status: $sline"
echo "$sline" | grep -q "dim 3x3x3 offset 6 2 0 centre $VCX $VCY $VCZ, progress 100, 27 cells, scan complete, output card ready" \
    || fail "the scanner did not capture the 27-cell volume: $sline"
sline=$(manswer scanner "$SCX" "$SCY" "$SCZ" take)
echo "scanner take: $sline"
echo "$sline" | grep -q "Scanner output card taken: 27 cells" || fail "the scan output card: $sline"
# The projector loads the scan card the scanner just wrote and projects it.
PRX=$((SCX + 16)); PRY=$SCY; PRZ=$SCZ
ctl wait 6 >/dev/null
ctl select "$CARD" >/dev/null || fail "cannot select the scanned card"
ctl wait 6 >/dev/null
sline=$(manswer projector "$PRX" "$PRY" "$PRZ" load)
echo "projector load: $sline"
echo "$sline" | grep -q "Projector card loaded: 27 cells" || fail "the projector did not load the scan card: $sline"
sline=$(manswer projector "$PRX" "$PRY" "$PRZ" on)
echo "projector on: $sline"
echo "$sline" | grep -q "Projector on" || fail "the projector did not switch on: $sline"
sline=$(manswer projectoradjust "$PRX" "$PRY" "$PRZ" scale 146)
echo "projector adjust: $sline"
echo "$sline" | grep -q "Projector scale destination 146" || fail "the projector scale destination: $sline"
ctl wait 160 >/dev/null
sline=$(manswer projectorstatus "$PRX" "$PRY" "$PRZ")
echo "projector status: $sline"
echo "$sline" | grep -q "projecting 27 cells, offset 4, scale 146, angle 0" \
    || fail "the projector is not projecting the scanned volume at scale 146: $sline"
ctl command "time set day" >/dev/null 2>&1 || true
ctl tp "$PRX.5" "$((PRY + 1))" "$((PRZ + 7)).5" >/dev/null
ctl wait 8 >/dev/null
ctl look-at block "$PRX" "$((PRY + 1))" "$PRZ" south >/dev/null 2>&1 || true
ctl wait 20 >/dev/null
proj_shot=$EVIDENCE/e2e-projector-scan.png
ctl screenshot "$proj_shot" >/dev/null 2>&1 || fail "cannot capture the projector frame"
echo "projector screenshot: $proj_shot"
sline=$(manswer projector "$PRX" "$PRY" "$PRZ" unload)
echo "projector unload: $sline"
echo "$sline" | grep -q "Projector card taken" || fail "the projector did not give the card back: $sline"
# A charged Builder replays the scanned card east and up of itself (the scan
# offset 6 2 0 the scanner stamped), paying the jar's 500 FE per cell.
QX=$((PX18 - 14)); QY=101; QZ=$((PZ18 + 14)); qface=south
ctl command "fill $((QX - 6)) 99 $((QZ - 6)) $((QX + 9)) 106 $((QZ + 6)) minecraft:air" >/dev/null 2>&1 || true
ctl command "fill $((QX - 6)) 100 $((QZ - 6)) $((QX + 9)) 100 $((QZ + 6)) minecraft:stone" >/dev/null
ctl setblock "$QX" $((QY - 2)) "$((QZ + 2))" minecraft:stone >/dev/null
ctl setblock "$QX" $((QY - 2)) "$((QZ + 3))" minecraft:stone >/dev/null
ctl setblock "$((QX - 1))" $((QY - 2)) "$((QZ + 2))" minecraft:stone >/dev/null
ctl setblock "$((QX - 1))" $((QY - 2)) "$((QZ + 3))" minecraft:stone >/dev/null
ctl setblock "$QX" "$QY" "$QZ" "$BUILDER" >/dev/null || fail "cannot set the scan replay Builder"
ctl setblock "$QX" $((QY + 1)) "$QZ" minecraft:chest >/dev/null
for _ in $(seq 1 27); do ctl container "$QX" $((QY + 1)) "$QZ" minecraft:stone 64 >/dev/null 2>&1 || true; done
ctl wait 8 >/dev/null
echo "scan replay Builder charge: $(manswer charge "$QX" "$QY" "$QZ" 1000000)"
ctl tp "$QX.5" "$QY" "$((QZ + 3)).5" >/dev/null
ctl wait 8 >/dev/null
install_held_card "Scan"
ctl wait 120 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
echo "scan replay status: $line"
echo "$line" | grep -q "Scan, 27 cells, 27 placed, scan complete" || fail "the scanned card did not replay 27 cells: $line"
replayed=$(volume $((QX + 5)) $((QY + 1)) $((QZ - 1)) $((QX + 7)) $((QY + 3)) $((QZ + 1)) minecraft:stone)
echo "replayed stone cells: $replayed (expected 27)"
[ "$replayed" -eq 27 ] || fail "the scan replay wrote $replayed stone cells, expected 27"
scan_spent=$(spent_of "$(energy "$QX" "$QY" "$QZ")")
echo "scan replay spent: $scan_spent FE (expected 13500 = 27 x 500)"
[ "$scan_spent" = 13500 ] || fail "the scan replay spent $scan_spent FE, expected 13500"
# The composer block: two authored cards into tabs 1 and 2, an empty card
# into OUT; the tick writes the 45-cell union onto it.
CPX=$((SCX + 12)); CPY=$SCY; CPZ=$SCZ
ctl command "clear @a" >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
ctl give "$CARD" 1 >/dev/null || fail "cannot give composer card 1"
ctl wait 6 >/dev/null
ctl select "$CARD" >/dev/null || fail "cannot select composer card 1"
ctl wait 6 >/dev/null
sline=$(answer shape box 3 3 3)
echo "$sline" | grep -q "Card set to Box (Solid) 3x3x3" || fail "composer card 1 was not written: $sline"
sline=$(manswer composer "$CPX" "$CPY" "$CPZ" load 1)
echo "composer load 1: $sline"
echo "$sline" | grep -q "Composer tab 1 loaded: Box 3x3x3 offset 0 0 0" || fail "composer tab 1: $sline"
ctl give "$CARD" 1 >/dev/null || fail "cannot give composer card 2"
ctl wait 6 >/dev/null
ctl select "$CARD" >/dev/null || fail "cannot select composer card 2"
ctl wait 6 >/dev/null
sline=$(answer shape box 3 3 3)
echo "$sline" | grep -q "Card set to Box (Solid) 3x3x3" || fail "composer card 2 was not written: $sline"
sline=$(answer offset 2 0 0)
echo "$sline" | grep -q "Card offset set to 2 0 0" || fail "composer card 2 offset: $sline"
sline=$(manswer composer "$CPX" "$CPY" "$CPZ" load 2)
echo "composer load 2: $sline"
echo "$sline" | grep -q "Composer tab 2 loaded: Box 3x3x3 offset 2 0 0" || fail "composer tab 2: $sline"
sline=$(manswer composerop "$CPX" "$CPY" "$CPZ" 2 union none false)
echo "composerop: $sline"
echo "$sline" | grep -q "Composer tab 2: union" || fail "the composer modifier: $sline"
ctl give "$CARD" 1 >/dev/null || fail "cannot give the composer output card"
ctl wait 6 >/dev/null
ctl select "$CARD" >/dev/null || fail "cannot select the composer output card"
ctl wait 6 >/dev/null
# The output card carries the projection offset (the jar's parentOffset): the
# union lands east and above the Builder instead of through it and the floor.
sline=$(answer shape box 3 3 3)
echo "$sline" | grep -q "Card set to Box (Solid) 3x3x3" || fail "the composer output card was not written: $sline"
sline=$(answer offset 6 2 0)
echo "$sline" | grep -q "Card offset set to 6 2 0" || fail "the composer output offset: $sline"
sline=$(manswer composer "$CPX" "$CPY" "$CPZ" out)
echo "composer out: $sline"
echo "$sline" | grep -q "Composer output card loaded" || fail "the composer output slot: $sline"
ctl wait 40 >/dev/null
composer_expect=45
[ "$SELFTEST" = composer ] && composer_expect=46
sline=$(manswer composerstatus "$CPX" "$CPY" "$CPZ")
echo "composer status: $sline"
echo "$sline" | grep -q "2 children, $composer_expect cells" \
    || fail "the composer did not compose $composer_expect cells: $sline"
sline=$(manswer composer "$CPX" "$CPY" "$CPZ" take)
echo "composer take: $sline"
echo "$sline" | grep -q "Composer output card taken: 2 children" || fail "the composed card: $sline"
# A charged Builder builds the composed card's 45-cell union (27 + 27 - 9).
QX=$((PX18 + 14)); QY=101; QZ=$((PZ18 + 14)); qface=south
ctl command "fill $((QX - 6)) 99 $((QZ - 6)) $((QX + 9)) 106 $((QZ + 6)) minecraft:air" >/dev/null 2>&1 || true
ctl command "fill $((QX - 6)) 100 $((QZ - 6)) $((QX + 9)) 100 $((QZ + 6)) minecraft:stone" >/dev/null
ctl setblock "$QX" $((QY - 2)) "$((QZ + 2))" minecraft:stone >/dev/null
ctl setblock "$QX" $((QY - 2)) "$((QZ + 3))" minecraft:stone >/dev/null
ctl setblock "$((QX - 1))" $((QY - 2)) "$((QZ + 2))" minecraft:stone >/dev/null
ctl setblock "$((QX - 1))" $((QY - 2)) "$((QZ + 3))" minecraft:stone >/dev/null
ctl setblock "$QX" "$QY" "$QZ" "$BUILDER" >/dev/null || fail "cannot set the composition Builder"
ctl setblock "$QX" $((QY + 1)) "$QZ" minecraft:chest >/dev/null
for _ in $(seq 1 27); do ctl container "$QX" $((QY + 1)) "$QZ" minecraft:stone 64 >/dev/null 2>&1 || true; done
ctl wait 8 >/dev/null
echo "composition Builder charge: $(manswer charge "$QX" "$QY" "$QZ" 1000000)"
ctl tp "$QX.5" "$QY" "$((QZ + 3)).5" >/dev/null
ctl wait 8 >/dev/null
ctl select "$CARD" >/dev/null || fail "cannot select the composed card"
ctl wait 6 >/dev/null
install_held_card "Composition"
ctl wait 120 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
echo "composition status: $line"
echo "$line" | grep -q "Composition, 45 cells, 45 placed, scan complete" \
    || fail "the composed card did not build its 45-cell union: $line"
stone_left=$(chest_count "$QX" $((QY + 1)) "$QZ" minecraft:stone)
echo "composition chest stone: $stone_left (expected 1683)"
[ "$stone_left" -eq 1683 ] || fail "the composition chest holds $stone_left stone, expected 1683 (1728 - 45)"
comp_spent=$(spent_of "$(energy "$QX" "$QY" "$QZ")")
echo "composition spent: $comp_spent FE (expected 22500 = 45 x 500)"
[ "$comp_spent" = 22500 ] || fail "the composition spent $comp_spent FE, expected 22500"
# Formula planes (slice 19, deviation 3): a plain solid 3x3x3 card projects
# its shell as tinted plane cubes (the jar's palette value 0, COL_DEFAULT).
# The leg runs last so the fresh card cannot steal the held-card selection
# the scan-replay and composition phases install from. The parsed readout
# counts the card's 27 cells exactly; the screenshot is read by eye against
# it. SELFTEST=projector-formula expects 28 and fails.
ctl command "clear @a" >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
ctl give "$CARD" 1 >/dev/null || fail "cannot give the formula card"
ctl wait 6 >/dev/null
ctl select "$CARD" >/dev/null || fail "cannot select the formula card"
ctl wait 6 >/dev/null
sline=$(answer shape box 3 3 3)
echo "$sline" | grep -q "Card set to Box (Solid) 3x3x3" || fail "the formula card was not written: $sline"
sline=$(manswer projector "$PRX" "$PRY" "$PRZ" load)
echo "projector formula load: $sline"
echo "$sline" | grep -q "Projector card loaded: 27 cells" || fail "the projector did not load the formula card: $sline"
sline=$(manswer projector "$PRX" "$PRY" "$PRZ" on)
echo "$sline" | grep -q "Projector on" || fail "the projector did not switch on for the formula card: $sline"
ctl wait 12 >/dev/null
formula_expect=27
[ "$SELFTEST" = projector-formula ] && formula_expect=28
sline=$(manswer projectorstatus "$PRX" "$PRY" "$PRZ")
echo "projector formula status: $sline"
echo "$sline" | grep -q "projecting $formula_expect cells, offset 4, scale 146, angle 0" \
    || fail "the projector did not project the formula card's $formula_expect cells: $sline"
ctl command "time set day" >/dev/null 2>&1 || true
ctl tp "$PRX.5" "$((PRY + 3))" "$((PRZ + 9)).5" >/dev/null
ctl wait 12 >/dev/null
ctl look-at block "$PRX" "$((PRY + 2))" "$PRZ" south >/dev/null 2>&1 || true
ctl wait 20 >/dev/null
formula_shot=$EVIDENCE/e2e-projector-formula.png
ctl screenshot "$formula_shot" >/dev/null 2>&1 || fail "cannot capture the projector formula frame"
echo "projector formula screenshot: $formula_shot"
# Grayscale toggle (slice 24): GRAYON greys the COL_DEFAULT planes
# (lum = 0.21R + 0.72G + 0.07B) in the very frame the purple screenshot above
# drew, from the same camera spot; the parsed readout still counts the same
# 27 cells, and GRAYOFF restores the purple. SELFTEST=grayscale expects the
# purple to survive grayon and fails.
sline=$(manswer projector "$PRX" "$PRY" "$PRZ" grayon)
echo "projector grayon: $sline"
echo "$sline" | grep -q "Projector grayscale on" \
    || fail "the projector did not switch grayscale on: $sline"
ctl wait 12 >/dev/null
sline=$(manswer projectorstatus "$PRX" "$PRY" "$PRZ")
echo "projector gray status: $sline"
echo "$sline" | grep -q "projecting 27 cells, offset 4, scale 146, angle 0" \
    || fail "the grayscaled projector did not project the formula card's 27 cells: $sline"
ctl wait 20 >/dev/null
grey_shot=$EVIDENCE/e2e-projector-grey.png
ctl screenshot "$grey_shot" >/dev/null 2>&1 || fail "cannot capture the projector grayscale frame"
echo "projector grayscale screenshot: $grey_shot"
grey_json=$(python3 "$PORT/tools/projector_pixels.py" "$formula_shot" "$grey_shot")
echo "projector pixels (purple off -> on): $grey_json"
purple_off=$(echo "$grey_json" | jq -r '.purple_off')
purple_on=$(echo "$grey_json" | jq -r '.purple_on_in_bbox')
grey_on=$(echo "$grey_json" | jq -r '.grey_on_in_bbox')
if [ "$SELFTEST" = grayscale ]; then
    [ "$purple_off" -gt 100 ] || fail "the grayscale-off frame has no purple planes to grey ($purple_off purple pixels)"
    [ "$purple_on" -gt $((purple_off / 2)) ] \
        || fail "SELFTEST=grayscale: the purple planes did not survive grayon ($purple_on of $purple_off purple pixels remain)"
else
    [ "$purple_off" -gt 100 ] || fail "the grayscale-off frame has no purple planes to grey ($purple_off purple pixels)"
    [ "$purple_on" -le $((purple_off / 10)) ] \
        || fail "purple planes survived grayscale on: $purple_on of $purple_off purple pixels remain"
    [ "$grey_on" -ge $((purple_off / 2)) ] \
        || fail "grey planes did not replace the purple ones: $grey_on grey pixels where $purple_off purple pixels were"
fi
sline=$(manswer projector "$PRX" "$PRY" "$PRZ" grayoff)
echo "projector grayoff: $sline"
echo "$sline" | grep -q "Projector grayscale off" \
    || fail "the projector did not switch grayscale off: $sline"
ctl wait 12 >/dev/null
sline=$(manswer projectorstatus "$PRX" "$PRY" "$PRZ")
echo "projector grayoff status: $sline"
echo "$sline" | grep -q "projecting 27 cells, offset 4, scale 146, angle 0" \
    || fail "the projector did not project the formula card's 27 cells after grayoff: $sline"
# Auto-rotate toggle (slice 25): the jar's tick-side advance (+1 degree a
# tick, reset to 0 at >=360) moves the parsed angle between two status reads
# with it on, at projecting 27 cells throughout; with it off the angle holds
# steady between two reads. The manual destination (0 here) is then set
# again and chases back to angle 0 for the ghost leg below.
# SELFTEST=autorotate inverts the advance assertion and fails.
sline=$(manswer projector "$PRX" "$PRY" "$PRZ" rotateon)
echo "projector rotateon: $sline"
echo "$sline" | grep -q "Projector auto-rotate on" \
    || fail "the projector did not switch auto-rotate on: $sline"
ctl wait 12 >/dev/null
sline=$(manswer projectorstatus "$PRX" "$PRY" "$PRZ")
echo "projector rotateon status A: $sline"
echo "$sline" | grep -q "projecting 27 cells, offset 4, scale 146, angle " \
    || fail "the auto-rotating projector did not project the formula card's 27 cells: $sline"
rotate_a=$(echo "$sline" | awk '{print $NF}')
case "$rotate_a" in (*[!0-9-]*|"") fail "cannot parse the angle from: $sline" ;; esac
ctl wait 20 >/dev/null
sline=$(manswer projectorstatus "$PRX" "$PRY" "$PRZ")
echo "projector rotateon status B: $sline"
echo "$sline" | grep -q "projecting 27 cells, offset 4, scale 146, angle " \
    || fail "the auto-rotating projector stopped projecting the formula card's 27 cells: $sline"
rotate_b=$(echo "$sline" | awk '{print $NF}')
case "$rotate_b" in (*[!0-9-]*|"") fail "cannot parse the angle from: $sline" ;; esac
if [ "$SELFTEST" = autorotate ]; then
    [ "$rotate_b" -le "$rotate_a" ] \
        || fail "SELFTEST=autorotate: the angle advanced with auto-rotate on ($rotate_a -> $rotate_b)"
else
    [ "$rotate_b" -gt "$rotate_a" ] \
        || fail "the angle did not advance with auto-rotate on ($rotate_a -> $rotate_b): $sline"
fi
sline=$(manswer projector "$PRX" "$PRY" "$PRZ" rotateoff)
echo "projector rotateoff: $sline"
echo "$sline" | grep -q "Projector auto-rotate off" \
    || fail "the projector did not switch auto-rotate off: $sline"
ctl wait 12 >/dev/null
sline=$(manswer projectorstatus "$PRX" "$PRY" "$PRZ")
echo "projector rotateoff status A: $sline"
echo "$sline" | grep -q "projecting 27 cells, offset 4, scale 146, angle " \
    || fail "the projector did not project the formula card's 27 cells after rotateoff: $sline"
rotate_c=$(echo "$sline" | awk '{print $NF}')
ctl wait 20 >/dev/null
sline=$(manswer projectorstatus "$PRX" "$PRY" "$PRZ")
echo "projector rotateoff status B: $sline"
echo "$sline" | grep -q "projecting 27 cells, offset 4, scale 146, angle " \
    || fail "the projector did not project the formula card's 27 cells after rotateoff: $sline"
rotate_d=$(echo "$sline" | awk '{print $NF}')
[ "$rotate_d" = "$rotate_c" ] \
    || fail "the angle did not hold steady with auto-rotate off ($rotate_c -> $rotate_d): $sline"
sline=$(manswer projectoradjust "$PRX" "$PRY" "$PRZ" angle 0)
echo "projector angle destination: $sline"
echo "$sline" | grep -q "Projector angle destination 0" \
    || fail "the manual angle destination was not set: $sline"
ctl wait 120 >/dev/null
sline=$(manswer projectorstatus "$PRX" "$PRY" "$PRZ")
echo "projector angle restored status: $sline"
echo "$sline" | grep -q "projecting 27 cells, offset 4, scale 146, angle 0" \
    || fail "the manual angle destination did not return the angle to 0: $sline"
# Sound toggle (slice 27): the jar's GUI `PARAM_SOUND` toggle — saved `sound`
# default on (contains-guarded load), set idempotently with no projection
# refresh (the `applySettings` arm, unlike GRAY). The jar defines no
# playback consumer for the field, so the proof is the parsed command
# replies with the readout still counting the same 27 cells in both
# states. SELFTEST=sound expects the soundoff reply to still read on.
sline=$(manswer projector "$PRX" "$PRY" "$PRZ" soundoff)
echo "projector soundoff: $sline"
if [ "$SELFTEST" = sound ]; then
    echo "$sline" | grep -q "Projector sound on" \
        || fail "SELFTEST=sound: soundoff did not read on ($sline) — the toggle is live"
else
    echo "$sline" | grep -q "Projector sound off" \
        || fail "the projector did not switch sound off: $sline"
fi
ctl wait 12 >/dev/null
sline=$(manswer projectorstatus "$PRX" "$PRY" "$PRZ")
echo "projector soundoff status: $sline"
echo "$sline" | grep -q "projecting 27 cells, offset 4, scale 146, angle 0" \
    || fail "the projector did not project the formula card's 27 cells after soundoff: $sline"
sline=$(manswer projector "$PRX" "$PRY" "$PRZ" soundon)
echo "projector soundon: $sline"
echo "$sline" | grep -q "Projector sound on" \
    || fail "the projector did not switch sound on: $sline"
ctl wait 12 >/dev/null
sline=$(manswer projectorstatus "$PRX" "$PRY" "$PRZ")
echo "projector soundon status: $sline"
echo "$sline" | grep -q "projecting 27 cells, offset 4, scale 146, angle 0" \
    || fail "the projector did not project the formula card's 27 cells after soundon: $sline"
# Render-models toggle (slice 28): the jar's GUI `PARAM_RENDERMODELS` toggle
# (saved `render_models`, default off; the apply arm refreshes). Off draws
# the COL_DEFAULT planes; on draws each cell's block model - for a plain
# palette-0 cell the dummy SUPPORT state every such cell decodes to, i.e.
# translucent cyan support cubes in place of the purple planes. The parsed
# readout still counts the same 27 cells in both states. Same camera spot
# as the formula/grey frames above. SELFTEST=rendermodels expects the
# purple planes to survive rendermodelson and fails.
sline=$(manswer projector "$PRX" "$PRY" "$PRZ" rendermodelsoff)
echo "projector rendermodelsoff: $sline"
echo "$sline" | grep -q "Projector render models off" \
    || fail "the projector did not switch render models off: $sline"
ctl wait 12 >/dev/null
sline=$(manswer projectorstatus "$PRX" "$PRY" "$PRZ")
echo "projector renderoff status: $sline"
echo "$sline" | grep -q "projecting 27 cells, offset 4, scale 146, angle 0" \
    || fail "the projector did not project the formula card's 27 cells with render models off: $sline"
ctl wait 20 >/dev/null
models_off_shot=$EVIDENCE/e2e-projector-models-off.png
ctl screenshot "$models_off_shot" >/dev/null 2>&1 || fail "cannot capture the render-models-off frame"
echo "projector render-models-off screenshot: $models_off_shot"
sline=$(manswer projector "$PRX" "$PRY" "$PRZ" rendermodelson)
echo "projector rendermodelson: $sline"
echo "$sline" | grep -q "Projector render models on" \
    || fail "the projector did not switch render models on: $sline"
ctl wait 12 >/dev/null
sline=$(manswer projectorstatus "$PRX" "$PRY" "$PRZ")
echo "projector rendermodeson status: $sline"
echo "$sline" | grep -q "projecting 27 cells, offset 4, scale 146, angle 0" \
    || fail "the projector did not project the formula card's 27 cells with render models on: $sline"
ctl wait 20 >/dev/null
models_on_shot=$EVIDENCE/e2e-projector-models-on.png
ctl screenshot "$models_on_shot" >/dev/null 2>&1 || fail "cannot capture the render-models-on frame"
echo "projector render-models-on screenshot: $models_on_shot"
models_json=$(python3 "$PORT/tools/projector_pixels.py" "$models_off_shot" "$models_on_shot")
echo "projector model pixels (planes off -> models on): $models_json"
m_purple_off=$(echo "$models_json" | jq -r '.purple_off')
m_purple_on=$(echo "$models_json" | jq -r '.purple_on_in_bbox')
m_changed=$(echo "$models_json" | jq -r '.changed_in_bbox')
if [ "$SELFTEST" = rendermodels ]; then
    [ "$m_purple_off" -gt 1000 ] || fail "the render-models-off frame has no purple planes ($m_purple_off purple pixels)"
    [ "$m_purple_on" -gt $((m_purple_off / 2)) ] \
        || fail "SELFTEST=rendermodels: the purple planes did not survive rendermodelson ($m_purple_on of $m_purple_off purple pixels remain)"
else
    [ "$m_purple_off" -gt 1000 ] || fail "the render-models-off frame has no purple planes ($m_purple_off purple pixels)"
    [ "$m_purple_on" -le $((m_purple_off / 10)) ] \
        || fail "purple planes survived render models on: $m_purple_on of $m_purple_off purple pixels remain"
    [ "$m_changed" -ge $((m_purple_off / 2)) ] \
        || fail "the render-models-on frame did not redraw the planes as block models: $m_changed changed pixels where $m_purple_off purple pixels stood"
fi
sline=$(manswer projector "$PRX" "$PRY" "$PRZ" rendermodelsoff)
echo "projector rendermodelsoff restore: $sline"
echo "$sline" | grep -q "Projector render models off" \
    || fail "the projector did not switch render models back off: $sline"
ctl wait 12 >/dev/null
sline=$(manswer projectorstatus "$PRX" "$PRY" "$PRZ")
echo "projector renderoff restored status: $sline"
echo "$sline" | grep -q "projecting 27 cells, offset 4, scale 146, angle 0" \
    || fail "the projector did not project the formula card's 27 cells after render models off: $sline"
sline=$(manswer projector "$PRX" "$PRY" "$PRZ" unload)
echo "projector formula unload: $sline"
echo "$sline" | grep -q "Projector card taken" || fail "the projector did not give the formula card back: $sline"
# Ghost materials (slice 20, deviation 3 update): tab 2's ghost slot stamps
# stone onto its child (`setGhostMaterial`); the same composed card then
# projects 45 cells — the ghost child's cells as stone against the plain
# child's COL_DEFAULT planes — and still builds its 45 cells in a charged
# Builder (the ghost material colours planes only; placement is unchanged).
# The slice-18 tabs are still loaded; a fresh output card takes the stamp.
# SELFTEST=ghost expects the stamp to name dirt and fails at the reply.
ghost_expect=minecraft:stone
[ "$SELFTEST" = ghost ] && ghost_expect=minecraft:dirt
sline=$(manswer composerghost "$CPX" "$CPY" "$CPZ" 2 minecraft:stone)
echo "composer ghost: $sline"
echo "$sline" | grep -q "Composer tab 2 ghost: $ghost_expect" \
    || fail "the ghost slot did not stamp $ghost_expect onto tab 2: $sline"
ctl give "$CARD" 1 >/dev/null || fail "cannot give the ghost output card"
ctl wait 6 >/dev/null
ctl select "$CARD" >/dev/null || fail "cannot select the ghost output card"
ctl wait 6 >/dev/null
sline=$(answer shape box 3 3 3)
echo "$sline" | grep -q "Card set to Box (Solid) 3x3x3" || fail "the ghost output card was not written: $sline"
sline=$(answer offset 6 2 0)
echo "$sline" | grep -q "Card offset set to 6 2 0" || fail "the ghost output offset: $sline"
sline=$(manswer composer "$CPX" "$CPY" "$CPZ" out)
echo "composer ghost out: $sline"
echo "$sline" | grep -q "Composer output card loaded" || fail "the ghost output slot: $sline"
ctl wait 40 >/dev/null
sline=$(manswer composerstatus "$CPX" "$CPY" "$CPZ")
echo "composer ghost status: $sline"
echo "$sline" | grep -q "2 children, 45 cells" \
    || fail "the ghosted composer did not compose 45 cells: $sline"
sline=$(manswer composer "$CPX" "$CPY" "$CPZ" take)
echo "composer ghost take: $sline"
echo "$sline" | grep -q "Composer output card taken: 2 children" || fail "the ghosted composed card: $sline"
sline=$(manswer projector "$PRX" "$PRY" "$PRZ" load)
echo "projector ghost load: $sline"
echo "$sline" | grep -q "Projector card loaded: 45 cells" || fail "the projector did not load the ghosted card: $sline"
sline=$(manswer projector "$PRX" "$PRY" "$PRZ" on)
echo "$sline" | grep -q "Projector on" || fail "the projector did not switch on for the ghosted card: $sline"
ctl wait 12 >/dev/null
sline=$(manswer projectorstatus "$PRX" "$PRY" "$PRZ")
echo "projector ghost status: $sline"
echo "$sline" | grep -q "projecting 45 cells, offset 4, scale 146, angle 0" \
    || fail "the projector did not project the ghosted card's 45 cells: $sline"
ctl command "time set day" >/dev/null 2>&1 || true
# Face-on from the south, aimed at the union's centre (x+1, one block above
# the projector): the plain child's purple planes on the west (left), the
# ghost child's stone cells on the east (right). The camera spot is the
# formula leg's, which stands on the rig platform. (Measured defects, kept
# in the evidence dir: the formula leg's exact framing cropped this wider
# volume to one purple plane face; spots 14 blocks south and south-east are
# off the platform inside the surrounding hills.)
ctl tp "$((PRX + 1)).5" "$((PRY + 3))" "$((PRZ + 9)).5" >/dev/null
ctl wait 12 >/dev/null
ctl look-at block "$((PRX + 1))" "$((PRY + 3))" "$PRZ" south >/dev/null 2>&1 || true
ctl wait 20 >/dev/null
ghost_shot=$EVIDENCE/e2e-projector-ghost.png
ctl screenshot "$ghost_shot" >/dev/null 2>&1 || fail "cannot capture the projector ghost frame"
echo "projector ghost screenshot: $ghost_shot"

# --- map colour id -> RGB (the pin's map_color + map_color_rgba) -----------
# ShapeBlockInfo.getColor tints a plane with its block's MapColor.col; the
# pin now decodes a packed map pixel to RGBA (BlockStates::map_color_rgba),
# so /rftoolsbuilder rgb reads a state's MapColor id, its base-shade RGBA
# and the jar's clamped tint back. SELFTEST=rgb inverts the red channel of
# the grass expectation, so that run MUST end in `FAIL:` too.
say "MAP COLOUR: /rftoolsbuilder rgb reads a state's MapColor id and RGBA, and a ghost plane wears it"
rgb_grass_expect=7fb238ff
[ "$SELFTEST" = rgb ] && rgb_grass_expect=80b238ff
rgb_grass=$(manswer rgb minecraft:grass_block)
echo "rgb grass: $rgb_grass"
echo "$rgb_grass" | grep -q "map colour 1, rgba $rgb_grass_expect" \
    || fail_selftest "the grass block readout is not MapColor 1 / $rgb_grass_expect: $rgb_grass"
rgb_stone=$(manswer rgb minecraft:stone)
echo "rgb stone: $rgb_stone"
echo "$rgb_stone" | grep -q "map colour 11, rgba 707070ff" \
    || fail "the stone readout is not MapColor 11 / 707070ff: $rgb_stone"
[ "$rgb_grass" != "$rgb_stone" ] || fail "two different blocks read the same map colour"
rgb_red=$(manswer rgb minecraft:redstone_block)
echo "rgb redstone block: $rgb_red"
echo "$rgb_red" | grep -q "map colour 4, rgba ff0000ff, tint d20000" \
    || fail "the redstone block is not MapColor 4 raw ff0000 clamped to d20000: $rgb_red"
# The tinted ghost plane: the same composition with redstone_block (MapColor
# FIRE, pure red) as tab 2's ghost. Off, the ghost child's cells are flat red
# planes; rendermodelson draws their textured models instead, so the red area
# must collapse. The predicate keeps red high but green/blue near zero, which
# the redstone texture (measured 175, 24, 5 average, no texel under g=12)
# cannot meet.
sline=$(manswer projector "$PRX" "$PRY" "$PRZ" unload)
echo "projector stone ghost unload: $sline"
echo "$sline" | grep -q "Projector card taken" || fail "the projector did not give the stone ghost card back: $sline"
sline=$(manswer composerghost "$CPX" "$CPY" "$CPZ" 2 minecraft:redstone_block)
echo "composer red ghost: $sline"
echo "$sline" | grep -q "Composer tab 2 ghost: minecraft:redstone_block" \
    || fail "the ghost slot did not stamp the redstone block: $sline"
ctl give "$CARD" 1 >/dev/null || fail "cannot give the map-colour output card"
ctl wait 6 >/dev/null
ctl select "$CARD" >/dev/null || fail "cannot select the map-colour output card"
ctl wait 6 >/dev/null
sline=$(answer shape box 3 3 3)
echo "$sline" | grep -q "Card set to Box (Solid) 3x3x3" || fail "the map-colour card was not written: $sline"
sline=$(answer offset 6 2 0)
echo "$sline" | grep -q "Card offset set to 6 2 0" || fail "the map-colour offset: $sline"
sline=$(manswer composer "$CPX" "$CPY" "$CPZ" out)
echo "composer map-colour out: $sline"
echo "$sline" | grep -q "Composer output card loaded" || fail "the map-colour output slot: $sline"
ctl wait 40 >/dev/null
sline=$(manswer composerstatus "$CPX" "$CPY" "$CPZ")
echo "composer map-colour status: $sline"
echo "$sline" | grep -q "2 children, 45 cells" \
    || fail "the map-coloured composer did not compose 45 cells: $sline"
sline=$(manswer composer "$CPX" "$CPY" "$CPZ" take)
echo "composer map-colour take: $sline"
echo "$sline" | grep -q "Composer output card taken: 2 children" || fail "the map-coloured composed card: $sline"
sline=$(manswer projector "$PRX" "$PRY" "$PRZ" load)
echo "projector map-colour load: $sline"
echo "$sline" | grep -q "Projector card loaded: 45 cells" || fail "the projector did not load the map-coloured card: $sline"
sline=$(manswer projector "$PRX" "$PRY" "$PRZ" on)
echo "$sline" | grep -q "Projector on" || fail "the projector did not switch on for the map-coloured card: $sline"
ctl wait 12 >/dev/null
sline=$(manswer projectorstatus "$PRX" "$PRY" "$PRZ")
echo "projector map-colour status: $sline"
echo "$sline" | grep -q "projecting 45 cells, offset 4, scale 146, angle 0" \
    || fail "the projector did not project the map-coloured card's 45 cells: $sline"
ctl command "time set day" >/dev/null 2>&1 || true
ctl tp "$((PRX + 1)).5" "$((PRY + 3))" "$((PRZ + 9)).5" >/dev/null
ctl wait 12 >/dev/null
ctl look-at block "$((PRX + 1))" "$((PRY + 3))" "$PRZ" south >/dev/null 2>&1 || true
ctl wait 20 >/dev/null
map_off_shot=$EVIDENCE/e2e-projector-mapcolour-off.png
ctl screenshot "$map_off_shot" >/dev/null 2>&1 || fail "cannot capture the map-colour plane frame"
echo "map-colour plane screenshot: $map_off_shot"
sline=$(manswer projector "$PRX" "$PRY" "$PRZ" rendermodelson)
echo "projector map-colour rendermodelson: $sline"
ctl wait 20 >/dev/null
map_on_shot=$EVIDENCE/e2e-projector-mapcolour-on.png
ctl screenshot "$map_on_shot" >/dev/null 2>&1 || fail "cannot capture the map-colour model frame"
echo "map-colour model screenshot: $map_on_shot"
sline=$(manswer projector "$PRX" "$PRY" "$PRZ" rendermodelsoff)
echo "projector map-colour rendermodelsoff: $sline"
ctl wait 12 >/dev/null
map_off_json=$(python3 "$PORT/tools/map_pixels.py" "$map_off_shot" d20000 60 8 8)
map_on_json=$(python3 "$PORT/tools/map_pixels.py" "$map_on_shot" d20000 60 8 8)
map_off=$(echo "$map_off_json" | jq -r '.pixels')
map_on=$(echo "$map_on_json" | jq -r '.pixels')
echo "map-colour plane pixels: off $map_off ($map_off_json), models on $map_on ($map_on_json)"
[ "$map_off" -gt 200 ] \
    || fail "the ghost planes did not render the redstone block's MapColor as red ($map_off pixels)"
[ "$map_on" -lt $((map_off / 4)) ] \
    || fail "the red plane pixels survived rendermodelson ($map_on of $map_off) - the models did not replace them"
sline=$(manswer projector "$PRX" "$PRY" "$PRZ" unload)
echo "projector map-colour unload: $sline"
echo "$sline" | grep -q "Projector card taken" || fail "the projector did not give the map-coloured card back: $sline"
# The same card in a charged Builder: the ghost material changes no placement.
QX=$((PX18 + 14)); QY=101; QZ=$((PZ18 + 14)); qface=south
ctl command "fill $((QX - 6)) 99 $((QZ - 6)) $((QX + 9)) 106 $((QZ + 6)) minecraft:air" >/dev/null 2>&1 || true
ctl command "fill $((QX - 6)) 100 $((QZ - 6)) $((QX + 9)) 100 $((QZ + 6)) minecraft:stone" >/dev/null
ctl setblock "$QX" $((QY - 2)) "$((QZ + 2))" minecraft:stone >/dev/null
ctl setblock "$QX" $((QY - 2)) "$((QZ + 3))" minecraft:stone >/dev/null
ctl setblock "$((QX - 1))" $((QY - 2)) "$((QZ + 2))" minecraft:stone >/dev/null
ctl setblock "$((QX - 1))" $((QY - 2)) "$((QZ + 3))" minecraft:stone >/dev/null
ctl setblock "$QX" "$QY" "$QZ" "$BUILDER" >/dev/null || fail "cannot set the ghost replay Builder"
ctl setblock "$QX" $((QY + 1)) "$QZ" minecraft:chest >/dev/null
for _ in $(seq 1 27); do ctl container "$QX" $((QY + 1)) "$QZ" minecraft:stone 64 >/dev/null 2>&1 || true; done
ctl wait 8 >/dev/null
echo "ghost replay Builder charge: $(manswer charge "$QX" "$QY" "$QZ" 1000000)"
ctl tp "$QX.5" "$QY" "$((QZ + 3)).5" >/dev/null
ctl wait 8 >/dev/null
ctl select "$CARD" >/dev/null || fail "cannot select the ghosted card"
ctl wait 6 >/dev/null
install_held_card "Composition"
ctl wait 120 >/dev/null
line=$(status "$QX" "$QY" "$QZ")
echo "ghost replay status: $line"
echo "$line" | grep -q "Composition, 45 cells, 45 placed, scan complete" \
    || fail "the ghosted card did not build its 45-cell union: $line"
stone_left=$(chest_count "$QX" $((QY + 1)) "$QZ" minecraft:stone)
echo "ghost replay chest stone: $stone_left (expected 1683)"
[ "$stone_left" = 1683 ] || fail "the ghost replay chest holds $stone_left stone, expected 1683 (1728 - 45)"

# --- the shape card screen (GuiShapeCard, gap 7) ---------------------------
# The card item's own mod screen: use the card, the mod opens its screen, its
# shape button rewrites the card, and a Builder reads the new shape back.
# SELFTEST=cardscreen expects the card to stay on the jar's default box, so a
# working button makes that leg exit 1.
say "CARD SCREEN: the shape card opens its own screen on use, and its shape button rewrites the card"
CSX=$((PX18 - 24)); CSY=101; CSZ=$((PZ18 - 24))
ctl command "fill $((CSX - 3)) 100 $((CSZ - 3)) $((CSX + 3)) 104 $((CSZ + 3)) minecraft:air" >/dev/null 2>&1 || true
ctl setblock "$CSX" $((CSY - 1)) "$CSZ" minecraft:stone >/dev/null
ctl setblock "$CSX" "$CSY" "$CSZ" "$BUILDER" >/dev/null || fail "cannot set the card screen Builder"
ctl tp "$CSX.5" "$CSY" "$((CSZ + 3)).5" >/dev/null
ctl wait 10 >/dev/null
ctl command "clear @a" >/dev/null
ctl wait 6 >/dev/null
ctl give "$CARD" 1 >/dev/null || fail "cannot give the card for its screen"
ctl wait 6 >/dev/null
ctl select "$CARD" >/dev/null || fail "cannot select the card for its screen"
ctl wait 6 >/dev/null
ctl look 0 -80 >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
ctl use-item >/dev/null || fail "the card's use was refused"
ctl wait 12 >/dev/null
cscreen=$(ctl screen)
echo "card screen: $cscreen"
echo "$cscreen" | jq -e '.screen == "mod"' >/dev/null \
    || fail "the card's use did not open the mod screen: $cscreen"
# The shape button is the first widget row of the screen's layout.
ctl click-at 86 42 >/dev/null || fail "cannot click the shape button"
ctl wait 6 >/dev/null
# Apply queues the edited card to the server, which owns the held stack's write.
ctl click-at 50 138 >/dev/null || fail "cannot click Apply"
ctl wait 40 >/dev/null
ctl key escape down >/dev/null 2>&1 || true
ctl key escape up >/dev/null 2>&1 || true
ctl wait 6 >/dev/null
ctl close >/dev/null 2>&1 || true
ctl wait 6 >/dev/null
csnow=$(ctl screen | jq -r '.screen')
[ "$csnow" = playing ] || fail "the card screen did not close: $csnow"
# The card now names the next shape: install it by the click and read the Builder.
ctl tp "$CSX.5" "$CSY" "$((CSZ + 3)).5" >/dev/null
ctl wait 6 >/dev/null
ctl look-at block "$CSX" "$CSY" "$CSZ" south >/dev/null 2>&1 || true
ctl wait 6 >/dev/null
use "$CSX" "$CSY" "$CSZ" south
ctl wait 20 >/dev/null
csline=$(status "$CSX" "$CSY" "$CSZ")
echo "card screen Builder: $csline"
if [ "$SELFTEST" = cardscreen ]; then
    echo "$csline" | grep -q "Box (Solid) 5x5x5 offset 0 0 0" \
        || fail_selftest "the shape button changed the card: expected the old always-default Box, read $csline"
else
    echo "$csline" | grep -q "Top Dome (Solid) 5x5x5 offset 0 0 0" \
        || fail "the shape button did not change the card: $csline"
fi

# --- fake-player placement: a bed's head (gap 11 / deviation 3) -------------
# A block whose placement writes more than one cell (a bed's head, a door's top)
# needs the game's own player placement path: the Builder places through a fake
# player now, so a bed in the chest above it becomes a foot AND a head.
# SELFTEST=placedby expects the head cell to be air (the pre-slice behaviour),
# so a working placement makes that leg exit 1.
say "PLACEDBY: a bed placed by the Builder gets its head from the game's setPlacedBy"
PBX=$((PX18 + 30)); PBY=101; PBZ=$((PZ18 + 30))
ctl command "fill $((PBX - 5)) 100 $((PBZ - 5)) $((PBX + 8)) 106 $((PBZ + 8)) minecraft:air" >/dev/null 2>&1 || true
ctl command "fill $((PBX - 5)) 100 $((PBZ - 5)) $((PBX + 8)) 100 $((PBZ + 8)) minecraft:stone" >/dev/null
ctl setblock "$PBX" "$PBY" "$PBZ" "$BUILDER" >/dev/null || fail "cannot set the placed-by Builder"
ctl setblock "$PBX" $((PBY + 1)) "$PBZ" minecraft:chest >/dev/null
ctl container "$PBX" $((PBY + 1)) "$PBZ" minecraft:white_bed 2 >/dev/null 2>&1 || fail "cannot put the bed in the chest"
ctl tp "$PBX.5" "$PBY" "$((PBZ + 3)).5" >/dev/null
ctl wait 10 >/dev/null
echo "placedby charge: $(charge "$PBX" "$PBY" "$PBZ")" >&2
QX=$PBX; QY=$PBY; QZ=$PBZ; qface=south
ctl command "clear @a" >/dev/null
ctl wait 4 >/dev/null
ctl give "$CARD" 1 >/dev/null || fail "cannot give the placed-by card"
ctl wait 6 >/dev/null
ctl select "$CARD" >/dev/null || fail "cannot select the placed-by card"
ctl wait 6 >/dev/null
line=$(answer shape box 1 1 1)
echo "$line" | grep -q "Box (Solid) 1x1x1" || fail "the placed-by card was not written: $line"
line=$(answer offset 2 0 0)
echo "$line" | grep -q "Card offset set to 2 0 0" || fail "the placed-by offset: $line"
install_held_card "Box (Solid) 1x1x1 offset 2 0 0"
ctl wait 60 >/dev/null
pline=$(status "$PBX" "$PBY" "$PBZ")
echo "placedby status: $pline"
echo "$pline" | grep -q "1 cells, 1 placed, scan complete" || fail "the bed pass did not place one cell: $pline"
bed_foot=$(block_state "$((PBX + 2))" "$PBY" "$PBZ")
echo "bed foot: $bed_foot"
echo "$bed_foot" | grep -q "minecraft:white_bed" || fail "the Builder did not place the bed's foot: $bed_foot"
echo "$bed_foot" | grep -q "part=foot" || fail "the placed bed is not the foot: $bed_foot"
bed_head=""
for delta in "-1 0" "1 0" "0 -1" "0 1"; do
    hx=$((PBX + 2 + ${delta% *})); hz=$((PBZ + ${delta#* }))
    hstate=$(block_state "$hx" "$PBY" "$hz")
    if echo "$hstate" | grep -q "part=head"; then
        bed_head="$hx $PBY $hz"
        echo "bed head: $hstate"
    fi
done
if [ "$SELFTEST" = placedby ]; then
    [ -z "$bed_head" ] || fail_selftest "the fake-player placement wrote the bed's head at $bed_head; the pre-slice behaviour is air"
else
    [ -n "$bed_head" ] || fail "the bed has no head: the placement wrote one cell only ($bed_foot)"
fi
beds_left=$(chest_count "$PBX" $((PBY + 1)) "$PBZ" minecraft:white_bed)
echo "beds left in the chest: $beds_left (expected 1)"
[ "$beds_left" -eq 1 ] || fail "the chest holds $beds_left beds, expected 1 (2 - 1 placed)"

echo "PASS: the carried recipes this game can supply craft in a real crafting table (the shape card from 4 paper, 2 bricks, 1 iron ingot and 2 redstone; the Builder from 4 bricks, an ender pearl, 3 redstone and a machine frame (the harness's load-only shim on the single-repo workspace)) with their ingredients consumed and their wrong-ingredient controls empty, the game log has no rejected ingredient, the Builder fills its 3x3x3 box from the chest above it (24 placed, 64 -> 40), a hollow 5x5x5 is a 98-cell shell (92 placed against a full chest), a box outside the world border builds 0 and spends nothing, a quarry card over 27 cells breaks them and leaves the configured replacement (25 cobblestone collected, the gravel and the tag-matched coarse dirt voided and not collected), the quarry card keeps its type and void list when it is taken out and put back, tag matching off collects the coarse dirt again, /rftoolsbuilder replace changes the replacement, a void card over 27 stone leaves 27 dirt with 27 quarried and 27 voided and collects nothing while a normal quarry card on the same rig collects all 27, a box card on the same rig collects nothing, a charged quarry's 27 stone cells spend exactly 40500 FE (the jar's per-block hardness multiplier, 27 x 300 x 5) while the same volume of obsidian spends 826200 FE (27 x 300 x 102), a silk card's 27 stone cells spend 121500 FE (27 x 900 x 5) and a fortune card's 81000 FE (27 x 600 x 5), and a void card's spend 33750 FE (27 x 250 x 5), an infused Builder (saved infusable 128, factor 0.5) spends 33750 FE where the same 27 stone cells un-infused spend 40500, and a fully infused 125-cell quarry finishes inside the card install's wait while the un-infused one has not and an empty buffer stalls at 0 quarried with 'not enough power', the Builder's loot table drops it, the card goes in, comes back out, resets to the 5x5x5 default, the placed volume survives a relaunch, a deny filter skips its 18 stone cells and spends exactly 18 x 50 = 900 FE on them while an empty filter spends 0, and a deny filter on a QUARRY card skips its 18 stone cells without breaking them or collecting their drops (9 quarried, 18 skipped, 900 FE, the chest holds only the 9 allowed dirt drops) while a filterless quarry on the same rig collects all 27, a pump card over 27 water sources moves exactly 27 x 1000 = 27000 mB into the Builder's tank and leaves the cells as air, a liquid card places the 27 buckets back and drains the tank to 0, a quarry card on the same water rig collects no fluid, and a mover controller spends the jar's 1000 FE to send a NoAI cow from a source mover to an available destination mover over exactly 4 interpolated ticks (arriving at the destination, not the source, with the marker block present) while a cardless source refuses the move and leaves its cow in place, and an infused mover controller (saved infusable 128, factor 0.5) spends 750 FE on the same 4-tick move where the plain controller spends 1000 and its /moverstatus reads 'infusion 0.5', and a charged shield projector composes a 27-cell volume whose generic spikes hurt the cow inside it while an identical cow outside stays at 10 health and an uncharged projector leaves its cow at 10 too, with the shield block and template block read back from the game, and a space chamber MOVE carries a NoAI cow and a 3x3x3 volume's nine floor blocks from the source to the destination (9 acted, offset 6 0 0) leaving the source empty while a COPY keeps the source cow and blocks and clones the source Builder's saved 5000 FE compound onto the destination Builder, with the controller and its status read back from the game, and a chamber MOVE of the same 3x3x3 volume at the controller's merged infusable 128 spends 11799 FE ((int)(500 x 3.5 / 4) x 27 = 437 x 27) where the plain pass spends 13500, with /chamberstatus reading 'infusion 0.5', and a composer card built from two 3x3x3 child boxes at offsets 0 and 2 whose 45-cell union is filled by a charged Builder (the chest losing exactly 45 stone) while a scan card records a 27-stone volume and re-plays all 27 around another Builder, and a progress HUD paints a 27-segment bar whose magenta fill area at 9 of 27 placed cells is exactly 9/27 of a full 27-of-27 bar (the count the /status readout printed) and vanishes when no Builder is targeted, and in-world hilight boxes drawn as world geometry track the Builder's acted cells: a partial pass paints its acted fraction of a full pass's cyan area to within one cell (the count the /status readout printed) and the boxes vanish when no Builder is targeted, a quarry over a bedrock cell leaves it bedrock and counts it skipped (26 quarried, 1 skipped) while a world-border-protected quarry mines only its 9 inside cells and leaves the 18 outside cells untouched, and /rftoolsbuilder replace, /charge and /energy are refused to a level-0 LAN guest (whose /status still answers, the parsed owner energy readout unchanged) while the owner's own replace still sets the replacement and the owner's own /charge fills the buffer to 1000000 FE, and the Builder GUI opens on its two container slots with the card in the first, its restart button re-runs a finished pass (1 placed, 26 skipped, the broken centre cell replaced) and a click-slot takes the card out of the Builder and puts it back (no shape card, then Box (Solid) 3x3x3 offset 6 0 0 again), and the scanner block captures a 27-stone volume into its output card (dim 3x3x3, centre scanner+6 2 0, progress 100) which the projector then projects as 27 cells at scale 146 while a charged Builder replays the same card for exactly 13500 FE, and the composer block writes the two-tab 45-cell union onto its output card for a charged Builder to build for exactly 22500 FE with the chest losing exactly 45 stone, and a plain formula card in the projector projects its 27 cells as tinted formula planes at scale 146 while the scan-card hologram is unchanged, and the projector's grayscale toggle greys those purple planes at the jar's 0.21/0.72/0.07 luminance with the parsed readout still counting 27 cells (grayoff restores the purple), and a composer ghost slot stamps stone onto the second child so the ghosted composition projects its 45 cells with the ghost child's stone cells against the plain child's default planes in the projector while the same card still builds all 45 cells in a charged Builder, and the projector's auto-rotate toggle advances the parsed angle between two reads with 27 cells projecting ($rotate_a -> $rotate_b) and holds it steady off ($rotate_c), the manual angle destination then returning it to 0, and the projector's sound toggle answers soundon/soundoff (saved 'sound', default on, no projection refresh as in the jar) with the parsed readout still counting 27 cells in both states, and the projector's render-models toggle redraws the purple planes as translucent support-block models ($m_purple_off purple pixels to $m_purple_on, $m_changed changed in the box) with the parsed readout still counting 27 cells, and the shape card opens its own screen on use where its shape button rewrites the card (a Builder reading Top Dome where the default was Box), and a bed in the chest above a Builder is placed on both cells: the foot where the card aimed and the head on an adjacent cell with part=head (the game's own setPlacedBy), the chest losing exactly one bed, and a space chamber pass with the entity mode off moves its 3x3x3 blocks while leaving the NoAI cow in the source and the mode on carries it to the destination, and a chamber controller inside the source refuses the pass with 'the chamber contains an unmovable machine' and both ends and the FE unchanged, and a click on a support block clears its whole connected chain (3 of 3 cells) while a chain two blocks away stays (3 of 3), and a refused offset-1 chamber pass leaves its plan markers behind with status=error beside the controller and status=ok beside an ordinary block, the click clearing those 3 connected markers too, and a pass with the support mode off clears a stray marker in its volume, and /rftoolsbuilder rgb reads the grass block's MapColor 1 as 0x7FB238, stone's 11 as 0x707070 and the redstone block's 4 as raw 0xFF0000 clamped to 0xD20000, and a redstone ghost's planes render that red while the block models replace them"

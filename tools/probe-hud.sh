#!/usr/bin/env bash
# Focused probe for gap 13's progress HUD: one charged Builder, a completed
# 3x3x3 pass, the crosshair on the Builder, then an offscreen screenshot whose
# magenta pixels are counted. This is a probe, not the e2e leg.
set -euo pipefail
CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
PORT=$CLONE/ports/rftoolsbuilder
eval "$(bash "$CLONE/ports/_shared/evidence/rftoolsbuilder-e2e/bundle-game.sh" env)"
SCRATCH=$(mktemp -d "$E2E_TMP/rfb-hud-probe.XXXXXX")
export HORIZON_HOME=$SCRATCH/game HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data XDG_CONFIG_HOME=$SCRATCH/config HORIZON_NO_AUDIO=1
SOCK=$E2E_TMP/rfb-hud-probe.sock
mkdir -p "$(dirname "$SOCK")"
rm -f "$SOCK"
cd "$SCRATCH"
ctl() { "$CTL" --socket "$SOCK" "$@"; }
fail() { echo "FAIL: $*" >&2; exit 1; }
action_bar() { ctl messages 20 | jq -r '.actionbar // ""' 2>/dev/null || echo ""; }
count_item() { ctl inventory | jq -r --arg i "$1" '.counts[$i] // 0' 2>/dev/null || echo 0; }
use() { ctl interact "$1" "$2" "$3" "$4" 2>&1 | head -2 >&2 || true; ctl wait 6 >/dev/null; }
manswer() {
    local prev out="" i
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
status() {
    local i before now=""
    before=$(ctl messages 20 | jq -r '.chat[]?' | grep -E "^Builder at $1 $2 $3:" | head -1 || true)
    for i in 1 2 3 4 5 6; do
        manswer status "$1" "$2" "$3" >/dev/null
        ctl wait 10 >/dev/null
        now=$(ctl messages 20 | jq -r '.chat[]?' | grep -E "^Builder at $1 $2 $3:" | head -1 || true)
        [ -n "$now" ] && [ "$now" != "$before" ] && { echo "$now"; return 0; }
    done
    echo "$now"
}
cleanup() { local s=$?; ctl quit >/dev/null 2>&1 || true; echo "EXIT:$s"; }
trap cleanup EXIT

"$CTL" --socket "$SOCK" launch --game "$GAME" --world RFToolsBuilderHudProbe --seed 20261105 \
    --creative --offscreen --wait --game-dir "$SCRATCH/game" --resources "$RES" >/dev/null
ctl wait-ready 180 >/dev/null

PX=$(ctl state | jq -r '.player.position[0]' | cut -d. -f1)
PZ=$(ctl state | jq -r '.player.position[2]' | cut -d. -f1)
ctl command "fill $((PX-12)) 100 $((PZ-12)) $((PX+12)) 100 $((PZ+12)) minecraft:stone" >/dev/null
ctl command "fill $((PX-12)) 101 $((PZ-12)) $((PX+12)) 118 $((PZ+12)) minecraft:air" >/dev/null
X=$PX; Y=102; Z=$PZ
ctl setblock "$X" "$((Y-2))" "$((Z+2))" minecraft:stone >/dev/null
ctl setblock "$X" "$((Y-2))" "$((Z+3))" minecraft:stone >/dev/null
ctl setblock "$((X-1))" "$((Y-2))" "$((Z+2))" minecraft:stone >/dev/null
ctl setblock "$((X-1))" "$((Y-2))" "$((Z+3))" minecraft:stone >/dev/null
ctl setblock "$X" "$Y" "$Z" rftoolsbuilder:builder >/dev/null || fail "cannot place the Builder"
ctl setblock "$X" "$((Y+1))" "$Z" minecraft:chest >/dev/null
for _ in $(seq 1 27); do ctl container "$X" "$((Y+1))" "$Z" minecraft:stone 64 >/dev/null 2>&1 || true; done
ctl wait 8 >/dev/null
echo "charge: $(manswer charge "$X" "$Y" "$Z" 1000000)"
ctl tp "$X.5" "$Y" "$((Z+3)).5" >/dev/null
ctl wait 8 >/dev/null
ctl command "clear @a" >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
ctl give rftoolsbuilder:shape_card_def 1 >/dev/null || fail "no card"
ctl wait 6 >/dev/null
ctl select rftoolsbuilder:shape_card_def >/dev/null || fail "cannot select card"
ctl wait 6 >/dev/null
OFFSET=${OFFSET:-6 0 0}
SHAPE=${SHAPE:-3 3 3}
echo "shape: $(manswer shape box $SHAPE)"
echo "offset: $(manswer offset $OFFSET)"
ctl look-at-block "$X" "$Y" "$Z" south >/dev/null 2>&1 || true
ctl wait 6 >/dev/null
use "$X" "$Y" "$Z" south
echo "click bar: $(action_bar); cards held $(count_item rftoolsbuilder:shape_card_def)"
ctl wait 120 >/dev/null
line=$(status "$X" "$Y" "$Z")
echo "status: $line"
ctl look-at-block "$X" "$Y" "$Z" >/dev/null 2>&1 || true
ctl wait 20 >/dev/null
ctl state | jq -c '{pos:.player.position, yaw, pitch, crosshair: .crosshair}'
shot=$PORT/../_shared/evidence/rftoolsbuilder-e2e/probe-hud.png
ctl screenshot "$shot" >/dev/null 2>&1 || fail "cannot screenshot"
echo "pixels: $(python3 "$PORT/tools/hud_pixels.py" "$shot")"
ctl look 0 -90 >/dev/null 2>&1 || true
ctl wait 20 >/dev/null
away=$PORT/../_shared/evidence/rftoolsbuilder-e2e/probe-hud-away.png
ctl screenshot "$away" >/dev/null 2>&1 || fail "cannot screenshot away"
echo "pixels-away: $(python3 "$PORT/tools/hud_pixels.py" "$away")"

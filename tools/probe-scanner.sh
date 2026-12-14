#!/usr/bin/env bash
# Probe (slice 24 debugging): is rftoolsbuilder:scanner placed by setblock at
# the slice-18 anchor spot in the 0.2.23 bundle game?
set -uo pipefail
CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
SHARED=$CLONE/ports/_shared/bin/horizon-11cd443
CTL=${CTL:-$SHARED/horizon-ctl}
GAME=${GAME:?bundle GAME required}
RES=${RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}
SOCK=${SOCK:-/tmp/opencode/rftoolsbuilder-probe.sock}
SCRATCH=$(mktemp -d /tmp/opencode/rftoolsbuilder-probe-home.XXXXXX)
export HORIZON_HOME=$SCRATCH/game HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data XDG_CONFIG_HOME=$SCRATCH/config HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")"; rm -f "$SOCK"; cd "$SCRATCH"
ctl() { "$CTL" --socket "$SOCK" "$@"; }
trap '"$CTL" --socket "$SOCK" quit >/dev/null 2>&1 || true; echo "PROBE_EXIT:$?"' EXIT
"$CTL" --socket "$SOCK" launch --game "$GAME" --world RFToolsBuilderProbe --seed 20261105 \
    --creative --offscreen --wait --game-dir "$SCRATCH/game" --resources "$RES" >/dev/null
ctl wait-ready 180 >/dev/null
echo "state: $(ctl state)"
PX=$(ctl state | jq -r '.player.position[0]' | cut -d. -f1)
PZ=$(ctl state | jq -r '.player.position[2]' | cut -d. -f1)
ctl command "fill $((PX-12)) 100 $((PZ-12)) $((PX+12)) 100 $((PZ+12)) minecraft:stone" >/dev/null
ctl tp "$PX.5" 101 "$((PZ+4)).5" >/dev/null
ctl wait 20 >/dev/null
echo "give scanner: $(ctl give rftoolsbuilder:scanner 1)"
ctl wait 6 >/dev/null
# The exact slice-18 anchor sequence, replies kept.
ctl tp "76.5" 101 "-61.5" >/dev/null
ctl wait 12 >/dev/null
echo "state after tp: $(ctl state | jq -c '.player.position')"
SCX=66; SCY=102; SCZ=-71
echo "fill air: $(ctl command "fill $((SCX-3)) $((SCY-2)) $((SCZ-3)) $((SCX+20)) $((SCY+5)) $((SCZ+6)) minecraft:air")"
echo "fill stone: $(ctl command "fill $((SCX-3)) $((SCY-2)) $((SCZ-3)) $((SCX+20)) $((SCY-2)) $((SCZ+6)) minecraft:stone")"
echo "setblock scanner: $(ctl setblock "$SCX" "$SCY" "$SCZ" rftoolsbuilder:scanner)"
ctl wait 5 >/dev/null
echo "block readback: $(ctl block "$SCX" "$SCY" "$SCZ")"
echo "setblock projector: $(ctl setblock "$((SCX+16))" "$SCY" "$SCZ" rftoolsbuilder:projector)"
ctl wait 5 >/dev/null
echo "projector readback: $(ctl block "$((SCX+16))" "$SCY" "$SCZ")"
ctl quit >/dev/null 2>&1 || true
echo "PROBE_DONE"

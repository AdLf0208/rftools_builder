#!/usr/bin/env bash
# Probe: launch the bundle game, place a Builder, run /rftoolsbuilder gui and
# print the raw chat + screen replies (slice-17 debug, not an assertion suite).
set -uo pipefail
CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
PORT=$CLONE/ports/rftoolsbuilder
CTL=${CTL:-$PORT/target/horizon-cargo/fast/horizon-ctl}
GAME=${GAME:?set GAME from bundle-game.sh env}
RES=${RES:?set RES from bundle-game.sh env}
SOCK=${SOCK:-/tmp/opencode/rftoolsbuilder-probe.sock}
SCRATCH=$(mktemp -d "${E2E_TMP:-/tmp/opencode}"/rftoolsbuilder-probe.XXXXXX)
export HORIZON_HOME=$SCRATCH/game HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data XDG_CONFIG_HOME=$SCRATCH/config HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")"; rm -f "$SOCK"
cd "$SCRATCH"
ctl() { "$CTL" --socket "$SOCK" "$@"; }
cleanup() { ctl quit >/dev/null 2>&1 || true; sleep 1; rm -rf "$SCRATCH"; echo "EXIT:$?"; }
trap cleanup EXIT
"$CTL" --socket "$SOCK" launch --game "$GAME" --world ProbeGui --seed 20261105 --creative --offscreen --wait --game-dir "$SCRATCH/game" --resources "$RES" >/dev/null
ctl wait-ready 180 >/dev/null
PX=$(ctl state | jq -r '.player.position[0]' | cut -d. -f1)
PZ=$(ctl state | jq -r '.player.position[2]' | cut -d. -f1)
ctl command "fill $((PX-12)) 100 $((PZ-12)) $((PX+12)) 100 $((PZ+12)) minecraft:stone" >/dev/null
ctl command "fill $((PX-12)) 101 $((PZ-12)) $((PX+12)) 118 $((PZ+12)) minecraft:air" >/dev/null
ctl tp "$PX.5" 101 "$((PZ+4)).5" >/dev/null
ctl wait 20 >/dev/null
BX=$PX; BY=102; BZ=$((PZ+1))
ctl setblock "$BX" $((BY-1)) "$BZ" minecraft:stone >/dev/null
ctl command "setblock $BX $BY $BZ rftoolsbuilder:builder" >/dev/null
ctl wait 10 >/dev/null
echo "block: $(ctl block $BX $BY $BZ)"
ctl tp "$BX.5" "$BY" "$((BZ+3)).5" >/dev/null
ctl wait 10 >/dev/null
echo "state before: $(ctl state | jq -c '{screen, pos: .player.position}')"
ctl chat "/rftoolsbuilder gui $BX $BY $BZ" >/dev/null
ctl wait 20 >/dev/null
echo "chat: $(ctl messages 20 | jq -c '.chat[]?')"
echo "actionbar: $(ctl messages 20 | jq -r '.actionbar // ""')"
echo "screen: $(ctl screen)"
echo "ui: $(ctl ui | head -c 600)"
echo "state after: $(ctl state | jq -c '{screen, pos: .player.position}')"
ctl screenshot "$SCRATCH/probe-gui.png" >/dev/null 2>&1 && echo "shot: $SCRATCH/probe-gui.png" || echo "shot failed"
cp "$SCRATCH/probe-gui.png" "$PORT/tmp/probe-gui.png" 2>/dev/null || true
exit 0

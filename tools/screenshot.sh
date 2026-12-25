#!/bin/bash
# Opens one screen of the debug build on a virtual display, clicks through it
# and saves screenshots. For checking the client on a Linux machine without a
# monitor. Needs: xvfb, xdotool, imagemagick, and `cargo build` first.
#
#   tools/screenshot.sh <screen> <output prefix> [step ...]
#
# Screens: loading welcome home computer friend online collection matches review
#          settings profile store crowns match victory defeat draw
# BC_SERVER=ws://127.0.0.1:7878 connects the game to a running server.
# Steps:   move X Y | click X Y | wait SECONDS | snap NAME
#          type TEXT | key NAME, for example Return, BackSpace or ctrl+a
#          wheel N turns the mouse wheel N notches down, or up if negative
#          hold NAME SECONDS keeps a key down
#          X and Y are design coordinates (1280x720, visible from y 36)
#
# Example, plays 1. e4 and waits for the answer:
#   tools/screenshot.sh match /tmp/shot click 393 555 click 393 399 wait 2
set -e
screen=$1 out=$2
shift 2
cd "$(dirname "$0")/.."
export LIBGL_ALWAYS_SOFTWARE=1 BC_SCREEN=$screen
# Start from the default settings and leave the real ones alone, unless told where.
export XDG_CONFIG_HOME=${XDG_CONFIG_HOME:-$(mktemp -d)}
xvfb-run -a -s "-screen 0 1280x684x24" bash -c '
out=$1; shift
target/debug/better-chess > "$out.log" 2>&1 & game=$!
for _ in $(seq 40); do
    xdotool search --name "Better Chess" windowmove 0 0 > /dev/null 2>&1 && break
    sleep .1
done
sleep 1
while [ $# -gt 0 ]; do
    case $1 in
        move) xdotool mousemove "$2" $(($3 - 36)); sleep .1; shift 3 ;;
        click)
            xdotool mousemove "$2" $(($3 - 36)); sleep .1
            xdotool mousedown 1; sleep .1; xdotool mouseup 1; sleep .1
            shift 3 ;;
        wheel)
            xdotool click --repeat "${2#-}" --delay 40 $(($2 < 0 ? 4 : 5)); sleep .2
            shift 2 ;;
        type) LC_ALL=C.UTF-8 xdotool type --delay 60 "$2"; sleep .2; shift 2 ;;
        key) xdotool key "$2"; sleep .1; shift 2 ;;
        hold) xdotool keydown "$2"; sleep "$3"; xdotool keyup "$2"; sleep .1; shift 3 ;;
        wait) sleep "$2"; shift 2 ;;
        snap) import -window root "$out-$2.png"; shift 2 ;;
        *) echo "unknown step: $1" >&2; break ;;
    esac
done
import -window root "$out.png"
kill $game
' _ "$out" "$@"

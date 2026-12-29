#!/bin/sh
# usage: program.sh CONTROL SERVER [server arguments]
# Runs the program, stops it when CONTROL/stop.png appears and starts it again
# when CONTROL/start.png appears. A script writes those two files.
set -eu
control=$1
shift
"$@" &
program=$!
trap 'kill "$program" 2>/dev/null || true; exit 0' INT TERM
while :; do
    if [ -e "$control/stop.png" ]; then
        kill "$program"
        wait "$program" || true
        rm "$control/stop.png"
    fi
    if [ -e "$control/start.png" ]; then
        rm "$control/start.png"
        "$@" &
        program=$!
    fi
    sleep 0.2
done

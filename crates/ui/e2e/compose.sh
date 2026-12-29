#!/bin/sh
# usage: compose.sh SCRIPT SETTINGS.json OUT.js
# Writes one file for browser_run_code_unsafe, which loads only files inside
# the project: session.js, then SCRIPT, with the settings it names in its head.
set -eu
here=$(dirname "$0")
{
    printf 'async (page) => {\nconst session = (\n'
    cat "$here/session.js"
    printf ');\nconst script = (\n'
    cat "$1"
    printf ');\nreturn (await session(page, %s)).run(script);\n}\n' "$(cat "$2")"
} >"$3"

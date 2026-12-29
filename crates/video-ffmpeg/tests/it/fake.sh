#!/bin/sh
step=frames
for word; do
    case $word in
        file:*) file=${word#file:} ;;
        -show_entries) step=probe ;;
    esac
done
printf '%s\n' "$@" >"$file.$step-args"
. "$file.$step"

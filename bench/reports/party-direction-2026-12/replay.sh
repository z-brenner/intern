#!/bin/bash
# usage: replay.sh BIN OUTDIR [extra flags...]
B=$1; O=$2; shift 2; mkdir -p $O
cd /tmp/w
declare -A REC=( [real1]=rec/9b-norepack-real1-42983156560/recording.json [real2]=rec/9b-norepack-real2-42983156560/recording.json [real3]=rec/a18-9b-real3-43302007759/recording.json [real4]=rec/a18-9b-real4-43302007759/recording.json [real5]=rec/a18-9b-real5-43302007759/recording.json [real6]=rec/a18-9b-real6-43302007759/recording.json [real7]=rec/a18-9b-real7-43302007759/recording.json [real8]=rec/a19-9b-real8-43666145989/recording.json [real9]=/mnt/project-files/heldout9/run1/recording.json [real10]=/mnt/project-files/heldout10/run1/recording.json [real11]=rec/r11/merged.json [real12]=rec/r12/merged.json )
for s in "${!REC[@]}"; do
  $B run --corpus empty --gold gold/$s.json --replay ${REC[$s]} --allow-stale --review-level strict --min-token-confidence 0.7 "$@" --output $O/$s.json --markdown $O/$s.md >$O/$s.log 2>&1 &
done; wait

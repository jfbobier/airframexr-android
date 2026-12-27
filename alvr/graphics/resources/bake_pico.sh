#!/usr/bin/env bash
# Keep the Quest brand and icon rows byte-identical. Only the 276 illustration rows change.
set -euo pipefail
cd "$(dirname "$0")"
{
    head -c $((420*90*4)) quest_lobby.rgba
    rsvg-convert pico_visor.svg | ffmpeg -loglevel error -i pipe:0 -f rawvideo -pix_fmt rgba pipe:1
    tail -c $((420*48*4)) quest_lobby.rgba
} >pico_lobby.rgba
test "$(stat -c %s pico_lobby.rgba)" = "$((420*414*4))"

set -euo pipefail
cd "$(dirname "$0")"
export RUSTC_WRAPPER='' CARGO_TARGET_DIR="$PWD/../target"
work="$PWD/build/native"
mkdir -p "$work"
plates="$PWD/build/altitude/build/keynote"
python=python3
if [[ -x .venv/bin/python ]]; then python=.venv/bin/python; fi
if [[ ! -f "${ROUGE_PLATES:-$plates}/pull-68.png" && -z "${ROUGE_PLATES:-}" ]]; then
    blender=${BLENDER:-$(command -v blender || echo /Applications/Blender.app/Contents/MacOS/Blender)}
    "$blender" --background --factory-startup --python-exit-code 1 -P keynote/studio.py
fi
if [[ ! -f "${ROUGE_PLATES:-$plates}/ridge.png" && -z "${ROUGE_PLATES:-}" ]]; then
    if ! "$python" -c 'import numpy, PIL, scipy' 2>/dev/null; then
        uv venv --allow-existing --python 3.12 .venv
        grep -E '^(numpy|pillow|scipy)==' requirements.txt | uv pip install -r -
        python=.venv/bin/python
    fi
    "$python" -m keynote.landscape
fi
cargo build --manifest-path demo/Cargo.toml -p keynote
bin="$CARGO_TARGET_DIR/debug/keynote"
case ${1:-play} in
    play) if [[ $# -gt 0 ]]; then shift; fi; exec "$bin" play "$@" ;;
    scrub) exec "$bin" "$@" ;;
    still) shift; cd "$work"; exec "$bin" still "$@" ;;
    export) ;;
    *) echo 'Usage: bash film/native.sh [play [FRAME] | scrub [FRAME] | still FRAME ... | export]' >&2; exit 2 ;;
esac
"$python" -m keynote.lock
title=$("$python" -c 'from keynote.native import TITLE; print(TITLE)')
credits=$("$python" -c 'from keynote.native import COMMENT; print(COMMENT)')
frames=$("$python" -c 'from keynote.native import DURATION; print(round(DURATION * 60))')
"$bin" render 0 "$frames" | ffmpeg -v error -y -f rawvideo -pix_fmt rgba -s 3840x2160 -r 60 -i - -i keynote/contour.m4a \
    -vf 'scale=out_color_matrix=bt709:out_range=tv,format=yuv420p' -colorspace bt709 -color_primaries bt709 -color_trc bt709 \
    -c:v libx264 -preset veryfast -crf 14 -g 120 -c:a copy -metadata title="$title" -metadata comment="$credits" \
    -movflags +faststart "$work/master.mp4"
test "$(ffprobe -v error -select_streams v -show_entries stream=nb_frames -of csv=p=0 "$work/master.mp4")" = "$frames"
mv "$work/master.mp4" 'Rouge - Native.mp4'
(cd "$work" && "$bin" still "$frames")
ffmpeg -v error -y -i "$work/$frames.png" -frames:v 1 -q:v 2 "$work/cover.jpg"
"$python" -m keynote.native

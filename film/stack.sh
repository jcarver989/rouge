set -eu
cd "$(dirname "$0")"
blender=${BLENDER:-blender}
if ! command -v "$blender" >/dev/null && [ -x /Applications/Blender.app/Contents/MacOS/Blender ]; then
    blender=/Applications/Blender.app/Contents/MacOS/Blender
fi
"$blender" -b --factory-startup --python-exit-code 1 -P stack.py -- 1440 16 "$@"

set -eu
export RUSTC_WRAPPER='' CARGO_TARGET_DIR="$PWD/../target" ROUGE_SHOTS="$PWD/build" ROUGE_SCRIPT=-
cargo build --manifest-path demo/Cargo.toml --bins --examples

app="$CARGO_TARGET_DIR/debug/ampere-studio"
if "$app" --original > build/before.log 2>&1 <<'STEPS'
click line-14
click solo
idle
shot lost
expect text selection "Preset 14"
STEPS
then exit 1; fi
grep 'FAILED: expected selection to read "Preset 14", but it reads "No preset"' build/before.log

"$app" > build/after.log <<'STEPS'
shot ampere
rect solo
rect files
rect boost
rect line-14
click line-14
shot select
shot line14 line-14
click boost
film drive 46 0.75
idle
shot boosted
click solo
film press 32 0.516667
idle
expect text selection "Preset 14"
shot fixed
click files
film menu 32 0.516667
idle
shot opened
click jump
idle
shot far
outline --within archive
press Escape
idle
STEPS

for i in $(seq 0 36); do
    printf 'size %d %d\nshot resize_%d\n' "$((1440 - i * 1028 / 36))" "$((848 - i))" "$i"
done >build/resize.steps
{
    printf 'click line-14\nclick solo\nidle\n'
    cat build/resize.steps
    cat <<'STEPS'
input touch
shot phone
tap files
film hand 40 0.65
idle
shot sheet
STEPS
} | "$app" >build/mobile.log

"$CARGO_TARGET_DIR/debug/examples/shore" > build/shore.log <<'STEPS'
shot shore
click lens
work
film slide 37 0.6
work
film slide2 61 1.0
idle
shot lens
click lens
idle
click flow
film current 91 1.5
film current2 91 1.5
film current3 91 1.5
STEPS
grep -A1 '^[0-9]*\. work$' build/shore.log | grep -E 'none|layouts 0, paints 0'

"$CARGO_TARGET_DIR/debug/examples/shore" lumina > build/lumina.log <<'STEPS'
idle
shot lumina
STEPS

"$CARGO_TARGET_DIR/debug/examples/collab_studio" > build/collab.log <<'STEPS'
idle
shot collab
STEPS

"$CARGO_TARGET_DIR/debug/examples/axes" > build/axes.log <<'STEPS'
idle
shot axes_workbench
STEPS

.venv/bin/python sequences.py

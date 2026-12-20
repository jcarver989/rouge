# rouge-cli

The `rouge` command-line tool for inspecting, driving, and recording running [Rouge](https://docs.rs/rouge) apps on macOS and Linux.

## Install

```sh
cargo install rouge-cli
```

Enable the `devtools` feature in your Rouge app (`cargo add rouge --features devtools`) and run a debug build (`ROUGE_DEVTOOLS=0` disables it in debug; release builds require `ROUGE_DEVTOOLS=1`).

## Commands (`rouge ui`)

```sh
rouge ui ls                                          # list running apps and windows
rouge ui do 'outline --interactive'                  # inspect controls
rouge ui do 'click time; expect text clock "7:30 AM"' # drive and assert
rouge ui history                                     # last 20 turns (or `history --since 41`)
rouge ui pick                                        # click an element to print its outline
rouge ui wait                                        # wait for a human to act and pause
rouge ui watch                                       # stream turns live
rouge ui repl                                        # interactive step prompt
rouge ui export --since 38 > steps.txt               # export a session to ROUGE_SCRIPT
```

Global flags on `rouge ui`:

- `--app <name>` (or `ROUGE_APP`) — target app by name or `<name>-<pid>`.
- `--window <id>` — target window ID reported by `rouge ui ls`.
- `--json` — print each reply as one line of JSON.
- `--work` — include layout/paint work counters for each turn.

Useful `do` flags:
- `--at <seq>` — abort if anything changed since turn `<seq>`.
- `--as-user` — inject steps as user turns without waiting for idle between steps.

See the [Rouge Testing and inspection guide](https://docs.rs/rouge/latest/rouge/guide/testing/) for the full step vocabulary.

# rouge-inspect

The wire vocabulary, turn journal types, and Unix domain socket client for inspecting and driving running [Rouge](https://docs.rs/rouge) apps.

Most developers interact with this protocol through the [`rouge-cli`](https://crates.io/crates/rouge-cli) (`rouge ui`) binary and `rouge`'s `devtools` feature. Depend on `rouge-inspect` directly when building custom tooling, IDE integrations, or agent harnesses.

## Core API

| Type / Function | Role |
|---|---|
| `endpoints()` / `Endpoint` | *(Unix)* Discover running Rouge apps listening in `socket_dir()` (`$XDG_RUNTIME_DIR/rouge` or `<temp>/rouge-$USER`). `Endpoint::pick(app)` selects one app or returns `ClientError::Ambiguous`. |
| `Client` | *(Unix)* `Client::connect(&endpoint)` and `.call(window, Command) -> Result<Reply, ClientError>`. |
| `Request` / `Command` / `Reply` | JSON-line RPC messages: `Command::{Do, Turns, Wait, Pick, Windows}`. |
| `Turn`, `Entry`, `Actor` | Numbered interaction turns attributed to `Actor::{User, Agent, App}` with step text, output, diff, work summary, shots, and errors. |
| `hex(u64)` | Formats a 64-bit image/transcript digest as 16 lowercase hex digits. |

See the [Rouge Testing and inspection guide](https://docs.rs/rouge/latest/rouge/guide/testing/) for the step language and `devtools` setup.

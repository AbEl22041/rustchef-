# Technical Report — rustchef

## Architecture

```
src/
  lib.rs                 pub mod cli; pub mod error; pub mod operations;
  main.rs                thin binary: parses Cli, dispatches, prints result
  cli.rs                 Cli (clap::Parser) + Commands (clap::Subcommand)
  error.rs               RustchefError (thiserror)
  operations/
    mod.rs               pub mod {encoding,hashing,crypto,extraction,analysis}
    encoding.rs           base64, hex, url, rot13
    hashing.rs            hash (md5/sha1/sha256/sha512)
    crypto.rs             xor, caesar (stub)
    extraction.rs         extract-ip, extract-email, extract-url, regex (stub)
    analysis.rs           stats, entropy, frequency (stub), detect (stub)
tests/
  cli.rs                 assert_cmd + predicates integration tests
```

The crate is both a library and a binary (`src/lib.rs` + `src/main.rs` with a
matching `[[bin]]` in `Cargo.toml`), rather than binary-only. This is what
lets each operation's doc comment include a runnable `# use rustchef::...`
example — binary-only crates can't have doctests, since there's no external
crate path for the example to `use`. `main.rs` is consequently just a thin
wrapper: parse args, resolve input, dispatch, print.

### Subcommand dispatch

Each operation is a variant of `Commands` (`cli.rs`), either unit (`Rot13`,
`Stats`, `Entropy`, …) or wrapping a per-operation `Args` struct defined in
its own `operations/*.rs` file (`Base64(encoding::Base64Args)`,
`Hash(hashing::HashArgs)`, `Xor(crypto::XorArgs)`, …). `main.rs::run` matches
on `&cli.command` and calls straight into the matching `operations::*`
function, all of which share the signature
`fn(..., input: &[u8]) -> Result<String, RustchefError>`. The result is
printed with `println!` unless it's empty (extraction with no matches),
in which case nothing is printed and the process still exits 0.

### Input resolution

`main.rs::read_input` resolves input with fixed precedence: positional
argument → `--file <PATH>` → stdin. Both `input` and `file` live on the
top-level `Cli` struct rather than per-subcommand, and `--file` is marked
`global = true` so it can also be passed after the subcommand name. If none
of the three sources yield any bytes, `read_input` returns
`RustchefError::NoInput` rather than silently proceeding on empty data.

### Shared error type

`RustchefError` (`error.rs`, via `thiserror`) has four variants:

- `Io` (`#[from] std::io::Error`) — file/stdin read failures
- `NoInput` — none of positional/`--file`/stdin provided data
- `NotImplemented(&'static str)` — stub operations (`caesar`, `regex`,
  `frequency`, `detect`)
- `InvalidInput { operation: &'static str, message: String }` — malformed
  operation input (bad base64/hex, non-UTF-8 decode result, empty XOR key,
  etc.), used consistently across every module

`main.rs` catches any `Err` at the top, prints `error: {err}` to stderr, and
exits 1. No operation panics on bad input; everything routes through this
enum.

## Implemented features (18 operations)

**Encoding (7)** — `base64` encode/decode, `hex` encode/decode, `url`
encode/decode, `rot13` (self-inverse).

**Hashing (4)** — `hash --algo {md5,sha1,sha256,sha512}`.

**Crypto (2)** — `xor` encode/decode (repeating-key XOR, cycled over input).

**Extraction (3)** — `extract-ip` (IPv4, octet-range validated),
`extract-email`, `extract-url` (http/https), all deduplicated in
first-seen order.

**Analysis (2)** — `stats` (chars/words/lines/bytes), `entropy` (Shannon
entropy, bits/byte).

Four additional subcommands (`caesar`, `regex`, `frequency`, `detect`) are
wired into the CLI and appear in `--help`, but their operation functions are
stubs returning `RustchefError::NotImplemented` — scaffolding for future
work, not counted among the 18.

## Design choices

**clap subcommands, one per operation.** CyberChef's model is "pick an
operation, configure it, run it" — a flat subcommand per operation (rather
than, say, a single `--op base64` flag) maps directly onto that and gets
auto-generated `--help` per operation for free, including argument
validation (e.g. `--algo` rejects anything outside `{md5,sha1,sha256,sha512}`
before the operation ever runs).

**thiserror for the error type.** A hand-written `enum` with `#[error(...)]`
messages gives every operation a single `Result<String, RustchefError>`
return type and a consistent, readable error surface, without hand-writing
`Display`/`Error` impls or reaching for a boxed dynamic error (which would
lose the ability to `match` on variants, as the integration tests and
`InvalidInput { operation, .. }` unit-test assertions do).

**One file per category.** `operations/{encoding,hashing,crypto,extraction,
analysis}.rs` mirrors CyberChef's own operation categories, keeps each file
focused on one concern, and means adding a new operation to an existing
category never touches unrelated files.

**Direction/algorithm flags instead of one subcommand per variant.** `hash`
takes `--algo` rather than shipping as four separate `md5`/`sha1`/`sha256`/
`sha512` subcommands, and `xor`/encoding operations take `--decode` rather
than separate `*-encode`/`*-decode` subcommands. This was a deliberate,
explicit requirement (rather than e.g. `base64-encode`/`base64-decode`
subcommands): it keeps the subcommand list short and mirrors how CyberChef
itself treats direction and algorithm as configuration of one operation, not
distinct operations.

## Dependencies

| Crate | Version | Purpose |
|-------|---------|---------|
| `clap` (derive, no `color`) | 4 | CLI parsing: `Cli`/`Commands`/per-op `Args` structs, `--help`/`--version` generation |
| `thiserror` | 2 | Derives `Display`/`Error` for `RustchefError` |
| `base64` | 0.22 | `base64` operation |
| `hex` | 0.4 | `hex` operation, and hex encode/decode inside `hash`/`xor` |
| `urlencoding` | 2 | `url` operation (percent-encoding) |
| `md-5` | 0.10 | MD5 in `hash` |
| `sha1` | 0.10 | SHA-1 in `hash` |
| `sha2` | 0.10 | SHA-256/SHA-512 in `hash` (also supplies the shared `Digest` trait used by `md-5`/`sha1`) |
| `regex` | 1 | `extract-ip`/`extract-email`/`extract-url` patterns |
| `assert_cmd` *(dev)* | 2 | Integration tests: run the compiled binary, assert on exit code/stdout/stderr |
| `predicates` *(dev)* | 3 | Composable assertions (`contains`, `is_empty`, …) for `assert_cmd` |

`std::sync::LazyLock` (stable since Rust 1.80) compiles each extraction
regex exactly once, without adding `once_cell` as a dependency.

## Limitations

- IPv4 only (no IPv6) for `extract-ip`.
- `extract-url` only matches `http://`/`https://` schemes.
- Decode-style operations require UTF-8 output (`base64 --decode`, `hex
  --decode`, `url --decode`, `xor --decode`, `rot13`); encode-style and
  hashing operations accept arbitrary bytes.
- Email/URL patterns are practical approximations, not full RFC 5322 / RFC
  3986 parsers.
- MD5 and SHA-1 are cryptographically broken and included only for
  CTF/forensics/legacy-hash-identification use cases.
- `entropy` is a byte-level (not character- or encoding-aware) Shannon
  entropy calculation over 256 possible byte values.
- `stats`' word count uses `str::split_whitespace`, which is ASCII/Unicode
  whitespace-based, not locale- or language-aware.
- `caesar`, `regex`, `frequency`, and `detect` are unimplemented stubs.

## Testing strategy

44 tests total, all passing; `cargo clippy --all-targets` is warning-free.

- **Unit tests (26)** — `#[cfg(test)] mod tests` inside each
  `operations/*.rs` file, next to the code they test. Each implemented
  operation has at least one known input/output vector (e.g. `"hello"` →
  base64 `"aGVsbG8="`, SHA-256 of `"hello"` cross-checked against `openssl
  dgst`, ROT13 self-inverse, XOR round-trip, IP/email/URL extraction against
  a shared multi-line sample), plus explicit error-path tests (invalid
  base64, odd-length hex, empty XOR key, non-UTF-8 decode result).
- **Doctests (14)** — the `# Examples` sections in each function's doc
  comment are real, compiled, and run via `cargo test --doc`, made possible
  by the crate also being a library (see Architecture above). These double
  as user-facing documentation and as tests — they can't silently drift out
  of date.
- **Integration tests (4)**, `tests/cli.rs`, using `assert_cmd` +
  `predicates` to drive the actual compiled binary as a subprocess: piped
  stdin produces the expected output, `--file` against a temp file (created
  and cleaned up via a `Drop` guard, since `tempfile` wasn't added as a
  dependency) produces the expected output, malformed input exits 1 with an
  `error:`-prefixed stderr message and empty stdout, and `--help` lists the
  operation subcommands.

All example commands and outputs in this report and in `README.md`/
`samples/examples.md` were captured by actually running the built binary
(and, for a subset, the Docker image) — not hand-derived — and re-verified
by a script that diffs documented output against live output.

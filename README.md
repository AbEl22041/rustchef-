# rustchef

A [CyberChef](https://gchq.github.io/CyberChef/)-inspired command-line tool
for data transformation, encoding/decoding, hashing, extraction, and
analysis — written in Rust. Every operation is its own subcommand; input
comes from a positional argument, a `--file`, or piped stdin; output goes to
stdout.

## Installation

### Build from source

Requires a Rust toolchain (edition 2024, e.g. via [rustup](https://rustup.rs)).

```sh
cargo build --release
./target/release/rustchef --help
```

### Docker

```sh
docker build -t rustchef .

# piped stdin
printf '%s' 'hello' | docker run --rm -i rustchef base64

# --file, with the samples/ directory mounted read-only
docker run --rm -v "$PWD/samples:/samples:ro" rustchef --file /samples/log.txt extract-ip
```

The image is a multi-stage build (`rust:slim` to compile, `debian:bookworm-slim`
to run) so the shipped image only contains the compiled binary, not the Rust
toolchain.

## Usage

```
rustchef [OPTIONS] [INPUT] <COMMAND>
```

Every command below was run against the files in [`samples/`](samples/) and
the output shown is exactly what the tool prints — see
[`samples/examples.md`](samples/examples.md) for the same reference in one
place alongside the sample files themselves.

### Encoding

| # | Operation | Command | Output |
|---|-----------|---------|--------|
| 1 | Base64 encode | `printf '%s' 'hello' \| rustchef base64` | `aGVsbG8=` |
| 2 | Base64 decode | `rustchef --file samples/encoded.txt base64 --decode` | `The secret message is: rustchef rocks!` |
| 3 | Hex encode | `printf '%s' 'hi' \| rustchef hex` | `6869` |
| 4 | Hex decode | `printf '%s' '6869' \| rustchef hex --decode` | `hi` |
| 5 | URL encode | `printf '%s' 'a b/c?d=e' \| rustchef url` | `a%20b%2Fc%3Fd%3De` |
| 6 | URL decode | `printf '%s' 'a%20b%2Fc%3Fd%3De' \| rustchef url --decode` | `a b/c?d=e` |
| 7 | ROT13 | `printf '%s' 'Hello, World!' \| rustchef rot13` | `Uryyb, Jbeyq!` |

### Hashing

All four go through one `hash` subcommand with `--algo {md5,sha1,sha256,sha512}`.

| # | Operation | Command | Output |
|---|-----------|---------|--------|
| 8 | MD5 | `printf '%s' 'hello' \| rustchef hash --algo md5` | `5d41402abc4b2a76b9719d911017c592` |
| 9 | SHA-1 | `printf '%s' 'hello' \| rustchef hash --algo sha1` | `aaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d` |
| 10 | SHA-256 | `printf '%s' 'hello' \| rustchef hash --algo sha256` | `2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824` |
| 11 | SHA-512 | `printf '%s' 'hello' \| rustchef hash --algo sha512` | `9b71d224bd62f3785d96d46ad3ea3d73319bfbc2890caadae2dff72519673ca72323c3d99ba5c11d7c7acc6e14b8c5da0c4663475c2e5c3adef46f73bcdec043` |

### Crypto

XOR goes through one `xor` subcommand; `--decode` flips direction.

| # | Operation | Command | Output |
|---|-----------|---------|--------|
| 12 | XOR encode | `printf '%s' 'hello' \| rustchef xor --key key` | `030015070a` |
| 13 | XOR decode | `printf '%s' '030015070a' \| rustchef xor --key key --decode` | `hello` |

### Extraction

Run against [`samples/log.txt`](samples/log.txt), which repeats several IPs,
emails, and URLs across log lines — output is deduplicated, first-seen order.

| # | Operation | Command | Output |
|---|-----------|---------|--------|
| 14 | Extract IPv4 addresses | `rustchef --file samples/log.txt extract-ip` | `10.0.0.5`, `192.168.1.1`, `203.0.113.7` (one per line) |
| 15 | Extract emails | `rustchef --file samples/log.txt extract-email` | `alice@example.com`, `bob@example.com`, `carol@example.org`, `dave@example.net` |
| 16 | Extract URLs | `rustchef --file samples/log.txt extract-url` | `https://example.com/reports/q1.pdf`, `http://api.internal.local/health`, `https://example.com/admin/audit?id=42` |

If nothing matches, these print nothing and exit `0` — it's not an error.

### Analysis

Run against [`samples/plain.txt`](samples/plain.txt).

| # | Operation | Command | Output |
|---|-----------|---------|--------|
| 17 | Stats | `rustchef --file samples/plain.txt stats` | `Characters: 124`, `Words: 23`, `Lines: 3`, `Bytes: 124` |
| 18 | Entropy | `rustchef --file samples/plain.txt entropy` | `4.6421` |

### Not yet implemented

`caesar`, `regex`, `frequency`, and `detect` are scaffolded as subcommands
(they appear in `--help`) but currently return exit code 1 with
`operation '<name>' is not implemented yet` — they are not counted among the
18 above.

## Input methods

Every subcommand accepts input the same way, resolved in this order:

1. **Positional argument** — `rustchef "hello" base64`
2. **`--file <PATH>`** — `rustchef --file samples/plain.txt stats`
3. **Piped stdin** (used if neither of the above is given) —
   `printf '%s' 'hello' | rustchef base64`

If none of the three provide any bytes (e.g. stdin is empty and not piped),
the tool exits with an error rather than silently doing nothing.

## Limitations

- **IPv4 only.** `extract-ip` matches dotted-quad IPv4 addresses (validating
  each octet is 0–255); it does not match IPv6.
- **http/https only.** `extract-url` only matches URLs starting with `http://`
  or `https://`; other schemes (`ftp://`, `ws://`, etc.) are ignored.
- **UTF-8 assumptions.** Decode-style operations (`base64 --decode`,
  `hex --decode`, `url --decode`, `xor --decode`, `rot13`, `stats`, and the
  extraction commands) require the resulting/input text to be valid UTF-8,
  and return a clear error if it isn't. Encode-style operations
  (`base64`, `hex`, `url`, `xor`, hashing) work on arbitrary bytes.
- **MD5 and SHA-1 are cryptographically broken.** They're included because
  they're still ubiquitous in CTFs, forensics, and legacy-hash
  identification — never use them where collision resistance matters.
- **Practical, not exhaustive, patterns.** The email and URL regexes are
  common practical patterns, not full RFC 5322 / RFC 3986 parsers; they can
  reject or accept unusual edge cases a formal parser would handle
  differently.
- **Plain-text help.** `--help` output has no ANSI color: clap's `color`
  feature (and its `anstream`/`windows-sys` dependency chain) is disabled,
  because the Windows GNU toolchain used during development couldn't link it
  (missing mingw `dlltool`/binutils). Purely cosmetic — no functional impact.

## License

MIT — see [`LICENSE`](LICENSE).

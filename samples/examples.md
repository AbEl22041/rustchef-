# rustchef examples

All 18 currently implemented operations, with the exact command and its
actual output. Commands assume you're running from the project root, either
via the local build (`./target/release/rustchef`) or the Docker image:

```sh
docker build -t rustchef .
docker run --rm -i rustchef <args...>          # for piped stdin
docker run --rm -v "$PWD/samples:/samples" rustchef --file /samples/<file> <args...>
```

The commands below use `rustchef` as shorthand for whichever of those you're
running. Sample files referenced here live in this `samples/` directory:

- [`log.txt`](log.txt) — log lines mixing IPv4 addresses, emails, and URLs
- [`encoded.txt`](encoded.txt) — a base64-encoded string
- [`plain.txt`](plain.txt) — plain text for `stats`/`entropy`

## Encoding (7)

### 1. Base64 encode

```sh
printf '%s' 'hello' | rustchef base64
```

```
aGVsbG8=
```

### 2. Base64 decode

```sh
rustchef --file samples/encoded.txt base64 --decode
```

```
The secret message is: rustchef rocks!
```

### 3. Hex encode

```sh
printf '%s' 'hi' | rustchef hex
```

```
6869
```

### 4. Hex decode

```sh
printf '%s' '6869' | rustchef hex --decode
```

```
hi
```

### 5. URL encode

```sh
printf '%s' 'a b/c?d=e' | rustchef url
```

```
a%20b%2Fc%3Fd%3De
```

### 6. URL decode

```sh
printf '%s' 'a%20b%2Fc%3Fd%3De' | rustchef url --decode
```

```
a b/c?d=e
```

### 7. ROT13

```sh
printf '%s' 'Hello, World!' | rustchef rot13
```

```
Uryyb, Jbeyq!
```

## Hashing (4)

All computed via the single `hash` subcommand with `--algo`.

### 8. MD5

```sh
printf '%s' 'hello' | rustchef hash --algo md5
```

```
5d41402abc4b2a76b9719d911017c592
```

### 9. SHA-1

```sh
printf '%s' 'hello' | rustchef hash --algo sha1
```

```
aaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d
```

### 10. SHA-256

```sh
printf '%s' 'hello' | rustchef hash --algo sha256
```

```
2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824
```

### 11. SHA-512

```sh
printf '%s' 'hello' | rustchef hash --algo sha512
```

```
9b71d224bd62f3785d96d46ad3ea3d73319bfbc2890caadae2dff72519673ca72323c3d99ba5c11d7c7acc6e14b8c5da0c4663475c2e5c3adef46f73bcdec043
```

## Crypto (2)

### 12. XOR encode

```sh
printf '%s' 'hello' | rustchef xor --key key
```

```
030015070a
```

### 13. XOR decode

```sh
printf '%s' '030015070a' | rustchef xor --key key --decode
```

```
hello
```

## Extraction (3)

Run against [`log.txt`](log.txt), which contains repeated IPs, emails, and
URLs across several log lines — output is deduplicated in first-seen order.

### 14. Extract IPv4 addresses

```sh
rustchef --file samples/log.txt extract-ip
```

```
10.0.0.5
192.168.1.1
203.0.113.7
```

### 15. Extract email addresses

```sh
rustchef --file samples/log.txt extract-email
```

```
alice@example.com
bob@example.com
carol@example.org
dave@example.net
```

### 16. Extract URLs

```sh
rustchef --file samples/log.txt extract-url
```

```
https://example.com/reports/q1.pdf
http://api.internal.local/health
https://example.com/admin/audit?id=42
```

## Analysis (2)

Run against [`plain.txt`](plain.txt).

### 17. Stats

```sh
rustchef --file samples/plain.txt stats
```

```
Characters: 124
Words: 23
Lines: 3
Bytes: 124
```

### 18. Entropy

```sh
rustchef --file samples/plain.txt entropy
```

```
4.6421
```

## Not yet implemented

`caesar`, `regex`, `frequency`, and `detect` are wired up as subcommands but
not yet implemented — running them returns exit code 1 with an
`operation '<name>' is not implemented yet` error, not a shown output.

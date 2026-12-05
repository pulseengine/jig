# jig on relay

jig 0.1.9 (the signed release binary, verified as in the README quick start) run on a fresh `git clone --depth 1` of [pulseengine/relay](https://github.com/pulseengine/relay) at [`946a650412d5`](https://github.com/pulseengine/relay/commit/946a650412d525cb50fe1dddf7ce123ff62c9f31), on 2026-12-05. Output as printed, unedited.

## `jig pins .`

Exit 0.

```text
pins: 22 files, 121 uses checked, 0 violations
```

## `jig lockfiles .`

Exit 0.

```text
lockfiles: 25 workspace(s), 0 lock-free by census, 0 violation(s)
```

## `jig caller --workflow .github/workflows/ci.yml`

Exit 0.

```text
caller: green
```

## `jig names . --patterns .github/private-name-shapes.txt`

relay's own tracked shapes file.

Exit 0.

```text
names: 1386 file(s) scanned, 3 binary, 0 allowed, 0 finding(s) for 7 pattern(s)
```

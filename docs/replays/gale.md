# jig on gale

jig 0.1.9 (the signed release binary, verified as in the README quick start) run on a fresh `git clone --depth 1` of [pulseengine/gale](https://github.com/pulseengine/gale) at [`538b06114da9`](https://github.com/pulseengine/gale/commit/538b06114da9b3c09ef69fa4d5c74c65de9d2f59), on 2026-12-05. Output as printed, unedited.

## `jig pins .`

Exit 1.

```text
.github/actions/setup-renode/action.yml:51: pip install without --require-hashes (runs.steps[0])
.github/workflows/coverage.yml:180: pip install without --require-hashes (jobs.zephyr-coverage.steps[2])
.github/workflows/coverage.yml:366: pip install without --require-hashes (jobs.zephyr-coverage-gale.steps[2])
.github/workflows/engine-bench-renode-flight.yml:105: pip install without --require-hashes (jobs.long-run-flight.steps[2])
.github/workflows/engine-bench-renode-flight.yml:165: uses: local './gale/.github/actions/setup-renode' names no file this scan read (missing, symlinked, or in a skipped directory), so it was not checked (jobs.long-run-flight.steps[6])
.github/workflows/engine-bench-renode-lto.yml:153: pip install without --require-hashes (jobs.long-run-lto.steps[3])
.github/workflows/engine-bench-renode-lto.yml:256: uses: local './gale/.github/actions/setup-renode' names no file this scan read (missing, symlinked, or in a skipped directory), so it was not checked (jobs.long-run-lto.steps[8])
.github/workflows/engine-bench-renode-synth.yml:174: pip install without --require-hashes (jobs.long-run-synth.steps[5])
.github/workflows/engine-bench-renode-synth.yml:261: pip install without --require-hashes (jobs.long-run-synth.steps[9])
.github/workflows/engine-bench-renode-synth.yml:212: uses: local './gale/.github/actions/setup-renode' names no file this scan read (missing, symlinked, or in a skipped directory), so it was not checked (jobs.long-run-synth.steps[7])
.github/workflows/engine-bench-renode.yml:110: pip install without --require-hashes (jobs.long-run.steps[2])
.github/workflows/engine-bench-renode.yml:168: uses: local './gale/.github/actions/setup-renode' names no file this scan read (missing, symlinked, or in a skipped directory), so it was not checked (jobs.long-run.steps[6])
.github/workflows/engine-bench-smoke.yml:111: pip install without --require-hashes (jobs.smoke.steps[2])
.github/workflows/llvm-lto.yml:215: pip install without --require-hashes (jobs.llvm-lto-build.steps[3])
.github/workflows/llvm-lto.yml:584: pip install without --require-hashes (jobs.llvm-lto-test.steps[4])
.github/workflows/nightly.yml:231: pip install without --require-hashes (jobs.zephyr-qemu-matrix.steps[2])
.github/workflows/release-wasm.yml:72: pip install without --require-hashes (jobs.build-wasm-dist.steps[3])
.github/workflows/renode-tests.yml:120: pip install without --require-hashes (jobs.renode-test.steps[2])
.github/workflows/renode-tests.yml:164: uses: local './gale/.github/actions/setup-renode' names no file this scan read (missing, symlinked, or in a skipped directory), so it was not checked (jobs.renode-test.steps[4])
.github/workflows/zephyr-tests.yml:267: pip install without --require-hashes (jobs.zephyr-test.steps[2])
.github/workflows/zephyr-tests.yml:406: pip install without --require-hashes (jobs.zephyr-mpu-test.steps[2])
.github/workflows/zephyr-tests.yml:565: pip install without --require-hashes (jobs.zephyr-smp-test.steps[2])
.github/workflows/zephyr-tests.yml:680: pip install without --require-hashes (jobs.size-comparison.steps[2])
pins: 35 files, 221 uses checked, 23 violations
```

## `jig lockfiles .`

Exit 1.

```text
benches/engine_control/wasm-component/Cargo.lock: no committed Cargo.lock for the workspace benches/engine_control/wasm-component/Cargo.toml
crates/gale-app-demo/Cargo.lock: no committed Cargo.lock for the workspace crates/gale-app-demo/Cargo.toml
crates/gale-kiln/Cargo.lock: no committed Cargo.lock for the workspace crates/gale-kiln/Cargo.toml
docs/research/sem-full-rust-poc/Cargo.lock: no committed Cargo.lock for the workspace docs/research/sem-full-rust-poc/Cargo.toml
ports/arch/armv7m/Cargo.lock: no committed Cargo.lock for the workspace ports/arch/armv7m/Cargo.toml
ports/arch/armv7m/mpu/Cargo.lock: no committed Cargo.lock for the workspace ports/arch/armv7m/mpu/Cargo.toml
ports/host/baremetal/Cargo.lock: no committed Cargo.lock for the workspace ports/host/baremetal/Cargo.toml
lockfiles: 55 workspace(s), 0 lock-free by census, 7 violation(s)
```

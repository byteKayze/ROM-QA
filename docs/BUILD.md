# Build

Standard Rust 1.85.1+ and Cargo:

```sh
cargo test --locked --offline
cargo build --release --locked --offline
```

The project has no dependency crates. Native Windows and macOS builds use the same Cargo commands with the corresponding Rust toolchain. A GitHub Actions workflow is supplied for all three runners; its actual remote execution is not being claimed.

For a Linux-hosted Windows GNU x64 cross-build using official Rust standalone rustc, host and target rust-std, and rust-mingw components:

```sh
rustc --target x86_64-pc-windows-gnu --edition=2021 -D warnings \
  -C opt-level=s -C lto -C codegen-units=1 -C strip=symbols \
  -C linker-flavor=ld.lld \
  -C linker="$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin/rust-lld" \
  -C link-self-contained=yes src/main.rs -o romqa-windows-x64.exe
```

The packaged Windows binary is cross-compiled; verify on a native Windows machine before claiming real device compatibility.

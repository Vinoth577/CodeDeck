# ffig — generated flutter_rust_bridge bindings

Bindings for the Rust runtime live in this standalone Dart package. Do not edit
generated files by hand. The generated API is not yet connected to `ui/`.

## Version and generation

Rust, Dart, and the generator are pinned to flutter_rust_bridge **2.13.0**.
Install the generator with:

```sh
cargo install --version 2.13.0 --locked flutter_rust_bridge_codegen
cargo install --version 1.0.130 --locked cargo-expand
```

Then regenerate with:

```sh
tools/generate_bridge.sh
```

Verify checked-in generated files without dirtying the tree:

```sh
tools/ci.sh ffig-freshness
```

Run `dart pub get` and `dart analyze` from this directory to verify the
generated Dart package. Rust source is in `../crates/runtime/`; generation
configuration is in the repository-root `flutter_rust_bridge.yaml`.

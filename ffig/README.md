# ffig — generated flutter_rust_bridge bindings

Bindings for the Rust runtime live in this Dart package, consumed by `ui/` as a
local path dependency. Do not edit generated files by hand. The Linux app build
builds and bundles the Rust shared library beside the app.

`ui/lib/data/native_bridge.dart` loads the bundled library on Linux. The
`ui/tool/bridge_smoke.dart` command exercises the generated API against the
bundled corpus; `tools/ci.sh flutter` builds the app and runs this smoke check.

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

import 'dart:io';

import 'package:codedeck_ffig/codedeck_ffig.dart' show RustLib;
import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated_io.dart'
    show ExternalLibrary;

/// Initializes the bundled Rust runtime on Linux.
Future<void> initializeRustBridge({String? libraryPath}) async {
  if (!Platform.isLinux) return;

  final executableDirectory = File(Platform.resolvedExecutable).parent.path;
  final separator = Platform.pathSeparator;
  final resolvedLibraryPath =
      libraryPath ??
      '$executableDirectory${separator}lib${separator}libcodedeck_runtime.so';
  await RustLib.init(
    externalLibrary: ExternalLibrary.open(resolvedLibraryPath),
  );
}

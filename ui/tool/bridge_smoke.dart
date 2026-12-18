import 'dart:io';

import 'package:codedeck_ffig/codedeck_ffig.dart';

import 'package:codedeck/data/native_bridge.dart';

Future<void> main(List<String> arguments) async {
  if (arguments.length != 1) {
    stderr.writeln('usage: dart run tool/bridge_smoke.dart <rust-library>');
    exitCode = 2;
    return;
  }

  final library = File(arguments.single).absolute;
  if (!library.existsSync()) {
    stderr.writeln('Rust library not found: ${library.path}');
    exitCode = 2;
    return;
  }

  final stateDirectory = await Directory.systemTemp.createTemp(
    'codedeck-bridge-smoke-',
  );
  try {
    await initializeRustBridge(libraryPath: library.path);
    final api = await ApiHandle.open(
      contentRoot: '',
      statePath: '${stateDirectory.path}/state.json',
    );
    final page = await api.search(
      request: const BridgeSearchRequest(
        query: 'Intelligent Boy Marks',
        page: 0,
        pageSize: 10,
        tags: [],
      ),
    );
    final foundExpectedProblem = page.items.any((item) => item.id == '10167');
    if (!foundExpectedProblem) {
      stderr.writeln(
        'Bundled-corpus search did not return expected problem 10167.',
      );
      exitCode = 1;
      return;
    }
    stdout.writeln(
      'Rust bridge search passed: ${page.total} match(es), '
      'including problem 10167.',
    );
  } finally {
    RustLib.dispose();
    await stateDirectory.delete(recursive: true);
  }
}

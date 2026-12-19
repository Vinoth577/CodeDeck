import 'dart:io';
import 'dart:ui' as ui;

import 'package:codedeck/app.dart';
import 'package:codedeck/design/theme.dart';
import 'package:codedeck/home/stats/stats_card.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

Future<void> _render(
  WidgetTester tester, {
  required String name,
  required Size size,
  required double pixelRatio,
  required Brightness brightness,
  required String directory,
}) async {
  tester.view.devicePixelRatio = pixelRatio;
  tester.view.physicalSize = size * pixelRatio;
  addTearDown(tester.view.reset);

  final key = GlobalKey();
  await tester.pumpWidget(
    RepaintBoundary(
      key: key,
      child: CodeDeckApp(brightness: brightness),
    ),
  );
  await tester.pump();

  final boundary =
      key.currentContext!.findRenderObject()! as RenderRepaintBoundary;
  final data = await tester.runAsync<ByteData>(() async {
    final image = await boundary.toImage(pixelRatio: pixelRatio);
    final bytes = await image.toByteData(format: ui.ImageByteFormat.png);
    image.dispose();
    return bytes!;
  });
  final file = File('$directory/$name');
  file.parent.createSync(recursive: true);
  file.writeAsBytesSync(data!.buffer.asUint8List());
  stdout.writeln(
    'preview: ${file.path} (${size.width * pixelRatio}x${size.height * pixelRatio})',
  );
}

Future<void> _renderStats(
  WidgetTester tester, {
  required String name,
  required Size size,
  required double pixelRatio,
  required String directory,
}) async {
  await _loadPreviewFonts();
  tester.view.devicePixelRatio = pixelRatio;
  tester.view.physicalSize = size * pixelRatio;
  addTearDown(tester.view.reset);

  final key = GlobalKey();
  await tester.pumpWidget(
    RepaintBoundary(
      key: key,
      child: MaterialApp(
        debugShowCheckedModeBanner: false,
        theme: buildCodeDeckTheme(Brightness.dark),
        home: Scaffold(
          body: Center(
            child: SingleChildScrollView(
              padding: const EdgeInsets.all(16),
              child: SizedBox(width: size.width - 32, child: const StatsCard()),
            ),
          ),
        ),
      ),
    ),
  );
  await tester.pump();

  final boundary =
      key.currentContext!.findRenderObject()! as RenderRepaintBoundary;
  final data = await tester.runAsync<ByteData>(() async {
    final image = await boundary.toImage(pixelRatio: pixelRatio);
    final bytes = await image.toByteData(format: ui.ImageByteFormat.png);
    image.dispose();
    return bytes!;
  });
  final file = File('$directory/$name');
  file.parent.createSync(recursive: true);
  file.writeAsBytesSync(data!.buffer.asUint8List());
  stdout.writeln(
    'preview: ${file.path} (${size.width * pixelRatio}x${size.height * pixelRatio})',
  );
}

Future<void> _loadPreviewFonts() async {
  for (final (family, path) in const [
    ('Geist', 'assets/fonts/Geist-Variable.ttf'),
    ('JetBrains Mono', 'assets/fonts/JetBrainsMono-Variable.ttf'),
  ]) {
    final loader = FontLoader(family)..addFont(rootBundle.load(path));
    await loader.load();
  }
}

void main() {
  final directory =
      Platform.environment['PREVIEW_DIR'] ??
      '${Directory.systemTemp.path}/codedeck_preview';

  testWidgets('desktop dark background preview', (tester) async {
    await _render(
      tester,
      name: 'background_desktop_dark.png',
      size: const Size(1440, 900),
      pixelRatio: 1,
      brightness: Brightness.dark,
      directory: directory,
    );
  });

  testWidgets('desktop light background preview', (tester) async {
    await _render(
      tester,
      name: 'background_desktop_light.png',
      size: const Size(1440, 900),
      pixelRatio: 1,
      brightness: Brightness.light,
      directory: directory,
    );
  });

  testWidgets('phone dark background preview', (tester) async {
    await _render(
      tester,
      name: 'background_phone_dark.png',
      size: const Size(390, 844),
      pixelRatio: 2,
      brightness: Brightness.dark,
      directory: directory,
    );
  });

  testWidgets('phone light background preview', (tester) async {
    await _render(
      tester,
      name: 'background_phone_light.png',
      size: const Size(390, 844),
      pixelRatio: 2,
      brightness: Brightness.light,
      directory: directory,
    );
  });

  testWidgets('stats desktop preview', (tester) async {
    await _renderStats(
      tester,
      name: 'stats_desktop.png',
      size: const Size(1200, 360),
      pixelRatio: 1,
      directory: directory,
    );
  });

  testWidgets('stats mobile preview', (tester) async {
    await _renderStats(
      tester,
      name: 'stats_mobile.png',
      size: const Size(390, 600),
      pixelRatio: 2,
      directory: directory,
    );
  });
}

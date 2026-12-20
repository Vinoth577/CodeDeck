import 'dart:io';
import 'dart:ui' as ui;

import 'package:codedeck/design/background.dart';
import 'package:codedeck/design/theme.dart';
import 'package:codedeck/shell/app_shell.dart';
import 'package:codedeck/shell/app_top_bar.dart';
import 'package:codedeck/shell/code_deck_brand.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

Future<void> _loadFonts() async {
  for (final (family, path) in const [
    ('Geist', 'assets/fonts/Geist-Variable.ttf'),
    ('JetBrains Mono', 'assets/fonts/JetBrainsMono-Variable.ttf'),
  ]) {
    final loader = FontLoader(family)..addFont(rootBundle.load(path));
    await loader.load();
  }
}

Future<void> renderAppShellPreview(
  WidgetTester tester, {
  required String name,
  required Size size,
  required double pixelRatio,
  required String directory,
  required bool collapsed,
  required WorkspaceDestination selected,
  required ShellStatus status,
}) async {
  await _loadFonts();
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
          body: CodeDeckBackground(
            child: AppShell(
              status: status,
              collapsed: collapsed,
              selected: selected,
              onToggleSidebar: () {},
              onDestination: (_) {},
              child: const SizedBox.expand(),
            ),
          ),
        ),
      ),
    ),
  );
  await tester.pumpAndSettle();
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

Future<void> renderAppHeaderPreview(
  WidgetTester tester, {
  required String name,
  required Size size,
  required double pixelRatio,
  required String directory,
  required ShellStatus status,
  bool showBrand = true,
}) async {
  await _loadFonts();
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
          body: CodeDeckBackground(
            child: SizedBox(
              width: size.width,
              height: size.height,
              child: AppTopBar(
                status: status,
                brand: showBrand ? const CodeDeckWordmark() : null,
              ),
            ),
          ),
        ),
      ),
    ),
  );
  await tester.pumpAndSettle();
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

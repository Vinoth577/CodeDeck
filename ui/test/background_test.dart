import 'dart:typed_data';
import 'dart:ui' as ui;

import 'package:codedeck/design/background.dart';
import 'package:codedeck/design/theme.dart';
import 'package:codedeck/design/tokens.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('CodeDeckBackground', () {
    testWidgets('paints the dark canvas and ledger grid from tokens', (
      tester,
    ) async {
      await tester.pumpWidget(
        MaterialApp(
          theme: buildCodeDeckTheme(Brightness.dark),
          home: const CodeDeckBackground(
            child: SizedBox.expand(key: Key('content')),
          ),
        ),
      );

      final canvas = tester.widget<ColoredBox>(
        find.byWidgetPredicate(
          (widget) =>
              widget is ColoredBox && widget.color == CodeDeckPalette.dark.bg,
        ),
      );
      expect(canvas.color, CodeDeckPalette.dark.bg);

      final grid = tester.widget<CustomPaint>(
        find.byWidgetPredicate(
          (widget) =>
              widget is CustomPaint && widget.painter is LedgerGridPainter,
        ),
      );
      final painter = grid.painter! as LedgerGridPainter;
      expect(painter.minorColor, CodeDeckPalette.dark.grid);
      expect(painter.majorColor, CodeDeckPalette.dark.gridStrong);
      expect(painter.minorStep, CodeDeckGrid.minorStep);
      expect(painter.majorStep, CodeDeckGrid.majorStep);
      expect(find.byKey(const Key('content')), findsOneWidget);
    });

    testWidgets('paints the light canvas and grid from tokens', (tester) async {
      await tester.pumpWidget(
        MaterialApp(
          theme: buildCodeDeckTheme(Brightness.light),
          home: const CodeDeckBackground(),
        ),
      );

      final grid = tester.widget<CustomPaint>(
        find.byWidgetPredicate(
          (widget) =>
              widget is CustomPaint && widget.painter is LedgerGridPainter,
        ),
      );
      final painter = grid.painter! as LedgerGridPainter;
      expect(painter.minorColor, CodeDeckPalette.light.grid);
      expect(painter.majorColor, CodeDeckPalette.light.gridStrong);
      expect(
        tester.widget<ColoredBox>(
          find.byWidgetPredicate(
            (widget) =>
                widget is ColoredBox &&
                widget.color == CodeDeckPalette.light.bg,
          ),
        ),
        isNotNull,
      );
    });

    testWidgets('can mount content on the bare canvas without the grid', (
      tester,
    ) async {
      await tester.pumpWidget(
        const MaterialApp(
          home: CodeDeckBackground(showGrid: false, child: SizedBox.expand()),
        ),
      );
      expect(
        find.byWidgetPredicate(
          (widget) =>
              widget is CustomPaint && widget.painter is LedgerGridPainter,
        ),
        findsNothing,
      );
    });
  });

  group('LedgerGridPainter', () {
    testWidgets('draws one-pixel rules at 1x with the token hierarchy', (
      tester,
    ) async {
      const bg = Color(0xFF09090B);
      const minor = Color(0xFF101013);
      const major = Color(0xFF18181B);
      const painter = LedgerGridPainter(
        minorColor: minor,
        majorColor: major,
        minorStep: 32,
        majorStep: 128,
        devicePixelRatio: 1,
      );

      final bytes = (await tester.runAsync<ByteData>(() async {
        final recorder = ui.PictureRecorder();
        final canvas = ui.Canvas(recorder);
        canvas.drawRect(
          const Rect.fromLTWH(0, 0, 200, 200),
          ui.Paint()..color = bg,
        );
        painter.paint(canvas, const Size(200, 200));
        final image = await recorder.endRecording().toImage(200, 200);
        final data = await image.toByteData(format: ui.ImageByteFormat.rawRgba);
        image.dispose();
        return data!;
      }))!;

      int pixelAt(int x, int y) {
        final offset = (y * 200 + x) * 4;
        final r = bytes.getUint8(offset);
        final g = bytes.getUint8(offset + 1);
        final b = bytes.getUint8(offset + 2);
        final a = bytes.getUint8(offset + 3);
        return (a << 24) | (r << 16) | (g << 8) | b;
      }

      expect(pixelAt(5, 5), bg.toARGB32());
      expect(pixelAt(32, 5), minor.toARGB32());
      expect(pixelAt(33, 5), bg.toARGB32());
      expect(pixelAt(64, 5), minor.toARGB32());
      expect(pixelAt(128, 5), major.toARGB32());
      expect(pixelAt(5, 32), minor.toARGB32());
      expect(pixelAt(5, 128), major.toARGB32());
    });

    testWidgets('keeps hairlines one device pixel wide at 2x', (tester) async {
      const bg = Color(0xFF09090B);
      const minor = Color(0xFF101013);
      const major = Color(0xFF18181B);
      const painter = LedgerGridPainter(
        minorColor: minor,
        majorColor: major,
        minorStep: 32,
        majorStep: 128,
        devicePixelRatio: 2,
      );

      final bytes = (await tester.runAsync<ByteData>(() async {
        final recorder = ui.PictureRecorder();
        final canvas = ui.Canvas(recorder)..scale(2);
        canvas.drawRect(
          const Rect.fromLTWH(0, 0, 200, 200),
          ui.Paint()..color = bg,
        );
        painter.paint(canvas, const Size(200, 200));
        final image = await recorder.endRecording().toImage(400, 400);
        final data = await image.toByteData(format: ui.ImageByteFormat.rawRgba);
        image.dispose();
        return data!;
      }))!;

      int pixelAt(int x, int y) {
        final offset = (y * 400 + x) * 4;
        final r = bytes.getUint8(offset);
        final g = bytes.getUint8(offset + 1);
        final b = bytes.getUint8(offset + 2);
        final a = bytes.getUint8(offset + 3);
        return (a << 24) | (r << 16) | (g << 8) | b;
      }

      expect(pixelAt(63, 10), bg.toARGB32());
      expect(pixelAt(64, 10), minor.toARGB32());
      expect(pixelAt(65, 10), bg.toARGB32());
      expect(pixelAt(256, 10), major.toARGB32());
      expect(pixelAt(10, 64), minor.toARGB32());
      expect(pixelAt(10, 256), major.toARGB32());
    });

    test('repaints only when colors, steps, or scale change', () {
      const base = LedgerGridPainter(
        minorColor: Color(0xFF101013),
        majorColor: Color(0xFF18181B),
        minorStep: 32,
        majorStep: 128,
        devicePixelRatio: 1,
      );
      expect(
        base.shouldRepaint(
          const LedgerGridPainter(
            minorColor: Color(0xFF101013),
            majorColor: Color(0xFF18181B),
            minorStep: 32,
            majorStep: 128,
            devicePixelRatio: 1,
          ),
        ),
        isFalse,
      );
      expect(
        base.shouldRepaint(
          const LedgerGridPainter(
            minorColor: Color(0xFF101013),
            majorColor: Color(0xFF18181B),
            minorStep: 32,
            majorStep: 128,
            devicePixelRatio: 2,
          ),
        ),
        isTrue,
      );
    });
  });
}

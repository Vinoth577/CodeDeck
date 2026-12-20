import 'package:codedeck/design/background.dart';
import 'package:codedeck/design/theme.dart';
import 'package:codedeck/design/tokens.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('CodeDeckBackground', () {
    testWidgets('paints the flat dark canvas from tokens', (tester) async {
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
      expect(
        find.descendant(
          of: find.byType(CodeDeckBackground),
          matching: find.byType(CustomPaint),
        ),
        findsNothing,
      );
      expect(find.byKey(const Key('content')), findsOneWidget);
    });

    testWidgets('paints the flat light canvas from tokens', (tester) async {
      await tester.pumpWidget(
        MaterialApp(
          theme: buildCodeDeckTheme(Brightness.light),
          home: const CodeDeckBackground(),
        ),
      );

      expect(
        find.byWidgetPredicate(
          (widget) =>
              widget is ColoredBox && widget.color == CodeDeckPalette.light.bg,
        ),
        findsOneWidget,
      );
      expect(
        find.descendant(
          of: find.byType(CodeDeckBackground),
          matching: find.byType(CustomPaint),
        ),
        findsNothing,
      );
    });
  });
}

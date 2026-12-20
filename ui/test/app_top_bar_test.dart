import 'package:codedeck/design/theme.dart';
import 'package:codedeck/design/tokens.dart';
import 'package:codedeck/shell/app_shell.dart';
import 'package:codedeck/shell/app_top_bar.dart';
import 'package:codedeck/shell/code_deck_brand.dart';
import 'package:codedeck/shell/shell_glyph.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'shell_test_support.dart';

void main() {
  group('AppTopBar', () {
    testWidgets('renders search, streak, sync, and online pill from inputs', (
      tester,
    ) async {
      await pumpShell(tester);

      expect(find.text('Search (Ctrl + K)'), findsOneWidget);
      expect(find.text('12'), findsOneWidget);
      expect(find.text('SYNCED 4m'), findsOneWidget);
      expect(find.text('ONLINE'), findsOneWidget);
      expect(find.text('OFFLINE'), findsNothing);

      final search = textWidget(tester, 'Search (Ctrl + K)');
      expect(search.style?.fontFamily, CodeDeckFonts.sans);
      expect(search.style?.fontSize, CodeDeckFontSize.caption);
      expect(search.style?.color, CodeDeckPalette.dark.text3);

      final streak = textWidget(tester, '12');
      expect(streak.style?.fontFamily, CodeDeckFonts.mono);
      expect(streak.style?.fontSize, CodeDeckFontSize.body);
      expect(streak.style?.fontWeight, FontWeight.w700);
      expect(streak.style?.color, CodeDeckPalette.dark.text);

      final sync = textWidget(tester, 'SYNCED 4m');
      expect(sync.style?.fontFamily, CodeDeckFonts.mono);
      expect(sync.style?.fontSize, CodeDeckFontSize.eyebrow);
      expect(sync.style?.color, CodeDeckPalette.dark.text3);

      expect(
        textWidget(tester, 'ONLINE').style?.color,
        CodeDeckPalette.dark.pass,
      );

      final searchBox = tester.getSize(
        find.byWidgetPredicate(
          (widget) =>
              widget is Container &&
              widget.decoration is BoxDecoration &&
              (widget.decoration! as BoxDecoration).color ==
                  CodeDeckPalette.dark.surfaceInset,
        ),
      );
      expect(searchBox, const Size(240, 34));

      expect(
        find.byWidgetPredicate(
          (widget) =>
              widget is ShellGlyph &&
              widget.kind == ShellGlyphKind.cloud &&
              widget.color == CodeDeckPalette.dark.pass,
        ),
        findsOneWidget,
      );
    });

    testWidgets('renders offline pill and explicit unknown placeholders', (
      tester,
    ) async {
      await pumpShell(tester, status: ShellStatus.unavailable);

      expect(find.text('--'), findsOneWidget);
      expect(find.text('NOT SYNCED'), findsOneWidget);
      expect(find.text('OFFLINE'), findsOneWidget);
      expect(find.text('ONLINE'), findsNothing);
      expect(
        textWidget(tester, 'OFFLINE').style?.color,
        CodeDeckPalette.dark.fail,
      );
      expect(
        find.byWidgetPredicate(
          (widget) =>
              widget is ShellGlyph &&
              widget.kind == ShellGlyphKind.cloudOff &&
              widget.color == CodeDeckPalette.dark.fail,
        ),
        findsOneWidget,
      );
    });

    testWidgets('standalone header can show the brand before search', (
      tester,
    ) async {
      await tester.pumpWidget(
        MaterialApp(
          theme: buildCodeDeckTheme(Brightness.dark),
          home: const Scaffold(
            body: SizedBox(
              width: 1000,
              child: AppTopBar(status: onlineStatus, brand: CodeDeckWordmark()),
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();
      expect(find.byType(CodeDeckWordmark), findsOneWidget);
      expect(
        tester.getTopLeft(find.text('Search (Ctrl + K)')).dx,
        greaterThan(tester.getTopLeft(find.byType(CodeDeckWordmark)).dx),
      );
    });
  });
}

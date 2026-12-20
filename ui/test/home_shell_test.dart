import 'dart:ui' show PointerDeviceKind;

import 'package:codedeck/app.dart';
import 'package:codedeck/home/home_header.dart';
import 'package:codedeck/shell/app_shell.dart';
import 'package:codedeck/shell/code_deck_brand.dart';
import 'package:codedeck/shell/connectivity_status_pill.dart';
import 'package:codedeck/shell/mobile_navigation.dart';
import 'package:codedeck/shell/shell_glyph.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('Home shell integration', () {
    testWidgets('desktop Home uses the shell with honest placeholders and no '
        'footer or grid', (tester) async {
      tester.view.devicePixelRatio = 1;
      tester.view.physicalSize = const Size(1600, 1000);
      addTearDown(tester.view.reset);
      await tester.pumpWidget(const CodeDeckApp());
      await tester.pumpAndSettle();

      expect(find.byType(AppShell), findsOneWidget);
      expect(find.text('--'), findsOneWidget);
      expect(find.text('NOT SYNCED'), findsOneWidget);
      expect(find.text('OFFLINE'), findsOneWidget);
      expect(find.textContaining('938 PROBLEMS'), findsNothing);
    });

    testWidgets('sidebar hover state resets across collapse and expand', (
      tester,
    ) async {
      tester.view.devicePixelRatio = 1;
      tester.view.physicalSize = const Size(1600, 1000);
      addTearDown(tester.view.reset);
      await tester.pumpWidget(const CodeDeckApp());
      await tester.pumpAndSettle();

      final gesture = await tester.createGesture(kind: PointerDeviceKind.mouse);
      await gesture.addPointer(location: Offset.zero);
      addTearDown(gesture.removePointer);

      await tester.tap(find.bySemanticsLabel('Close sidebar'));
      await tester.pumpAndSettle();
      expect(find.byType(CodeDeckLogoMark), findsOneWidget);

      await gesture.moveTo(const Offset(32, 32));
      await tester.pumpAndSettle();
      expect(
        find.byWidgetPredicate(
          (widget) =>
              widget is ShellGlyph && widget.kind == ShellGlyphKind.panelOpen,
        ),
        findsOneWidget,
      );

      await tester.tapAt(const Offset(32, 32));
      await tester.pumpAndSettle();
      expect(find.byType(CodeDeckWordmark), findsOneWidget);

      await gesture.moveTo(const Offset(500, 500));
      await tester.pumpAndSettle();
      await tester.tap(find.bySemanticsLabel('Close sidebar'));
      await tester.pumpAndSettle();

      expect(find.byType(CodeDeckLogoMark), findsOneWidget);
      expect(
        find.byWidgetPredicate(
          (widget) =>
              widget is ShellGlyph && widget.kind == ShellGlyphKind.panelOpen,
        ),
        findsNothing,
      );
      expect(find.text('Open sidebar'), findsNothing);

      await gesture.moveTo(const Offset(32, 32));
      await tester.pumpAndSettle();
      expect(
        find.byWidgetPredicate(
          (widget) =>
              widget is ShellGlyph && widget.kind == ShellGlyphKind.panelOpen,
        ),
        findsOneWidget,
      );
    });

    testWidgets('narrow Home keeps compact header and bottom navigation', (
      tester,
    ) async {
      tester.view.devicePixelRatio = 1;
      tester.view.physicalSize = const Size(390, 844);
      addTearDown(tester.view.reset);
      await tester.pumpWidget(const CodeDeckApp());
      await tester.pumpAndSettle();

      expect(find.byType(AppShell), findsNothing);
      expect(find.byType(HomeHeader), findsOneWidget);
      expect(find.byType(ConnectivityStatusPill), findsOneWidget);
      expect(find.text('OFFLINE'), findsOneWidget);
      expect(find.text('ONLINE'), findsNothing);
      expect(find.text('Search problems'), findsNothing);
      expect(find.text('Search (Ctrl + K)'), findsNothing);
      expect(find.byType(MobileNavigation), findsOneWidget);
    });
  });
}

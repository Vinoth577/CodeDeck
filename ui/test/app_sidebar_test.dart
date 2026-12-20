import 'dart:ui' show PointerDeviceKind;

import 'package:codedeck/design/tokens.dart';
import 'package:codedeck/shell/app_shell.dart';
import 'package:codedeck/shell/app_sidebar.dart';
import 'package:codedeck/shell/code_deck_brand.dart';
import 'package:codedeck/shell/shell_glyph.dart';
import 'package:codedeck/shell/sidebar_item.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'shell_test_support.dart';

void main() {
  group('AppSidebar', () {
    testWidgets('expanded shows wordmark, uppercase labels, active state, and '
        'profile', (tester) async {
      final destinations = <WorkspaceDestination>[];
      var toggled = false;
      await pumpShell(
        tester,
        selected: WorkspaceDestination.practice,
        onToggle: () => toggled = true,
        onDestination: destinations.add,
      );

      expect(tester.getSize(find.byType(AppSidebar)).width, 240);
      expect(find.byType(CodeDeckWordmark), findsOneWidget);
      for (final label in [
        'HOME',
        'PRACTICE',
        'PROGRESS',
        'COMPETE',
        'PROFILE',
      ]) {
        expect(find.text(label), findsOneWidget);
      }
      expect(
        textWidget(tester, 'PRACTICE').style?.color,
        CodeDeckPalette.dark.text,
      );
      expect(
        textWidget(tester, 'HOME').style?.color,
        CodeDeckPalette.dark.text3,
      );

      await tester.tap(find.text('PROFILE'));
      await tester.tap(find.text('PRACTICE'));
      expect(destinations, [
        WorkspaceDestination.profile,
        WorkspaceDestination.practice,
      ]);

      await tester.tap(find.bySemanticsLabel('Close sidebar'));
      expect(toggled, isTrue);
    });

    testWidgets('expanded toggle hover swaps icon and shows tooltip', (
      tester,
    ) async {
      await pumpShell(tester);
      expect(
        find.byWidgetPredicate(
          (widget) =>
              widget is ShellGlyph && widget.kind == ShellGlyphKind.panelRest,
        ),
        findsOneWidget,
      );

      final gesture = await tester.createGesture(kind: PointerDeviceKind.mouse);
      await gesture.addPointer(location: Offset.zero);
      addTearDown(gesture.removePointer);
      await gesture.moveTo(const Offset(210, 32));
      await tester.pumpAndSettle();

      expect(find.text('Close sidebar'), findsOneWidget);
      expect(
        find.byWidgetPredicate(
          (widget) =>
              widget is ShellGlyph && widget.kind == ShellGlyphKind.panelClose,
        ),
        findsOneWidget,
      );
    });

    testWidgets('collapsed shows only mark and icon-only nav items, and '
        'hover reveals open button and tooltips', (tester) async {
      final destinations = <WorkspaceDestination>[];
      var toggled = false;
      await pumpShell(
        tester,
        collapsed: true,
        onToggle: () => toggled = true,
        onDestination: destinations.add,
      );

      expect(tester.getSize(find.byType(AppSidebar)).width, 64);
      expect(find.byType(CodeDeckLogoMark), findsOneWidget);
      expect(find.byType(CodeDeckWordmark), findsNothing);
      for (final label in [
        'HOME',
        'PRACTICE',
        'PROGRESS',
        'COMPETE',
        'PROFILE',
      ]) {
        expect(find.text(label), findsNothing);
      }
      final itemSize = tester.getSize(find.byType(SidebarItem).first);
      expect(itemSize, const Size(40, 40));

      final gesture = await tester.createGesture(kind: PointerDeviceKind.mouse);
      await gesture.addPointer(location: Offset.zero);
      addTearDown(gesture.removePointer);

      await gesture.moveTo(tester.getCenter(find.byType(CodeDeckLogoMark)));
      await tester.pumpAndSettle();
      expect(find.text('Open sidebar'), findsOneWidget);
      expect(find.byType(CodeDeckLogoMark), findsNothing);
      expect(
        find.byWidgetPredicate(
          (widget) =>
              widget is ShellGlyph && widget.kind == ShellGlyphKind.panelOpen,
        ),
        findsOneWidget,
      );

      await gesture.moveTo(const Offset(400, 400));
      await tester.pumpAndSettle();
      await gesture.moveTo(tester.getCenter(find.byType(SidebarItem).at(1)));
      await tester.pumpAndSettle();
      expect(find.text('PRACTICE'), findsOneWidget);
      final tooltipText = tester.getTopLeft(find.text('PRACTICE'));
      expect(tooltipText.dx, greaterThanOrEqualTo(64));

      await tester.tap(find.byType(SidebarItem).at(1));
      expect(destinations, [WorkspaceDestination.practice]);

      await gesture.moveTo(tester.getCenter(find.byType(CodeDeckLogoMark)));
      await tester.pumpAndSettle();
      await tester.tapAt(const Offset(32, 32));
      expect(toggled, isTrue);
    });
  });
}

import 'dart:io';

import 'package:codedeck/design/tokens.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('CodeDeckPalette', () {
    test('dark palette matches Zinc Mono Ledger', () {
      const p = CodeDeckPalette.dark;
      expect(p.brightness, Brightness.dark);
      expect(p.bg, const Color(0xFF09090B));
      expect(p.surface, const Color(0xFF101013));
      expect(p.surfaceRaised, const Color(0xFF18181B));
      expect(p.surfaceInset, const Color(0xFF0D0D0F));
      expect(p.border, const Color(0xFF27272A));
      expect(p.borderStrong, const Color(0xFF3F3F46));
      expect(p.grid, const Color(0xFF101013));
      expect(p.gridStrong, const Color(0xFF18181B));
      expect(p.text, const Color(0xFFFAFAFA));
      expect(p.text2, const Color(0xFFA1A1AA));
      expect(p.text3, const Color(0xFF71717A));
      expect(p.primary, const Color(0xFFFAFAFA));
      expect(p.onPrimary, const Color(0xFF09090B));
      expect(p.pass, const Color(0xFF22C55E));
      expect(p.streak, const Color(0xFFFBBF24));
      expect(p.fail, const Color(0xFFEF4444));
      expect(p.info, const Color(0xFF38BDF8));
      expect(p.scrim, const Color(0x99000000));
    });

    test('light palette preserves the same semantic roles', () {
      const p = CodeDeckPalette.light;
      expect(p.brightness, Brightness.light);
      expect(p.bg, const Color(0xFFFFFFFF));
      expect(p.surface, const Color(0xFFFAFAFA));
      expect(p.surfaceRaised, const Color(0xFFFFFFFF));
      expect(p.surfaceInset, const Color(0xFFF4F4F5));
      expect(p.border, const Color(0xFFE4E4E7));
      expect(p.borderStrong, const Color(0xFFD4D4D8));
      expect(p.grid, const Color(0xFFFAFAFA));
      expect(p.gridStrong, const Color(0xFFF4F4F5));
      expect(p.text, const Color(0xFF09090B));
      expect(p.text2, const Color(0xFF52525B));
      expect(p.text3, const Color(0xFF71717A));
      expect(p.primary, const Color(0xFF18181B));
      expect(p.onPrimary, const Color(0xFFFAFAFA));
      expect(p.pass, const Color(0xFF16A34A));
      expect(p.streak, const Color(0xFFD97706));
      expect(p.fail, const Color(0xFFDC2626));
      expect(p.info, const Color(0xFF0284C7));
      expect(p.scrim, const Color(0x99000000));
    });

    test('layout, grid, and typography scales follow the design contract', () {
      expect(CodeDeckSpace.xs, 4);
      expect(CodeDeckSpace.huge, 64);
      expect(CodeDeckRadius.panel, 12);
      expect(CodeDeckRadius.control, 8);
      expect(CodeDeckRadius.dialog, 16);
      expect(CodeDeckLayout.railWidth, 240);
      expect(CodeDeckLayout.desktopBreakpoint, 900);
      expect(CodeDeckLayout.controlHeightDesktop, 40);
      expect(CodeDeckLayout.controlHeightMobile, 48);
      expect(CodeDeckGrid.minorStep, 32);
      expect(CodeDeckGrid.majorStep, 128);
      expect(CodeDeckGrid.majorStep % CodeDeckGrid.minorStep, 0);
      expect(CodeDeckFontSize.eyebrow, 11);
      expect(CodeDeckFontSize.h1, 30);
      expect(CodeDeckFontSize.display, 44);
    });

    test('token table in DESIGN-CONCEPT.md matches code', () {
      final doc = File('../DESIGN-CONCEPT.md');
      expect(
        doc.existsSync(),
        isTrue,
        reason: 'Run flutter test from ui/ so the design contract resolves.',
      );
      final rows = <String, ({Color dark, Color light})>{
        'Background': (
          dark: CodeDeckPalette.dark.bg,
          light: CodeDeckPalette.light.bg,
        ),
        'Surface': (
          dark: CodeDeckPalette.dark.surface,
          light: CodeDeckPalette.light.surface,
        ),
        'Raised surface': (
          dark: CodeDeckPalette.dark.surfaceRaised,
          light: CodeDeckPalette.light.surfaceRaised,
        ),
        'Inset surface': (
          dark: CodeDeckPalette.dark.surfaceInset,
          light: CodeDeckPalette.light.surfaceInset,
        ),
        'Border': (
          dark: CodeDeckPalette.dark.border,
          light: CodeDeckPalette.light.border,
        ),
        'Strong border': (
          dark: CodeDeckPalette.dark.borderStrong,
          light: CodeDeckPalette.light.borderStrong,
        ),
        'Grid line': (
          dark: CodeDeckPalette.dark.grid,
          light: CodeDeckPalette.light.grid,
        ),
        'Grid line strong': (
          dark: CodeDeckPalette.dark.gridStrong,
          light: CodeDeckPalette.light.gridStrong,
        ),
        'Primary text': (
          dark: CodeDeckPalette.dark.text,
          light: CodeDeckPalette.light.text,
        ),
        'Secondary text': (
          dark: CodeDeckPalette.dark.text2,
          light: CodeDeckPalette.light.text2,
        ),
        'Muted text': (
          dark: CodeDeckPalette.dark.text3,
          light: CodeDeckPalette.light.text3,
        ),
        'Primary action': (
          dark: CodeDeckPalette.dark.primary,
          light: CodeDeckPalette.light.primary,
        ),
        'Pass': (
          dark: CodeDeckPalette.dark.pass,
          light: CodeDeckPalette.light.pass,
        ),
        'Streak': (
          dark: CodeDeckPalette.dark.streak,
          light: CodeDeckPalette.light.streak,
        ),
        'Failure': (
          dark: CodeDeckPalette.dark.fail,
          light: CodeDeckPalette.light.fail,
        ),
        'Information': (
          dark: CodeDeckPalette.dark.info,
          light: CodeDeckPalette.light.info,
        ),
      };
      final rowPattern = RegExp(
        r'^\|\s*([^|]+?)\s*\|\s*`#([0-9A-Fa-f]{6})`\s*\|\s*`#([0-9A-Fa-f]{6})`\s*\|',
      );
      final seen = <String>{};
      for (final line in doc.readAsLinesSync()) {
        final match = rowPattern.firstMatch(line);
        if (match == null) continue;
        final name = match.group(1)!.trim();
        final expected = rows[name];
        if (expected == null) continue;
        seen.add(name);
        final darkHex = match.group(2)!.toUpperCase();
        final lightHex = match.group(3)!.toUpperCase();
        expect(
          expected.dark.toARGB32() & 0x00FFFFFF,
          int.parse(darkHex, radix: 16),
          reason: '$name dark token drifted from DESIGN-CONCEPT.md',
        );
        expect(
          expected.light.toARGB32() & 0x00FFFFFF,
          int.parse(lightHex, radix: 16),
          reason: '$name light token drifted from DESIGN-CONCEPT.md',
        );
      }
      expect(
        seen,
        rows.keys.toSet(),
        reason: 'Every token row must exist in DESIGN-CONCEPT.md',
      );
    });
  });
}

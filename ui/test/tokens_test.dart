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

    test('layout and typography scales follow the design contract', () {
      expect(CodeDeckSpace.xs, 4);
      expect(CodeDeckSpace.huge, 64);
      expect(CodeDeckRadius.panel, 12);
      expect(CodeDeckRadius.control, 8);
      expect(CodeDeckRadius.dialog, 16);
      expect(CodeDeckLayout.railWidth, 240);
      expect(CodeDeckLayout.desktopBreakpoint, 900);
      expect(CodeDeckLayout.controlHeightDesktop, 40);
      expect(CodeDeckLayout.controlHeightMobile, 48);
      expect(CodeDeckFontSize.eyebrow, 11);
      expect(CodeDeckFontSize.h1, 30);
      expect(CodeDeckFontSize.display, 44);
    });
  });
}

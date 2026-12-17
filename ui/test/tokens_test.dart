import 'package:codedeck/design/tokens.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('CodeDeckPalette', () {
    test('matches ui-ux-plan.md dark tokens', () {
      const p = CodeDeckPalette.dark;
      expect(p.brightness.toString(), 'Brightness.dark');
      expect(p.bg, const Color(0xFF0B0F17));
      expect(p.surface, const Color(0xFF11161F));
      expect(p.surface2, const Color(0xFF161C27));
      expect(p.border, const Color(0x14FFFFFF));
      expect(p.borderStrong, const Color(0x24FFFFFF));
      expect(p.text, const Color(0xFFE8ECF4));
      expect(p.text2, const Color(0xFF9BA6B8));
      expect(p.text3, const Color(0xFF626D80));
      expect(p.accent, const Color(0xFF22C55E));
      expect(p.onAccent, const Color(0xFF06130A));
      expect(p.warn, const Color(0xFFF59E0B));
      expect(p.danger, const Color(0xFFEF4444));
      expect(p.info, const Color(0xFF38BDF8));
      expect(p.scrim, const Color(0x99000000));
    });

    test('matches ui-ux-plan.md light tokens', () {
      const p = CodeDeckPalette.light;
      expect(p.bg, const Color(0xFFF7F8FA));
      expect(p.surface, const Color(0xFFFFFFFF));
      expect(p.surface2, const Color(0xFFF1F3F6));
      expect(p.border, const Color(0x1A0F172A));
      expect(p.borderStrong, const Color(0x2E0F172A));
      expect(p.text, const Color(0xFF0F172A));
      expect(p.text2, const Color(0xFF475569));
      expect(p.text3, const Color(0xFF94A3B8));
      expect(p.accent, const Color(0xFF15803D));
      expect(p.onAccent, const Color(0xFFFFFFFF));
      expect(p.warn, const Color(0xFFB45309));
      expect(p.danger, const Color(0xFFDC2626));
      expect(p.info, const Color(0xFF0284C7));
      expect(p.scrim, const Color(0x99000000));
    });

    test('scale constants follow the plan', () {
      expect(CodeDeckSpace.xs, 4);
      expect(CodeDeckSpace.huge, 64);
      expect(CodeDeckRadius.panel, 0);
      expect(CodeDeckRadius.control, 4);
      expect(CodeDeckRadius.dialog, 6);
      expect(CodeDeckLayout.railWidth, 240);
      expect(CodeDeckLayout.desktopBreakpoint, 900);
      expect(CodeDeckFontSize.eyebrow, 11);
      expect(CodeDeckFontSize.display, 40);
    });
  });
}

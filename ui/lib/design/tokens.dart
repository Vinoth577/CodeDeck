import 'package:material_ui/material_ui.dart';

/// CodeDeck design tokens (ui-ux-plan.md §3).
///
/// Swiss Console: flat, hairline borders, zero blur/glass/shadow, one green
/// accent. Values here are the single source of truth for Dart code.
@immutable
class CodeDeckPalette {
  const CodeDeckPalette({
    required this.brightness,
    required this.bg,
    required this.surface,
    required this.surface2,
    required this.border,
    required this.borderStrong,
    required this.text,
    required this.text2,
    required this.text3,
    required this.accent,
    required this.onAccent,
    required this.warn,
    required this.danger,
    required this.info,
    required this.scrim,
  });

  final Brightness brightness;
  final Color bg;
  final Color surface;
  final Color surface2;
  final Color border;
  final Color borderStrong;
  final Color text;
  final Color text2;
  final Color text3;
  final Color accent;
  final Color onAccent;
  final Color warn;
  final Color danger;
  final Color info;
  final Color scrim;

  /// Dark default (ui-ux-plan.md §3.1).
  static const dark = CodeDeckPalette(
    brightness: Brightness.dark,
    bg: Color(0xFF0B0F17),
    surface: Color(0xFF11161F),
    surface2: Color(0xFF161C27),
    border: Color(0x14FFFFFF),
    borderStrong: Color(0x24FFFFFF),
    text: Color(0xFFE8ECF4),
    text2: Color(0xFF9BA6B8),
    text3: Color(0xFF626D80),
    accent: Color(0xFF22C55E),
    onAccent: Color(0xFF06130A),
    warn: Color(0xFFF59E0B),
    danger: Color(0xFFEF4444),
    info: Color(0xFF38BDF8),
    scrim: Color(0x99000000),
  );

  /// Light variant (ui-ux-plan.md §3.1).
  static const light = CodeDeckPalette(
    brightness: Brightness.light,
    bg: Color(0xFFF7F8FA),
    surface: Color(0xFFFFFFFF),
    surface2: Color(0xFFF1F3F6),
    border: Color(0x1A0F172A),
    borderStrong: Color(0x2E0F172A),
    text: Color(0xFF0F172A),
    text2: Color(0xFF475569),
    text3: Color(0xFF94A3B8),
    accent: Color(0xFF15803D),
    onAccent: Color(0xFFFFFFFF),
    warn: Color(0xFFB45309),
    danger: Color(0xFFDC2626),
    info: Color(0xFF0284C7),
    scrim: Color(0x99000000),
  );

  static CodeDeckPalette of(Brightness brightness) =>
      brightness == Brightness.dark ? dark : light;
}

/// Shortcut for widgets: `context.palette`.
extension CodeDeckPaletteContext on BuildContext {
  CodeDeckPalette get palette => CodeDeckPalette.of(Theme.of(this).brightness);
}

/// 4px base spacing scale.
abstract final class CodeDeckSpace {
  static const double xs = 4;
  static const double sm = 8;
  static const double md = 12;
  static const double lg = 16;
  static const double xl = 24;
  static const double xxl = 32;
  static const double xxxl = 48;
  static const double huge = 64;
}

/// Sharp architecture, slightly rounded controls and dialogs.
abstract final class CodeDeckRadius {
  static const double panel = 0;
  static const double control = 4;
  static const double dialog = 6;
  static const double sheet = 8;
  static const double sheetTop = 12;
}

/// Layout constants (ui-ux-plan.md §4–§5).
abstract final class CodeDeckLayout {
  static const double desktopBreakpoint = 900;
  static const double railWidth = 240;
  static const double statusRailHeight = 28;
  static const double mobileNavHeight = 56;
  static const double controlHeightDesktop = 36;
  static const double controlHeightMobile = 44;
  static const double iconSmall = 16;
  static const double iconMedium = 20;
  static const double iconLarge = 24;
  static const double proseMeasure = 72 * 8;
}

abstract final class CodeDeckFonts {
  static const String sans = 'Geist';
  static const String mono = 'JetBrains Mono';
}

/// Typography scale (ratio 1.25, nothing below 11px).
abstract final class CodeDeckFontSize {
  static const double eyebrow = 11;
  static const double caption = 12;
  static const double body = 14;
  static const double h4 = 16;
  static const double h3 = 18;
  static const double h2 = 22;
  static const double h1 = 28;
  static const double display = 40;
}

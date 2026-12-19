import 'package:material_ui/material_ui.dart';

/// CodeDeck Zinc Mono Ledger design tokens.
///
/// Values mirror the token table in `../../DESIGN-CONCEPT.md`; update both
/// together when the approved visual system changes.
@immutable
class CodeDeckPalette {
  const CodeDeckPalette({
    required this.brightness,
    required this.bg,
    required this.surface,
    required this.surfaceRaised,
    required this.surfaceInset,
    required this.border,
    required this.borderStrong,
    required this.grid,
    required this.gridStrong,
    required this.text,
    required this.text2,
    required this.text3,
    required this.primary,
    required this.onPrimary,
    required this.pass,
    required this.progressEasy,
    required this.progressMedium,
    required this.progressHard,
    required this.streak,
    required this.fail,
    required this.info,
    required this.scrim,
  });

  final Brightness brightness;
  final Color bg;
  final Color surface;
  final Color surfaceRaised;
  final Color surfaceInset;
  final Color border;
  final Color borderStrong;

  /// Minor rule of the app-wide ledger canvas.
  final Color grid;

  /// Major rule of the app-wide ledger canvas.
  final Color gridStrong;
  final Color text;
  final Color text2;
  final Color text3;
  final Color primary;
  final Color onPrimary;
  final Color pass;
  final Color progressEasy;
  final Color progressMedium;
  final Color progressHard;
  final Color streak;
  final Color fail;
  final Color info;
  final Color scrim;

  /// Dark default: zinc surfaces, monochrome actions, semantic status colors.
  static const dark = CodeDeckPalette(
    brightness: Brightness.dark,
    bg: Color(0xFF09090B),
    surface: Color(0xFF101013),
    surfaceRaised: Color(0xFF18181B),
    surfaceInset: Color(0xFF0D0D0F),
    border: Color(0xFF27272A),
    borderStrong: Color(0xFF3F3F46),
    grid: Color(0xFF101013),
    gridStrong: Color(0xFF18181B),
    text: Color(0xFFFAFAFA),
    text2: Color(0xFFA1A1AA),
    text3: Color(0xFF71717A),
    primary: Color(0xFFFAFAFA),
    onPrimary: Color(0xFF09090B),
    pass: Color(0xFF22C55E),
    progressEasy: Color(0xFF245B49),
    progressMedium: Color(0xFF294775),
    progressHard: Color(0xFF7C4A21),
    streak: Color(0xFFFBBF24),
    fail: Color(0xFFEF4444),
    info: Color(0xFF38BDF8),
    scrim: Color(0x99000000),
  );

  /// Light variant keeps the same semantic roles on neutral zinc surfaces.
  static const light = CodeDeckPalette(
    brightness: Brightness.light,
    bg: Color(0xFFFFFFFF),
    surface: Color(0xFFFAFAFA),
    surfaceRaised: Color(0xFFFFFFFF),
    surfaceInset: Color(0xFFF4F4F5),
    border: Color(0xFFE4E4E7),
    borderStrong: Color(0xFFD4D4D8),
    grid: Color(0xFFFAFAFA),
    gridStrong: Color(0xFFF4F4F5),
    text: Color(0xFF09090B),
    text2: Color(0xFF52525B),
    text3: Color(0xFF71717A),
    primary: Color(0xFF18181B),
    onPrimary: Color(0xFFFAFAFA),
    pass: Color(0xFF16A34A),
    progressEasy: Color(0xFF245B49),
    progressMedium: Color(0xFF294775),
    progressHard: Color(0xFF7C4A21),
    streak: Color(0xFFD97706),
    fail: Color(0xFFDC2626),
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

/// Radius scale from controls through grouped panels and dialogs.
abstract final class CodeDeckRadius {
  static const double panel = 12;
  static const double control = 8;
  static const double dialog = 16;
  static const double sheet = 16;
  static const double sheetTop = 16;
}

/// Layout constants for desktop and touch surfaces.
abstract final class CodeDeckLayout {
  static const double desktopBreakpoint = 900;
  static const double railWidth = 240;
  static const double statusRailHeight = 28;
  static const double mobileNavHeight = 56;
  static const double controlHeightDesktop = 40;
  static const double controlHeightMobile = 48;
  static const double iconSmall = 16;
  static const double iconMedium = 20;
  static const double iconLarge = 24;
  static const double proseMeasure = 72 * 8;
}

/// The single ledger canvas drawn behind every screen.
///
/// Both steps are multiples of the 4px base scale: a fine 32px rule with a
/// stronger 128px rule to keep the surface measured without becoming a
/// decoration. No gradients, glow, glass, or shadows are used.
abstract final class CodeDeckGrid {
  static const double minorStep = 32;
  static const double majorStep = 128;
}

abstract final class CodeDeckFonts {
  static const String sans = 'Geist';
  static const String mono = 'JetBrains Mono';
}

/// Typography scale; titles and numeric displays use JetBrains Mono.
abstract final class CodeDeckFontSize {
  static const double eyebrow = 11;
  static const double caption = 12;
  static const double body = 14;
  static const double h4 = 16;
  static const double h3 = 18;
  static const double h2 = 20;
  static const double h1 = 30;
  static const double display = 44;
}

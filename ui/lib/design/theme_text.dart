import 'package:material_ui/material_ui.dart';

import 'tokens.dart';

/// Typography scale for the Zinc Mono Ledger theme.
TextTheme codeDeckTextTheme(CodeDeckPalette palette) {
  const figures = [FontFeature.tabularFigures()];
  final mono = TextStyle(
    fontFamily: CodeDeckFonts.mono,
    fontFeatures: figures,
    color: palette.text,
  );
  final sans = TextStyle(fontFamily: CodeDeckFonts.sans, color: palette.text);
  return TextTheme(
    displayLarge: mono.copyWith(
      fontSize: CodeDeckFontSize.display,
      fontWeight: FontWeight.w700,
      height: 1.0,
    ),
    headlineLarge: mono.copyWith(
      fontSize: CodeDeckFontSize.h1,
      fontWeight: FontWeight.w700,
      height: 1.1,
      letterSpacing: -0.3,
    ),
    headlineMedium: sans.copyWith(
      fontSize: CodeDeckFontSize.h2,
      fontWeight: FontWeight.w600,
      height: 1.2,
      letterSpacing: -0.22,
    ),
    headlineSmall: sans.copyWith(
      fontSize: CodeDeckFontSize.h3,
      fontWeight: FontWeight.w600,
      height: 1.2,
      letterSpacing: -0.18,
    ),
    titleLarge: sans.copyWith(
      fontSize: CodeDeckFontSize.h4 + 2,
      fontWeight: FontWeight.w600,
      height: 1.2,
    ),
    titleMedium: sans.copyWith(
      fontSize: CodeDeckFontSize.h4,
      fontWeight: FontWeight.w600,
    ),
    bodyLarge: sans.copyWith(
      fontSize: CodeDeckFontSize.body,
      fontWeight: FontWeight.w400,
      height: 1.5,
    ),
    bodyMedium: sans.copyWith(
      fontSize: CodeDeckFontSize.caption,
      fontWeight: FontWeight.w400,
      height: 1.5,
      color: palette.text2,
    ),
    bodySmall: sans.copyWith(
      fontSize: CodeDeckFontSize.eyebrow,
      fontWeight: FontWeight.w400,
      height: 1.5,
      color: palette.text3,
    ),
    labelLarge: sans.copyWith(
      fontSize: CodeDeckFontSize.body,
      fontWeight: FontWeight.w500,
    ),
    labelMedium: mono.copyWith(
      fontSize: CodeDeckFontSize.caption,
      fontWeight: FontWeight.w500,
      color: palette.text2,
    ),
    labelSmall: mono.copyWith(
      fontSize: CodeDeckFontSize.eyebrow,
      fontWeight: FontWeight.w500,
      letterSpacing: 0.88,
      color: palette.text3,
    ),
  );
}

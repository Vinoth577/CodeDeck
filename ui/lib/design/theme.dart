import 'package:material_ui/material_ui.dart';

import 'tokens.dart';

/// Builds the Zinc Mono Ledger [ThemeData] for [brightness].
ThemeData buildCodeDeckTheme(Brightness brightness) {
  final palette = CodeDeckPalette.of(brightness);
  return ThemeData(
    useMaterial3: true,
    brightness: brightness,
    colorScheme: ColorScheme(
      brightness: brightness,
      primary: palette.primary,
      onPrimary: palette.onPrimary,
      secondary: palette.info,
      onSecondary: palette.surface,
      error: palette.fail,
      onError: const Color(0xFFFFFFFF),
      surface: palette.surface,
      onSurface: palette.text,
      outline: palette.border,
      outlineVariant: palette.borderStrong,
      scrim: palette.scrim,
    ),
    scaffoldBackgroundColor: palette.bg,
    canvasColor: palette.bg,
    fontFamily: CodeDeckFonts.sans,
    textTheme: _textTheme(palette),
    splashFactory: NoSplash.splashFactory,
    visualDensity: VisualDensity.standard,
    iconTheme: IconThemeData(
      color: palette.text2,
      size: CodeDeckLayout.iconMedium,
    ),
    dividerTheme: DividerThemeData(
      color: palette.border,
      thickness: 1,
      space: 1,
    ),
    appBarTheme: AppBarTheme(
      backgroundColor: palette.surface,
      foregroundColor: palette.text,
      elevation: 0,
      scrolledUnderElevation: 0,
      shadowColor: const Color(0x00000000),
      surfaceTintColor: const Color(0x00000000),
      centerTitle: false,
    ),
    cardTheme: CardThemeData(
      color: palette.surface,
      elevation: 0,
      shadowColor: const Color(0x00000000),
      surfaceTintColor: const Color(0x00000000),
      margin: EdgeInsets.zero,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(CodeDeckRadius.panel),
        side: BorderSide(color: palette.border),
      ),
    ),
    dialogTheme: DialogThemeData(
      backgroundColor: palette.surface,
      elevation: 0,
      shadowColor: const Color(0x00000000),
      surfaceTintColor: const Color(0x00000000),
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(CodeDeckRadius.dialog),
        side: BorderSide(color: palette.border),
      ),
    ),
    bottomSheetTheme: BottomSheetThemeData(
      backgroundColor: palette.surface,
      elevation: 0,
      modalElevation: 0,
      shadowColor: const Color(0x00000000),
      surfaceTintColor: const Color(0x00000000),
      shape: RoundedRectangleBorder(
        borderRadius: const BorderRadius.vertical(
          top: Radius.circular(CodeDeckRadius.sheetTop),
        ),
        side: BorderSide(color: palette.border),
      ),
    ),
    inputDecorationTheme: InputDecorationThemeData(
      filled: true,
      fillColor: palette.surfaceInset,
      contentPadding: const EdgeInsets.symmetric(
        horizontal: CodeDeckSpace.lg,
        vertical: CodeDeckSpace.md,
      ),
      hintStyle: TextStyle(
        color: palette.text3,
        fontSize: CodeDeckFontSize.body,
      ),
      labelStyle: TextStyle(
        color: palette.text2,
        fontSize: CodeDeckFontSize.body,
      ),
      enabledBorder: OutlineInputBorder(
        borderRadius: BorderRadius.circular(CodeDeckRadius.control),
        borderSide: BorderSide(color: palette.border),
      ),
      focusedBorder: OutlineInputBorder(
        borderRadius: BorderRadius.circular(CodeDeckRadius.control),
        borderSide: BorderSide(color: palette.borderStrong, width: 2),
      ),
      errorBorder: OutlineInputBorder(
        borderRadius: BorderRadius.circular(CodeDeckRadius.control),
        borderSide: BorderSide(color: palette.fail),
      ),
    ),
    filledButtonTheme: FilledButtonThemeData(style: _buttonStyle(palette)),
    elevatedButtonTheme: ElevatedButtonThemeData(
      style: _buttonStyle(palette).copyWith(
        backgroundColor: WidgetStatePropertyAll(palette.surface),
        foregroundColor: WidgetStatePropertyAll(palette.text),
        side: WidgetStatePropertyAll(BorderSide(color: palette.border)),
        elevation: const WidgetStatePropertyAll(0),
      ),
    ),
    outlinedButtonTheme: OutlinedButtonThemeData(
      style: _buttonStyle(palette).copyWith(
        backgroundColor: WidgetStatePropertyAll(palette.surface),
        foregroundColor: WidgetStatePropertyAll(palette.text),
        side: WidgetStatePropertyAll(BorderSide(color: palette.border)),
      ),
    ),
    textButtonTheme: TextButtonThemeData(
      style: ButtonStyle(
        foregroundColor: WidgetStateProperty.resolveWith(
          (states) => states.contains(WidgetState.disabled)
              ? palette.text3
              : palette.primary,
        ),
        elevation: const WidgetStatePropertyAll(0),
        shadowColor: const WidgetStatePropertyAll(Color(0x00000000)),
        textStyle: const WidgetStatePropertyAll(
          TextStyle(
            fontFamily: CodeDeckFonts.sans,
            fontSize: CodeDeckFontSize.body,
            fontWeight: FontWeight.w500,
          ),
        ),
        shape: WidgetStatePropertyAll(
          RoundedRectangleBorder(
            borderRadius: BorderRadius.circular(CodeDeckRadius.control),
          ),
        ),
      ),
    ),
    chipTheme: ChipThemeData(
      backgroundColor: palette.surfaceRaised,
      selectedColor: palette.primary.withValues(alpha: 0.10),
      disabledColor: palette.surfaceRaised,
      side: BorderSide(color: palette.border),
      shape: const StadiumBorder(),
      labelStyle: TextStyle(
        fontFamily: CodeDeckFonts.mono,
        fontSize: CodeDeckFontSize.eyebrow,
        letterSpacing: 0.88,
        color: palette.text2,
      ),
      padding: const EdgeInsets.symmetric(
        horizontal: CodeDeckSpace.sm,
        vertical: CodeDeckSpace.xs,
      ),
    ),
  );
}

ButtonStyle _buttonStyle(CodeDeckPalette palette) {
  return ButtonStyle(
    backgroundColor: WidgetStateProperty.resolveWith(
      (states) => states.contains(WidgetState.disabled)
          ? palette.surfaceRaised
          : palette.primary,
    ),
    foregroundColor: WidgetStateProperty.resolveWith(
      (states) => states.contains(WidgetState.disabled)
          ? palette.text3
          : palette.onPrimary,
    ),
    elevation: const WidgetStatePropertyAll(0),
    shadowColor: const WidgetStatePropertyAll(Color(0x00000000)),
    minimumSize: const WidgetStatePropertyAll(
      Size(0, CodeDeckLayout.controlHeightDesktop),
    ),
    padding: const WidgetStatePropertyAll(
      EdgeInsets.symmetric(
        horizontal: CodeDeckSpace.lg,
        vertical: CodeDeckSpace.md,
      ),
    ),
    textStyle: const WidgetStatePropertyAll(
      TextStyle(
        fontFamily: CodeDeckFonts.sans,
        fontSize: CodeDeckFontSize.body,
        fontWeight: FontWeight.w500,
      ),
    ),
    shape: WidgetStatePropertyAll(
      RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(CodeDeckRadius.control),
      ),
    ),
  );
}

TextTheme _textTheme(CodeDeckPalette palette) {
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

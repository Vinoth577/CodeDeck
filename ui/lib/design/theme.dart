import 'package:material_ui/material_ui.dart';

import 'tokens.dart';
import 'theme_buttons.dart';
import 'theme_text.dart';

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
    textTheme: codeDeckTextTheme(palette),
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
    filledButtonTheme: filledButtonTheme(palette),
    elevatedButtonTheme: elevatedButtonTheme(palette),
    outlinedButtonTheme: outlinedButtonTheme(palette),
    textButtonTheme: textButtonTheme(palette),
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

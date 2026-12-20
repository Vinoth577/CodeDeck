import 'package:material_ui/material_ui.dart';

import 'tokens.dart';

const _buttonTextStyle = WidgetStatePropertyAll(
  TextStyle(
    fontFamily: CodeDeckFonts.sans,
    fontSize: CodeDeckFontSize.body,
    fontWeight: FontWeight.w500,
  ),
);

/// Shared button shape and typography.
ButtonStyle codeDeckButtonStyle(CodeDeckPalette palette) {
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
    textStyle: _buttonTextStyle,
    shape: WidgetStatePropertyAll(
      RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(CodeDeckRadius.control),
      ),
    ),
  );
}

FilledButtonThemeData filledButtonTheme(CodeDeckPalette palette) =>
    FilledButtonThemeData(style: codeDeckButtonStyle(palette));

ElevatedButtonThemeData elevatedButtonTheme(CodeDeckPalette palette) =>
    ElevatedButtonThemeData(
      style: codeDeckButtonStyle(palette).copyWith(
        backgroundColor: WidgetStatePropertyAll(palette.surface),
        foregroundColor: WidgetStatePropertyAll(palette.text),
        side: WidgetStatePropertyAll(BorderSide(color: palette.border)),
        elevation: const WidgetStatePropertyAll(0),
      ),
    );

OutlinedButtonThemeData outlinedButtonTheme(CodeDeckPalette palette) =>
    OutlinedButtonThemeData(
      style: codeDeckButtonStyle(palette).copyWith(
        backgroundColor: WidgetStatePropertyAll(palette.surface),
        foregroundColor: WidgetStatePropertyAll(palette.text),
        side: WidgetStatePropertyAll(BorderSide(color: palette.border)),
      ),
    );

TextButtonThemeData textButtonTheme(CodeDeckPalette palette) =>
    TextButtonThemeData(
      style: ButtonStyle(
        foregroundColor: WidgetStateProperty.resolveWith(
          (states) => states.contains(WidgetState.disabled)
              ? palette.text3
              : palette.primary,
        ),
        elevation: const WidgetStatePropertyAll(0),
        shadowColor: const WidgetStatePropertyAll(Color(0x00000000)),
        textStyle: _buttonTextStyle,
        shape: WidgetStatePropertyAll(
          RoundedRectangleBorder(
            borderRadius: BorderRadius.circular(CodeDeckRadius.control),
          ),
        ),
      ),
    );

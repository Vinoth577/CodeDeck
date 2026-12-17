import 'package:codedeck/design/theme.dart';
import 'package:codedeck/design/tokens.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('buildCodeDeckTheme', () {
    test('dark theme is flat with hairline borders', () {
      final theme = buildCodeDeckTheme(Brightness.dark);
      expect(theme.brightness, Brightness.dark);
      expect(theme.scaffoldBackgroundColor, CodeDeckPalette.dark.bg);
      expect(theme.colorScheme.primary, CodeDeckPalette.dark.accent);
      expect(theme.cardTheme.elevation, 0);
      expect(theme.dialogTheme.elevation, 0);
      expect(theme.bottomSheetTheme.elevation, 0);
      expect(theme.appBarTheme.elevation, 0);
      expect(theme.textTheme.bodyLarge?.fontFamily, 'Geist');
      expect(theme.textTheme.labelSmall?.fontFamily, 'JetBrains Mono');
      expect(theme.textTheme.displayLarge?.fontSize, 40);
      expect(theme.textTheme.labelSmall?.letterSpacing, closeTo(0.88, 0.001));
    });

    test('light theme switches palette', () {
      final theme = buildCodeDeckTheme(Brightness.light);
      expect(theme.brightness, Brightness.light);
      expect(theme.scaffoldBackgroundColor, CodeDeckPalette.light.bg);
      expect(theme.colorScheme.primary, CodeDeckPalette.light.accent);
      expect(theme.textTheme.bodyLarge?.fontFamily, 'Geist');
    });
  });
}

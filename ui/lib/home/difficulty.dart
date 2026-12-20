import 'package:material_ui/material_ui.dart';

import '../design/primitives.dart';
import '../design/tokens.dart';

/// Foreground/background pair for a difficulty label.
@immutable
class DifficultyColors {
  const DifficultyColors({required this.foreground, required this.background});

  final Color foreground;
  final Color background;
}

/// One palette for every difficulty label (unknown falls back to neutral).
DifficultyColors difficultyColors(CodeDeckPalette palette, String? difficulty) {
  return switch (difficulty?.toLowerCase()) {
    'easy' => DifficultyColors(
      foreground: palette.pass,
      background: palette.progressEasy.withValues(alpha: 0.35),
    ),
    'medium' => DifficultyColors(
      foreground: palette.info,
      background: palette.progressMedium.withValues(alpha: 0.35),
    ),
    'hard' => DifficultyColors(
      foreground: palette.streak,
      background: palette.progressHard.withValues(alpha: 0.35),
    ),
    _ => DifficultyColors(
      foreground: palette.text2,
      background: palette.surfaceRaised,
    ),
  };
}

/// Difficulty label rendered as a pill.
class DifficultyBadge extends StatelessWidget {
  const DifficultyBadge({required this.label, super.key});

  final String? label;

  @override
  Widget build(BuildContext context) {
    final colors = difficultyColors(context.palette, label);
    return CodeDeckPill(
      label: label ?? 'Unknown',
      foreground: colors.foreground,
      background: colors.background,
    );
  }
}

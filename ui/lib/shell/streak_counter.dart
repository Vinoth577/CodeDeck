import 'package:material_ui/material_ui.dart';

import '../design/tokens.dart';
import 'shell_constants.dart';
import 'shell_glyph.dart';

/// Flame plus streak count; `null` renders the unknown placeholder.
class StreakCounter extends StatelessWidget {
  const StreakCounter({
    required this.count,
    this.glyphSize,
    this.fontSize,
    super.key,
  });

  final int? count;
  final double? glyphSize;
  final double? fontSize;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        ShellGlyph(
          kind: ShellGlyphKind.flame,
          color: palette.streak,
          size: glyphSize ?? ShellMetrics.headerGlyphSize,
        ),
        const SizedBox(width: CodeDeckSpace.xs + 2),
        Text(
          count?.toString() ?? ShellStrings.streakPlaceholder,
          style: TextStyle(
            color: palette.text,
            fontFamily: CodeDeckFonts.mono,
            fontSize: fontSize ?? CodeDeckFontSize.body,
            fontWeight: FontWeight.w700,
          ),
        ),
      ],
    );
  }
}

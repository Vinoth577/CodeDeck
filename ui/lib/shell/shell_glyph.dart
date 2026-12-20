import 'package:material_ui/material_ui.dart';

import 'shell_glyph_kind.dart';
import 'shell_glyph_painter.dart';

export 'shell_glyph_kind.dart';

/// Custom-painted shell icons so previews render without an icon font.
class ShellGlyph extends StatelessWidget {
  const ShellGlyph({
    required this.kind,
    required this.color,
    this.size = 18,
    super.key,
  });

  final ShellGlyphKind kind;
  final Color color;
  final double size;

  @override
  Widget build(BuildContext context) => SizedBox.square(
    dimension: size,
    child: CustomPaint(
      painter: ShellGlyphPainter(kind: kind, color: color),
    ),
  );
}

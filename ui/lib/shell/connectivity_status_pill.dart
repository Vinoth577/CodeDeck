import 'package:material_ui/material_ui.dart';

import '../design/tokens.dart';
import 'shell_constants.dart';
import 'shell_glyph.dart';
import 'shell_models.dart';

/// Fully rounded ONLINE/OFFLINE status pill shared by desktop and mobile shell.
class ConnectivityStatusPill extends StatelessWidget {
  const ConnectivityStatusPill({required this.connectivity, super.key});

  final ConnectivityStatus connectivity;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final online = connectivity == ConnectivityStatus.online;
    final color = online ? palette.pass : palette.fail;
    return Container(
      padding: const EdgeInsets.symmetric(
        horizontal: ShellMetrics.pillHorizontalPadding,
        vertical: ShellMetrics.pillVerticalPadding,
      ),
      decoration: BoxDecoration(
        color: palette.surfaceRaised,
        border: Border.all(color: palette.border),
        borderRadius: BorderRadius.circular(ShellMetrics.pillRadius),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          ShellGlyph(
            kind: online ? ShellGlyphKind.cloud : ShellGlyphKind.cloudOff,
            color: color,
            size: ShellMetrics.pillGlyphSize,
          ),
          const SizedBox(width: CodeDeckSpace.xs + 2),
          Text(
            online ? ShellStrings.online : ShellStrings.offline,
            style: TextStyle(
              color: color,
              fontFamily: CodeDeckFonts.mono,
              fontSize: CodeDeckFontSize.eyebrow,
              fontWeight: FontWeight.w600,
              letterSpacing: 0.5,
            ),
          ),
        ],
      ),
    );
  }
}

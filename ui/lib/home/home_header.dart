import 'package:material_ui/material_ui.dart';

import '../design/tokens.dart';
import '../shell/connectivity_status_pill.dart';
import '../shell/shell_glyph.dart';
import '../shell/shell_models.dart';

/// Compact mobile header: brand, connectivity status, and streak counter.
class HomeHeader extends StatelessWidget {
  const HomeHeader({
    required this.streakDays,
    required this.connectivity,
    this.compact = false,
    super.key,
  });

  final int streakDays;
  final ConnectivityStatus connectivity;
  final bool compact;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Container(
      height: 72,
      padding: EdgeInsets.symmetric(horizontal: compact ? 16 : 24),
      decoration: BoxDecoration(
        color: palette.surface,
        border: Border(bottom: BorderSide(color: palette.border)),
      ),
      child: Row(
        children: [
          Expanded(
            child: Text(
              'CodeDeck',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                color: palette.text,
                fontFamily: CodeDeckFonts.mono,
                fontWeight: FontWeight.w700,
                fontSize: compact ? 15 : 18,
              ),
            ),
          ),
          ConnectivityStatusPill(connectivity: connectivity),
          SizedBox(width: compact ? 12 : 24),
          ShellGlyph(
            kind: ShellGlyphKind.flame,
            color: palette.streak,
            size: 18,
          ),
          const SizedBox(width: 6),
          Text(
            '$streakDays',
            style: TextStyle(
              color: palette.text,
              fontFamily: CodeDeckFonts.mono,
              fontSize: CodeDeckFontSize.h3,
              fontWeight: FontWeight.w700,
            ),
          ),
          const SizedBox(width: 4),
        ],
      ),
    );
  }
}

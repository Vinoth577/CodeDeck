import 'package:material_ui/material_ui.dart';

import '../design/tokens.dart';

class HomeHeader extends StatelessWidget {
  const HomeHeader({required this.streakDays, this.compact = false, super.key});

  final int streakDays;
  final bool compact;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Container(
      height: 72,
      padding: EdgeInsets.symmetric(horizontal: compact ? 16 : 24),
      decoration: BoxDecoration(
        color: palette.surface.withValues(alpha: 0.94),
        border: Border(bottom: BorderSide(color: palette.border)),
      ),
      child: Row(
        children: [
          Text(
            'CodeDeck',
            style: TextStyle(
              color: palette.text,
              fontFamily: CodeDeckFonts.mono,
              fontWeight: FontWeight.w700,
              fontSize: compact ? 15 : 18,
            ),
          ),
          const Spacer(),
          Flexible(
            child: ConstrainedBox(
              constraints: BoxConstraints(maxWidth: compact ? 220 : 360),
              child: _SearchHint(compact: compact),
            ),
          ),
          SizedBox(width: compact ? 12 : 24),
          Icon(Icons.local_fire_department, color: palette.streak, size: 20),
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

class _SearchHint extends StatelessWidget {
  const _SearchHint({required this.compact});

  final bool compact;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Container(
      height: 40,
      padding: const EdgeInsets.symmetric(horizontal: 12),
      decoration: BoxDecoration(
        color: palette.surfaceInset,
        border: Border.all(color: palette.border),
        borderRadius: BorderRadius.circular(CodeDeckRadius.control),
      ),
      child: Row(
        children: [
          Icon(Icons.search, size: 18, color: palette.text3),
          const SizedBox(width: 9),
          Expanded(
            child: Text(
              'Search problems',
              style: TextStyle(color: palette.text3, fontSize: 13),
            ),
          ),
          if (!compact)
            Text(
              'CTRL + K',
              style: TextStyle(
                color: palette.text3,
                fontFamily: CodeDeckFonts.mono,
                fontSize: CodeDeckFontSize.eyebrow,
              ),
            ),
        ],
      ),
    );
  }
}

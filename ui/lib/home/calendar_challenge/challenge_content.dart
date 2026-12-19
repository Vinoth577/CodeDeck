import 'package:material_ui/material_ui.dart';

import '../../design/tokens.dart';
import 'calendar_challenge_card.dart';
import 'calendar_challenge_glyph.dart';

class UnavailableChallengeContent extends StatelessWidget {
  const UnavailableChallengeContent({
    super.key,
    required this.message,
    required this.onRetry,
  });

  final String? message;
  final VoidCallback onRetry;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Container(
      padding: const EdgeInsets.all(CodeDeckSpace.md),
      decoration: BoxDecoration(
        color: palette.surfaceInset,
        border: Border.all(color: palette.border),
        borderRadius: BorderRadius.circular(CodeDeckRadius.control),
      ),
      child: Row(
        children: [
          CalendarChallengeGlyph(
            kind: CalendarChallengeGlyphKind.cloudOff,
            color: palette.text3,
          ),
          const SizedBox(width: CodeDeckSpace.sm),
          Expanded(
            child: Text(
              message ?? 'Challenge data is unavailable.',
              style: TextStyle(
                color: palette.text2,
                fontSize: CodeDeckFontSize.caption,
              ),
            ),
          ),
          TextButton(onPressed: onRetry, child: const Text('Retry')),
        ],
      ),
    );
  }
}

class AvailableChallengeContent extends StatelessWidget {
  const AvailableChallengeContent({
    super.key,
    required this.challenge,
    required this.onSolve,
    required this.bookmarked,
    required this.starred,
    required this.onBookmark,
    required this.onStar,
  });

  final CalendarChallengeData challenge;
  final VoidCallback onSolve;
  final bool bookmarked;
  final bool starred;
  final VoidCallback onBookmark;
  final VoidCallback onStar;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final compact = MediaQuery.sizeOf(context).width < 480;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Text(
          challenge.title,
          style: TextStyle(
            color: palette.text,
            fontFamily: CodeDeckFonts.mono,
            fontSize: CodeDeckFontSize.h3,
            fontWeight: FontWeight.w700,
          ),
        ),
        const SizedBox(height: CodeDeckSpace.xs),
        Text(
          challenge.summary,
          maxLines: compact ? 1 : 2,
          overflow: TextOverflow.ellipsis,
          style: TextStyle(
            color: palette.text2,
            fontSize: CodeDeckFontSize.body,
          ),
        ),
        const SizedBox(height: CodeDeckSpace.md),
        Wrap(
          spacing: CodeDeckSpace.sm,
          runSpacing: CodeDeckSpace.sm,
          children: [
            _Badge(
              label: challenge.difficultyLabel,
              color: challenge.difficulty.foreground(palette),
              fill: challenge.difficulty.background(palette),
            ),
            _Badge(
              label: challenge.topic,
              color: palette.text2,
              fill: palette.surfaceRaised,
            ),
          ],
        ),
        const SizedBox(height: CodeDeckSpace.lg),
        Row(
          children: [
            Expanded(
              child: FilledButton(
                onPressed: onSolve,
                style: FilledButton.styleFrom(
                  backgroundColor: palette.primary,
                  foregroundColor: palette.onPrimary,
                  minimumSize: const Size.fromHeight(
                    CodeDeckLayout.controlHeightMobile,
                  ),
                  shape: RoundedRectangleBorder(
                    borderRadius: BorderRadius.circular(CodeDeckRadius.control),
                  ),
                ),
                child: SizedBox(
                  height: CodeDeckLayout.controlHeightMobile - CodeDeckSpace.xl,
                  child: Center(
                    child: Row(
                      mainAxisSize: MainAxisSize.min,
                      children: [
                        const Text('Solve Challenge'),
                        const SizedBox(width: CodeDeckSpace.sm),
                        CalendarChallengeGlyph(
                          kind: CalendarChallengeGlyphKind.arrowForward,
                          color: palette.onPrimary,
                          size: 16,
                        ),
                      ],
                    ),
                  ),
                ),
              ),
            ),
            const SizedBox(width: CodeDeckSpace.sm),
            _ToggleAction(
              icon: CalendarChallengeGlyphKind.bookmark,
              selected: bookmarked,
              tooltip: 'Bookmark challenge',
              onPressed: onBookmark,
            ),
            const SizedBox(width: CodeDeckSpace.sm),
            _ToggleAction(
              icon: CalendarChallengeGlyphKind.star,
              selected: starred,
              tooltip: 'Star challenge',
              onPressed: onStar,
            ),
          ],
        ),
      ],
    );
  }
}

class _Badge extends StatelessWidget {
  const _Badge({required this.label, required this.color, required this.fill});

  final String label;
  final Color color;
  final Color fill;

  @override
  Widget build(BuildContext context) => Container(
    padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 5),
    decoration: BoxDecoration(
      color: fill,
      borderRadius: BorderRadius.circular(999),
    ),
    child: Text(
      label,
      style: TextStyle(
        color: color,
        fontSize: CodeDeckFontSize.caption,
        fontWeight: FontWeight.w500,
      ),
    ),
  );
}

class _ToggleAction extends StatelessWidget {
  const _ToggleAction({
    required this.icon,
    required this.selected,
    required this.tooltip,
    required this.onPressed,
  });

  final CalendarChallengeGlyphKind icon;
  final bool selected;
  final String tooltip;
  final VoidCallback onPressed;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return IconButton(
      tooltip: tooltip,
      onPressed: onPressed,
      icon: CalendarChallengeGlyph(
        kind: icon,
        color: palette.text2,
        filled: selected,
      ),
      style: IconButton.styleFrom(
        foregroundColor: palette.text2,
        backgroundColor: palette.surfaceRaised,
        side: BorderSide(color: palette.border),
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(CodeDeckRadius.control),
        ),
        minimumSize: const Size.square(CodeDeckLayout.controlHeightMobile),
      ),
    );
  }
}

extension on ChallengeDifficulty {
  Color foreground(CodeDeckPalette palette) => switch (this) {
    ChallengeDifficulty.easy => palette.pass,
    ChallengeDifficulty.medium => palette.info,
    ChallengeDifficulty.hard => palette.streak,
  };

  Color background(CodeDeckPalette palette) => switch (this) {
    ChallengeDifficulty.easy => palette.progressEasy.withValues(alpha: 0.35),
    ChallengeDifficulty.medium => palette.progressMedium.withValues(
      alpha: 0.35,
    ),
    ChallengeDifficulty.hard => palette.progressHard.withValues(alpha: 0.35),
  };
}

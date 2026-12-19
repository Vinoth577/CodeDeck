import 'package:material_ui/material_ui.dart';

import '../../design/tokens.dart';
import 'calendar_challenge_card.dart';
import 'calendar_challenge_glyph.dart';
import 'challenge_content.dart';

class ChallengeSection extends StatelessWidget {
  const ChallengeSection({
    super.key,
    required this.challenge,
    required this.unavailableMessage,
    required this.onRetry,
    required this.onSolve,
    required this.bookmarked,
    required this.starred,
    required this.onBookmark,
    required this.onStar,
  });

  final CalendarChallengeData? challenge;
  final String? unavailableMessage;
  final VoidCallback onRetry;
  final VoidCallback onSolve;
  final bool bookmarked;
  final bool starred;
  final VoidCallback onBookmark;
  final VoidCallback onStar;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Row(
          children: [
            Expanded(
              child: Text(
                "TODAY'S CHALLENGE",
                style: TextStyle(
                  color: palette.text2,
                  fontFamily: CodeDeckFonts.mono,
                  fontSize: CodeDeckFontSize.eyebrow,
                  letterSpacing: 0.4,
                ),
              ),
            ),
            if (challenge != null) ...[
              CalendarChallengeGlyph(
                kind: CalendarChallengeGlyphKind.clock,
                color: palette.text3,
                size: 14,
              ),
              const SizedBox(width: CodeDeckSpace.xs),
              Text(
                challenge!.countdown,
                style: TextStyle(
                  color: palette.text2,
                  fontFamily: CodeDeckFonts.mono,
                  fontSize: CodeDeckFontSize.caption,
                ),
              ),
            ],
          ],
        ),
        const SizedBox(height: CodeDeckSpace.md),
        if (challenge == null)
          UnavailableChallengeContent(
            message: unavailableMessage,
            onRetry: onRetry,
          )
        else
          AvailableChallengeContent(
            challenge: challenge!,
            onSolve: onSolve,
            bookmarked: bookmarked,
            starred: starred,
            onBookmark: onBookmark,
            onStar: onStar,
          ),
      ],
    );
  }
}

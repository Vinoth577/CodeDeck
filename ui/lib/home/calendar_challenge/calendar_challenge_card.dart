import 'package:material_ui/material_ui.dart';

import '../../design/tokens.dart';
import 'calendar_month_view.dart';
import 'challenge_section.dart';

class CalendarChallengeData {
  const CalendarChallengeData({
    required this.title,
    required this.summary,
    required this.difficulty,
    required this.difficultyLabel,
    required this.topic,
    required this.countdown,
  });

  final String title;
  final String summary;
  final ChallengeDifficulty difficulty;
  final String difficultyLabel;
  final String topic;
  final String countdown;
}

enum ChallengeDifficulty { easy, medium, hard }

class CalendarChallengeCard extends StatelessWidget {
  const CalendarChallengeCard({
    required this.month,
    required this.today,
    required this.activeDates,
    required this.onPreviousMonth,
    required this.onNextMonth,
    required this.onSelectDate,
    required this.activeDayCount,
    required this.challenge,
    required this.onRetry,
    required this.onSolve,
    required this.bookmarked,
    required this.starred,
    required this.onBookmark,
    required this.onStar,
    this.unavailableMessage,
    super.key,
  });

  final DateTime month;
  final DateTime today;
  final Set<DateTime> activeDates;
  final VoidCallback onPreviousMonth;
  final VoidCallback onNextMonth;
  final ValueChanged<DateTime> onSelectDate;
  final int activeDayCount;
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
    return Container(
      decoration: BoxDecoration(
        color: palette.surface,
        border: Border.all(color: palette.border),
        borderRadius: BorderRadius.circular(CodeDeckRadius.panel),
      ),
      clipBehavior: Clip.antiAlias,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Padding(
            padding: const EdgeInsets.all(CodeDeckSpace.lg),
            child: CalendarMonthView(
              month: month,
              today: today,
              activeDates: activeDates,
              activeDayCount: activeDayCount,
              onPreviousMonth: onPreviousMonth,
              onNextMonth: onNextMonth,
              onSelectDate: onSelectDate,
            ),
          ),
          Divider(height: 1, thickness: 1, color: palette.border),
          Padding(
            padding: const EdgeInsets.all(CodeDeckSpace.lg),
            child: ChallengeSection(
              challenge: challenge,
              unavailableMessage: unavailableMessage,
              onRetry: onRetry,
              onSolve: onSolve,
              bookmarked: bookmarked,
              starred: starred,
              onBookmark: onBookmark,
              onStar: onStar,
            ),
          ),
        ],
      ),
    );
  }
}

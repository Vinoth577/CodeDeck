import 'package:material_ui/material_ui.dart';

/// Today's challenge shown beside the calendar.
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

/// Values rendered by the calendar/challenge card.
@immutable
class CalendarChallengeViewState {
  const CalendarChallengeViewState({
    required this.month,
    required this.today,
    required this.selectedDate,
    required this.activeDates,
    required this.activeDayCount,
    this.challenge,
    this.unavailableMessage,
    this.bookmarked = false,
    this.starred = false,
  });

  final DateTime month;
  final DateTime today;
  final DateTime selectedDate;
  final Set<DateTime> activeDates;
  final int activeDayCount;
  final CalendarChallengeData? challenge;
  final String? unavailableMessage;
  final bool bookmarked;
  final bool starred;
}

/// Callbacks for the calendar/challenge card.
///
/// A `null` action disables its control instead of silently doing nothing.
@immutable
class CalendarChallengeActions {
  const CalendarChallengeActions({
    required this.onPreviousMonth,
    required this.onNextMonth,
    required this.onSelectDate,
    this.onRetry,
    this.onSolve,
    this.onBookmark,
    this.onStar,
  });

  final VoidCallback onPreviousMonth;
  final VoidCallback onNextMonth;
  final ValueChanged<DateTime> onSelectDate;
  final VoidCallback? onRetry;
  final VoidCallback? onSolve;
  final VoidCallback? onBookmark;
  final VoidCallback? onStar;
}

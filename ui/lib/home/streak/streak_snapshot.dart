/// Activity state for one day in the seven-day streak strip.
enum StreakDayState { completed, today, inactive }

class StreakDay {
  const StreakDay({required this.label, required this.state});

  final String label;
  final StreakDayState state;
}

/// Values shown by [StreakCard]. A null metric is rendered as unknown.
class StreakSnapshot {
  const StreakSnapshot({
    required this.hasAttempts,
    required this.days,
    this.currentStreak,
    this.bestStreak,
  });

  final bool hasAttempts;
  final int? currentStreak;
  final int? bestStreak;
  final List<StreakDay> days;
}

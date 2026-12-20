import 'package:material_ui/material_ui.dart';

import '../../design/tokens.dart';
import 'streak_glyph.dart';
import 'streak_snapshot.dart';

export 'streak_snapshot.dart';
export 'streak_glyph.dart' show StreakCheckIcon, StreakFlameIcon;

/// Reusable streak summary. All account metrics and day states are inputs.
class StreakCard extends StatelessWidget {
  const StreakCard({required this.snapshot, super.key});

  final StreakSnapshot snapshot;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Container(
      padding: const EdgeInsets.all(CodeDeckSpace.lg),
      decoration: BoxDecoration(
        color: palette.surface,
        border: Border.all(color: palette.border),
        borderRadius: BorderRadius.circular(CodeDeckRadius.panel),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          _StreakHeader(snapshot: snapshot),
          const SizedBox(height: CodeDeckSpace.xl),
          if (snapshot.hasAttempts)
            _StreakMetric(snapshot: snapshot)
          else
            const _FirstRunMessage(),
          const SizedBox(height: CodeDeckSpace.xl),
          _StreakWeek(days: snapshot.days, inactiveOnly: !snapshot.hasAttempts),
        ],
      ),
    );
  }
}

class _StreakHeader extends StatelessWidget {
  const _StreakHeader({required this.snapshot});

  final StreakSnapshot snapshot;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final best = snapshot.bestStreak == null
        ? 'UNKNOWN'
        : '${snapshot.bestStreak}D';
    return Row(
      children: [
        Text('STREAK', style: _eyebrow(palette.text3)),
        const Spacer(),
        Flexible(
          child: Text(
            'BEST: $best · 7-DAY ACTIVITY',
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            textAlign: TextAlign.end,
            style: _eyebrow(palette.text3),
          ),
        ),
      ],
    );
  }
}

class _StreakMetric extends StatelessWidget {
  const _StreakMetric({required this.snapshot});

  final StreakSnapshot snapshot;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final count = snapshot.currentStreak?.toString() ?? 'unknown';
    return Row(
      children: [
        StreakFlameIcon(color: palette.streak, size: CodeDeckLayout.iconLarge),
        const SizedBox(width: CodeDeckSpace.md),
        Flexible(
          child: Text.rich(
            TextSpan(
              children: [
                TextSpan(
                  text: count,
                  style: TextStyle(
                    color: palette.text,
                    fontFamily: CodeDeckFonts.mono,
                    fontSize: CodeDeckFontSize.display,
                    fontWeight: FontWeight.w700,
                    height: 1,
                  ),
                ),
                if (snapshot.currentStreak != null)
                  TextSpan(
                    text: ' day streak',
                    style: TextStyle(
                      color: palette.text2,
                      fontFamily: CodeDeckFonts.sans,
                      fontSize: CodeDeckFontSize.body,
                    ),
                  ),
              ],
            ),
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
          ),
        ),
      ],
    );
  }
}

class _FirstRunMessage extends StatelessWidget {
  const _FirstRunMessage();

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Text(
      'Complete your first practice to start a streak.',
      style: TextStyle(color: palette.text2, fontSize: CodeDeckFontSize.body),
    );
  }
}

class _StreakWeek extends StatelessWidget {
  const _StreakWeek({required this.days, required this.inactiveOnly});

  final List<StreakDay> days;
  final bool inactiveOnly;

  @override
  Widget build(BuildContext context) => Row(
    children: [
      for (final day in days)
        Expanded(
          child: Padding(
            padding: const EdgeInsets.symmetric(horizontal: CodeDeckSpace.xs),
            child: _StreakDayTile(
              day: day,
              state: inactiveOnly ? StreakDayState.inactive : day.state,
            ),
          ),
        ),
    ],
  );
}

class _StreakDayTile extends StatelessWidget {
  const _StreakDayTile({required this.day, required this.state});

  final StreakDay day;
  final StreakDayState state;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final completed = state == StreakDayState.completed;
    final today = state == StreakDayState.today;
    final indicator = completed
        ? StreakCheckIcon(color: palette.pass)
        : today
        ? StreakFlameIcon(color: palette.streak)
        : const SizedBox.square(dimension: CodeDeckLayout.iconSmall);
    return Column(
      children: [
        Text(
          day.label,
          style: TextStyle(
            color: palette.text3,
            fontFamily: CodeDeckFonts.mono,
            fontSize: CodeDeckFontSize.caption,
          ),
        ),
        const SizedBox(height: CodeDeckSpace.sm),
        Container(
          width: 40,
          height: 40,
          decoration: BoxDecoration(
            color: completed
                ? palette.progressEasy.withValues(alpha: 0.45)
                : today
                ? palette.streak.withValues(alpha: 0.10)
                : palette.surfaceInset,
            border: Border.all(
              color: completed
                  ? palette.progressEasy
                  : today
                  ? palette.streak
                  : palette.border,
              width: today ? 1.5 : 1,
            ),
            borderRadius: BorderRadius.circular(CodeDeckRadius.control),
          ),
          child: Center(child: indicator),
        ),
      ],
    );
  }
}

TextStyle _eyebrow(Color color) => TextStyle(
  color: color,
  fontFamily: CodeDeckFonts.mono,
  fontSize: CodeDeckFontSize.eyebrow,
  fontWeight: FontWeight.w600,
  letterSpacing: 0.9,
);

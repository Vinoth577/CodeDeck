import 'package:material_ui/material_ui.dart';

import '../../design/tokens.dart';
import 'stats_snapshot.dart';

class StatsMetricTile extends StatelessWidget {
  const StatsMetricTile({
    required this.label,
    required this.value,
    this.note,
    this.noteColor,
    this.compact = false,
    super.key,
  });

  final String label;
  final String value;
  final String? note;
  final Color? noteColor;
  final bool compact;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Container(
      constraints: const BoxConstraints(minHeight: 152),
      padding: const EdgeInsets.all(CodeDeckSpace.md),
      decoration: BoxDecoration(
        color: palette.surface,
        border: Border.all(color: palette.border),
        borderRadius: BorderRadius.circular(CodeDeckRadius.control),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        mainAxisAlignment: MainAxisAlignment.spaceBetween,
        children: [
          Text(
            label,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(
              color: palette.text2,
              fontFamily: CodeDeckFonts.mono,
              fontSize: CodeDeckFontSize.eyebrow,
              letterSpacing: 0.4,
            ),
          ),
          Text(
            value,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(
              color: palette.text,
              fontFamily: CodeDeckFonts.mono,
              fontSize: compact ? 26 : 28,
              fontWeight: FontWeight.w700,
            ),
          ),
          if (note != null)
            Container(
              padding: const EdgeInsets.symmetric(
                horizontal: CodeDeckSpace.sm,
                vertical: CodeDeckSpace.xs,
              ),
              decoration: BoxDecoration(
                color: palette.surfaceRaised,
                borderRadius: BorderRadius.circular(999),
              ),
              child: Text(
                note!,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  color: noteColor ?? palette.text2,
                  fontSize: CodeDeckFontSize.caption,
                  fontFamily: CodeDeckFonts.mono,
                ),
              ),
            ),
        ],
      ),
    );
  }
}

class StatsAttemptedMetric extends StatelessWidget {
  const StatsAttemptedMetric({
    required this.stats,
    this.compact = false,
    super.key,
  });

  final StatsSnapshot? stats;
  final bool compact;

  @override
  Widget build(BuildContext context) {
    final value = stats?.attemptedThisWeek;
    return StatsMetricTile(
      label: 'ATTEMPTED',
      value: stats?.attempted?.toString() ?? '—',
      note: value == null || value == 0 ? null : '+$value this week',
      compact: compact,
    );
  }
}

class StatsAccuracyMetric extends StatelessWidget {
  const StatsAccuracyMetric({
    required this.stats,
    this.compact = false,
    super.key,
  });

  final StatsSnapshot? stats;
  final bool compact;

  @override
  Widget build(BuildContext context) {
    final change = stats?.accuracyChange;
    return StatsMetricTile(
      label: 'ACCURACY',
      value: stats?.accuracy == null
          ? '—'
          : '${stats!.accuracy!.toStringAsFixed(1)}%',
      note: change == null
          ? null
          : change == 0
          ? '0.0%'
          : '${change > 0 ? '↑' : '↓'} ${change > 0 ? '+' : ''}'
                '${change.toStringAsFixed(1)}%',
      noteColor: change == null || change == 0
          ? context.palette.text2
          : change > 0
          ? context.palette.pass
          : context.palette.fail,
      compact: compact,
    );
  }
}

import 'package:material_ui/material_ui.dart';

import '../../design/tokens.dart';
import 'circle_check_icon.dart';
import 'stats_snapshot.dart';

class StatsSolvedMetric extends StatelessWidget {
  const StatsSolvedMetric({
    required this.stats,
    this.compact = false,
    super.key,
  });

  final StatsSnapshot? stats;
  final bool compact;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final categoriesAvailable =
        stats?.easySolved != null &&
        stats?.mediumSolved != null &&
        stats?.hardSolved != null;
    final breakdown = categoriesAvailable
        ? 'Easy ${stats!.easySolved} · Med ${stats!.mediumSolved} · '
              'Hard ${stats!.hardSolved}'
        : 'Breakdown unavailable';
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
        children: [
          Row(
            children: [
              CircleCheckIcon(
                size: CodeDeckLayout.iconSmall,
                color: palette.text2,
              ),
              const SizedBox(width: CodeDeckSpace.xs),
              Text(
                'SOLVED',
                style: TextStyle(
                  color: palette.text2,
                  fontFamily: CodeDeckFonts.mono,
                  fontSize: CodeDeckFontSize.eyebrow,
                  letterSpacing: 0.4,
                ),
              ),
            ],
          ),
          const SizedBox(height: CodeDeckSpace.sm),
          Text(
            stats?.solved?.toString() ?? '—',
            style: TextStyle(
              color: palette.text,
              fontFamily: CodeDeckFonts.mono,
              fontSize: compact ? 26 : 28,
              fontWeight: FontWeight.w700,
            ),
          ),
          const SizedBox(height: CodeDeckSpace.xs),
          Text(breakdown, style: TextStyle(color: palette.text2, fontSize: 12)),
          const SizedBox(height: CodeDeckSpace.md),
          StatsSolvedBar(stats: stats),
        ],
      ),
    );
  }
}

class StatsSolvedBar extends StatelessWidget {
  const StatsSolvedBar({required this.stats, super.key});

  final StatsSnapshot? stats;

  @override
  Widget build(BuildContext context) {
    final values = [stats?.easySolved, stats?.mediumSolved, stats?.hardSolved];
    if (values.any((value) => value == null)) {
      return Text(
        'Progress unavailable',
        style: TextStyle(color: context.palette.text3, fontSize: 12),
      );
    }
    final total = values.fold<int>(0, (sum, value) => sum + value!);
    if (total == 0) {
      return ClipRRect(
        borderRadius: BorderRadius.circular(CodeDeckRadius.control),
        child: LinearProgressIndicator(
          value: 0,
          minHeight: 5,
          backgroundColor: context.palette.surfaceRaised,
          color: context.palette.pass,
        ),
      );
    }
    final colors = [
      context.palette.progressEasy,
      context.palette.progressMedium,
      context.palette.progressHard,
    ];
    return ClipRRect(
      borderRadius: BorderRadius.circular(CodeDeckRadius.control),
      child: Row(
        children: [
          for (var i = 0; i < values.length; i++) ...[
            if (i > 0) const SizedBox(width: 2),
            Expanded(
              flex: values[i]!,
              child: ColoredBox(
                color: colors[i],
                child: const SizedBox(height: 5),
              ),
            ),
          ],
        ],
      ),
    );
  }
}

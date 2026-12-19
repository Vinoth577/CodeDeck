import 'package:material_ui/material_ui.dart';

import '../../design/tokens.dart';
import 'solved_metric.dart';
import 'stats_metrics.dart';
import 'stats_snapshot.dart';

export 'stats_snapshot.dart';

/// Home stats panel. Values are optional until the account data is available.
class StatsCard extends StatelessWidget {
  const StatsCard({super.key, this.stats});

  final StatsSnapshot? stats;

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.all(CodeDeckSpace.lg),
      decoration: BoxDecoration(
        color: context.palette.bg,
        border: Border.all(color: context.palette.border),
        borderRadius: BorderRadius.circular(CodeDeckRadius.panel),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            'STATS',
            style: TextStyle(
              color: context.palette.text3,
              fontFamily: CodeDeckFonts.mono,
              fontSize: CodeDeckFontSize.eyebrow,
              fontWeight: FontWeight.w600,
              letterSpacing: 0.9,
            ),
          ),
          const SizedBox(height: CodeDeckSpace.md),
          LayoutBuilder(
            builder: (context, constraints) {
              if (constraints.maxWidth < 480) {
                return Column(
                  children: [
                    StatsSolvedMetric(stats: stats, compact: true),
                    const SizedBox(height: CodeDeckSpace.md),
                    Row(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Expanded(
                          child: StatsAttemptedMetric(
                            stats: stats,
                            compact: true,
                          ),
                        ),
                        const SizedBox(width: CodeDeckSpace.md),
                        Expanded(
                          child: StatsAccuracyMetric(
                            stats: stats,
                            compact: true,
                          ),
                        ),
                      ],
                    ),
                  ],
                );
              }
              return Row(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Expanded(child: StatsSolvedMetric(stats: stats)),
                  const SizedBox(width: CodeDeckSpace.md),
                  Expanded(child: StatsAttemptedMetric(stats: stats)),
                  const SizedBox(width: CodeDeckSpace.md),
                  Expanded(child: StatsAccuracyMetric(stats: stats)),
                ],
              );
            },
          ),
        ],
      ),
    );
  }
}

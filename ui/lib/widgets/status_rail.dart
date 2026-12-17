import 'package:material_ui/material_ui.dart';

import '../design/tokens.dart';

/// Persistent mono status rail: `STRK 0 · TODAY 0 · SYNC IDLE · JOBS 0`.
class StatusRail extends StatelessWidget {
  const StatusRail({
    super.key,
    required this.streak,
    required this.today,
    required this.sync,
    required this.jobs,
    this.showBottomBorder = true,
  });

  final int streak;
  final String today;
  final String sync;
  final int jobs;
  final bool showBottomBorder;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final style = Theme.of(context).textTheme.labelSmall!
        .copyWith(color: palette.text3);
    return Container(
      height: CodeDeckLayout.statusRailHeight,
      padding: const EdgeInsets.symmetric(horizontal: CodeDeckSpace.lg),
      decoration: BoxDecoration(
        color: palette.surface,
        border: showBottomBorder
            ? Border(bottom: BorderSide(color: palette.border))
            : null,
      ),
      alignment: Alignment.centerLeft,
      child: SingleChildScrollView(
        scrollDirection: Axis.horizontal,
        child: Text(
          'STRK $streak · TODAY $today · SYNC $sync · JOBS $jobs',
          style: style,
        ),
      ),
    );
  }
}

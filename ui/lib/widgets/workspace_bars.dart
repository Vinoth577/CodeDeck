import 'dart:io';

import 'package:material_ui/material_ui.dart';

import '../design/tokens.dart';

class WorkspaceTopBar extends StatelessWidget {
  const WorkspaceTopBar({
    required this.section,
    required this.onSearch,
    super.key,
  });

  final String section;
  final VoidCallback onSearch;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final textTheme = Theme.of(context).textTheme;
    final compact = MediaQuery.sizeOf(context).width < 1100;
    return Container(
      height: 56,
      padding: EdgeInsets.symmetric(
        horizontal: compact ? CodeDeckSpace.md : CodeDeckSpace.xl,
      ),
      decoration: BoxDecoration(
        color: palette.bg,
        border: Border(bottom: BorderSide(color: palette.border)),
      ),
      child: Row(
        children: [
          Text('CODEDECK', style: textTheme.labelSmall),
          const Padding(
            padding: EdgeInsets.symmetric(horizontal: CodeDeckSpace.md),
            child: Text('/'),
          ),
          Text(section.toUpperCase(), style: textTheme.labelSmall),
          const Spacer(),
          OutlinedButton.icon(
            onPressed: onSearch,
            icon: const Icon(Icons.search, size: 14),
            label: Text(
              Platform.isMacOS ? '⌘ K' : 'CTRL K',
              style: textTheme.labelSmall,
            ),
          ),
          if (!compact) ...[
            const SizedBox(width: CodeDeckSpace.xl),
            const _JobStatus(),
            const SizedBox(width: CodeDeckSpace.lg),
            Text('STREAK  — DAYS', style: textTheme.labelSmall),
          ],
        ],
      ),
    );
  }
}

class _JobStatus extends StatelessWidget {
  const _JobStatus();

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Container(
      padding: const EdgeInsets.symmetric(
        horizontal: CodeDeckSpace.md,
        vertical: CodeDeckSpace.sm,
      ),
      decoration: BoxDecoration(
        border: Border.all(color: palette.border),
        borderRadius: BorderRadius.circular(CodeDeckRadius.control),
      ),
      child: Row(
        children: [
          Icon(Icons.circle, size: 6, color: palette.text3),
          const SizedBox(width: CodeDeckSpace.sm),
          Text(
            'JOBS NOT CONNECTED',
            style: Theme.of(context).textTheme.labelSmall,
          ),
        ],
      ),
    );
  }
}

class WorkspaceFooter extends StatelessWidget {
  const WorkspaceFooter({super.key});

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final theme = Theme.of(context);
    return Container(
      height: 48,
      padding: const EdgeInsets.symmetric(horizontal: CodeDeckSpace.xl),
      decoration: BoxDecoration(
        color: palette.surface,
        border: Border(top: BorderSide(color: palette.border)),
      ),
      child: Row(
        children: [
          Text('TODAY  — COMPLETED', style: theme.textTheme.labelSmall),
          const SizedBox(width: CodeDeckSpace.xxl),
          Expanded(
            child: Text(
              'CORPUS BUNDLED  ·  SYNC NOT AVAILABLE YET',
              style: theme.textTheme.labelSmall?.copyWith(color: palette.text3),
              overflow: TextOverflow.ellipsis,
            ),
          ),
          const SizedBox(width: CodeDeckSpace.md),
          Text(
            'JOB CENTRE NOT CONNECTED',
            style: theme.textTheme.labelSmall?.copyWith(color: palette.text3),
          ),
        ],
      ),
    );
  }
}

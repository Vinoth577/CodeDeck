part of '../screens/practice_screen.dart';

class _ProblemList extends StatelessWidget {
  const _ProblemList({required this.problems});

  final List<BridgeProblem> problems;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Container(
      decoration: BoxDecoration(
        color: palette.surface,
        border: Border.all(color: palette.border),
        borderRadius: BorderRadius.circular(CodeDeckRadius.panel),
      ),
      child: Column(
        children: [
          for (var index = 0; index < problems.length; index++) ...[
            _ProblemRow(problem: problems[index]),
            if (index != problems.length - 1)
              Divider(color: palette.border, height: 1),
          ],
        ],
      ),
    );
  }
}

class _ProblemRow extends StatelessWidget {
  const _ProblemRow({required this.problem});

  final BridgeProblem problem;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final theme = Theme.of(context);
    final narrow = MediaQuery.sizeOf(context).width < 640;
    return Padding(
      padding: EdgeInsets.symmetric(
        horizontal: narrow ? CodeDeckSpace.md : CodeDeckSpace.lg,
        vertical: CodeDeckSpace.md,
      ),
      child: Row(
        children: [
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  problem.title,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: theme.textTheme.titleMedium?.copyWith(
                    color: palette.text,
                    fontWeight: FontWeight.w600,
                  ),
                ),
                const SizedBox(height: CodeDeckSpace.xs),
                Wrap(
                  spacing: CodeDeckSpace.sm,
                  crossAxisAlignment: WrapCrossAlignment.center,
                  children: [
                    _MetaLabel('LEVEL ${problem.level ?? '—'}'),
                    const _MetaDot(),
                    _MetaLabel(_categoryLabel(problem.categoryIndex)),
                    const _MetaDot(),
                    _MetaLabel(_languageLabel(problem)),
                    const _MetaDot(),
                    _MetaLabel(
                      '${problem.solutionCount} ${problem.solutionCount == 1 ? 'SOLUTION' : 'SOLUTIONS'}',
                    ),
                  ],
                ),
              ],
            ),
          ),
          const SizedBox(width: CodeDeckSpace.lg),
          if (!narrow)
            SizedBox(
              width: 92,
              child: Text(
                problem.programId == null ? 'LEARN' : 'ID ${problem.id}',
                style: theme.textTheme.labelSmall?.copyWith(
                  color: palette.text2,
                ),
                textAlign: TextAlign.right,
              ),
            ),
          const SizedBox(width: CodeDeckSpace.lg),
          _StatusBadge(status: problem.siteStatus),
        ],
      ),
    );
  }
}

class _MetaLabel extends StatelessWidget {
  const _MetaLabel(this.text);

  final String text;

  @override
  Widget build(BuildContext context) => Text(
    text,
    style: Theme.of(context).textTheme.labelSmall?.copyWith(fontSize: 10),
  );
}

class _MetaDot extends StatelessWidget {
  const _MetaDot();

  @override
  Widget build(BuildContext context) =>
      Text('·', style: Theme.of(context).textTheme.labelSmall);
}

class _StatusBadge extends StatelessWidget {
  const _StatusBadge({required this.status});

  final BridgeSiteStatus status;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final (label, color) = switch (status) {
      BridgeSiteStatus.solved => ('solved', palette.pass),
      BridgeSiteStatus.attempted => ('attempted', palette.streak),
      BridgeSiteStatus.unknown => ('unknown', palette.text3),
    };
    return Container(
      constraints: const BoxConstraints(minWidth: 94, minHeight: 32),
      padding: const EdgeInsets.symmetric(horizontal: CodeDeckSpace.sm),
      decoration: BoxDecoration(
        border: Border.all(color: color.withValues(alpha: 0.7)),
        borderRadius: BorderRadius.circular(CodeDeckRadius.control),
      ),
      child: Row(
        mainAxisAlignment: MainAxisAlignment.start,
        mainAxisSize: MainAxisSize.min,
        children: [
          Icon(Icons.circle, size: 6, color: color),
          const SizedBox(width: CodeDeckSpace.xs),
          Text(
            label,
            style: Theme.of(context).textTheme.labelSmall
                ?.copyWith(color: palette.text2, letterSpacing: 0),
          ),
        ],
      ),
    );
  }
}

class _Pagination extends StatelessWidget {
  const _Pagination({
    required this.currentPage,
    required this.pageCount,
    required this.total,
    required this.onPageSelected,
  });

  final int currentPage;
  final int pageCount;
  final int total;
  final ValueChanged<int> onPageSelected;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final textTheme = Theme.of(context).textTheme;
    final controls = <Widget>[
      _PageButton(
        label: '‹',
        enabled: currentPage > 0,
        selected: false,
        onPressed: () => onPageSelected(currentPage - 1),
      ),
      for (var page = 0; page < pageCount && page < 3; page++)
        _PageButton(
          label: (page + 1).toString().padLeft(2, '0'),
          enabled: true,
          selected: page == currentPage,
          onPressed: () => onPageSelected(page),
        ),
      if (pageCount > 4) ...[
        _PageButton(
          label: '…',
          enabled: false,
          selected: false,
          onPressed: () {},
        ),
        _PageButton(
          label: pageCount.toString().padLeft(2, '0'),
          enabled: true,
          selected: currentPage == pageCount - 1,
          onPressed: () => onPageSelected(pageCount - 1),
        ),
      ],
      _PageButton(
        label: '›',
        enabled: currentPage + 1 < pageCount,
        selected: false,
        onPressed: () => onPageSelected(currentPage + 1),
      ),
    ];
    return Wrap(
      crossAxisAlignment: WrapCrossAlignment.center,
      alignment: WrapAlignment.spaceBetween,
      spacing: CodeDeckSpace.lg,
      runSpacing: CodeDeckSpace.md,
      children: [
        Text(
          'SHOWING ${_visibleText(currentPage, total)}',
          style: textTheme.labelSmall?.copyWith(color: palette.text3),
        ),
        Row(mainAxisSize: MainAxisSize.min, children: controls),
      ],
    );
  }

  String _visibleText(int page, int count) {
    if (count == 0) return '0 OF 0';
    final first = page * _PracticeScreenState._pageSize + 1;
    final last = (first + _PracticeScreenState._pageSize - 1).clamp(0, count);
    return '$first–$last OF $count';
  }
}

class _PageButton extends StatelessWidget {
  const _PageButton({
    required this.label,
    required this.enabled,
    required this.selected,
    required this.onPressed,
  });

  final String label;
  final bool enabled;
  final bool selected;
  final VoidCallback onPressed;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final foreground = selected ? palette.text : palette.text2;
    return Padding(
      padding: const EdgeInsets.only(right: CodeDeckSpace.xs),
      child: SizedBox(
        width: 36,
        height: 36,
        child: OutlinedButton(
          onPressed: enabled ? onPressed : null,
          style: OutlinedButton.styleFrom(
            foregroundColor: foreground,
            backgroundColor: selected ? palette.surfaceRaised : null,
            padding: EdgeInsets.zero,
            minimumSize: const Size(36, 36),
            side: BorderSide(color: palette.border),
            shape: RoundedRectangleBorder(
              borderRadius: BorderRadius.circular(CodeDeckRadius.control),
            ),
          ),
          child: Text(label, style: Theme.of(context).textTheme.labelSmall),
        ),
      ),
    );
  }
}

class _LoadingPanel extends StatelessWidget {
  const _LoadingPanel();

  @override
  Widget build(BuildContext context) => Container(
    padding: const EdgeInsets.all(CodeDeckSpace.xl),
    decoration: BoxDecoration(
      border: Border.all(color: context.palette.border),
      borderRadius: BorderRadius.circular(CodeDeckRadius.panel),
    ),
    child: const LinearProgressIndicator(),
  );
}

class _ErrorPanel extends StatelessWidget {
  const _ErrorPanel({required this.message, required this.onRetry});

  final String message;
  final VoidCallback onRetry;

  @override
  Widget build(BuildContext context) => _MessagePanel(
    title: 'Local search unavailable',
    message: message,
    action: TextButton(onPressed: onRetry, child: const Text('Retry')),
  );
}

class _EmptyPanel extends StatelessWidget {
  const _EmptyPanel({required this.onClear});

  final VoidCallback onClear;

  @override
  Widget build(BuildContext context) => _MessagePanel(
    title: 'No problems match these filters',
    message: 'Clear the search or filters to see more of the local corpus.',
    action: TextButton(onPressed: onClear, child: const Text('Clear filters')),
  );
}

class _MessagePanel extends StatelessWidget {
  const _MessagePanel({
    required this.title,
    required this.message,
    required this.action,
  });

  final String title;
  final String message;
  final Widget action;

  @override
  Widget build(BuildContext context) => Container(
    padding: const EdgeInsets.all(CodeDeckSpace.xl),
    decoration: BoxDecoration(
      color: context.palette.surface,
      border: Border.all(color: context.palette.border),
      borderRadius: BorderRadius.circular(CodeDeckRadius.panel),
    ),
    child: Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(title, style: Theme.of(context).textTheme.titleMedium),
        const SizedBox(height: CodeDeckSpace.xs),
        Text(message, style: Theme.of(context).textTheme.bodyMedium),
        const SizedBox(height: CodeDeckSpace.md),
        action,
      ],
    ),
  );
}

class _SortOrder {
  const _SortOrder._(this.label);

  static const bestMatch = _SortOrder._('Best match ↓');
  static const title = _SortOrder._('Title A–Z');
  static const identifier = _SortOrder._('ID ascending');
  static const values = [bestMatch, title, identifier];

  final String label;
}

String _statusLabel(BridgeStatusFilter? status) => switch (status) {
  null => 'Any',
  BridgeStatusFilter.solved => 'Solved',
  BridgeStatusFilter.attempted => 'Attempted',
  BridgeStatusFilter.notSolved => 'Not solved',
  BridgeStatusFilter.unknown => 'Unknown',
};

bool _hasLanguage(BridgeProblem problem, String language) {
  final prefix = switch (language) {
    'C' => 'c',
    'C++' => 'cpp',
    'Java' => 'java',
    'Python' => 'python',
    'SQL' => 'sql',
    _ => '',
  };
  return problem.tags.any(
    (tag) =>
        tag == prefix ||
        tag.startsWith('$prefix ') ||
        tag.startsWith('$prefix('),
  );
}

String _languageLabel(BridgeProblem problem) {
  for (final language in _PracticeScreenState._languages) {
    if (_hasLanguage(problem, language)) return language.toUpperCase();
  }
  return '—';
}

String _categoryLabel(int? categoryIndex) =>
    categoryIndex == null ? 'CATEGORY —' : 'CATEGORY ${categoryIndex + 1}';

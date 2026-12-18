part of '../screens/practice_screen.dart';

class _PageHeading extends StatelessWidget {
  const _PageHeading({required this.total});

  final int? total;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final palette = context.palette;
    return Row(
      crossAxisAlignment: CrossAxisAlignment.end,
      children: [
        Expanded(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text('Practice', style: theme.textTheme.headlineLarge),
              const SizedBox(height: CodeDeckSpace.xs),
              Text(
                'Search the local problem corpus. Your list stays available offline.',
                style: theme.textTheme.bodyLarge?.copyWith(
                  color: palette.text2,
                ),
              ),
            ],
          ),
        ),
        if (total != null)
          _CountBadge(label: 'CORPUS', value: total!.toString()),
      ],
    );
  }
}

class _SearchField extends StatelessWidget {
  const _SearchField({
    required this.controller,
    required this.focusNode,
    required this.onChanged,
  });

  final TextEditingController controller;
  final FocusNode focusNode;
  final ValueChanged<String> onChanged;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return TextField(
      controller: controller,
      focusNode: focusNode,
      onChanged: onChanged,
      decoration: InputDecoration(
        hintText: 'Search titles or statements…',
        prefixIcon: Icon(Icons.search, color: palette.text3),
        suffixIcon: const Padding(
          padding: EdgeInsets.only(right: CodeDeckSpace.md),
          child: _KeyHint(),
        ),
        suffixIconConstraints: const BoxConstraints(minWidth: 52),
      ),
      textInputAction: TextInputAction.search,
    );
  }
}

class _KeyHint extends StatelessWidget {
  const _KeyHint();

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme.labelSmall!;
    return Container(
      padding: const EdgeInsets.symmetric(
        horizontal: CodeDeckSpace.sm,
        vertical: CodeDeckSpace.xs,
      ),
      decoration: BoxDecoration(
        border: Border.all(color: context.palette.border),
        borderRadius: BorderRadius.circular(CodeDeckRadius.control),
      ),
      child: Text('CTRL K', style: text),
    );
  }
}

class _FilterRow extends StatelessWidget {
  const _FilterRow({
    required this.level,
    required this.status,
    required this.language,
    required this.selectedTags,
    required this.availableTags,
    required this.sortOrder,
    required this.onLevelSelected,
    required this.onStatusSelected,
    required this.onLanguageSelected,
    required this.onTagToggled,
    required this.onSortSelected,
  });

  final int? level;
  final BridgeStatusFilter? status;
  final String? language;
  final Set<String> selectedTags;
  final List<String> availableTags;
  final _SortOrder sortOrder;
  final ValueChanged<int?> onLevelSelected;
  final ValueChanged<BridgeStatusFilter?> onStatusSelected;
  final ValueChanged<String?> onLanguageSelected;
  final ValueChanged<String> onTagToggled;
  final ValueChanged<_SortOrder> onSortSelected;

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (context, constraints) {
        final compact = constraints.maxWidth < 640;
        return Wrap(
          spacing: CodeDeckSpace.sm,
          runSpacing: CodeDeckSpace.sm,
          children: [
            _MenuButton<int?>(
              label: level == null ? 'LEVEL  ANY' : 'LEVEL  $level',
              value: level,
              values: [
                const _MenuItem(label: 'Any level', value: null),
                for (var level = 1; level <= 6; level++)
                  _MenuItem(label: 'Level $level', value: level),
              ],
              onSelected: onLevelSelected,
            ),
            _MenuButton<BridgeStatusFilter?>(
              label: 'STATUS  ${_statusLabel(status).toUpperCase()}',
              value: status,
              values: const [
                _MenuItem(label: 'Any status', value: null),
                _MenuItem(label: 'Solved', value: BridgeStatusFilter.solved),
                _MenuItem(
                  label: 'Attempted',
                  value: BridgeStatusFilter.attempted,
                ),
                _MenuItem(label: 'Unknown', value: BridgeStatusFilter.unknown),
              ],
              onSelected: onStatusSelected,
            ),
            _MenuButton<String?>(
              label: 'LANGUAGE  ${language?.toUpperCase() ?? 'ANY'}',
              value: language,
              values: [
                const _MenuItem(label: 'Any language', value: null),
                for (final language in _PracticeScreenState._languages)
                  _MenuItem(label: language, value: language),
              ],
              onSelected: onLanguageSelected,
            ),
            _TagMenu(
              availableTags: availableTags,
              selectedTags: selectedTags,
              onToggled: onTagToggled,
            ),
            _MenuButton<_SortOrder>(
              label: sortOrder.label.toUpperCase(),
              value: sortOrder,
              values: [
                for (final sort in _SortOrder.values)
                  _MenuItem(label: sort.label, value: sort),
              ],
              onSelected: onSortSelected,
              compact: compact,
            ),
          ],
        );
      },
    );
  }
}

class _MenuItem<T> {
  const _MenuItem({required this.label, required this.value});

  final String label;
  final T value;
}

class _MenuButton<T> extends StatelessWidget {
  const _MenuButton({
    required this.label,
    required this.value,
    required this.values,
    required this.onSelected,
    this.compact = false,
  });

  final String label;
  final T value;
  final List<_MenuItem<T>> values;
  final ValueChanged<T> onSelected;
  final bool compact;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return PopupMenuButton<T>(
      tooltip: label,
      initialValue: value,
      onSelected: onSelected,
      itemBuilder: (context) => [
        for (final item in values)
          PopupMenuItem<T>(value: item.value, child: Text(item.label)),
      ],
      child: Container(
        constraints: BoxConstraints(
          minHeight: CodeDeckLayout.controlHeightDesktop,
          minWidth: compact ? 140 : 96,
        ),
        padding: const EdgeInsets.symmetric(horizontal: CodeDeckSpace.md),
        decoration: BoxDecoration(
          color: palette.surfaceInset,
          border: Border.all(color: palette.border),
          borderRadius: BorderRadius.circular(CodeDeckRadius.control),
        ),
        alignment: Alignment.center,
        child: Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            Text(label, style: Theme.of(context).textTheme.labelSmall),
            const SizedBox(width: CodeDeckSpace.sm),
            Icon(Icons.expand_more, size: 16, color: palette.text3),
          ],
        ),
      ),
    );
  }
}

class _TagMenu extends StatelessWidget {
  const _TagMenu({
    required this.availableTags,
    required this.selectedTags,
    required this.onToggled,
  });

  final List<String> availableTags;
  final Set<String> selectedTags;
  final ValueChanged<String> onToggled;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return PopupMenuButton<String>(
      tooltip: 'Filter by tag',
      onSelected: onToggled,
      itemBuilder: (context) => [
        for (final tag in availableTags)
          CheckedPopupMenuItem<String>(
            value: tag,
            checked: selectedTags.contains(tag),
            child: Text(tag.toUpperCase()),
          ),
      ],
      child: Container(
        height: CodeDeckLayout.controlHeightDesktop,
        padding: const EdgeInsets.symmetric(horizontal: CodeDeckSpace.md),
        decoration: BoxDecoration(
          color: palette.surfaceInset,
          border: Border.all(color: palette.border),
          borderRadius: BorderRadius.circular(CodeDeckRadius.control),
        ),
        alignment: Alignment.center,
        child: Text('+ TAG', style: Theme.of(context).textTheme.labelSmall),
      ),
    );
  }
}

class _OfflineNotice extends StatelessWidget {
  const _OfflineNotice();

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Container(
      constraints: const BoxConstraints(minHeight: 40),
      padding: const EdgeInsets.symmetric(horizontal: CodeDeckSpace.md),
      decoration: BoxDecoration(
        color: palette.surface,
        border: Border.all(color: palette.border),
        borderRadius: BorderRadius.circular(CodeDeckRadius.control),
      ),
      child: Row(
        children: [
          Icon(Icons.circle, size: 7, color: palette.streak),
          const SizedBox(width: CodeDeckSpace.sm),
          Text(
            'OFFLINE',
            style: Theme.of(context).textTheme.labelSmall
                ?.copyWith(color: palette.text2),
          ),
          const SizedBox(width: CodeDeckSpace.lg),
          Expanded(
            child: Text(
              'Browse and read work locally. Account actions are not connected yet.',
              style: Theme.of(context).textTheme.bodySmall
                  ?.copyWith(color: palette.text2),
            ),
          ),
        ],
      ),
    );
  }
}

class _CountBadge extends StatelessWidget {
  const _CountBadge({required this.label, required this.value});

  final String label;
  final String value;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Container(
      padding: const EdgeInsets.symmetric(
        horizontal: CodeDeckSpace.md,
        vertical: CodeDeckSpace.sm,
      ),
      decoration: BoxDecoration(
        color: palette.surface,
        border: Border.all(color: palette.border),
        borderRadius: BorderRadius.circular(CodeDeckRadius.control),
      ),
      child: Text(
        '$label   $value',
        style: Theme.of(context).textTheme.labelSmall,
      ),
    );
  }
}

import 'dart:io';

import 'package:material_ui/material_ui.dart';

import '../design/tokens.dart';

class WorkspaceDestination {
  const WorkspaceDestination(
    this.label,
    this.icon, {
    required this.screenSection,
  });

  final String label;
  final IconData icon;

  /// Functional Brief screen section; checked by the Flutter CI scope sensor.
  final String screenSection;
}

const workspaceDestinations = [
  WorkspaceDestination('Today', Icons.today_outlined, screenSection: '6.2'),
  WorkspaceDestination(
    'Practice',
    Icons.grid_view_outlined,
    screenSection: '6.3',
  ),
  WorkspaceDestination(
    'Progress',
    Icons.insights_outlined,
    screenSection: '6.8',
  ),
];

class WorkspaceSidebar extends StatelessWidget {
  const WorkspaceSidebar({
    required this.selectedIndex,
    required this.onSelected,
    super.key,
  });

  final int selectedIndex;
  final ValueChanged<int> onSelected;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return SizedBox(
      width: CodeDeckLayout.railWidth,
      child: DecoratedBox(
        decoration: BoxDecoration(
          color: palette.surface,
          border: Border(right: BorderSide(color: palette.border)),
        ),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            _BrandHeader(),
            Padding(
              padding: const EdgeInsets.fromLTRB(
                CodeDeckSpace.lg,
                CodeDeckSpace.xl,
                CodeDeckSpace.lg,
                CodeDeckSpace.xs,
              ),
              child: Text(
                'WORKSPACE',
                style: Theme.of(context).textTheme.labelSmall,
              ),
            ),
            for (var index = 0; index < workspaceDestinations.length; index++)
              _DestinationTile(
                index: index,
                destination: workspaceDestinations[index],
                selected: index == selectedIndex,
                onTap: () => onSelected(index),
              ),
            const Spacer(),
            const _LocalCorpusStatus(),
            const _LocalProfile(),
          ],
        ),
      ),
    );
  }
}

class _BrandHeader extends StatelessWidget {
  const _BrandHeader();

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final textTheme = Theme.of(context).textTheme;
    return Container(
      padding: const EdgeInsets.all(CodeDeckSpace.lg),
      decoration: BoxDecoration(
        border: Border(bottom: BorderSide(color: palette.border)),
      ),
      child: Row(
        children: [
          Container(
            width: 40,
            height: 40,
            alignment: Alignment.center,
            decoration: BoxDecoration(
              color: palette.primary,
              borderRadius: BorderRadius.circular(CodeDeckRadius.control),
            ),
            child: Text(
              'C',
              style: textTheme.titleMedium?.copyWith(color: palette.onPrimary),
            ),
          ),
          const SizedBox(width: CodeDeckSpace.md),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text('CODEDECK', style: textTheme.labelMedium),
                const SizedBox(height: CodeDeckSpace.xs),
                Text('PRACTICE WORKSPACE', style: textTheme.labelSmall),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

class _DestinationTile extends StatelessWidget {
  const _DestinationTile({
    required this.index,
    required this.destination,
    required this.selected,
    required this.onTap,
  });

  final int index;
  final WorkspaceDestination destination;
  final bool selected;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final color = selected ? palette.text : palette.text2;
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: CodeDeckSpace.sm),
      child: Semantics(
        button: true,
        selected: selected,
        child: InkWell(
          onTap: onTap,
          hoverColor: palette.surfaceRaised,
          borderRadius: BorderRadius.circular(CodeDeckRadius.control),
          child: Container(
            constraints: const BoxConstraints(minHeight: 44),
            padding: const EdgeInsets.symmetric(horizontal: CodeDeckSpace.md),
            decoration: BoxDecoration(
              color: selected ? palette.surfaceRaised : null,
              borderRadius: BorderRadius.circular(CodeDeckRadius.control),
              border: selected
                  ? Border(left: BorderSide(color: palette.primary, width: 2))
                  : null,
            ),
            child: Row(
              children: [
                SizedBox(
                  width: 24,
                  child: Text(
                    (index + 1).toString().padLeft(2, '0'),
                    style: Theme.of(context).textTheme.labelSmall?.copyWith(
                      color: selected ? palette.text2 : palette.text3,
                    ),
                  ),
                ),
                const SizedBox(width: CodeDeckSpace.sm),
                Icon(destination.icon, size: 16, color: color),
                const SizedBox(width: CodeDeckSpace.sm),
                Expanded(
                  child: Text(
                    destination.label,
                    style: Theme.of(context).textTheme.labelLarge?.copyWith(
                      color: color,
                      fontWeight: selected ? FontWeight.w600 : FontWeight.w500,
                    ),
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

class _LocalCorpusStatus extends StatelessWidget {
  const _LocalCorpusStatus();

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final available = Platform.isLinux;
    return Container(
      margin: const EdgeInsets.all(CodeDeckSpace.md),
      padding: const EdgeInsets.all(CodeDeckSpace.md),
      decoration: BoxDecoration(
        color: palette.surface,
        border: Border.all(color: palette.border),
        borderRadius: BorderRadius.circular(CodeDeckRadius.panel),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Icon(Icons.circle, size: 7, color: palette.streak),
              const SizedBox(width: CodeDeckSpace.sm),
              Expanded(
                child: Text(
                  available ? 'OFFLINE · READY' : 'LOCAL SEARCH · PENDING',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: Theme.of(context).textTheme.labelSmall?.copyWith(
                    color: available ? palette.streak : palette.text2,
                  ),
                ),
              ),
            ],
          ),
          const SizedBox(height: CodeDeckSpace.sm),
          Text(
            available
                ? '938 problems available locally'
                : 'The native corpus loader is not connected on this platform.',
            style: Theme.of(context).textTheme.bodySmall
                ?.copyWith(color: palette.text2),
          ),
        ],
      ),
    );
  }
}

class _LocalProfile extends StatelessWidget {
  const _LocalProfile();

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Container(
      padding: const EdgeInsets.all(CodeDeckSpace.md),
      decoration: BoxDecoration(
        border: Border(top: BorderSide(color: palette.border)),
      ),
      child: Row(
        children: [
          CircleAvatar(
            radius: 16,
            backgroundColor: palette.surfaceRaised,
            child: Text('C', style: Theme.of(context).textTheme.labelMedium),
          ),
          const SizedBox(width: CodeDeckSpace.md),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  'Local profile',
                  overflow: TextOverflow.ellipsis,
                  style: Theme.of(context).textTheme.labelLarge,
                ),
                Text(
                  'SIGNED OUT',
                  style: Theme.of(context).textTheme.labelSmall,
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

class WorkspaceBottomNavigation extends StatelessWidget {
  const WorkspaceBottomNavigation({
    required this.selectedIndex,
    required this.onSelected,
    super.key,
  });

  final int selectedIndex;
  final ValueChanged<int> onSelected;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Container(
      decoration: BoxDecoration(
        color: palette.surface,
        border: Border(top: BorderSide(color: palette.border)),
      ),
      child: SafeArea(
        top: false,
        child: SizedBox(
          height: CodeDeckLayout.mobileNavHeight,
          child: Row(
            children: [
              for (var index = 0; index < workspaceDestinations.length; index++)
                Expanded(
                  child: _BottomNavigationItem(
                    index: index,
                    destination: workspaceDestinations[index],
                    selected: index == selectedIndex,
                    onTap: () => onSelected(index),
                  ),
                ),
            ],
          ),
        ),
      ),
    );
  }
}

class _BottomNavigationItem extends StatelessWidget {
  const _BottomNavigationItem({
    required this.index,
    required this.destination,
    required this.selected,
    required this.onTap,
  });

  final int index;
  final WorkspaceDestination destination;
  final bool selected;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final color = selected ? palette.text : palette.text2;
    return Semantics(
      button: true,
      selected: selected,
      child: InkWell(
        onTap: onTap,
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            Icon(destination.icon, size: 18, color: color),
            const SizedBox(height: CodeDeckSpace.xs),
            Text(
              '${(index + 1).toString().padLeft(2, '0')} ${destination.label}',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: Theme.of(context).textTheme.labelSmall
                  ?.copyWith(color: color, fontSize: 9),
            ),
          ],
        ),
      ),
    );
  }
}

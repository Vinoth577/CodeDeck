import 'package:material_ui/material_ui.dart';

import '../design/tokens.dart';

enum WorkspaceDestination { home, practice, progress, compete }

class WorkspaceRail extends StatelessWidget {
  const WorkspaceRail({
    required this.collapsed,
    required this.onToggle,
    required this.onDestination,
    super.key,
  });

  final bool collapsed;
  final VoidCallback onToggle;
  final ValueChanged<WorkspaceDestination> onDestination;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final width = collapsed ? 72.0 : CodeDeckLayout.railWidth;
    return AnimatedContainer(
      duration: const Duration(milliseconds: 180),
      width: width,
      decoration: BoxDecoration(
        color: palette.surface,
        border: Border(right: BorderSide(color: palette.border)),
      ),
      child: Column(
        children: [
          SizedBox(
            height: 72,
            child: Row(
              children: [
                Expanded(
                  child: collapsed
                      ? const SizedBox.shrink()
                      : Padding(
                          padding: const EdgeInsets.only(left: 20),
                          child: Text(
                            'CodeDeck',
                            style: TextStyle(
                              color: palette.text,
                              fontFamily: CodeDeckFonts.mono,
                              fontSize: 19,
                              fontWeight: FontWeight.w700,
                            ),
                          ),
                        ),
                ),
                IconButton(
                  tooltip: collapsed ? 'Expand navigation' : 'Fold navigation',
                  onPressed: onToggle,
                  icon: Icon(
                    collapsed
                        ? Icons.keyboard_double_arrow_right
                        : Icons.keyboard_double_arrow_left,
                    size: 18,
                  ),
                ),
              ],
            ),
          ),
          Divider(height: 1, color: palette.border),
          const SizedBox(height: 16),
          for (final destination in WorkspaceDestination.values)
            _RailItem(
              destination: destination,
              collapsed: collapsed,
              selected: destination == WorkspaceDestination.home,
              onTap: () => onDestination(destination),
            ),
          const Spacer(),
          Divider(height: 1, color: palette.border),
          _ProfileItem(collapsed: collapsed),
        ],
      ),
    );
  }
}

class _RailItem extends StatelessWidget {
  const _RailItem({
    required this.destination,
    required this.collapsed,
    required this.selected,
    required this.onTap,
  });

  final WorkspaceDestination destination;
  final bool collapsed;
  final bool selected;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final (label, icon) = _destinationDetails(destination);
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 3),
      child: Tooltip(
        message: collapsed ? label : '',
        child: Material(
          color: selected ? palette.surfaceRaised : Colors.transparent,
          borderRadius: BorderRadius.circular(CodeDeckRadius.control),
          child: InkWell(
            onTap: onTap,
            borderRadius: BorderRadius.circular(CodeDeckRadius.control),
            child: SizedBox(
              height: 44,
              child: Row(
                mainAxisAlignment: collapsed
                    ? MainAxisAlignment.center
                    : MainAxisAlignment.start,
                children: [
                  const SizedBox(width: 12),
                  Icon(
                    icon,
                    size: CodeDeckLayout.iconMedium,
                    color: selected ? palette.text : palette.text2,
                  ),
                  if (!collapsed) ...[
                    const SizedBox(width: 12),
                    Text(
                      label,
                      style: TextStyle(
                        color: selected ? palette.text : palette.text2,
                        fontSize: CodeDeckFontSize.body,
                        fontWeight: selected
                            ? FontWeight.w600
                            : FontWeight.w400,
                      ),
                    ),
                  ],
                  if (collapsed) const SizedBox(width: 12),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}

class _ProfileItem extends StatelessWidget {
  const _ProfileItem({required this.collapsed});

  final bool collapsed;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Padding(
      padding: const EdgeInsets.all(12),
      child: Row(
        mainAxisAlignment: collapsed
            ? MainAxisAlignment.center
            : MainAxisAlignment.start,
        children: [
          CircleAvatar(
            radius: 16,
            backgroundColor: palette.surfaceRaised,
            child: Icon(Icons.person_outline, size: 18, color: palette.text2),
          ),
          if (!collapsed) ...[
            const SizedBox(width: 10),
            Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text('Local profile', style: TextStyle(color: palette.text)),
                Text(
                  'SIGNED OUT',
                  style: TextStyle(
                    color: palette.text3,
                    fontFamily: CodeDeckFonts.mono,
                    fontSize: CodeDeckFontSize.eyebrow,
                    letterSpacing: 0.5,
                  ),
                ),
              ],
            ),
          ],
        ],
      ),
    );
  }
}

class MobileNavigation extends StatelessWidget {
  const MobileNavigation({required this.onDestination, super.key});

  final ValueChanged<WorkspaceDestination> onDestination;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Container(
      height: 64,
      decoration: BoxDecoration(
        color: palette.surface,
        border: Border(top: BorderSide(color: palette.border)),
      ),
      child: Row(
        mainAxisAlignment: MainAxisAlignment.spaceEvenly,
        children: [
          for (final destination in WorkspaceDestination.values)
            IconButton(
              tooltip: _destinationDetails(destination).$1,
              onPressed: () => onDestination(destination),
              icon: Icon(
                _destinationDetails(destination).$2,
                color: destination == WorkspaceDestination.home
                    ? palette.text
                    : palette.text3,
              ),
            ),
        ],
      ),
    );
  }
}

(String, IconData) _destinationDetails(WorkspaceDestination destination) {
  return switch (destination) {
    WorkspaceDestination.home => ('Home', Icons.home_outlined),
    WorkspaceDestination.practice => ('Practice', Icons.code),
    WorkspaceDestination.progress => ('Progress', Icons.bar_chart),
    WorkspaceDestination.compete => ('Compete', Icons.emoji_events_outlined),
  };
}

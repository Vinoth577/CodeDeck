import 'package:material_ui/material_ui.dart';

import '../design/tokens.dart';
import '../screens/home_screen.dart';
import '../widgets/status_rail.dart';

/// Responsive app shell: desktop left rail (240px) or mobile bottom nav.
class AppShell extends StatefulWidget {
  const AppShell({super.key});

  @override
  State<AppShell> createState() => _AppShellState();
}

class _AppShellState extends State<AppShell> {
  int _index = 0;

  static const _destinations = [
    _Destination('Home', Icons.space_dashboard_outlined),
    _Destination('Practice', Icons.grid_view_outlined),
    _Destination('Progress', Icons.insights_outlined),
    _Destination('Compete', Icons.leaderboard_outlined),
    _Destination('Profile', Icons.person_outline),
  ];

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (context, constraints) {
        final desktop =
            constraints.maxWidth >= CodeDeckLayout.desktopBreakpoint;
        final content = _screenFor(_index);
        if (desktop) {
          return Scaffold(
            body: Row(
              children: [
                _DesktopRail(
                  destinations: _destinations,
                  selected: _index,
                  onSelect: (i) => setState(() => _index = i),
                ),
                Expanded(
                  child: Column(
                    children: [
                      const StatusRail(
                        streak: 0,
                        today: '0/0',
                        sync: 'IDLE',
                        jobs: 0,
                      ),
                      Expanded(child: content),
                    ],
                  ),
                ),
              ],
            ),
          );
        }
        return Scaffold(
          body: SafeArea(
            bottom: false,
            child: Column(
              children: [
                const StatusRail(
                  streak: 0,
                  today: '0/0',
                  sync: 'IDLE',
                  jobs: 0,
                ),
                Expanded(child: content),
              ],
            ),
          ),
          bottomNavigationBar: _MobileNav(
            destinations: _destinations,
            selected: _index,
            onSelect: (i) => setState(() => _index = i),
          ),
        );
      },
    );
  }

  Widget _screenFor(int index) {
    if (index == 0) return const HomeScreen();
    final destination = _destinations[index];
    return _PlaceholderScreen(label: destination.label);
  }
}

class _Destination {
  const _Destination(this.label, this.icon);

  final String label;
  final IconData icon;
}

class _DesktopRail extends StatelessWidget {
  const _DesktopRail({
    required this.destinations,
    required this.selected,
    required this.onSelect,
  });

  final List<_Destination> destinations;
  final int selected;
  final ValueChanged<int> onSelect;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final textTheme = Theme.of(context).textTheme;
    return Container(
      width: CodeDeckLayout.railWidth,
      decoration: BoxDecoration(
        color: palette.surface,
        border: Border(right: BorderSide(color: palette.border)),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Container(
            padding: const EdgeInsets.all(CodeDeckSpace.lg),
            decoration: BoxDecoration(
              border: Border(bottom: BorderSide(color: palette.border)),
            ),
            child: Row(
              children: [
                Container(
                  width: 32,
                  height: 32,
                  alignment: Alignment.center,
                  decoration: BoxDecoration(
                    color: palette.accent,
                    borderRadius: BorderRadius.circular(CodeDeckRadius.control),
                  ),
                  child: Text(
                    'CD',
                    style: textTheme.labelMedium?.copyWith(
                      color: palette.onAccent,
                      fontWeight: FontWeight.w600,
                    ),
                  ),
                ),
                const SizedBox(width: CodeDeckSpace.md),
                Expanded(child: Text('CODEDECK', style: textTheme.labelSmall)),
              ],
            ),
          ),
          const SizedBox(height: CodeDeckSpace.sm),
          for (var i = 0; i < destinations.length; i++)
            _RailItem(
              destination: destinations[i],
              active: i == selected,
              onTap: () => onSelect(i),
            ),
          const Spacer(),
          Container(
            padding: const EdgeInsets.all(CodeDeckSpace.lg),
            decoration: BoxDecoration(
              border: Border(top: BorderSide(color: palette.border)),
            ),
            child: Text('CORE v0.1.0', style: textTheme.labelSmall),
          ),
        ],
      ),
    );
  }
}

class _RailItem extends StatelessWidget {
  const _RailItem({
    required this.destination,
    required this.active,
    required this.onTap,
  });

  final _Destination destination;
  final bool active;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final color = active ? palette.text : palette.text2;
    return Semantics(
      button: true,
      selected: active,
      child: InkWell(
        onTap: onTap,
        hoverColor: palette.surface2,
        child: Container(
          height: CodeDeckLayout.controlHeightMobile,
          decoration: BoxDecoration(
            color: active ? palette.surface2 : null,
            border: Border(
              left: BorderSide(
                color: active ? palette.accent : const Color(0x00000000),
                width: 2,
              ),
            ),
          ),
          padding: const EdgeInsets.symmetric(horizontal: CodeDeckSpace.lg),
          child: Row(
            children: [
              Icon(
                destination.icon,
                size: CodeDeckLayout.iconMedium,
                color: color,
              ),
              const SizedBox(width: CodeDeckSpace.md),
              Text(
                destination.label,
                style: Theme.of(context).textTheme.labelLarge?.copyWith(
                  color: color,
                  fontWeight: active ? FontWeight.w600 : FontWeight.w500,
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

class _MobileNav extends StatelessWidget {
  const _MobileNav({
    required this.destinations,
    required this.selected,
    required this.onSelect,
  });

  final List<_Destination> destinations;
  final int selected;
  final ValueChanged<int> onSelect;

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
              for (var i = 0; i < destinations.length; i++)
                Expanded(
                  child: _MobileNavItem(
                    destination: destinations[i],
                    active: i == selected,
                    onTap: () => onSelect(i),
                  ),
                ),
            ],
          ),
        ),
      ),
    );
  }
}

class _MobileNavItem extends StatelessWidget {
  const _MobileNavItem({
    required this.destination,
    required this.active,
    required this.onTap,
  });

  final _Destination destination;
  final bool active;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final color = active ? palette.accent : palette.text2;
    return Semantics(
      button: true,
      selected: active,
      child: InkWell(
        onTap: onTap,
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            Icon(
              destination.icon,
              size: CodeDeckLayout.iconMedium,
              color: color,
            ),
            const SizedBox(height: CodeDeckSpace.xs),
            Text(
              destination.label.toUpperCase(),
              style: Theme.of(context).textTheme.labelSmall
                  ?.copyWith(color: color, fontSize: 10),
            ),
          ],
        ),
      ),
    );
  }
}

class _PlaceholderScreen extends StatelessWidget {
  const _PlaceholderScreen({required this.label});

  final String label;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final textTheme = Theme.of(context).textTheme;
    return Center(
      child: Padding(
        padding: const EdgeInsets.all(CodeDeckSpace.xxl),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Text(label.toUpperCase(), style: textTheme.labelSmall),
            const SizedBox(height: CodeDeckSpace.sm),
            Text(
              'This screen is scaffolded, not wired yet.',
              style: textTheme.titleLarge,
              textAlign: TextAlign.center,
            ),
            const SizedBox(height: CodeDeckSpace.sm),
            Text(
              'The next phase connects the Rust core and local corpus.',
              style: textTheme.bodyMedium?.copyWith(color: palette.text2),
              textAlign: TextAlign.center,
            ),
          ],
        ),
      ),
    );
  }
}

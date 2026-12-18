import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../data/practice_data_source.dart';
import '../design/tokens.dart';
import '../screens/home_screen.dart';
import '../screens/practice_screen.dart';
import '../widgets/workspace_bars.dart';
import '../widgets/workspace_navigation.dart';

class AppShell extends StatefulWidget {
  const AppShell({this.practiceDataSource, super.key});

  final PracticeDataSource? practiceDataSource;

  @override
  State<AppShell> createState() => _AppShellState();
}

class _AppShellState extends State<AppShell> {
  final _searchFocusNode = FocusNode();
  late final PracticeDataSource _practiceDataSource;
  int _index = 1;

  @override
  void initState() {
    super.initState();
    _practiceDataSource =
        widget.practiceDataSource ?? NativePracticeDataSource();
  }

  @override
  void dispose() {
    _searchFocusNode.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Focus(
      onKeyEvent: (node, event) {
        if (event is KeyDownEvent &&
            event.logicalKey == LogicalKeyboardKey.keyK &&
            (HardwareKeyboard.instance.isControlPressed ||
                HardwareKeyboard.instance.isMetaPressed)) {
          _searchFocusNode.requestFocus();
          return KeyEventResult.handled;
        }
        return KeyEventResult.ignored;
      },
      child: LayoutBuilder(
        builder: (context, constraints) {
          final desktop =
              constraints.maxWidth >= CodeDeckLayout.desktopBreakpoint;
          final content = _screenFor(_index);
          if (desktop) {
            return Scaffold(
              body: Row(
                children: [
                  WorkspaceSidebar(
                    selectedIndex: _index,
                    onSelected: (value) => setState(() => _index = value),
                  ),
                  Expanded(
                    child: Column(
                      children: [
                        WorkspaceTopBar(
                          section: workspaceDestinations[_index].label,
                          onSearch: _searchFocusNode.requestFocus,
                        ),
                        Expanded(child: content),
                        const WorkspaceFooter(),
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
                  WorkspaceTopBar(
                    section: workspaceDestinations[_index].label,
                    onSearch: _searchFocusNode.requestFocus,
                  ),
                  Expanded(child: content),
                ],
              ),
            ),
            bottomNavigationBar: WorkspaceBottomNavigation(
              selectedIndex: _index,
              onSelected: (value) => setState(() => _index = value),
            ),
          );
        },
      ),
    );
  }

  Widget _screenFor(int index) {
    if (index == 0) return const HomeScreen();
    if (index == 1) {
      return PracticeScreen(
        dataSource: _practiceDataSource,
        searchFocusNode: _searchFocusNode,
      );
    }
    return _PlaceholderScreen(label: workspaceDestinations[index].label);
  }
}

class _PlaceholderScreen extends StatelessWidget {
  const _PlaceholderScreen({required this.label});

  final String label;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final theme = Theme.of(context);
    return Center(
      child: Padding(
        padding: const EdgeInsets.all(CodeDeckSpace.xxl),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Text(label.toUpperCase(), style: theme.textTheme.labelSmall),
            const SizedBox(height: CodeDeckSpace.sm),
            Text(
              'This workspace area is not connected yet.',
              style: theme.textTheme.titleLarge,
              textAlign: TextAlign.center,
            ),
            const SizedBox(height: CodeDeckSpace.sm),
            Text(
              'Practice search works from the bundled corpus on Linux.',
              style: theme.textTheme.bodyMedium?.copyWith(color: palette.text2),
              textAlign: TextAlign.center,
            ),
          ],
        ),
      ),
    );
  }
}

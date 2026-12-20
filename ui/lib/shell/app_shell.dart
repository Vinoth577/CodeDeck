import 'package:material_ui/material_ui.dart';

import 'app_sidebar.dart';
import 'app_top_bar.dart';
import 'shell_models.dart';

export 'shell_models.dart';

/// Desktop workspace shell: persistent sidebar plus the shared 64px top row.
class AppShell extends StatelessWidget {
  const AppShell({
    required this.child,
    required this.status,
    required this.collapsed,
    required this.selected,
    required this.onToggleSidebar,
    required this.onDestination,
    super.key,
  });

  final Widget child;
  final ShellStatus status;
  final bool collapsed;
  final WorkspaceDestination selected;
  final VoidCallback onToggleSidebar;
  final ValueChanged<WorkspaceDestination> onDestination;

  @override
  Widget build(BuildContext context) {
    return Row(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        AppSidebar(
          collapsed: collapsed,
          selected: selected,
          onToggle: onToggleSidebar,
          onDestination: onDestination,
        ),
        Expanded(
          child: Column(
            children: [
              AppTopBar(status: status),
              Expanded(child: child),
            ],
          ),
        ),
      ],
    );
  }
}

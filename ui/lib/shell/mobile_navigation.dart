import 'package:material_ui/material_ui.dart';

import '../design/tokens.dart';
import 'shell_glyph.dart';
import 'shell_models.dart';

/// Narrow-width icon-only bottom navigation retained from the Home shell.
class MobileNavigation extends StatelessWidget {
  const MobileNavigation({
    required this.onDestination,
    this.selected = WorkspaceDestination.home,
    super.key,
  });

  final ValueChanged<WorkspaceDestination> onDestination;
  final WorkspaceDestination selected;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Container(
      height: CodeDeckLayout.mobileNavHeight + CodeDeckSpace.sm,
      decoration: BoxDecoration(
        color: palette.surface,
        border: Border(top: BorderSide(color: palette.border)),
      ),
      child: Row(
        mainAxisAlignment: MainAxisAlignment.spaceEvenly,
        children: [
          for (final destination in WorkspaceDestination.primary)
            IconButton(
              tooltip: destination.title,
              onPressed: () => onDestination(destination),
              icon: ShellGlyph(
                kind: destinationGlyph(destination),
                color: destination == selected ? palette.text : palette.text3,
                size: CodeDeckLayout.iconMedium,
              ),
            ),
        ],
      ),
    );
  }
}

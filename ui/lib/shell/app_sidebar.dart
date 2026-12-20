import 'package:material_ui/material_ui.dart';

import '../design/tokens.dart';
import 'code_deck_brand.dart';
import 'shell_constants.dart';
import 'shell_glyph.dart';
import 'shell_models.dart';
import 'sidebar_item.dart';
import 'sidebar_tooltip.dart';

/// Persistent left workspace navigation with collapsed and expanded widths.
class AppSidebar extends StatelessWidget {
  const AppSidebar({
    required this.collapsed,
    required this.selected,
    required this.onToggle,
    required this.onDestination,
    super.key,
  });

  final bool collapsed;
  final WorkspaceDestination selected;
  final VoidCallback onToggle;
  final ValueChanged<WorkspaceDestination> onDestination;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final width = collapsed
        ? ShellMetrics.sidebarCollapsedWidth
        : ShellMetrics.sidebarExpandedWidth;
    return SizedBox(
      width: width,
      child: DecoratedBox(
        decoration: BoxDecoration(
          color: palette.surface,
          border: Border(right: BorderSide(color: palette.border)),
        ),
        child: Column(
          children: [
            _SidebarHeader(collapsed: collapsed, onToggle: onToggle),
            Expanded(
              child: SingleChildScrollView(
                padding: const EdgeInsets.fromLTRB(
                  ShellMetrics.navHorizontalPadding,
                  ShellMetrics.navListTopPadding,
                  ShellMetrics.navHorizontalPadding,
                  0,
                ),
                child: Column(
                  children: [
                    for (
                      var index = 0;
                      index < WorkspaceDestination.primary.length;
                      index++
                    ) ...[
                      if (index > 0)
                        const SizedBox(height: ShellMetrics.navGap),
                      SidebarItem(
                        destination: WorkspaceDestination.primary[index],
                        collapsed: collapsed,
                        selected:
                            WorkspaceDestination.primary[index] == selected,
                        onTap: () =>
                            onDestination(WorkspaceDestination.primary[index]),
                      ),
                    ],
                  ],
                ),
              ),
            ),
            Container(
              decoration: BoxDecoration(
                border: Border(top: BorderSide(color: palette.border)),
              ),
              padding: const EdgeInsets.symmetric(
                horizontal: ShellMetrics.navHorizontalPadding,
                vertical: CodeDeckSpace.sm,
              ),
              child: SidebarItem(
                destination: WorkspaceDestination.profile,
                collapsed: collapsed,
                selected: selected == WorkspaceDestination.profile,
                onTap: () => onDestination(WorkspaceDestination.profile),
              ),
            ),
          ],
        ),
      ),
    );
  }
}

class _SidebarHeader extends StatefulWidget {
  const _SidebarHeader({required this.collapsed, required this.onToggle});

  final bool collapsed;
  final VoidCallback onToggle;

  @override
  State<_SidebarHeader> createState() => _SidebarHeaderState();
}

class _SidebarHeaderState extends State<_SidebarHeader> {
  bool _headerHovered = false;
  bool _toggleHovered = false;

  @override
  void didUpdateWidget(covariant _SidebarHeader oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.collapsed != widget.collapsed) {
      _headerHovered = false;
      _toggleHovered = false;
    }
  }

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final collapsed = widget.collapsed;
    return Container(
      height: ShellMetrics.topRowHeight,
      decoration: BoxDecoration(
        border: Border(bottom: BorderSide(color: palette.border)),
      ),
      child: collapsed ? _collapsedHeader(palette) : _expandedHeader(palette),
    );
  }

  Widget _collapsedHeader(CodeDeckPalette palette) {
    return Center(
      child: MouseRegion(
        onEnter: (_) => setState(() => _headerHovered = true),
        onExit: (_) => setState(() => _headerHovered = false),
        child: SidebarTooltip(
          message: ShellStrings.openSidebar,
          visible: _headerHovered,
          child: _headerHovered
              ? _SidebarButton(
                  glyph: ShellGlyphKind.panelOpen,
                  background: palette.surfaceRaised,
                  onTap: widget.onToggle,
                  label: ShellStrings.openSidebar,
                )
              : Semantics(
                  button: true,
                  label: ShellStrings.openSidebar,
                  child: InkWell(
                    onTap: widget.onToggle,
                    borderRadius: BorderRadius.circular(CodeDeckRadius.control),
                    child: const CodeDeckLogoMark(),
                  ),
                ),
        ),
      ),
    );
  }

  Widget _expandedHeader(CodeDeckPalette palette) {
    return Padding(
      padding: const EdgeInsets.only(left: CodeDeckSpace.lg, right: 12),
      child: Row(
        children: [
          const Expanded(
            child: Align(
              alignment: Alignment.centerLeft,
              child: CodeDeckWordmark(),
            ),
          ),
          MouseRegion(
            onEnter: (_) => setState(() => _toggleHovered = true),
            onExit: (_) => setState(() => _toggleHovered = false),
            child: SidebarTooltip(
              message: ShellStrings.closeSidebar,
              visible: _toggleHovered,
              child: _SidebarButton(
                glyph: _toggleHovered
                    ? ShellGlyphKind.panelClose
                    : ShellGlyphKind.panelRest,
                background: _toggleHovered
                    ? palette.surfaceRaised
                    : Colors.transparent,
                onTap: widget.onToggle,
                label: ShellStrings.closeSidebar,
              ),
            ),
          ),
        ],
      ),
    );
  }
}

class _SidebarButton extends StatelessWidget {
  const _SidebarButton({
    required this.glyph,
    required this.background,
    required this.onTap,
    required this.label,
  });

  final ShellGlyphKind glyph;
  final Color background;
  final VoidCallback onTap;
  final String label;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Semantics(
      button: true,
      label: label,
      child: Material(
        color: background,
        borderRadius: BorderRadius.circular(CodeDeckRadius.control),
        child: InkWell(
          onTap: onTap,
          borderRadius: BorderRadius.circular(CodeDeckRadius.control),
          child: SizedBox.square(
            dimension: ShellMetrics.toggleButtonSize,
            child: Center(
              child: ShellGlyph(
                kind: glyph,
                color: palette.text2,
                size: ShellMetrics.toggleIconSize,
              ),
            ),
          ),
        ),
      ),
    );
  }
}

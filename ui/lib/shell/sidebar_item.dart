import 'package:material_ui/material_ui.dart';

import '../design/tokens.dart';
import 'shell_constants.dart';
import 'shell_glyph.dart';
import 'shell_models.dart';
import 'sidebar_tooltip.dart';

/// A navigation rail row with resting, hover, active, and collapsed states.
class SidebarItem extends StatefulWidget {
  const SidebarItem({
    required this.destination,
    required this.collapsed,
    required this.selected,
    required this.onTap,
    super.key,
  });

  final WorkspaceDestination destination;
  final bool collapsed;
  final bool selected;
  final VoidCallback onTap;

  @override
  State<SidebarItem> createState() => _SidebarItemState();
}

class _SidebarItemState extends State<SidebarItem> {
  bool _hovered = false;

  @override
  void didUpdateWidget(covariant SidebarItem oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.collapsed != widget.collapsed) {
      _hovered = false;
    }
  }

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final active = widget.selected || _hovered;
    final foreground = active ? palette.text : palette.text3;
    return Semantics(
      button: true,
      label: widget.collapsed ? widget.destination.label : null,
      child: MouseRegion(
        onEnter: (_) => setState(() => _hovered = true),
        onExit: (_) => setState(() => _hovered = false),
        child: SidebarTooltip(
          message: widget.destination.label,
          visible: widget.collapsed && _hovered,
          child: Material(
            color: Colors.transparent,
            child: InkWell(
              onTap: widget.onTap,
              borderRadius: BorderRadius.circular(CodeDeckRadius.control),
              child: Container(
                width: widget.collapsed
                    ? ShellMetrics.navItemSize
                    : double.infinity,
                height: ShellMetrics.navItemSize,
                decoration: BoxDecoration(
                  color: active ? palette.surfaceRaised : Colors.transparent,
                  borderRadius: BorderRadius.circular(CodeDeckRadius.control),
                  border: Border.all(
                    color: widget.selected
                        ? palette.border
                        : Colors.transparent,
                  ),
                ),
                child: Row(
                  mainAxisAlignment: widget.collapsed
                      ? MainAxisAlignment.center
                      : MainAxisAlignment.start,
                  children: [
                    if (!widget.collapsed)
                      const SizedBox(width: ShellMetrics.navIconGap),
                    ShellGlyph(
                      kind: destinationGlyph(widget.destination),
                      color: foreground,
                      size: ShellMetrics.navIconSize,
                    ),
                    if (!widget.collapsed) ...[
                      const SizedBox(width: ShellMetrics.navIconGap),
                      Flexible(
                        child: Text(
                          widget.destination.label,
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: TextStyle(
                            color: foreground,
                            fontFamily: CodeDeckFonts.mono,
                            fontSize: CodeDeckFontSize.caption,
                            fontWeight: FontWeight.w600,
                            letterSpacing: 0.4,
                          ),
                        ),
                      ),
                    ],
                  ],
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}

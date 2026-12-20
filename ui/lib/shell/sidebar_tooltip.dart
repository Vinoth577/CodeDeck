import 'package:material_ui/material_ui.dart';

import '../design/tokens.dart';
import 'shell_constants.dart';

/// Right-side floating tooltip used by collapsed sidebar controls.
class SidebarTooltip extends StatefulWidget {
  const SidebarTooltip({
    required this.message,
    required this.visible,
    required this.child,
    super.key,
  });

  final String message;
  final bool visible;
  final Widget child;

  @override
  State<SidebarTooltip> createState() => _SidebarTooltipState();
}

class _SidebarTooltipState extends State<SidebarTooltip> {
  final LayerLink _link = LayerLink();
  OverlayEntry? _entry;

  @override
  void didUpdateWidget(covariant SidebarTooltip oldWidget) {
    super.didUpdateWidget(oldWidget);
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (!mounted) return;
      _sync();
    });
  }

  @override
  void dispose() {
    _remove();
    super.dispose();
  }

  void _sync() {
    if (widget.visible && _entry == null) {
      final palette = context.palette;
      _entry = OverlayEntry(
        builder: (_) => CompositedTransformFollower(
          link: _link,
          showWhenUnlinked: false,
          targetAnchor: Alignment.centerRight,
          followerAnchor: Alignment.centerLeft,
          offset: const Offset(ShellMetrics.tooltipOffset, 0),
          child: IgnorePointer(
            child: Material(
              color: Colors.transparent,
              child: Container(
                padding: const EdgeInsets.symmetric(
                  horizontal: CodeDeckSpace.sm + 2,
                  vertical: CodeDeckSpace.xs + 2,
                ),
                decoration: BoxDecoration(
                  color: palette.surfaceRaised,
                  border: Border.all(color: palette.border),
                  borderRadius: BorderRadius.circular(CodeDeckRadius.control),
                ),
                child: Text(
                  widget.message,
                  style: TextStyle(
                    color: palette.text,
                    fontFamily: CodeDeckFonts.sans,
                    fontSize: CodeDeckFontSize.caption,
                    height: 1.2,
                  ),
                ),
              ),
            ),
          ),
        ),
      );
      Overlay.of(context, rootOverlay: true).insert(_entry!);
    } else if (!widget.visible) {
      _remove();
    }
  }

  void _remove() {
    _entry?.remove();
    _entry = null;
  }

  @override
  Widget build(BuildContext context) =>
      CompositedTransformTarget(link: _link, child: widget.child);
}

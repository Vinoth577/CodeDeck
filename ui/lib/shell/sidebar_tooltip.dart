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
  void initState() {
    super.initState();
    if (widget.visible) _scheduleSync();
  }

  @override
  void didUpdateWidget(covariant SidebarTooltip oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.visible != widget.visible ||
        oldWidget.message != widget.message) {
      _scheduleSync();
    }
  }

  @override
  void dispose() {
    _remove();
    super.dispose();
  }

  void _scheduleSync() {
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (!mounted) return;
      _sync();
    });
  }

  void _sync() {
    if (widget.visible) {
      if (_entry == null) {
        _entry = OverlayEntry(builder: _buildOverlay);
        Overlay.of(context, rootOverlay: true).insert(_entry!);
      } else {
        _entry!.markNeedsBuild();
      }
    } else {
      _remove();
    }
  }

  Widget _buildOverlay(BuildContext overlayContext) {
    final palette = overlayContext.palette;
    return Positioned(
      left: 0,
      top: 0,
      child: CompositedTransformFollower(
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
  }

  void _remove() {
    final entry = _entry;
    _entry = null;
    if (entry != null) {
      entry.remove();
      entry.dispose();
    }
  }

  @override
  Widget build(BuildContext context) =>
      CompositedTransformTarget(link: _link, child: widget.child);
}

import 'package:material_ui/material_ui.dart';

import '../design/tokens.dart';
import 'shell_constants.dart';
import 'shell_glyph.dart';
import 'shell_models.dart';

/// Top workspace bar: search, streak, sync status, and connectivity pill.
class AppTopBar extends StatelessWidget {
  const AppTopBar({required this.status, this.brand, super.key});

  final ShellStatus status;

  /// Optional brand for standalone header renders; the sidebar owns it in
  /// the shared top row of AppShell.
  final Widget? brand;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Container(
      height: ShellMetrics.topRowHeight,
      padding: const EdgeInsets.symmetric(
        horizontal: ShellMetrics.headerHorizontalPadding,
      ),
      decoration: BoxDecoration(
        color: palette.surface,
        border: Border(bottom: BorderSide(color: palette.border)),
      ),
      child: Row(
        children: [
          if (brand != null) ...[
            brand!,
            const SizedBox(width: ShellMetrics.headerLeftGap),
          ],
          const _SearchField(),
          const Spacer(),
          _StreakCounter(count: status.streakCount),
          const SizedBox(width: ShellMetrics.headerRightGap),
          _SyncStatus(label: status.syncLabel),
          const SizedBox(width: ShellMetrics.headerRightGap),
          _ConnectivityPill(connectivity: status.connectivity),
        ],
      ),
    );
  }
}

class _SearchField extends StatelessWidget {
  const _SearchField();

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Container(
      width: ShellMetrics.searchWidth,
      height: ShellMetrics.searchHeight,
      padding: const EdgeInsets.symmetric(horizontal: CodeDeckSpace.sm + 2),
      decoration: BoxDecoration(
        color: palette.surfaceInset,
        border: Border.all(color: palette.border),
        borderRadius: BorderRadius.circular(ShellMetrics.searchRadius),
      ),
      child: Row(
        children: [
          ShellGlyph(
            kind: ShellGlyphKind.search,
            color: palette.text3,
            size: ShellMetrics.searchIconSize,
          ),
          const SizedBox(width: CodeDeckSpace.sm),
          Expanded(
            child: Text(
              ShellStrings.searchPlaceholder,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                color: palette.text3,
                fontFamily: CodeDeckFonts.sans,
                fontSize: CodeDeckFontSize.caption,
              ),
            ),
          ),
        ],
      ),
    );
  }
}

class _StreakCounter extends StatelessWidget {
  const _StreakCounter({required this.count});

  final int? count;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        ShellGlyph(
          kind: ShellGlyphKind.flame,
          color: palette.streak,
          size: ShellMetrics.headerGlyphSize,
        ),
        const SizedBox(width: CodeDeckSpace.xs + 2),
        Text(
          count?.toString() ?? ShellStrings.streakPlaceholder,
          style: TextStyle(
            color: palette.text,
            fontFamily: CodeDeckFonts.mono,
            fontSize: CodeDeckFontSize.body,
            fontWeight: FontWeight.w700,
          ),
        ),
      ],
    );
  }
}

class _SyncStatus extends StatelessWidget {
  const _SyncStatus({required this.label});

  final String? label;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        ShellGlyph(
          kind: ShellGlyphKind.refresh,
          color: palette.text3,
          size: ShellMetrics.syncGlyphSize,
        ),
        const SizedBox(width: CodeDeckSpace.sm),
        Text(
          label ?? ShellStrings.syncPlaceholder,
          style: TextStyle(
            color: palette.text3,
            fontFamily: CodeDeckFonts.mono,
            fontSize: CodeDeckFontSize.eyebrow,
            letterSpacing: 0.4,
          ),
        ),
      ],
    );
  }
}

class _ConnectivityPill extends StatelessWidget {
  const _ConnectivityPill({required this.connectivity});

  final ConnectivityStatus connectivity;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final online = connectivity == ConnectivityStatus.online;
    final color = online ? palette.pass : palette.fail;
    return Container(
      padding: const EdgeInsets.symmetric(
        horizontal: ShellMetrics.pillHorizontalPadding,
        vertical: ShellMetrics.pillVerticalPadding,
      ),
      decoration: BoxDecoration(
        color: palette.surfaceRaised,
        border: Border.all(color: palette.border),
        borderRadius: BorderRadius.circular(ShellMetrics.pillRadius),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          ShellGlyph(
            kind: online ? ShellGlyphKind.cloud : ShellGlyphKind.cloudOff,
            color: color,
            size: ShellMetrics.pillGlyphSize,
          ),
          const SizedBox(width: CodeDeckSpace.xs + 2),
          Text(
            online ? ShellStrings.online : ShellStrings.offline,
            style: TextStyle(
              color: color,
              fontFamily: CodeDeckFonts.mono,
              fontSize: CodeDeckFontSize.eyebrow,
              fontWeight: FontWeight.w600,
              letterSpacing: 0.5,
            ),
          ),
        ],
      ),
    );
  }
}

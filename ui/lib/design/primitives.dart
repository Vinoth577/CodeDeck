import 'package:material_ui/material_ui.dart';

import 'tokens.dart';

/// Mono eyebrow heading shared by the Home panels.
class CodeDeckSectionHeader extends StatelessWidget {
  const CodeDeckSectionHeader(
    this.title, {
    this.trailing,
    this.color,
    this.letterSpacing = 0.9,
    super.key,
  });

  final String title;
  final Widget? trailing;
  final Color? color;
  final double letterSpacing;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Row(
      children: [
        Expanded(
          child: Text(
            title,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(
              color: color ?? palette.text3,
              fontFamily: CodeDeckFonts.mono,
              fontSize: CodeDeckFontSize.eyebrow,
              fontWeight: FontWeight.w600,
              letterSpacing: letterSpacing,
            ),
          ),
        ),
        if (trailing != null) trailing!,
      ],
    );
  }
}

/// Small rounded status label.
class CodeDeckPill extends StatelessWidget {
  const CodeDeckPill({
    required this.label,
    required this.foreground,
    required this.background,
    this.padding = const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
    super.key,
  });

  final String label;
  final Color foreground;
  final Color background;
  final EdgeInsetsGeometry padding;

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: padding,
      decoration: BoxDecoration(
        color: background,
        borderRadius: BorderRadius.circular(999),
      ),
      child: Text(
        label,
        maxLines: 1,
        overflow: TextOverflow.ellipsis,
        style: TextStyle(
          color: foreground,
          fontFamily: CodeDeckFonts.mono,
          fontSize: CodeDeckFontSize.caption,
        ),
      ),
    );
  }
}

import 'package:material_ui/material_ui.dart';

import 'tokens.dart';

/// Bordered surface panel shared by the Home cards.
class CodeDeckPanel extends StatelessWidget {
  const CodeDeckPanel({
    required this.child,
    this.padding,
    this.clipBehavior,
    this.color,
    super.key,
  });

  final Widget child;
  final EdgeInsetsGeometry? padding;
  final Clip? clipBehavior;
  final Color? color;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Container(
      clipBehavior: clipBehavior ?? Clip.none,
      padding: padding,
      decoration: BoxDecoration(
        color: color ?? palette.surface,
        border: Border.all(color: palette.border),
        borderRadius: BorderRadius.circular(CodeDeckRadius.panel),
      ),
      child: child,
    );
  }
}

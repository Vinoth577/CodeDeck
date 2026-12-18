import 'package:material_ui/material_ui.dart';

import '../design/tokens.dart';

/// Bordered ledger panel with a single grouped surface.
class HairlinePanel extends StatelessWidget {
  const HairlinePanel({
    super.key,
    required this.eyebrow,
    required this.child,
    this.action,
  });

  final String eyebrow;
  final Widget child;
  final Widget? action;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final textTheme = Theme.of(context).textTheme;
    return DecoratedBox(
      decoration: BoxDecoration(
        color: palette.surface,
        border: Border.all(color: palette.border),
        borderRadius: BorderRadius.circular(CodeDeckRadius.panel),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        mainAxisSize: MainAxisSize.min,
        children: [
          Container(
            height: 40,
            padding: const EdgeInsets.symmetric(horizontal: CodeDeckSpace.lg),
            decoration: BoxDecoration(
              border: Border(bottom: BorderSide(color: palette.border)),
            ),
            child: Row(
              children: [
                Expanded(
                  child: Text(
                    eyebrow.toUpperCase(),
                    style: textTheme.labelSmall,
                  ),
                ),
                ?action,
              ],
            ),
          ),
          Padding(
            padding: const EdgeInsets.all(CodeDeckSpace.xl),
            child: child,
          ),
        ],
      ),
    );
  }
}

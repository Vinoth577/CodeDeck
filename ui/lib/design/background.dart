import 'package:material_ui/material_ui.dart';

import 'tokens.dart';

/// The single app-wide background: a flat canvas with no grid or texture.
///
/// Every screen mounts its content above this layer, so the workspace keeps
/// one continuous surface while navigating. No gradients, glow, glass, or
/// decorative shadows are used.
class CodeDeckBackground extends StatelessWidget {
  const CodeDeckBackground({this.child, super.key});

  /// Content painted above the background.
  final Widget? child;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return ColoredBox(
      color: palette.bg,
      child: child ?? const SizedBox.expand(),
    );
  }
}

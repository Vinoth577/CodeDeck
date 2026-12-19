import 'package:material_ui/material_ui.dart';

import 'tokens.dart';

/// The single app-wide background: the canvas plus its ledger grid.
///
/// Every screen mounts its content above this layer, so the workspace keeps
/// one continuous surface while navigating. The grid stays static while the
/// content scrolls.
class CodeDeckBackground extends StatelessWidget {
  const CodeDeckBackground({this.child, this.showGrid = true, super.key});

  /// Content painted above the background.
  final Widget? child;

  /// Whether the ledger grid is drawn over the base canvas.
  final bool showGrid;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return ColoredBox(
      color: palette.bg,
      child: Stack(
        fit: StackFit.expand,
        children: [
          if (showGrid)
            RepaintBoundary(
              child: CustomPaint(
                painter: LedgerGridPainter(
                  minorColor: palette.grid,
                  majorColor: palette.gridStrong,
                  minorStep: CodeDeckGrid.minorStep,
                  majorStep: CodeDeckGrid.majorStep,
                  devicePixelRatio: MediaQuery.devicePixelRatioOf(context),
                ),
                child: const SizedBox.expand(),
              ),
            ),
          ?child,
        ],
      ),
    );
  }
}

/// Paints the 32px / 128px ledger grid as crisp one-device-pixel rules.
///
/// No anti-aliasing is used so every rule lands on an exact device pixel,
/// which keeps the grid quiet at fractional display scales.
class LedgerGridPainter extends CustomPainter {
  const LedgerGridPainter({
    required this.minorColor,
    required this.majorColor,
    required this.minorStep,
    required this.majorStep,
    required this.devicePixelRatio,
  }) : assert(minorStep > 0),
       assert(majorStep >= minorStep),
       assert(devicePixelRatio > 0);

  final Color minorColor;
  final Color majorColor;
  final double minorStep;
  final double majorStep;
  final double devicePixelRatio;

  @override
  void paint(Canvas canvas, Size size) {
    if (size.isEmpty) return;
    final majorEvery = (majorStep / minorStep).round();
    if (majorEvery < 1) return;
    final hairline = 1 / devicePixelRatio;
    final minorPaint = Paint()
      ..color = minorColor
      ..strokeWidth = hairline
      ..isAntiAlias = false;
    final majorPaint = Paint()
      ..color = majorColor
      ..strokeWidth = hairline
      ..isAntiAlias = false;

    for (var index = 0; index * minorStep <= size.width; index++) {
      final x = _snap(index * minorStep, devicePixelRatio);
      final paint = index % majorEvery == 0 ? majorPaint : minorPaint;
      canvas.drawLine(Offset(x, 0), Offset(x, size.height), paint);
    }
    for (var index = 0; index * minorStep <= size.height; index++) {
      final y = _snap(index * minorStep, devicePixelRatio);
      final paint = index % majorEvery == 0 ? majorPaint : minorPaint;
      canvas.drawLine(Offset(0, y), Offset(size.width, y), paint);
    }
  }

  /// Centers a one-device-pixel rule inside the device pixel it lands on.
  double _snap(double logical, double dpr) {
    final device = (logical * dpr).floor();
    return (device + 0.5) / dpr;
  }

  @override
  bool shouldRepaint(LedgerGridPainter oldDelegate) {
    return oldDelegate.minorColor != minorColor ||
        oldDelegate.majorColor != majorColor ||
        oldDelegate.minorStep != minorStep ||
        oldDelegate.majorStep != majorStep ||
        oldDelegate.devicePixelRatio != devicePixelRatio;
  }
}

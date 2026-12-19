import 'package:material_ui/material_ui.dart';

class StreakFlameIcon extends StatelessWidget {
  const StreakFlameIcon({required this.color, this.size = 20, super.key});

  final Color color;
  final double size;

  @override
  Widget build(BuildContext context) =>
      CustomPaint(size: Size.square(size), painter: _StreakFlamePainter(color));
}

class StreakCheckIcon extends StatelessWidget {
  const StreakCheckIcon({required this.color, this.size = 18, super.key});

  final Color color;
  final double size;

  @override
  Widget build(BuildContext context) =>
      CustomPaint(size: Size.square(size), painter: _StreakCheckPainter(color));
}

class _StreakFlamePainter extends CustomPainter {
  const _StreakFlamePainter(this.color);

  final Color color;

  @override
  void paint(Canvas canvas, Size size) {
    final path = Path()
      ..moveTo(size.width * 0.53, size.height * 0.06)
      ..cubicTo(
        size.width * 0.62,
        size.height * 0.31,
        size.width * 0.96,
        size.height * 0.39,
        size.width * 0.88,
        size.height * 0.70,
      )
      ..cubicTo(
        size.width * 0.82,
        size.height * 0.94,
        size.width * 0.62,
        size.height * 0.98,
        size.width * 0.48,
        size.height * 0.96,
      )
      ..cubicTo(
        size.width * 0.18,
        size.height * 0.91,
        size.width * 0.08,
        size.height * 0.67,
        size.width * 0.21,
        size.height * 0.43,
      )
      ..cubicTo(
        size.width * 0.28,
        size.height * 0.31,
        size.width * 0.39,
        size.height * 0.22,
        size.width * 0.42,
        size.height * 0.08,
      )
      ..cubicTo(
        size.width * 0.46,
        size.height * 0.19,
        size.width * 0.49,
        size.height * 0.26,
        size.width * 0.53,
        size.height * 0.06,
      )
      ..close();
    canvas.drawPath(
      path,
      Paint()
        ..color = color
        ..style = PaintingStyle.stroke
        ..strokeWidth = size.width * 0.09
        ..strokeCap = StrokeCap.round
        ..strokeJoin = StrokeJoin.round,
    );
  }

  @override
  bool shouldRepaint(_StreakFlamePainter oldDelegate) =>
      oldDelegate.color != color;
}

class _StreakCheckPainter extends CustomPainter {
  const _StreakCheckPainter(this.color);

  final Color color;

  @override
  void paint(Canvas canvas, Size size) {
    final path = Path()
      ..moveTo(size.width * 0.2, size.height * 0.52)
      ..lineTo(size.width * 0.43, size.height * 0.74)
      ..lineTo(size.width * 0.82, size.height * 0.28);
    canvas.drawPath(
      path,
      Paint()
        ..color = color
        ..style = PaintingStyle.stroke
        ..strokeWidth = size.width * 0.12
        ..strokeCap = StrokeCap.round
        ..strokeJoin = StrokeJoin.round,
    );
  }

  @override
  bool shouldRepaint(_StreakCheckPainter oldDelegate) =>
      oldDelegate.color != color;
}

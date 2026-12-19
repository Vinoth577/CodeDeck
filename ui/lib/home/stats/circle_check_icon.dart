import 'package:material_ui/material_ui.dart';

class CircleCheckIcon extends StatelessWidget {
  const CircleCheckIcon({required this.color, required this.size, super.key});

  final Color color;
  final double size;

  @override
  Widget build(BuildContext context) =>
      CustomPaint(size: Size.square(size), painter: _CircleCheckPainter(color));
}

class _CircleCheckPainter extends CustomPainter {
  const _CircleCheckPainter(this.color);

  final Color color;

  @override
  void paint(Canvas canvas, Size size) {
    final paint = Paint()
      ..color = color
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1.5
      ..strokeCap = StrokeCap.round
      ..strokeJoin = StrokeJoin.round;
    final center = Offset(size.width / 2, size.height / 2);
    canvas.drawCircle(center, size.shortestSide / 2 - 1, paint);
    canvas.drawPath(
      Path()
        ..moveTo(size.width * 0.29, size.height * 0.52)
        ..lineTo(size.width * 0.44, size.height * 0.67)
        ..lineTo(size.width * 0.73, size.height * 0.36),
      paint,
    );
  }

  @override
  bool shouldRepaint(_CircleCheckPainter oldDelegate) =>
      oldDelegate.color != color;
}

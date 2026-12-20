import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

enum CalendarChallengeGlyphKind {
  arrowForward,
  bookmark,
  chevronLeft,
  chevronRight,
  clock,
  cloudOff,
  star,
}

class CalendarChallengeGlyph extends StatelessWidget {
  const CalendarChallengeGlyph({
    required this.kind,
    required this.color,
    this.size = 18,
    this.filled = false,
    super.key,
  });

  final CalendarChallengeGlyphKind kind;
  final Color color;
  final double size;
  final bool filled;

  @override
  Widget build(BuildContext context) => SizedBox.square(
    dimension: size,
    child: CustomPaint(
      painter: _GlyphPainter(kind: kind, color: color, filled: filled),
    ),
  );
}

class _GlyphPainter extends CustomPainter {
  const _GlyphPainter({
    required this.kind,
    required this.color,
    required this.filled,
  });

  final CalendarChallengeGlyphKind kind;
  final Color color;
  final bool filled;

  @override
  void paint(Canvas canvas, Size size) {
    final stroke = Paint()
      ..color = color
      ..style = filled ? PaintingStyle.fill : PaintingStyle.stroke
      ..strokeWidth = size.shortestSide * 0.1
      ..strokeCap = StrokeCap.round
      ..strokeJoin = StrokeJoin.round;
    switch (kind) {
      case CalendarChallengeGlyphKind.chevronLeft:
        _chevron(canvas, size, stroke, left: true);
      case CalendarChallengeGlyphKind.chevronRight:
        _chevron(canvas, size, stroke, left: false);
      case CalendarChallengeGlyphKind.arrowForward:
        _forward(canvas, size, stroke);
      case CalendarChallengeGlyphKind.clock:
        _clock(canvas, size, stroke);
      case CalendarChallengeGlyphKind.bookmark:
        _bookmark(canvas, size, stroke);
      case CalendarChallengeGlyphKind.star:
        _star(canvas, size, stroke);
      case CalendarChallengeGlyphKind.cloudOff:
        _cloudOff(canvas, size, stroke);
    }
  }

  void _chevron(Canvas canvas, Size size, Paint paint, {required bool left}) {
    final startX = left ? size.width * 0.62 : size.width * 0.38;
    final endX = left ? size.width * 0.38 : size.width * 0.62;
    canvas.drawPath(
      Path()
        ..moveTo(startX, size.height * 0.2)
        ..lineTo(endX, size.height * 0.5)
        ..lineTo(startX, size.height * 0.8),
      paint,
    );
  }

  void _forward(Canvas canvas, Size size, Paint paint) {
    canvas.drawPath(
      Path()
        ..moveTo(size.width * 0.16, size.height * 0.5)
        ..lineTo(size.width * 0.82, size.height * 0.5)
        ..moveTo(size.width * 0.56, size.height * 0.22)
        ..lineTo(size.width * 0.84, size.height * 0.5)
        ..lineTo(size.width * 0.56, size.height * 0.78),
      paint,
    );
  }

  void _clock(Canvas canvas, Size size, Paint paint) {
    final center = Offset(size.width / 2, size.height / 2);
    canvas.drawCircle(center, size.shortestSide * 0.38, paint);
    canvas.drawLine(center, Offset(center.dx, size.height * 0.25), paint);
    canvas.drawLine(center, Offset(size.width * 0.7, center.dy), paint);
  }

  void _bookmark(Canvas canvas, Size size, Paint paint) {
    final path = Path()
      ..moveTo(size.width * 0.25, size.height * 0.12)
      ..lineTo(size.width * 0.75, size.height * 0.12)
      ..lineTo(size.width * 0.75, size.height * 0.88)
      ..lineTo(size.width * 0.5, size.height * 0.68)
      ..lineTo(size.width * 0.25, size.height * 0.88)
      ..close();
    canvas.drawPath(path, paint);
  }

  void _star(Canvas canvas, Size size, Paint paint) {
    final center = Offset(size.width / 2, size.height / 2);
    final outer = size.shortestSide * 0.43;
    final inner = outer * 0.45;
    final path = Path();
    for (var point = 0; point < 10; point++) {
      final angle = -math.pi / 2 + point * math.pi / 5;
      final radius = point.isEven ? outer : inner;
      final position = Offset(
        center.dx + radius * math.cos(angle),
        center.dy + radius * math.sin(angle),
      );
      if (point == 0) {
        path.moveTo(position.dx, position.dy);
      } else {
        path.lineTo(position.dx, position.dy);
      }
    }
    path.close();
    canvas.drawPath(path, paint);
  }

  void _cloudOff(Canvas canvas, Size size, Paint paint) {
    final path = Path()
      ..moveTo(size.width * 0.27, size.height * 0.72)
      ..lineTo(size.width * 0.72, size.height * 0.72)
      ..quadraticBezierTo(
        size.width * 0.88,
        size.height * 0.72,
        size.width * 0.88,
        size.height * 0.56,
      )
      ..quadraticBezierTo(
        size.width * 0.88,
        size.height * 0.4,
        size.width * 0.7,
        size.height * 0.38,
      )
      ..quadraticBezierTo(
        size.width * 0.63,
        size.height * 0.16,
        size.width * 0.43,
        size.height * 0.29,
      )
      ..quadraticBezierTo(
        size.width * 0.26,
        size.height * 0.22,
        size.width * 0.22,
        size.height * 0.42,
      )
      ..quadraticBezierTo(
        size.width * 0.08,
        size.height * 0.5,
        size.width * 0.16,
        size.height * 0.65,
      );
    canvas.drawPath(path, paint);
    canvas.drawLine(
      Offset(size.width * 0.18, size.height * 0.18),
      Offset(size.width * 0.82, size.height * 0.82),
      paint,
    );
  }

  @override
  bool shouldRepaint(_GlyphPainter oldDelegate) =>
      kind != oldDelegate.kind ||
      color != oldDelegate.color ||
      filled != oldDelegate.filled;
}

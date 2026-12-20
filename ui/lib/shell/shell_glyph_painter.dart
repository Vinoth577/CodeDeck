import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

import 'shell_glyph_kind.dart';
import 'shell_navigation_glyphs.dart';

class ShellGlyphPainter extends CustomPainter {
  const ShellGlyphPainter({required this.kind, required this.color});

  final ShellGlyphKind kind;
  final Color color;

  @override
  void paint(Canvas canvas, Size size) {
    final stroke = Paint()
      ..color = color
      ..style = PaintingStyle.stroke
      ..strokeWidth = size.shortestSide * 0.085
      ..strokeCap = StrokeCap.round
      ..strokeJoin = StrokeJoin.round;
    switch (kind) {
      case ShellGlyphKind.search:
        canvas.drawCircle(
          Offset(size.width * 0.43, size.height * 0.43),
          size.width * 0.27,
          stroke,
        );
        canvas.drawLine(
          Offset(size.width * 0.63, size.height * 0.63),
          Offset(size.width * 0.85, size.height * 0.85),
          stroke,
        );
      case ShellGlyphKind.flame:
        _flame(canvas, size, stroke);
      case ShellGlyphKind.refresh:
        _refresh(canvas, size, stroke);
      case ShellGlyphKind.cloud:
        _cloud(canvas, size, stroke);
      case ShellGlyphKind.cloudOff:
        _cloud(canvas, size, stroke);
        canvas.drawLine(
          Offset(size.width * 0.16, size.height * 0.16),
          Offset(size.width * 0.84, size.height * 0.84),
          stroke,
        );
      case ShellGlyphKind.panelOpen:
        _panel(canvas, size, stroke, chevron: 1);
      case ShellGlyphKind.panelClose:
        _panel(canvas, size, stroke, chevron: -1);
      case ShellGlyphKind.panelRest:
        _panel(canvas, size, stroke, chevron: 0);
      case ShellGlyphKind.home:
        paintHomeGlyph(canvas, size, stroke);
      case ShellGlyphKind.practice:
        paintPracticeGlyph(canvas, size, stroke);
      case ShellGlyphKind.progress:
        paintProgressGlyph(canvas, size, stroke);
      case ShellGlyphKind.compete:
        paintCompeteGlyph(canvas, size, stroke);
      case ShellGlyphKind.profile:
        paintProfileGlyph(canvas, size, stroke);
    }
  }

  void _flame(Canvas canvas, Size size, Paint paint) {
    final w = size.width;
    final h = size.height;
    canvas.drawPath(
      Path()
        ..moveTo(w * 0.53, h * 0.06)
        ..cubicTo(w * 0.62, h * 0.31, w * 0.96, h * 0.39, w * 0.88, h * 0.70)
        ..cubicTo(w * 0.82, h * 0.94, w * 0.62, h * 0.98, w * 0.48, h * 0.96)
        ..cubicTo(w * 0.18, h * 0.91, w * 0.08, h * 0.67, w * 0.21, h * 0.43)
        ..cubicTo(w * 0.28, h * 0.31, w * 0.39, h * 0.22, w * 0.42, h * 0.08)
        ..cubicTo(w * 0.46, h * 0.19, w * 0.49, h * 0.26, w * 0.53, h * 0.06)
        ..close(),
      paint,
    );
  }

  void _refresh(Canvas canvas, Size size, Paint paint) {
    final center = Offset(size.width * 0.5, size.height * 0.5);
    final radius = size.shortestSide * 0.32;
    final rect = Rect.fromCircle(center: center, radius: radius);
    const start1 = -math.pi * 0.85;
    const start2 = math.pi * 0.15;
    const sweep = math.pi * 0.62;
    canvas.drawArc(rect, start1, sweep, false, paint);
    canvas.drawArc(rect, start2, sweep, false, paint);
    _arrowHead(canvas, center, radius, start1 + sweep, paint);
    _arrowHead(canvas, center, radius, start2 + sweep, paint);
  }

  void _arrowHead(
    Canvas canvas,
    Offset center,
    double radius,
    double angle,
    Paint paint,
  ) {
    final tip =
        center + Offset(math.cos(angle) * radius, math.sin(angle) * radius);
    final direction = Offset(-math.sin(angle), math.cos(angle));
    final back = tip - direction * (radius * 0.55);
    final normal = Offset(-direction.dy, direction.dx) * (radius * 0.32);
    canvas.drawPath(
      Path()
        ..moveTo(back.dx + normal.dx, back.dy + normal.dy)
        ..lineTo(tip.dx, tip.dy)
        ..lineTo(back.dx - normal.dx, back.dy - normal.dy),
      paint,
    );
  }

  void _cloud(Canvas canvas, Size size, Paint paint) {
    final w = size.width;
    final h = size.height;
    canvas.drawPath(
      Path()
        ..moveTo(w * 0.27, h * 0.72)
        ..lineTo(w * 0.72, h * 0.72)
        ..quadraticBezierTo(w * 0.88, h * 0.72, w * 0.88, h * 0.56)
        ..quadraticBezierTo(w * 0.88, h * 0.40, w * 0.70, h * 0.38)
        ..quadraticBezierTo(w * 0.63, h * 0.16, w * 0.43, h * 0.29)
        ..quadraticBezierTo(w * 0.26, h * 0.22, w * 0.22, h * 0.42)
        ..quadraticBezierTo(w * 0.08, h * 0.50, w * 0.16, h * 0.65),
      paint,
    );
  }

  void _panel(Canvas canvas, Size size, Paint paint, {required int chevron}) {
    final w = size.width;
    final h = size.height;
    final rect = Rect.fromLTRB(w * 0.16, h * 0.14, w * 0.84, h * 0.86);
    canvas.drawRRect(
      RRect.fromRectAndRadius(rect, Radius.circular(size.shortestSide * 0.08)),
      paint,
    );
    canvas.drawLine(
      Offset(w * 0.36, h * 0.14),
      Offset(w * 0.36, h * 0.86),
      paint,
    );
    if (chevron == 1) {
      canvas.drawPath(
        Path()
          ..moveTo(w * 0.52, h * 0.36)
          ..lineTo(w * 0.66, h * 0.5)
          ..lineTo(w * 0.52, h * 0.64),
        paint,
      );
    } else if (chevron == -1) {
      canvas.drawPath(
        Path()
          ..moveTo(w * 0.68, h * 0.36)
          ..lineTo(w * 0.54, h * 0.5)
          ..lineTo(w * 0.68, h * 0.64),
        paint,
      );
    }
  }

  @override
  bool shouldRepaint(ShellGlyphPainter oldDelegate) =>
      kind != oldDelegate.kind || color != oldDelegate.color;
}

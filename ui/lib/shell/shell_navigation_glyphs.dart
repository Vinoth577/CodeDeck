import 'package:material_ui/material_ui.dart';

import 'shell_glyph_kind.dart';

/// Draws the navigation rail glyphs for [kind].
void paintNavigationGlyph(
  Canvas canvas,
  Size size,
  Paint paint,
  ShellGlyphKind kind,
) {
  switch (kind) {
    case ShellGlyphKind.home:
      _home(canvas, size, paint);
    case ShellGlyphKind.practice:
      _practice(canvas, size, paint);
    case ShellGlyphKind.progress:
      _progress(canvas, size, paint);
    case ShellGlyphKind.compete:
      _compete(canvas, size, paint);
    case ShellGlyphKind.profile:
      _profile(canvas, size, paint);
    default:
      break;
  }
}

void _home(Canvas canvas, Size size, Paint paint) {
  final w = size.width;
  final h = size.height;
  canvas.drawPath(
    Path()
      ..moveTo(w * 0.14, h * 0.46)
      ..lineTo(w * 0.5, h * 0.16)
      ..lineTo(w * 0.86, h * 0.46)
      ..moveTo(w * 0.24, h * 0.42)
      ..lineTo(w * 0.24, h * 0.84)
      ..lineTo(w * 0.76, h * 0.84)
      ..lineTo(w * 0.76, h * 0.42),
    paint,
  );
}

void _practice(Canvas canvas, Size size, Paint paint) {
  final w = size.width;
  final h = size.height;
  canvas.drawPath(
    Path()
      ..moveTo(w * 0.36, h * 0.28)
      ..lineTo(w * 0.16, h * 0.5)
      ..lineTo(w * 0.36, h * 0.72)
      ..moveTo(w * 0.64, h * 0.28)
      ..lineTo(w * 0.84, h * 0.5)
      ..lineTo(w * 0.64, h * 0.72)
      ..moveTo(w * 0.56, h * 0.2)
      ..lineTo(w * 0.44, h * 0.8),
    paint,
  );
}

void _progress(Canvas canvas, Size size, Paint paint) {
  final w = size.width;
  final h = size.height;
  final bottom = h * 0.84;
  for (final (x, height) in const [(0.22, 0.28), (0.43, 0.46), (0.64, 0.62)]) {
    final rect = Rect.fromLTRB(
      w * x,
      bottom - h * height,
      w * x + w * 0.14,
      bottom,
    );
    canvas.drawRRect(
      RRect.fromRectAndRadius(rect, Radius.circular(size.shortestSide * 0.03)),
      paint,
    );
  }
}

void _compete(Canvas canvas, Size size, Paint paint) {
  final w = size.width;
  final h = size.height;
  canvas.drawPath(
    Path()
      ..moveTo(w * 0.28, h * 0.18)
      ..lineTo(w * 0.72, h * 0.18)
      ..lineTo(w * 0.68, h * 0.44)
      ..quadraticBezierTo(w * 0.64, h * 0.62, w * 0.5, h * 0.62)
      ..quadraticBezierTo(w * 0.36, h * 0.62, w * 0.32, h * 0.44)
      ..close()
      ..moveTo(w * 0.28, h * 0.26)
      ..quadraticBezierTo(w * 0.12, h * 0.26, w * 0.18, h * 0.44)
      ..quadraticBezierTo(w * 0.22, h * 0.50, w * 0.34, h * 0.50)
      ..moveTo(w * 0.72, h * 0.26)
      ..quadraticBezierTo(w * 0.88, h * 0.26, w * 0.82, h * 0.44)
      ..quadraticBezierTo(w * 0.78, h * 0.50, w * 0.66, h * 0.50)
      ..moveTo(w * 0.5, h * 0.62)
      ..lineTo(w * 0.5, h * 0.78)
      ..moveTo(w * 0.35, h * 0.82)
      ..lineTo(w * 0.65, h * 0.82),
    paint,
  );
}

void _profile(Canvas canvas, Size size, Paint paint) {
  final center = Offset(size.width * 0.5, size.height * 0.5);
  canvas.drawCircle(center, size.shortestSide * 0.36, paint);
  canvas.drawCircle(
    Offset(size.width * 0.5, size.height * 0.39),
    size.shortestSide * 0.11,
    paint,
  );
  canvas.drawPath(
    Path()
      ..moveTo(size.width * 0.28, size.height * 0.74)
      ..quadraticBezierTo(
        size.width * 0.35,
        size.height * 0.55,
        size.width * 0.5,
        size.height * 0.55,
      )
      ..quadraticBezierTo(
        size.width * 0.65,
        size.height * 0.55,
        size.width * 0.72,
        size.height * 0.74,
      )
      ..close(),
    paint,
  );
}

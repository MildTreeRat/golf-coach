import 'dart:io';

import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';

import '../core/core_api.dart';

/// A STRIKEPRO label as Rust shaped it, over its crop if there is one, with a circle and dots on it.
/// [M46 P23]
///
/// **Every shape is Rust's, in the crop's frame** (the M46 plan's C20 and `api::drill`'s module doc):
/// 0 to 1 across the label's box from its left edge and down it from its top edge. This scales each by
/// the box it is drawn in and paints, and works out nothing. The box is [LabelShape.aspect], the crop's
/// own shape, so the crop is drawn filling it and every dot lands where Rust put it.
///
/// With [onTap], a tap anywhere on the box is answered in that same frame, which is the one `pick_mark`
/// takes. The crop is drawn as printed, logo at the top, so a label stuck logo-down shows upside down
/// (P18 finding 8): the frame is the crop's, and turning the picture would move the tap off it.
class LabelView extends StatelessWidget {
  const LabelView({
    super.key,
    required this.label,
    this.cropPath,
    this.circle,
    this.dots = const [],
    this.onTap,
  });

  final LabelShape label;

  /// The rectified crop, a JPEG Rust wrote, or none: then the label is drawn alone.
  final String? cropPath;

  /// The circle the strike was hit at, or none in the baseline.
  final LabelCircle? circle;

  /// Where the strikes landed.
  final List<LabelPoint> dots;

  /// A tap on the label, [x] and [y] from 0 to 1 across it as drawn, or none for a label that is only
  /// shown.
  final void Function(double x, double y)? onTap;

  @override
  Widget build(BuildContext context) {
    final cropPath = this.cropPath;
    return AspectRatio(
      aspectRatio: label.aspect,
      child: LayoutBuilder(
        builder: (context, box) {
          final painted = Stack(
            fit: StackFit.expand,
            children: [
              if (cropPath != null)
                Image.file(
                  File(cropPath),
                  key: const ValueKey('label-crop'),
                  fit: BoxFit.fill,
                  gaplessPlayback: true,
                  // A crop that cannot be shown leaves the drawn label, which still holds every dot.
                  errorBuilder: (context, error, _) => const SizedBox.shrink(),
                ),
              CustomPaint(
                painter: LabelPainter(
                  label: label,
                  circle: circle,
                  dots: dots,
                  paper: cropPath == null,
                ),
              ),
            ],
          );
          final onTap = this.onTap;
          if (onTap == null) {
            return painted;
          }
          return GestureDetector(
            behavior: HitTestBehavior.opaque,
            onTapUp: (tap) => onTap(
              (tap.localPosition.dx / box.maxWidth).clamp(0.0, 1.0),
              (tap.localPosition.dy / box.maxHeight).clamp(0.0, 1.0),
            ),
            child: painted,
          );
        },
      ),
    );
  }
}

/// Paints [LabelView]'s shapes: the label's outline and its printed cross, the circle, and the dots.
///
/// **The colours are fixed, not the theme's**: they are drawn on the label, which is white paper in the
/// crop and drawn as paper without one, whichever appearance the app is in. A dark theme's primary is
/// a pale colour that would vanish on it.
class LabelPainter extends CustomPainter {
  const LabelPainter({
    required this.label,
    this.circle,
    this.dots = const [],
    this.paper = true,
  });

  final LabelShape label;
  final LabelCircle? circle;
  final List<LabelPoint> dots;

  /// Fill the outline as the label's paper, for a label drawn with no crop under it.
  final bool paper;

  static const paperColour = Color(0xFFF0F0EA);
  static const edgeColour = Color(0xFF5F6368);
  static const crossColour = Color(0xFFC62828);
  static const circleColour = Color(0xFF1565C0);
  static const dotColour = Color(0xFFEF6C00);
  static const dotEdgeColour = Color(0xFF212121);

  /// A dot's radius, logical pixels: large enough to see at arm's length, and the same on every label.
  static const dotRadius = 6.0;

  @override
  void paint(Canvas canvas, Size size) {
    Offset at(double x, double y) => Offset(x * size.width, y * size.height);
    Paint stroke(Color colour, double width) => Paint()
      ..color = colour
      ..style = PaintingStyle.stroke
      ..strokeWidth = width;

    final outline = Path()
      ..addPolygon([
        for (final point in label.outline) at(point.x, point.y),
      ], true);
    if (paper) {
      canvas.drawPath(outline, Paint()..color = paperColour);
    }
    canvas.drawPath(outline, stroke(edgeColour, 1.5));

    final cross = at(label.cross.x, label.cross.y);
    final arm = size.shortestSide * 0.08;
    canvas
      ..drawLine(
        cross - Offset(arm, 0),
        cross + Offset(arm, 0),
        stroke(crossColour, 1.5),
      )
      ..drawLine(
        cross - Offset(0, arm),
        cross + Offset(0, arm),
        stroke(crossColour, 1.5),
      );

    final circle = this.circle;
    if (circle != null) {
      canvas.drawOval(
        Rect.fromCenter(
          center: at(circle.x, circle.y),
          width: 2 * circle.rx * size.width,
          height: 2 * circle.ry * size.height,
        ),
        stroke(circleColour, 2.5),
      );
    }

    for (final dot in dots) {
      final centre = at(dot.x, dot.y);
      canvas
        ..drawCircle(centre, dotRadius, Paint()..color = dotColour)
        ..drawCircle(centre, dotRadius, stroke(dotEdgeColour, 1.5));
    }
  }

  @override
  bool shouldRepaint(LabelPainter old) =>
      old.label != label ||
      old.circle != circle ||
      old.paper != paper ||
      !listEquals(old.dots, dots);
}

import 'package:flutter/material.dart';

import '../core/core_api.dart';
import 'label_painter.dart';

/// Paints C21's heat map, Rust's grid of densities over the label, as cells of one fixed sequential
/// colour ramp, clipped to the label's outline. [M46 P25]
///
/// **Every number is Rust's** (rule 8): each cell's value, 0 to 1 with the densest at exactly 1, and
/// each cell's size as a share of the label's box (`HeatMapView`). This scales the cells by the box it is
/// drawn in and colours them, and smooths, normalises and thresholds nothing. The grid's last row and
/// column run past the label's box, which is why the cells are clipped to the outline rather than to
/// the box.
///
/// **It paints the label's paper itself**, under the cells, since a paper painted over them would hide
/// them: [LabelView] has [LabelPainter] leave the paper out when a heat map is shown, and draws the
/// outline, the cross and the circle over the cells.
class HeatPainter extends CustomPainter {
  const HeatPainter({required this.heat, required this.label});

  final HeatMapView heat;
  final LabelShape label;

  /// The ramp's stops, lowest first: yellow through orange to a deep red, ColorBrewer's five-class
  /// YlOrRd, a sequential ramp that stays in order in greyscale and for the common colour blindnesses.
  /// **The lowest is transparent**, so the faint tail of the density fades into the label's paper rather
  /// than tinting the whole label, and a cell is only as strong as its value. Fixed, not the theme's, for
  /// [LabelPainter]'s reason: it is drawn on the label's paper whichever appearance the app is in.
  static const ramp = <(double, Color)>[
    (0.0, Color(0x00FFFFB2)),
    (0.2, Color(0xFFFECC5C)),
    (0.5, Color(0xFFFD8D3C)),
    (0.8, Color(0xFFF03B20)),
    (1.0, Color(0xFFBD0026)),
  ];

  /// A cell's colour for its value, along [ramp]. A value outside 0 to 1, which Rust never sends, takes
  /// the nearer end rather than throwing in a paint.
  static Color colourOf(double value) {
    final v = value.isNaN ? 0.0 : value.clamp(0.0, 1.0);
    for (var i = 1; i < ramp.length; i++) {
      final (high, to) = ramp[i];
      if (v <= high) {
        final (low, from) = ramp[i - 1];
        return Color.lerp(from, to, (v - low) / (high - low))!;
      }
    }
    return ramp.last.$2;
  }

  @override
  void paint(Canvas canvas, Size size) {
    final outline = Path()
      ..addPolygon([
        for (final point in label.outline)
          Offset(point.x * size.width, point.y * size.height),
      ], true);
    final width = heat.cellWidth * size.width;
    final height = heat.cellHeight * size.height;
    canvas
      ..save()
      ..clipPath(outline)
      ..drawPath(outline, Paint()..color = LabelPainter.paperColour);
    for (final (r, row) in heat.rows.indexed) {
      for (final (c, value) in row.indexed) {
        canvas.drawRect(
          Rect.fromLTWH(c * width, r * height, width, height),
          // Not anti-aliased, so that two cells meeting at a fraction of a pixel leave no seam between
          // them.
          Paint()
            ..color = colourOf(value)
            ..isAntiAlias = false,
        );
      }
    }
    canvas.restore();
  }

  /// The view's values only change with a new view, and `HeatMapView`'s `==` compares its rows by
  /// identity, so a new grid repaints and the same one does not.
  @override
  bool shouldRepaint(HeatPainter old) => old.heat != heat || old.label != label;
}

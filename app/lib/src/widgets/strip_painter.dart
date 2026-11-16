import 'dart:io';

import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';

import '../core/core_api.dart';

/// One divot on the strip: its span from start to end and its estimated low point, each a share across
/// the strip from its left edge, as Rust worked them (`PowderStrikeCard.bar` and `.low_point_at`, and
/// P27's `PowderBar`). [M44 P25]
typedef StripBar = ({StripSpan span, double? lowPointAt});

/// The powder line's strip as Rust shaped it: the strip's JPEG with the line and the window drawn over
/// it, and each divot as a bar beneath, from its start to its end with a dot at its estimated low point
/// (the M44 plan's C18). [M44 P25]
///
/// **Every shape is Rust's, as a share across the strip** (`api::powder`'s module doc): the strip is the
/// photo turned so the line runs up it with the target to the right, so where the line, the window and
/// each divot lie is a place across it, and nothing down it is golf. This scales each by the width it is
/// drawn at and paints, and works out nothing. So **the bars are drawn beneath the photo, a row each**,
/// not over it: Rust gives a divot's span across the strip and not its height in it, and a bar laid over
/// the photo at a made-up height would say the divot is there.
///
/// **The photo fills the width**, scaled to it at its own shape, so a share across the view is the same
/// share across the image, which is what `pick_divot` takes. Until the JPEG is read (or if it cannot be)
/// the photo's box is [placeholderHeight] tall, the line and window still drawn and a tap still placed
/// across it: its height is layout and never golf.
///
/// With [onTap], a tap on the photo is answered as a share across it, 0 at its left edge and 1 at its
/// right. [taps] are the taps taken so far, drawn as marks, so the golfer sees where the first of a
/// pick's two landed.
///
/// The progress view draws its diagram with the same [StripPainter], with no photo ([StripDiagram]).
class PowderStripView extends StatelessWidget {
  const PowderStripView({
    super.key,
    required this.strip,
    this.stripPath,
    this.bars = const [],
    this.taps = const [],
    this.onTap,
  });

  /// The line and the window, across the strip.
  final StripView strip;

  /// The strip's JPEG, Rust's, or none: then the line and the window are drawn on paper.
  final String? stripPath;

  /// The divots this card shows, a row each beneath the photo.
  final List<StripBar> bars;

  /// The taps taken so far on the photo, shares across it.
  final List<double> taps;

  /// A tap on the photo, as a share across it, or none for a strip that is only shown.
  final void Function(double x)? onTap;

  /// The photo's box before its JPEG is read, logical pixels.
  static const placeholderHeight = 160.0;

  /// One bar's row beneath the photo, logical pixels: room for the bar and its dot.
  static const barRow = 28.0;

  @override
  Widget build(BuildContext context) {
    final stripPath = this.stripPath;
    final onTap = this.onTap;
    final photo = LayoutBuilder(
      builder: (context, box) {
        final painted = Stack(
          children: [
            ConstrainedBox(
              constraints: const BoxConstraints(minHeight: placeholderHeight),
              child: stripPath == null
                  ? const SizedBox(width: double.infinity)
                  : Image.file(
                      File(stripPath),
                      key: const ValueKey('strip-photo'),
                      width: double.infinity,
                      fit: BoxFit.fitWidth,
                      gaplessPlayback: true,
                      // A strip that cannot be shown leaves the line and the window, and a tap is still
                      // placed across the box, which is the strip's width.
                      errorBuilder: (context, error, _) =>
                          const SizedBox(width: double.infinity),
                    ),
            ),
            Positioned.fill(
              child: CustomPaint(
                painter: StripPainter(
                  strip: strip,
                  taps: taps,
                  labels: true,
                  paper: stripPath == null,
                ),
              ),
            ),
          ],
        );
        if (onTap == null) {
          return painted;
        }
        return GestureDetector(
          behavior: HitTestBehavior.opaque,
          onTapUp: (tap) =>
              onTap((tap.localPosition.dx / box.maxWidth).clamp(0.0, 1.0)),
          child: painted,
        );
      },
    );
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        photo,
        if (bars.isNotEmpty)
          SizedBox(
            key: const ValueKey('strip-bars'),
            height: barRow * bars.length,
            child: CustomPaint(
              painter: StripPainter(strip: strip, bars: bars, paper: true),
            ),
          ),
      ],
    );
  }
}

/// The progress view's diagram (the M44 plan's C18): the line and the club's window across a strip of
/// paper, the line's and the target's words along its top, and every divot beneath as a bar from its
/// start to its end with a dot at its estimated low point, a row each, oldest at the top. [M44 P27]
///
/// **Every shape is Rust's**, as on the card: `PowderProgressView.strip` and each `PowderBar`, shares
/// across a frame of one unit an inch that Rust widened to hold every bar and the window, so nothing
/// is clipped and nothing here is measured. The line and the band run down the words' strip and every
/// bar's row, so each divot is seen against them.
///
/// **The rows shrink as divots gather**, from [PowderStripView.barRow] each, the card's, down to
/// [minRow], so that up to [fitsHeight]'s worth of a club's divots are seen whole at a glance, and a
/// long history grows the diagram again rather than squeezing a bar under its dot. Up and down mean
/// nothing but the order: a strike stores no place along the line.
///
/// **A baseline's bars are drawn as a block's are**, though each carries its stage. The tape's view
/// draws a differential strike apart because it was aimed off the label's centre, so its circle does
/// not judge it. A baseline's divot is aimed where a block's is, just after the line, so the band
/// says as much about it as about any.
class StripDiagram extends StatelessWidget {
  const StripDiagram({super.key, required this.strip, this.bars = const []});

  /// The line and the window, across the diagram.
  final StripView strip;

  /// The divots, oldest first.
  final List<StripBar> bars;

  /// The words' strip along the top, logical pixels: one line of [StripPainter]'s words.
  static const wordsHeight = 28.0;

  /// The height the bars are fitted into before their rows reach [minRow], logical pixels.
  static const fitsHeight = 320.0;

  /// The thinnest row a bar is given, logical pixels: a 2 px bar and its dot, apart from the next.
  static const minRow = 6.0;

  /// The row each of [count] bars is given: the card's, until [fitsHeight] is filled, then less, to
  /// [minRow] at the least.
  static double rowFor(int count) => count == 0
      ? 0
      : (fitsHeight / count).clamp(minRow, PowderStripView.barRow);

  @override
  Widget build(BuildContext context) => Column(
    crossAxisAlignment: CrossAxisAlignment.stretch,
    children: [
      SizedBox(
        key: const ValueKey('diagram-words'),
        height: wordsHeight,
        child: CustomPaint(
          painter: StripPainter(strip: strip, labels: true, paper: true),
        ),
      ),
      if (bars.isNotEmpty)
        SizedBox(
          key: const ValueKey('diagram-bars'),
          height: rowFor(bars.length) * bars.length,
          child: CustomPaint(
            painter: StripPainter(strip: strip, bars: bars, paper: true),
          ),
        ),
    ],
  );
}

/// Paints the strip's shapes in the box it is given: the window as a band, the line, each bar in a row
/// of its own with its dot, the taps, and the line's and the target's words. [M44 P25]
///
/// **The colours are fixed, not the theme's**, as `LabelPainter`'s are: they are drawn on turf in the
/// photo and on paper beneath it, whichever appearance the app is in.
class StripPainter extends CustomPainter {
  const StripPainter({
    required this.strip,
    this.bars = const [],
    this.taps = const [],
    this.labels = false,
    this.paper = false,
  });

  final StripView strip;
  final List<StripBar> bars;
  final List<double> taps;

  /// Draw [StripView.lineLabel] by the line's top and [StripView.targetSide] at the right edge.
  final bool labels;

  /// Fill the box as paper, for a strip drawn with no photo under it.
  final bool paper;

  static const paperColour = Color(0xFFF0F0EA);
  static const lineColour = Color(0xFFC62828);
  static const windowColour = Color(0xFF1565C0);
  static const barColour = Color(0xFFEF6C00);
  static const dotColour = Color(0xFF212121);
  static const tapColour = Color(0xFFFFD600);
  static const inkColour = Color(0xFF212121);

  @override
  void paint(Canvas canvas, Size size) {
    double across(double share) => share.clamp(0.0, 1.0) * size.width;
    Paint stroke(Color colour, double width) => Paint()
      ..color = colour
      ..style = PaintingStyle.stroke
      ..strokeWidth = width;

    if (paper) {
      canvas.drawRect(Offset.zero & size, Paint()..color = paperColour);
    }

    final window = strip.window;
    if (window != null) {
      final band = Rect.fromLTRB(
        across(window.from < window.to ? window.from : window.to),
        0,
        across(window.from < window.to ? window.to : window.from),
        size.height,
      );
      canvas
        ..drawRect(band, Paint()..color = windowColour.withValues(alpha: 0.22))
        ..drawLine(band.topRight, band.bottomRight, stroke(windowColour, 1.5));
    }

    final line = across(strip.lineAt);
    canvas.drawLine(
      Offset(line, 0),
      Offset(line, size.height),
      stroke(lineColour, 2.5),
    );

    if (bars.isNotEmpty) {
      final row = size.height / bars.length;
      for (final (i, bar) in bars.indexed) {
        final y = row * (i + 0.5);
        final thick = (row * 0.4).clamp(2.0, 10.0);
        canvas.drawLine(
          Offset(across(bar.span.from), y),
          Offset(across(bar.span.to), y),
          stroke(barColour, thick)..strokeCap = StrokeCap.round,
        );
        final low = bar.lowPointAt;
        if (low != null) {
          canvas.drawCircle(
            Offset(across(low), y),
            thick * 0.6 + 1,
            Paint()..color = dotColour,
          );
        }
      }
    }

    for (final tap in taps) {
      final x = across(tap);
      canvas
        ..drawLine(Offset(x, 0), Offset(x, size.height), stroke(inkColour, 4))
        ..drawLine(Offset(x, 0), Offset(x, size.height), stroke(tapColour, 2));
    }

    if (labels) {
      _word(canvas, strip.lineLabel, Offset(line + 4, 4), size);
      _word(
        canvas,
        strip.targetSide,
        Offset(size.width - 4, 4),
        size,
        end: true,
      );
    }
  }

  /// [word] on a pale halo at [at], its left edge there, or its right edge with [end], kept inside
  /// [size] so that a line near an edge keeps its word on the strip.
  void _word(
    Canvas canvas,
    String word,
    Offset at,
    Size size, {
    bool end = false,
  }) {
    final text = TextPainter(
      text: TextSpan(
        text: word,
        style: const TextStyle(
          color: inkColour,
          fontSize: 12,
          fontWeight: FontWeight.w700,
        ),
      ),
      textDirection: TextDirection.ltr,
    )..layout();
    final left = (end ? at.dx - text.width : at.dx).clamp(
      2.0,
      (size.width - text.width - 2).clamp(2.0, double.infinity),
    );
    final corner = Offset(left, at.dy);
    canvas.drawRRect(
      RRect.fromRectAndRadius(
        (corner & text.size).inflate(2),
        const Radius.circular(3),
      ),
      Paint()..color = paperColour.withValues(alpha: 0.85),
    );
    text.paint(canvas, corner);
  }

  @override
  bool shouldRepaint(StripPainter old) =>
      old.strip != strip ||
      old.labels != labels ||
      old.paper != paper ||
      !listEquals(old.bars, bars) ||
      !listEquals(old.taps, taps);
}

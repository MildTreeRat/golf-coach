// The golf ball that replaces the tab bar: the M46 plan's D15 and C18. [M46 P26]
//
// It was built as a widget on its own, and since M46 P27 the shell mounts it over its pages in place of
// the tab bar (`shell.dart`).

import 'dart:math' as math;
import 'dart:ui' show lerpDouble;

import 'package:flutter/material.dart';

import 'theme.dart';

/// The app's navigation: a golf ball at the foot of the page that fans an arc of greens, one per page,
/// each with a flag naming it. Tapping a green rolls the ball into its cup, then opens the page.
/// [M46 P26]
///
/// **It is an overlay, not a bar.** It fills the box it is given, which must be bounded, and is meant
/// to sit over the pages in a [Stack]. Closed, nothing but the ball takes a touch, so the page under it
/// works as if the ball were not there, apart from the [clearance] at its foot. Open, a scrim covers
/// the page. A tap on the scrim closes the arc, and so does the ball. [BlockSemantics] hides the page
/// from VoiceOver while the arc is open, so a semantics label finds only the greens, even when a page
/// shows a title with the same word.
///
/// **It holds whether the arc is open, not which page is shown.** [current] is the parent's to keep.
/// [onSelected] is told the index once the ball is in the cup, and the parent switches the page. The
/// current page's green rolls and calls [onSelected] like any other, since a green that did something
/// different for one page would need its own explanation and the parent's switch is a no-op.
///
/// **Reduced motion.** With it on, the arc opens and closes at once and a green opens its page at once,
/// with no roll. The plan's C18 names `MediaQuery.disableAnimations` for "iOS Reduce Motion", but iOS
/// does not set that flag: Flutter reports Reduce Motion as `AccessibilityFeatures.reduceMotion`, and
/// `disableAnimations` as Android's "Remove animations" (`MediaQueryData.disableAnimations`' own doc,
/// Flutter 3.47). So either one stills it: the first keeps C18's letter, the second its intent.
///
/// A route was the other way to show the arc, and was not taken: "tap outside" would then be a pop,
/// and the roll's page switch would follow a pop, so two owners would hold one open arc. The sheets
/// and pushed screens on the root navigator (the block sheet, the progress view) cover the ball, which
/// is right, since none of them leads to another page.
class GolfNav extends StatefulWidget {
  const GolfNav({
    super.key,
    required this.pages,
    required this.current,
    required this.onSelected,
  });

  /// Each page's name, in the arc's order from left to right. Each green's flag shows it, and it is
  /// the green's semantics label (C18). The layout is measured for four and for five (M56 C4); more
  /// are not checked to fit.
  final List<String> pages;

  /// The index into [pages] of the page shown, whose flag is marked.
  final int current;

  /// Told the index of the green tapped, after the roll.
  final ValueChanged<int> onSelected;

  /// The ball's semantics label (C18).
  static const ballLabel = 'Navigate';

  /// The height, above the safe area, a page should keep clear at its foot so nothing sits under the
  /// ball: its touch target and a gap on either side.
  static const clearance = touchTarget + 2 * _gap;

  /// The roll into a cup, C18's "about 450 ms".
  static const rollDuration = Duration(milliseconds: 450);

  /// The arc fanning out from the ball, and folding back into it. Short, since it stands between the
  /// golfer and every page.
  static const fanDuration = Duration(milliseconds: 200);

  @override
  State<GolfNav> createState() => _GolfNavState();
}

/// Between the ball's touch target and the safe area below it, and above it to the page.
const _gap = 8.0;

/// The ball as drawn, inside its [touchTarget].
const _ballDiameter = 44.0;

/// The least left clear at either side of the arc.
const _edge = 4.0;

/// The most a green may be across, and the most from one green's centre to the next.
///
/// **The greens are spaced evenly across the screen and set on a circle about the ball**, rather than
/// at even angles about it. At even angles (160° to 20°) on a 320 pt screen, worked out by hand for
/// these sizes, each outer green's box overlaps its neighbour's by 16 pt across and 13 pt down, so a
/// tap near the edge could be answered by the wrong page. Spaced across, no box reaches the next for any width, and the circle
/// still makes the arc.
///
/// **Five greens still fit that spacing** (M56 C4). At 320 pt the five share `(320 - 8) / 5 = 62.4`
/// pt, so each green is 60.4 across, still a [touchTarget]. The outer cups sit 124.8 pt either side
/// of the ball and 70.9 pt above it, so the green's foot clears the ball's 56 pt target. A sixth
/// would be `(320 - 8) / 6 = 52` pt of spacing and a 50 pt green, under the target, which is why
/// five is the count this measurement stops at.
const _greenWidthMost = 64.0;
const _spacingMost = 76.0;

/// A green is its flag over its pin, with the green itself at its foot.
const _greenHeight = 76.0;
const _flagHeight = 24.0;

/// From a green's foot up to its cup, which is the point the arc places and the ball rolls to.
const _cupFromFoot = 12.0;

/// How far the arc's circle reaches beyond the outer greens, in spacings: enough that the outer two sit
/// clear above the ball's row, not beside it.
const _arcBeyondEnds = 0.3;

/// The scrim's darkest, once the arc is open.
const _scrimAlpha = 0.5;

/// The part of the roll spent rolling. The rest is the drop into the cup, as the ball shrinks to
/// [_inCup] of its size.
const _rolling = 0.75;
const _inCup = 0.3;

/// Where each part sits in a box of [size] with [inset] of safe area at its foot.
class _Layout {
  _Layout(Size size, double inset, int count)
    : spacing = math.min(_spacingMost, (size.width - 2 * _edge) / count),
      rest = Offset(
        size.width / 2,
        size.height - inset - _gap - touchTarget / 2,
      ) {
    final half = (count - 1) / 2;
    final radius = spacing * (half + _arcBeyondEnds);
    cups = [
      for (var i = 0; i < count; i++)
        rest +
            Offset(
              (i - half) * spacing,
              -math.sqrt(
                radius * radius - (i - half) * spacing * (i - half) * spacing,
              ),
            ),
    ];
  }

  final double spacing;

  /// The ball's centre at rest, above the safe area.
  final Offset rest;

  /// Each green's cup, the arc's points.
  late final List<Offset> cups;

  /// A green's width: at most the spacing less a hairline, so that no green's box reaches the next.
  double get greenWidth => math.min(_greenWidthMost, spacing - 2);
}

class _GolfNavState extends State<GolfNav> with TickerProviderStateMixin {
  late final _fan = AnimationController(
    vsync: this,
    duration: GolfNav.fanDuration,
  );
  late final _roll = AnimationController(
    vsync: this,
    duration: GolfNav.rollDuration,
  )..addStatusListener(_rolled);

  bool _open = false;

  /// The green the ball is rolling to, while it rolls.
  int? _target;

  @override
  void dispose() {
    _fan.dispose();
    _roll.dispose();
    super.dispose();
  }

  /// Reduced motion, by either of the two flags (the class doc says why two).
  bool _still() =>
      MediaQuery.disableAnimationsOf(context) ||
      View.of(context).platformDispatcher.accessibilityFeatures.reduceMotion;

  /// A roll runs only with the arc open, so a closed arc never has a roll to wait for.
  void _toggle() {
    if (_open) {
      _close();
      return;
    }
    setState(() => _open = true);
    if (_still()) {
      _fan.value = 1;
    } else {
      _fan.forward();
    }
  }

  /// A roll in progress is not stopped: the ball is on its way, and the page follows.
  void _close() {
    if (_roll.isAnimating) {
      return;
    }
    setState(() => _open = false);
    if (_still()) {
      _fan.value = 0;
    } else {
      _fan.reverse();
    }
  }

  void _choose(int index) {
    if (!_open || _roll.isAnimating) {
      return;
    }
    if (_still()) {
      _arrive(index);
      return;
    }
    setState(() => _target = index);
    _roll.forward(from: 0);
  }

  void _rolled(AnimationStatus status) {
    final target = _target;
    if (status == AnimationStatus.completed && target != null) {
      _arrive(target);
    }
  }

  /// The ball is in the cup: the arc closes at once, behind the page it opens, and the ball is back at
  /// rest on that page.
  void _arrive(int index) {
    setState(() {
      _open = false;
      _target = null;
    });
    _fan.value = 0;
    _roll.value = 0;
    widget.onSelected(index);
  }

  @override
  Widget build(BuildContext context) {
    assert(widget.pages.isNotEmpty);
    assert(0 <= widget.current && widget.current < widget.pages.length);
    final inset = MediaQuery.paddingOf(context).bottom;
    final scrim = Theme.of(context).colorScheme.scrim;
    return LayoutBuilder(
      builder: (context, box) {
        assert(box.hasBoundedWidth && box.hasBoundedHeight);
        final layout = _Layout(box.biggest, inset, widget.pages.length);
        return AnimatedBuilder(
          animation: Listenable.merge([_fan, _roll]),
          builder: (context, _) {
            final fan = Curves.easeOutCubic.transform(_fan.value);
            final width = layout.greenWidth;
            return Stack(
              clipBehavior: Clip.none,
              children: [
                if (_open)
                  Positioned.fill(
                    child: BlockSemantics(
                      child: GestureDetector(
                        behavior: HitTestBehavior.opaque,
                        excludeFromSemantics: true,
                        onTap: _close,
                        child: ColoredBox(
                          color: scrim.withValues(alpha: _scrimAlpha * fan),
                        ),
                      ),
                    ),
                  ),
                if (_fan.value > 0)
                  for (final (i, page) in widget.pages.indexed)
                    _placed(
                      Offset.lerp(layout.rest, layout.cups[i], fan)!,
                      width,
                      // Folding away, a green is neither touched nor read.
                      _open
                          ? _Green(
                              label: page,
                              current: i == widget.current,
                              width: width,
                              opacity: fan,
                              onTap: () => _choose(i),
                            )
                          : IgnorePointer(
                              child: ExcludeSemantics(
                                child: _Green(
                                  label: page,
                                  current: i == widget.current,
                                  width: width,
                                  opacity: fan,
                                  onTap: null,
                                ),
                              ),
                            ),
                    ),
                _ball(layout),
              ],
            );
          },
        );
      },
    );
  }

  /// A green whose cup is at [cup].
  Positioned _placed(Offset cup, double width, Widget green) => Positioned(
    left: cup.dx - width / 2,
    top: cup.dy - (_greenHeight - _cupFromFoot),
    child: green,
  );

  Widget _ball(_Layout layout) {
    var centre = layout.rest;
    var turn = 0.0;
    var scale = 1.0;
    final target = _target;
    if (target != null) {
      final t = _roll.value;
      final travel = Curves.easeInOut.transform((t / _rolling).clamp(0.0, 1.0));
      final path = layout.cups[target] - layout.rest;
      centre = layout.rest + path * travel;
      // Rolling without slipping turns the ball by the distance over its radius. Only the part across
      // the screen shows as a turn in the plane: a ball rolling straight up the screen turns about an
      // axis lying in it.
      turn = path.dx * travel / (_ballDiameter / 2);
      if (t > _rolling) {
        scale = lerpDouble(
          1,
          _inCup,
          Curves.easeIn.transform((t - _rolling) / (1 - _rolling)),
        )!;
      }
    }
    return Positioned(
      left: centre.dx - touchTarget / 2,
      top: centre.dy - touchTarget / 2,
      child: Semantics(
        container: true,
        button: true,
        label: GolfNav.ballLabel,
        child: GestureDetector(
          behavior: HitTestBehavior.opaque,
          onTap: _toggle,
          child: SizedBox.square(
            key: const ValueKey('golf-nav-ball'),
            dimension: touchTarget,
            child: Center(
              child: CustomPaint(
                size: const Size.square(_ballDiameter),
                painter: BallPainter(turn: turn, scale: scale),
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// One green: its flag naming the page over its pin, and the green with its cup at the foot.
///
/// The flag is the theme's, so the current page's is marked in the app's own primary colour and in
/// bold, which is the mark a colour-blind golfer still sees. The pin and green are [GreenPainter]'s.
class _Green extends StatelessWidget {
  const _Green({
    required this.label,
    required this.current,
    required this.width,
    required this.opacity,
    required this.onTap,
  });

  final String label;
  final bool current;
  final double width;
  final double opacity;
  final VoidCallback? onTap;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final scheme = theme.colorScheme;
    return Semantics(
      container: true,
      button: true,
      selected: current,
      label: label,
      child: GestureDetector(
        behavior: HitTestBehavior.opaque,
        onTap: onTap,
        // The flag's text is the label already: read twice, VoiceOver would say it twice.
        child: ExcludeSemantics(
          child: Opacity(
            opacity: opacity,
            child: SizedBox(
              width: width,
              height: _greenHeight,
              child: Column(
                children: [
                  Container(
                    height: _flagHeight,
                    alignment: Alignment.center,
                    padding: const EdgeInsets.symmetric(horizontal: 4),
                    decoration: BoxDecoration(
                      color: current
                          ? scheme.primary
                          : scheme.surfaceContainerHighest,
                      borderRadius: BorderRadius.circular(4),
                      border: current
                          ? null
                          : Border.all(color: scheme.outlineVariant),
                    ),
                    // Scaled down rather than cut off, at a large text size or on a narrow screen.
                    child: FittedBox(
                      fit: BoxFit.scaleDown,
                      child: Text(
                        label,
                        maxLines: 1,
                        style: theme.textTheme.labelMedium?.copyWith(
                          color: current ? scheme.onPrimary : scheme.onSurface,
                          fontWeight: current
                              ? FontWeight.w800
                              : FontWeight.w500,
                        ),
                      ),
                    ),
                  ),
                  const Expanded(
                    child: CustomPaint(
                      size: Size.infinite,
                      painter: GreenPainter(),
                    ),
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// A green under its flag: the pin from the flag down to the cup, the green round the cup, and the cup.
///
/// **The colours are fixed, not the theme's**, as `LabelPainter`'s are: a green is green and a pin is
/// white in either appearance, and the scrim under the arc darkens whatever page is behind it.
class GreenPainter extends CustomPainter {
  const GreenPainter();

  static const greenColour = Color(0xFF43A047);
  static const fringeColour = Color(0xFF2E7D32);
  static const cupColour = Color(0xFF1B1B1B);
  static const pinColour = Color(0xFFF5F5F5);

  @override
  void paint(Canvas canvas, Size size) {
    final cup = Offset(size.width / 2, size.height - _cupFromFoot);
    final green = Rect.fromCenter(
      center: cup,
      width: size.width - 4,
      height: 2 * (_cupFromFoot - 1),
    );
    canvas
      ..drawOval(green, Paint()..color = greenColour)
      ..drawOval(
        green,
        Paint()
          ..color = fringeColour
          ..style = PaintingStyle.stroke
          ..strokeWidth = 1.5,
      )
      ..drawOval(
        Rect.fromCenter(center: cup, width: 12, height: 6),
        Paint()..color = cupColour,
      )
      ..drawLine(
        Offset(size.width / 2, 0),
        cup,
        Paint()
          ..color = pinColour
          ..strokeWidth = 2
          ..strokeCap = StrokeCap.round,
      );
  }

  @override
  bool shouldRepaint(GreenPainter oldDelegate) => false;
}

/// The golf ball: a white sphere lit from the upper left, with dimples on a hexagonal grid that turn
/// with [turn] (radians, clockwise on the screen) while the light stays put, and drawn at [scale] of
/// its size as it drops into a cup.
///
/// A dimple is drawn narrower across the radius the nearer it is to the rim, as a dimple on a sphere
/// is seen, which is what makes a disc read as a ball. The colours are fixed: a golf ball is white in
/// either appearance, and its shadow is what sets it off a light page.
class BallPainter extends CustomPainter {
  const BallPainter({this.turn = 0, this.scale = 1});

  final double turn;
  final double scale;

  static const litColour = Color(0xFFFAFAFA);
  static const shadeColour = Color(0xFFC4C8CD);
  static const edgeColour = Color(0xFF8F959B);
  static const dimpleColour = Color(0x4D5F656B);
  static const shadowColour = Color(0x66000000);

  /// Dimples across the ball's radius, so their size follows the ball's as it shrinks.
  static const dimplesPerRadius = 3.4;

  /// Dimples this near the rim, as a share of the radius, are left out: they would be slivers.
  static const rim = 0.93;

  @override
  void paint(Canvas canvas, Size size) {
    final centre = size.center(Offset.zero);
    final radius = size.shortestSide / 2 * scale;
    if (radius <= 0) {
      return;
    }
    final ball = Rect.fromCircle(center: centre, radius: radius);
    canvas
      ..drawCircle(
        centre + Offset(0, radius * 0.12),
        radius,
        Paint()
          ..color = shadowColour
          ..maskFilter = MaskFilter.blur(BlurStyle.normal, radius * 0.15),
      )
      ..drawCircle(
        centre,
        radius,
        Paint()
          ..shader = const RadialGradient(
            center: Alignment(-0.35, -0.4),
            radius: 0.95,
            colors: [litColour, shadeColour],
          ).createShader(ball),
      );

    final pitch = radius / dimplesPerRadius;
    final dimple = Paint()..color = dimpleColour;
    final across = math.cos(turn);
    final down = math.sin(turn);
    final rows = (radius / (pitch * math.sqrt(3) / 2)).ceil();
    final columns = (radius / pitch).ceil() + 1;
    for (var row = -rows; row <= rows; row++) {
      final y = row * pitch * math.sqrt(3) / 2;
      final shift = row.isOdd ? pitch / 2 : 0.0;
      for (var column = -columns; column <= columns; column++) {
        final x = column * pitch + shift;
        final at = Offset(x * across - y * down, x * down + y * across);
        final distance = at.distance / radius;
        if (distance > rim) {
          continue;
        }
        final depth = math.sqrt(1 - distance * distance);
        canvas
          ..save()
          ..translate(centre.dx + at.dx, centre.dy + at.dy)
          ..rotate(math.atan2(at.dy, at.dx))
          ..drawOval(
            Rect.fromCenter(
              center: Offset.zero,
              width: pitch * 0.62 * (0.3 + 0.7 * depth),
              height: pitch * 0.62,
            ),
            dimple,
          )
          ..restore();
      }
    }

    canvas.drawCircle(
      centre,
      radius,
      Paint()
        ..color = edgeColour
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1,
    );
  }

  @override
  bool shouldRepaint(BallPainter oldDelegate) =>
      oldDelegate.turn != turn || oldDelegate.scale != scale;
}

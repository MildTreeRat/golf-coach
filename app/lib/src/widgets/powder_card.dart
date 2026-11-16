import 'dart:io';

import 'package:flutter/material.dart';

import '../core/core_api.dart';
import 'strip_painter.dart';

/// The powder drill's reading card: one answer of `record_powder_photo`, `pick_divot` or
/// `declare_no_divot` (the M44 plan's C18). [M44 P25]
///
/// **Every word and shape on it is Rust's** (rule 8): the sentence saying why nothing was placed, the
/// new line's note, each strike's divot, verdict, ball-first line and estimated low point, the
/// guesstimate's note, the pick's two prompts, "No divot"'s words, the direction question, and the
/// strip's line, window and bars. What this adds is layout, and the three plain words a button needs
/// ([retake], [skip], [startAgain]). A strike with no divot has no bar, and shows as Rust words it
/// ("not read"), never at the line.
///
/// **A block's result is not on the card**, as on the tape's: it is the page's, at P26.
///
/// What each status asks of the golfer:
///
/// - **`Read`, `Picked` and `NoDivot`**: nothing. The strip with each divot's bar, and each strike's
///   lines, keyed `strike-<id>`.
/// - **`NeedsPick`**: two taps on the strip, where the divot starts and where it ends, under Rust's
///   two prompts in turn (P11 finding 6). The first is marked on the strip, and [startAgain] takes it
///   back, so a slip is not a stored divot. **No retake**: the reference has moved on, so the next
///   strike's photo is how a pick is skipped.
/// - **`NoNewDivot`**: Rust's "No divot" button, and a retake when Rust says one helps. **No tap**:
///   the strip shows nothing new to place (`crate::powder`'s doc).
/// - **`NotRead` with `direction_prompt`**: Rust's sentence, then its question over the photo the
///   golfer took, the kept original, and one tap on it on the target's side (D21 step 3). The tap is
///   a share across and down the photo's own box, which is drawn at the photo's decoded shape, so it
///   is a share of the image Rust reads.
/// - **Inside a library batch**: "Skip" in place of the retake on any strike that waits, since a
///   library photo cannot be taken again; the batch's next photo stores it as it stands.
/// - **`NotRead`**: Rust's sentence. The strike is stored and not counted, and the shutter is the
///   retake.
class PowderCardView extends StatelessWidget {
  const PowderCardView({
    super.key = const ValueKey('powder-card'),
    required this.outcome,
    this.pickStart,
    this.directionPhoto,
    this.directionAspect = 1,
    this.inBatch = false,
    this.onStripTap,
    this.onStartAgain,
    this.onNoDivot,
    this.onRetake,
    this.onSkip,
    this.onDirection,
  });

  final PowderOutcome outcome;

  /// A pick's first tap, a share across the strip, while the second is awaited.
  final double? pickStart;

  /// The kept original the direction question is asked over, or none: then the question is not
  /// asked, since there is nothing to tap.
  final String? directionPhoto;

  /// [directionPhoto]'s width over its height as Swift decoded it, upright.
  final double directionAspect;

  /// Whether a library batch is running, which shows "Skip" where the camera's card shows "Retake".
  final bool inBatch;

  /// A tap on a waiting strike's strip, a share across it, or none while the page is busy.
  final void Function(double x)? onStripTap;

  /// [startAgain], or none while the page is busy.
  final VoidCallback? onStartAgain;

  /// Rust's "No divot", or none while the page is busy.
  final VoidCallback? onNoDivot;

  /// [retake], or none while the page is busy or inside a library batch.
  final VoidCallback? onRetake;

  /// [skip], inside a library batch alone.
  final VoidCallback? onSkip;

  /// The golfer's tap on the photo, shares across and down it, or none while the page is busy.
  final void Function(double x, double y)? onDirection;

  static const retake = 'Retake';

  static const skip = 'Skip';

  /// Takes a pick's first tap back.
  static const startAgain = 'Start again';

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final colors = theme.colorScheme;
    final outcome = this.outcome;
    final message = outcome.message;
    final lineNote = outcome.lineNote;
    final strip = outcome.strip;
    final guesstimate = outcome.guesstimateNote;
    final picking = outcome.status == PowderStatus.needsPick;
    final pickStart = this.pickStart;
    final directionPhoto = this.directionPhoto;
    final prompt = outcome.directionPrompt;
    final asking = prompt != null && directionPhoto != null;
    final waiting =
        picking || outcome.status == PowderStatus.noNewDivot || asking;
    final prompts = outcome.tapPrompts;
    final tapPrompt = !picking || prompts.isEmpty
        ? null
        : prompts[pickStart == null ? 0 : prompts.length - 1];
    return Card(
      margin: EdgeInsets.zero,
      clipBehavior: Clip.antiAlias,
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            if (message != null)
              Container(
                margin: const EdgeInsets.only(bottom: 12),
                padding: const EdgeInsets.all(12),
                decoration: BoxDecoration(
                  color: colors.errorContainer,
                  borderRadius: BorderRadius.circular(12),
                ),
                child: Text(
                  message,
                  key: const ValueKey('powder-message'),
                  style: TextStyle(color: colors.onErrorContainer),
                ),
              ),
            if (lineNote != null)
              Padding(
                padding: const EdgeInsets.only(bottom: 8),
                child: Text(
                  lineNote,
                  key: const ValueKey('powder-line-note'),
                  style: theme.textTheme.titleMedium,
                ),
              ),
            if (asking) ...[
              Padding(
                padding: const EdgeInsets.only(bottom: 8),
                child: Text(
                  prompt,
                  key: const ValueKey('direction-prompt'),
                  style: theme.textTheme.titleLarge,
                ),
              ),
              _DirectionPhoto(
                path: directionPhoto,
                aspect: directionAspect,
                onTap: onDirection,
              ),
            ],
            if (tapPrompt != null)
              Padding(
                padding: const EdgeInsets.only(bottom: 8),
                child: Text(
                  tapPrompt,
                  key: const ValueKey('tap-prompt'),
                  style: theme.textTheme.titleLarge,
                ),
              ),
            if (strip != null)
              PowderStripView(
                key: const ValueKey('powder-strip'),
                strip: strip,
                stripPath: outcome.stripPath,
                bars: [
                  for (final strike in outcome.strikes)
                    if (strike.bar case final bar?)
                      (span: bar, lowPointAt: strike.lowPointAt),
                ],
                taps: [?pickStart],
                onTap: picking ? onStripTap : null,
              ),
            for (final strike in outcome.strikes) _StrikeLines(strike: strike),
            if (guesstimate != null)
              Padding(
                padding: const EdgeInsets.only(top: 12),
                child: Text(
                  guesstimate,
                  key: const ValueKey('powder-guesstimate'),
                  style: theme.textTheme.bodySmall,
                ),
              ),
            if (waiting) ...[
              const SizedBox(height: 12),
              Wrap(
                spacing: 12,
                runSpacing: 8,
                children: [
                  if (picking && pickStart != null)
                    TextButton(
                      key: const ValueKey('pick-again'),
                      onPressed: onStartAgain,
                      child: const Text(startAgain),
                    ),
                  if (outcome.noDivotLabel case final label?
                      when outcome.status == PowderStatus.noNewDivot)
                    FilledButton(
                      key: const ValueKey('no-divot'),
                      onPressed: onNoDivot,
                      child: Text(label),
                    ),
                  if (outcome.status == PowderStatus.noNewDivot &&
                      outcome.retakeHelps &&
                      !inBatch)
                    OutlinedButton(
                      key: const ValueKey('retake'),
                      onPressed: onRetake,
                      child: const Text(retake),
                    ),
                  if (inBatch)
                    OutlinedButton(
                      key: const ValueKey('skip'),
                      onPressed: onSkip,
                      child: const Text(skip),
                    ),
                ],
              ),
            ],
          ],
        ),
      ),
    );
  }
}

/// The photo the golfer took, at its decoded shape, for the one tap that says which way they were
/// hitting. The box is the photo's own shape and the image fills it, so a share across and down the box
/// is the same share of the image Swift decoded and Rust reads (P24 finding 5), and no letterbox sits
/// between them. Drawn from a smaller decode, since the tap needs only the box.
class _DirectionPhoto extends StatelessWidget {
  const _DirectionPhoto({
    required this.path,
    required this.aspect,
    required this.onTap,
  });

  final String path;
  final double aspect;
  final void Function(double x, double y)? onTap;

  /// The width the photo is decoded at for the screen, pixels: a phone's width at 3×, and a tenth of
  /// a 24 MP photo's memory.
  static const decodeWidth = 1200;

  @override
  Widget build(BuildContext context) {
    final onTap = this.onTap;
    return AspectRatio(
      key: const ValueKey('direction-photo'),
      aspectRatio: aspect,
      child: LayoutBuilder(
        builder: (context, box) {
          final photo = Image.file(
            File(path),
            fit: BoxFit.fill,
            cacheWidth: decodeWidth,
            gaplessPlayback: true,
            // A photo that cannot be shown leaves its box, which a tap still lands in, and the
            // golfer still sees the question.
            errorBuilder: (context, error, _) => const ColoredBox(
              color: Color(0xFF5F6368),
              child: SizedBox.expand(),
            ),
          );
          if (onTap == null) {
            return photo;
          }
          return GestureDetector(
            behavior: HitTestBehavior.opaque,
            onTapUp: (tap) => onTap(
              (tap.localPosition.dx / box.maxWidth).clamp(0.0, 1.0),
              (tap.localPosition.dy / box.maxHeight).clamp(0.0, 1.0),
            ),
            child: photo,
          );
        },
      ),
    );
  }
}

/// One stored strike: its divot, large, and beneath it its verdict against the window, whether the
/// ball came first, and the estimated low point, each as Rust wrote it and each only when Rust gave it.
class _StrikeLines extends StatelessWidget {
  _StrikeLines({required this.strike})
    : super(key: ValueKey('strike-${strike.strikeId}'));

  final PowderStrikeCard strike;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Padding(
      padding: const EdgeInsets.only(top: 12),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(strike.divot, style: theme.textTheme.titleLarge),
          for (final line in [
            strike.verdict,
            strike.ballFirst,
            strike.lowPoint,
          ])
            if (line != null) Text(line, style: theme.textTheme.bodyLarge),
        ],
      ),
    );
  }
}

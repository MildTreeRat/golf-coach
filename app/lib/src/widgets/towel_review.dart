import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart' show PlatformViewHitTestBehavior;
import 'package:flutter/services.dart';

import '../core/core_api.dart';

/// One stored towel clip: the flag's sentence, the inches, and the clip itself. [M54 P15]
///
/// **The sentence is Rust's** (`flag_sentence`, on [TowelStored.sentence]). A change of flag or of
/// inches is [onFlag] and [onInches], and the sentence that comes back replaces this one. What this
/// adds is layout, and the three plain words a flag button needs. Unclear offers those three and
/// shows no inches: a number on a clip that could not be judged is not one this card types in.
///
/// Playback is [clipPath], the stored file. Absent, there is nothing to play, and no other path
/// is drawn.
class TowelReview extends StatefulWidget {
  const TowelReview({
    super.key = const ValueKey('towel-review'),
    required this.stored,
    this.clipPath,
    this.note,
    this.onFlag,
    this.onInches,
  });

  final TowelStored stored;

  /// `clips/<strike_id>.mp4`, from `towel_clip_path`. Null while that call has not answered.
  final String? clipPath;

  /// A refusal, in Rust's words, or none.
  final String? note;

  /// A flag the golfer chose. Null while the page is busy.
  final void Function(TowelFlag flag)? onFlag;

  /// The inches field as typed, submitted. Null while the page is busy, and never called for an
  /// unclear flag, which has no field.
  final void Function(String text)? onInches;

  static const hit = 'Hit the towel';

  static const cleared = 'Cleared the towel';

  static const notJudged = 'Could not be judged';

  @override
  State<TowelReview> createState() => _TowelReviewState();
}

class _TowelReviewState extends State<TowelReview> {
  late final TextEditingController _inches;

  @override
  void initState() {
    super.initState();
    _inches = TextEditingController(text: _inchesOf(widget.stored));
  }

  @override
  void didUpdateWidget(TowelReview old) {
    super.didUpdateWidget(old);
    final next = _inchesOf(widget.stored);
    if (old.stored.flag != widget.stored.flag ||
        old.stored.lowPointIn != widget.stored.lowPointIn) {
      _inches.text = next;
    }
  }

  @override
  void dispose() {
    _inches.dispose();
    super.dispose();
  }

  /// The stored number, or empty when the flag stands without one. Empty is not zero.
  static String _inchesOf(TowelStored stored) {
    final inches = stored.lowPointIn;
    if (stored.flag == TowelFlag.unclear || inches == null) return '';
    return inches.toString();
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final colors = theme.colorScheme;
    final stored = widget.stored;
    final note = widget.note;
    final clip = widget.clipPath;
    final unclear = stored.flag == TowelFlag.unclear;
    return Card(
      margin: EdgeInsets.zero,
      clipBehavior: Clip.antiAlias,
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            if (note != null)
              Container(
                key: const ValueKey('towel-note'),
                margin: const EdgeInsets.only(bottom: 12),
                padding: const EdgeInsets.all(12),
                decoration: BoxDecoration(
                  color: colors.errorContainer,
                  borderRadius: BorderRadius.circular(12),
                ),
                child: Text(
                  note,
                  style: TextStyle(color: colors.onErrorContainer),
                ),
              ),
            Text(
              stored.sentence,
              key: const ValueKey('towel-sentence'),
              style: theme.textTheme.titleLarge,
            ),
            if (clip != null) ...[
              const SizedBox(height: 12),
              SizedBox(
                key: const ValueKey('towel-playback'),
                height: 180,
                child: UiKitView(
                  viewType: TowelClipView.viewType,
                  creationParams: {'path': clip},
                  creationParamsCodec: const StandardMessageCodec(),
                  hitTestBehavior: PlatformViewHitTestBehavior.transparent,
                ),
              ),
            ],
            const SizedBox(height: 12),
            Wrap(
              spacing: 12,
              runSpacing: 8,
              children: [
                for (final (flag, label, key) in _flags)
                  _flagButton(flag, label, key, stored.flag),
              ],
            ),
            if (!unclear) ...[
              const SizedBox(height: 12),
              TextField(
                key: const ValueKey('towel-inches'),
                controller: _inches,
                enabled: widget.onInches != null,
                keyboardType: const TextInputType.numberWithOptions(
                  signed: true,
                  decimal: true,
                ),
                textInputAction: TextInputAction.done,
                decoration: const InputDecoration(labelText: 'Inches'),
                onSubmitted: widget.onInches,
              ),
            ],
          ],
        ),
      ),
    );
  }

  Widget _flagButton(
    TowelFlag flag,
    String label,
    String key,
    TowelFlag current,
  ) {
    final selected = flag == current;
    final onPressed = widget.onFlag == null ? null : () => widget.onFlag!(flag);
    final child = Text(label);
    if (selected) {
      return FilledButton(
        key: ValueKey(key),
        onPressed: onPressed,
        child: child,
      );
    }
    return OutlinedButton(
      key: ValueKey(key),
      onPressed: onPressed,
      child: child,
    );
  }
}

const _flags = [
  (TowelFlag.contacted, TowelReview.hit, 'flag-contacted'),
  (TowelFlag.cleared, TowelReview.cleared, 'flag-cleared'),
  (TowelFlag.unclear, TowelReview.notJudged, 'flag-unclear'),
];

/// The stored clip, played by [TowelClipView] in Swift. The path is the only thing that crosses.
class TowelClipView {
  static const viewType = 'towel-clip';
}

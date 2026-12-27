import 'package:flutter/material.dart';

import '../ui/theme.dart';

/// The body Record and Improve share: the prompt, the last photo, and one place for a shutter.
/// [M50 P13]
///
/// Laid out for a glance at arm's length (D3). The sentence is the one the page passes, shown in
/// [captureType] and the accent, and it sits above the photo so it stays readable with the phone at
/// the golfer's side. A null prompt leaves that line out. The photo fills the height left under it.
/// One control sits at the thumb, in a room the size of Record's shutter, and the page passes that
/// control in. This widget does not open the camera. Library stays on the camera overlay (D21), so
/// the column has a single place.
///
/// It names no capture. A fourth registry row is the same body, with that row's sentence.
///
/// It fills the height it is given. The page column bounds it, the way Record's column already
/// bounds its card, so the photo stays large and the shutter stays put. The shell's [SafeArea] is
/// outside this widget.
class CaptureLayout extends StatelessWidget {
  const CaptureLayout({
    super.key,
    this.prompt,
    this.photo,
    this.shutter,
    this.promptTrailing,
  });

  /// The sentence for the capture being asked, shown as given. None leaves the
  /// line out, which is a session with nothing on: this widget has no idle sentence.
  final String? prompt;

  /// Sits next to the prompt when one is shown. Record and Improve pass the
  /// question mark for the capture being asked (M56 P13, D7). Null leaves the
  /// sentence as it was. The sentence itself is unchanged (D17).
  final Widget? promptTrailing;

  /// The last photo, or none before one has been stored. A [FileImage] of the file the page kept.
  final ImageProvider? photo;

  /// The one control. None still leaves the room, so the photo does not grow into it.
  final Widget? shutter;

  /// The shutter's room. Record's shutter is already this side, past the 56 every target gets,
  /// because it is the one tap between swings.
  static const shutterRoom = 88.0;

  /// The rim around the photo. A read's card already pads by 12, and that rim is what gives the
  /// black well an edge on the near-black page.
  static const _rim = 12.0;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    final prompt = this.prompt;
    final photo = this.photo;
    return ColoredBox(
      key: const ValueKey('capture-page'),
      color: colors.surface,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          if (prompt != null)
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 16, 16, 12),
              child: promptTrailing == null
                  ? Text(
                      prompt,
                      key: const ValueKey('capture-prompt'),
                      textAlign: TextAlign.center,
                      style: captureType.copyWith(color: colors.primary),
                    )
                  : Stack(
                      alignment: Alignment.centerRight,
                      children: [
                        SizedBox(
                          width: double.infinity,
                          child: Text(
                            prompt,
                            key: const ValueKey('capture-prompt'),
                            textAlign: TextAlign.center,
                            style: captureType.copyWith(color: colors.primary),
                          ),
                        ),
                        promptTrailing!,
                      ],
                    ),
            ),
          Expanded(
            child: Padding(
              padding: const EdgeInsets.symmetric(horizontal: 16),
              child: Card(
                key: const ValueKey('capture-card'),
                margin: EdgeInsets.zero,
                elevation: 0,
                color: colors.surfaceContainerHighest,
                clipBehavior: Clip.antiAlias,
                child: Padding(
                  padding: const EdgeInsets.all(_rim),
                  child: SizedBox.expand(
                    child: DecoratedBox(
                      key: const ValueKey('capture-photo'),
                      decoration: BoxDecoration(
                        color: colors.surfaceContainerLowest,
                        borderRadius: BorderRadius.circular(12),
                      ),
                      child: photo == null
                          ? null
                          : ClipRRect(
                              borderRadius: BorderRadius.circular(12),
                              child: Image(
                                image: photo,
                                fit: BoxFit.contain,
                                gaplessPlayback: true,
                                // A photo that cannot be decoded leaves the well, which is still
                                // the last photo's place.
                                errorBuilder: (context, error, stack) =>
                                    const SizedBox.expand(),
                              ),
                            ),
                    ),
                  ),
                ),
              ),
            ),
          ),
          Padding(
            padding: const EdgeInsets.fromLTRB(16, 8, 16, 16),
            child: ConstrainedBox(
              key: const ValueKey('capture-shutter'),
              constraints: const BoxConstraints(minHeight: shutterRoom),
              child: Center(
                child: shutter ?? const SizedBox.square(dimension: shutterRoom),
              ),
            ),
          ),
        ],
      ),
    );
  }
}

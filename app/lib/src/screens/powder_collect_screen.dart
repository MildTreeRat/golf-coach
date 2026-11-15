import 'package:flutter/material.dart';

import '../state/powder_flow.dart';
import '../widgets/drill_problem.dart';

/// Collect mode (the M44 plan's D15): the powder drill's camera before its reader exists, and after
/// it, for gathering the photos that improve it. [M44 P15] With "From library" beside the shutter,
/// for photos already taken (D17). [M44 P15b]
///
/// **Laid out as the tape drill's loop is**, for a glance between swings: what to do and what has been
/// kept at the top, and the shutter large at the thumb with the library beside it. **No Rust word is
/// shown here** (C15), so every word is the app's: there is no reading, no strike and no block, and
/// the count is of photos kept, the one thing either button does. Each photo goes into
/// [powderCollectPath] whole, oldest first from the library (D18), with its time beside it in
/// [powderCollectRecord], and the export carries the folder (C14).
///
/// A step inside the Drills tab, under its header and back arrow, rather than a page pushed over the
/// app, as the tape's club loop is.
class PowderCollectView extends StatelessWidget {
  const PowderCollectView({super.key, required this.flow});

  final PowderFlow flow;

  /// What the golfer does between swings, from the plan's run sheet (P16): the next ball on the line
  /// is the photo's scale (D4), and it is taken from address (D5), as the camera's words say again.
  static const howTo =
      'Spray one straight line of powder across your target line. After each swing, set the next '
      'ball on the line, stand where you address it, and take the photo. Then hit it.';

  /// What becomes of a photo here, which is what makes it collect mode and not the drill.
  static const kept =
      'Nothing is read and no strike is stored. Every photo is kept on this phone and goes in the '
      'next export, to build the divot reader from.';

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final held = flow.held;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Expanded(
          child: SingleChildScrollView(
            padding: const EdgeInsets.all(16),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                if (flow.busy) ...[
                  const LinearProgressIndicator(),
                  const SizedBox(height: 16),
                ],
                if (flow.problem case final problem?)
                  DrillProblem(text: problem),
                Text(howTo, style: theme.textTheme.bodyLarge),
                const SizedBox(height: 12),
                Text(kept, style: theme.textTheme.bodyMedium),
                const SizedBox(height: 32),
                Text(
                  '${flow.collected}',
                  key: const ValueKey('powder-collected'),
                  textAlign: TextAlign.center,
                  style: theme.textTheme.displayMedium,
                ),
                Text(
                  flow.collected == 1
                      ? 'photo this visit'
                      : 'photos this visit',
                  textAlign: TextAlign.center,
                  style: theme.textTheme.titleMedium,
                ),
                const SizedBox(height: 8),
                Text(
                  held == null
                      ? 'The photos on this phone could not be counted.'
                      : '$held kept on this phone for the next export',
                  key: const ValueKey('powder-held'),
                  textAlign: TextAlign.center,
                  style: theme.textTheme.bodyMedium,
                ),
              ],
            ),
          ),
        ),
        _Shutter(flow: flow),
      ],
    );
  }
}

/// The shutter, the tape drill's size, at the thumb, and "From library" beside it, as the tape's loop
/// has it (the M47 plan's D3). The library was left out at first, since a collect photo is taken from
/// address with the camera's words (the plan's P14 finding 2), until the user's own divot photos,
/// taken with the iPhone's Camera before collect mode existed, needed a way in (D17). [M44 P15b]
class _Shutter extends StatelessWidget {
  const _Shutter({required this.flow});

  final PowderFlow flow;

  static const size = 88.0;

  /// The library's button, the tape loop's words.
  static const fromLibrary = 'From library';

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.fromLTRB(16, 8, 16, 16),
    child: Row(
      mainAxisAlignment: MainAxisAlignment.center,
      children: [
        const Spacer(),
        SizedBox.square(
          dimension: size,
          child: FilledButton(
            key: const ValueKey('powder-collect-shutter'),
            onPressed: flow.busy ? null : flow.takePhoto,
            style: FilledButton.styleFrom(
              shape: const CircleBorder(),
              padding: EdgeInsets.zero,
              minimumSize: const Size.square(size),
            ),
            child: const Icon(Icons.photo_camera, size: 40),
          ),
        ),
        Expanded(
          child: Align(
            alignment: Alignment.centerLeft,
            child: Padding(
              padding: const EdgeInsets.only(left: 16),
              child: OutlinedButton.icon(
                key: const ValueKey('powder-collect-library'),
                onPressed: flow.busy ? null : flow.importPhotos,
                icon: const Icon(Icons.photo_library_outlined),
                label: const Text(fromLibrary),
              ),
            ),
          ),
        ),
      ],
    ),
  );
}

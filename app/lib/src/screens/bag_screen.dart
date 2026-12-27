import 'package:flutter/material.dart';

import '../state/app_model.dart';
import '../widgets/tutorial_mark.dart';
import 'bag_column.dart';

export 'bag_column.dart' show LoftDialog;

/// Which clubs are in the bag, and a loft on each if known (D7). [M38 P19]
///
/// First-run setup's second step, with [onDone]. Settings' Add a golfer opens
/// the same screen over the tabs, with no [onDone]. The bag row selects Profile. [M52 P5]
/// The pinned scene,
/// the fan, the shelf, the ball, the ticks, the loft and the hand control are [BagColumn], which
/// this screen hosts. Setup, and a new golfer from Settings, are its callers.
/// Profile is not. [M52 P3, M52 P5]
///
/// **The search stays in the app bar** (M45 P32, D4, D6). It opens the gear database, whose tabs are
/// clubs, bags and balls. It is in the bar and in no row because a row, or a button on the bag's and
/// the ball's rows, moved the rows below it down a phone's screen, past where P31's tests find the
/// shelf. The button calls [BagColumnController.find], which lets the column's views go while the
/// picker covers them. A choice writes through the model, which reads the bag again, so the scene is
/// read again and the bag is drawn with what was chosen.
class BagScreen extends StatefulWidget {
  const BagScreen({super.key, required this.model, this.onDone});

  final AppModel model;

  /// Setup's last step. Offered once the bag holds a club, since an empty bag is what opens setup on
  /// this screen.
  final VoidCallback? onDone;

  /// The column's camera, timing and heights. Callers and the tests name them here; they are
  /// [BagColumn]'s.
  static const bagCamera = BagColumn.bagCamera;
  static const fanCamera = BagColumn.fanCamera;
  static const fanTime = BagColumn.fanTime;
  static const viewShare = BagColumn.viewShare;
  static const shelfHeight = BagColumn.shelfHeight;

  @override
  State<BagScreen> createState() => _BagScreenState();
}

class _BagScreenState extends State<BagScreen> {
  final _column = BagColumnController();

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: widget.model,
      builder: (context, _) {
        final model = widget.model;
        return Scaffold(
          appBar: AppBar(
            title: const Text('Your bag'),
            actions: [
              IconButton(
                key: const ValueKey(('gear', 'find')),
                tooltip: 'Find your clubs in the gear database',
                icon: const Icon(Icons.search),
                onPressed: () {
                  _column.find();
                },
              ),
            ],
          ),
          body: SafeArea(
            child: BagColumn(
              model: model,
              controller: _column,
              // Setup's bag, and a new golfer from Settings. Profile hosts the
              // same column and leaves this unset: its bag mark is P15's. [M56 P14]
              tickMark: TutorialMark(
                core: model.core,
                tutorialId: 'setup_bag',
                label: 'Your bag',
              ),
            ),
          ),
          bottomNavigationBar: widget.onDone == null
              ? null
              : SafeArea(
                  child: Padding(
                    padding: const EdgeInsets.all(16),
                    child: FilledButton(
                      onPressed: model.bag.isEmpty ? null : widget.onDone,
                      child: const Text('Done'),
                    ),
                  ),
                ),
        );
      },
    );
  }
}

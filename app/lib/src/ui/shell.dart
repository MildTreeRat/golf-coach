import 'package:flutter/material.dart';

import '../screens/drills_screen.dart';
import '../screens/history_screen.dart';
import '../screens/profile_screen.dart';
import '../screens/record_screen.dart';
import '../screens/settings_screen.dart';
import '../screens/shot_detail_screen.dart';
import '../state/app_model.dart';
import 'golf_nav.dart';

/// The five pages (D13), Record first. [M38 P19]
///
/// Each page is kept alive in an [IndexedStack], so a half-typed field or a scrolled list survives a
/// look at another page, and the Record page's last card is still there after one. Each began as a
/// placeholder, and P21, P24, P26 and P27 replaced Record's, History's, Profile's and Settings' with
/// their screens. A History row opens P25's detail screen over the pages.
///
/// **Drills is the fifth page, and second among the greens** [M46 P23], in the place the M46 plan's
/// C18 gives it.
///
/// **The golf ball is the navigation** [M46 P27], in place of the tab bar that stood in until then
/// (the M46 plan's D15 and C18). [GolfNav] lies over the whole [Scaffold], so the open arc's scrim
/// covers every page, and a page changes only once the ball is in its green's cup, which is when each
/// page's `active` turns. The [Scaffold] keeps an empty strip at its foot, [GolfNav.clearance] tall
/// above the safe area, and the ball rests in it. So no page's last row, nor the Record and Drills
/// shutters, sits under the ball, and a [SnackBar] shows above the ball rather than over it. Padding
/// each page by the clearance was the other way, and would have left a snackbar over the ball for its
/// four seconds.
class Shell extends StatefulWidget {
  const Shell({super.key, required this.model});

  final AppModel model;

  @override
  State<Shell> createState() => _ShellState();
}

/// The pages in the arc's order, left to right. Each green's flag is its [label].
enum ShellTab {
  record('Record'),
  drills('Drills'),
  history('History'),
  profile('Profile'),
  settings('Settings');

  const ShellTab(this.label);

  final String label;
}

class _ShellState extends State<Shell> {
  ShellTab _tab = ShellTab.record;

  @override
  Widget build(BuildContext context) {
    return Stack(
      children: [
        Scaffold(
          body: SafeArea(
            child: IndexedStack(
              index: _tab.index,
              children: [
                for (final tab in ShellTab.values)
                  switch (tab) {
                    ShellTab.record => RecordScreen(model: widget.model),
                    // Told the same as History below: entering it is when it reads the clubs again.
                    ShellTab.drills => DrillsScreen(
                      model: widget.model,
                      active: _tab == ShellTab.drills,
                    ),
                    // Told whether it is the page shown, since entering it is when it reads the stores
                    // again, and the ball's green below is the only place a page changes (P19 finding
                    // 10).
                    ShellTab.history => HistoryScreen(
                      model: widget.model,
                      active: _tab == ShellTab.history,
                      openShot: (context, row) =>
                          showShotDetail(context, widget.model, row),
                    ),
                    // Told the same, for the same reason: a grade moves with every shot written.
                    ShellTab.profile => ProfileScreen(
                      model: widget.model,
                      active: _tab == ShellTab.profile,
                    ),
                    // Told the same, since the shots since the last export move with every shot
                    // written.
                    ShellTab.settings => SettingsScreen(
                      model: widget.model,
                      active: _tab == ShellTab.settings,
                    ),
                  },
              ],
            ),
          ),
          // The ball's strip: in the bottom bar's slot, so the body and a snackbar both stop above it.
          bottomNavigationBar: const SafeArea(
            top: false,
            child: SizedBox(height: GolfNav.clearance),
          ),
        ),
        // Closed, it takes no touch but the ball's, so a tap anywhere else still reaches the page.
        Positioned.fill(
          child: GolfNav(
            pages: [for (final tab in ShellTab.values) tab.label],
            current: _tab.index,
            onSelected: (index) =>
                setState(() => _tab = ShellTab.values[index]),
          ),
        ),
      ],
    );
  }
}

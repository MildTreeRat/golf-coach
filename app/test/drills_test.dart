import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/state/drill_flow.dart' show tapeOriginalsPath;

import 'fakes.dart';

// The topic wizard left with the Drills page (M50 P17). What stays is the
// fixtures the progress view still pumps, and where a tape photo is kept.

/// A label shaped as Rust draws one: a box of the iron label's aspect, its cross below the middle.
const iron = LabelShape(
  labelType: 'strikepro_iron',
  aspect: 1.83,
  outline: [
    LabelPoint(x: 0, y: 0),
    LabelPoint(x: 1, y: 0),
    LabelPoint(x: 1, y: 1),
    LabelPoint(x: 0, y: 1),
  ],
  cross: LabelPoint(x: 0.5, y: 0.55),
);

const ironClub = DrillClubView(
  club: '7i',
  category: 'mid_iron',
  categoryName: 'Mid irons',
  labelType: 'strikepro_iron',
  canStart: true,
  line: 'No level yet: the baseline sets it',
);

const putter = DrillClubView(
  club: 'putter',
  category: 'putter',
  categoryName: 'Putters',
  canStart: false,
  line: 'No STRIKEPRO label fits this club',
);

DrillView baselineView(int counted) => DrillView(
  club: '7i',
  stage: DrillStage.baseline,
  stageName: 'Baseline',
  levelLine: 'No level yet: the baseline sets it',
  blockLine: 'Baseline: $counted of 10',
  callWanted: false,
);

/// A golfer whose bag holds a 7i and a putter, and a second golfer, each with Rust's drill lines.
FakeCore drillCore() {
  final core = setUpCore();
  core.bags['aaron'] = const [
    BagSlot(club: '7i', loftDeg: 34, loftDisplay: '34°'),
    BagSlot(club: 'putter'),
  ];
  core.drillClubLists['aaron'] = const [ironClub, putter];
  core.drillViews['7i'] = baselineView(0);
  core.golfers.add(
    const GolferView(
      playerId: 'sam',
      displayName: 'Sam',
      handedness: Handedness.left,
    ),
  );
  core.bags['sam'] = const [BagSlot(club: 'driver')];
  core.drillClubLists['sam'] = const [
    DrillClubView(
      club: 'driver',
      category: 'driver',
      categoryName: 'Drivers',
      labelType: 'strikepro_driver',
      canStart: true,
      line: 'No level yet: the baseline sets it',
    ),
  ];
  return core;
}

/// Whether the button keyed [key] is on screen and takes a tap, which it does once the page is idle.
bool enabled(WidgetTester tester, String key) {
  final button = find.byKey(ValueKey(key));
  if (button.evaluate().isEmpty) return false;
  final widget = tester.widget<Widget>(button);
  final onPressed = switch (widget) {
    ButtonStyleButton(:final onPressed) => onPressed,
    IconButton(:final onPressed) => onPressed,
    _ => null,
  };
  return onPressed != null;
}

/// Pumps frames while real time passes, until [done]: a test whose calls cross the real bridge gets
/// its answers on the real event loop, which a widget test's clock does not run.
Future<void> pumpUntil(WidgetTester tester, bool Function() done) async {
  for (var at = 0; at < 3000; at++) {
    await tester.runAsync(
      () => Future<void>.delayed(const Duration(milliseconds: 10)),
    );
    await tester.pump();
    if (done()) {
      return;
    }
  }
  fail('still waiting after 30 s of real time');
}

void main() {
  test('a drill photo is kept where Rust\'s TAPE_ORIGINALS_DIR says the export walks', () {
    expect(tapeOriginalsPath, '.app/tape_originals');
  });
}

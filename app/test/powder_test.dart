import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/state/powder_flow.dart' show powderCollectPath;

import 'drills_test.dart' show drillCore;
import 'fakes.dart';

// The topic wizard and Collect photos left with the Drills page (M50 P17, D20).
// The folder the export still walks stays. The progress view still opens a
// club's drill from these lines.

/// Rust's lines for a 7i with no drill yet and a putter the drill does not offer (D9).
const sevenIron = PowderClubView(
  club: '7i',
  category: 'mid_iron',
  categoryName: 'Mid irons',
  canStart: true,
  line: 'No level yet: the baseline sets it',
);

const putter = PowderClubView(
  club: 'putter',
  category: 'putter',
  categoryName: 'Putters',
  canStart: false,
  line: 'Not offered: the drill is for clubs hit off the turf',
);

/// The tape drill's golfer, with the powder drill's lines for the same bag.
FakeCore powderCore() =>
    drillCore()..powderClubLists['aaron'] = const [sevenIron, putter];

/// The 7i's drill as `start_powder` answers it before its first strike. [M44 P25]
const sevenIronView = PowderView(
  club: '7i',
  stage: PowderStage.baseline,
  stageName: 'Baseline',
  levelLine: 'No level yet: the baseline sets it',
  blockLine: 'Baseline: 0 of 10',
);

/// [powderCore] with the 7i's drill to open, and the answers each photo gets.
FakeCore loopCore(List<Object> answers) => powderCore()
  ..powderViews['7i'] = sevenIronView
  ..powderAnswers.addAll(answers);

void main() {
  test(
    'collect mode\'s folder stays, for the export, with the screen gone',
    () {
      expect(powderCollectPath, '.app/powder_collect');
    },
  );
}

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/screens/profile_screen.dart';
import 'package:golf_app/src/screens/record_screen.dart';

import 'fakes.dart';
import 'history_test.dart' show scrollToCard, sessionOf, shotRow, today;
import 'record_test.dart';

// The session strip opens one club's grade route (M52 P2). The grades are the
// window from the session clock through now. The shot list and the two
// progress buttons are the home's all-time read. The home underneath does not
// change, and the ball's Profile carries no window.

const sessionShots = '3 tracked shots this session';
const allTimeShots = '12 tracked shots, all-time';
const sessionGrade = 'the session grade';
const allTimeGrade = 'the all-time grade';
const sessionCarry = 'the session carry';
const allTimeCarry = 'the all-time carry';
const pwSession = 'pw in the window';
const pwAllTime = 'pw all-time shots';
const playerSession = 'the session across the bag';
const playerAllTime = 'all-time across the bag';
const olderCarry = 'the older 7i';
const pwCarry = 'the pw ball';

const tape = DrillClubView(
  club: '7i',
  category: 'mid_iron',
  categoryName: 'Mid irons',
  labelType: 'strikepro_iron',
  canStart: true,
  stage: DrillStage.ladder,
  stageName: 'Ladder',
  line: 'Level 3 of 7: 10 mm',
);

const powder = PowderClubView(
  club: '7i',
  category: 'mid_iron',
  categoryName: 'Mid irons',
  canStart: true,
  stage: PowderStage.ladder,
  stageName: 'Ladder',
  line: 'Level 3 of 6: 2.0 in',
);

/// A card under the shelf is outside the viewport, so the default finder skips
/// its text. [matches] does not.
Finder under(String list, Finder match) => find.byElementPredicate((element) {
  if (match is! MatchFinder || !match.matches(element)) return false;
  final key = ValueKey<String>(list);
  var found = false;
  element.visitAncestorElements((ancestor) {
    if (ancestor.widget.key == key) found = true;
    return !found;
  });
  return found;
}, skipOffstage: false);

int counted(FakeCore core, String prefix) =>
    core.calls.where((call) => call.startsWith(prefix)).length;

FakeCore prepared(ProfileView window) {
  final core = recordCore()
    ..profiles['aaron'] = life
    ..spanProfile = window
    ..recordAnswers.add(outcome(RecordStatus.read, card: shotCard('1')));
  core.sessions['aaron'] = [
    sessionOf(today, [
      shotRow('1', carry: olderCarry),
      ShotRow(
        sessionId: today,
        swingId: '2',
        time: '2026-11-05T09:00:00-05:00',
        timeDisplay: '09:00',
        club: 'pw',
        mode: PracticeMode.fundamentals,
        carryLabel: 'Carry Yd',
        carryDisplay: pwCarry,
        ballSpeedLabel: 'Ball Speed Mph',
        flagged: false,
        corrected: false,
        mishit: false,
        untracked: false,
        leftOut: const [],
      ),
    ]),
  ];
  core.drillClubLists['aaron'] = const [tape];
  core.powderClubLists['aaron'] = const [powder];
  return core;
}

/// Stores one photo so the strip exists, and returns the session clock.
Future<DateTime> storeOne(WidgetTester tester, FakeCore core) async {
  await pumpRecord(
    tester,
    core,
    FakePhone(taken: [photo('camera-1.jpg')], reads: [screenRead()]),
  );
  await tester.tap(shutter());
  await tester.pumpAndSettle();
  final started = tester
      .widget<RecordScreen>(find.byType(RecordScreen))
      .session!
      .started;
  expect(started, isNotNull);
  return started!;
}

void main() {
  testWidgets(
    'the strip opens the session grades, and the tail and the home stay all-time',
    (tester) async {
      final core = prepared(window);
      final started = await storeOne(tester, core);
      expect(core.spanStarts, [rfc3339(started)]);
      expect(counted(core, 'listSessions'), 0);
      expect(counted(core, 'gradedProfile aaron'), 0);

      await tester.tap(find.byKey(const ValueKey('session-strip')));
      await tester.pumpAndSettle();

      expect(find.byType(ClubGradeScreen), findsOneWidget);
      expect(find.text(ProfileScreen.reading), findsNothing);
      expect(
        tester.widget<Text>(find.byKey(const ValueKey('profile-heading'))).data,
        '7i',
      );
      expect(
        under('profile-grade-list', find.text(sessionShots)),
        findsOneWidget,
      );
      expect(
        under('profile-grade-list', find.text(sessionGrade)),
        findsOneWidget,
      );
      expect(
        under('profile-grade-list', find.text(sessionCarry)),
        findsOneWidget,
      );
      expect(under('profile-grade-list', find.text(pwSession)), findsNothing);
      expect(
        under('profile-grade-list', find.text(allTimeShots)),
        findsNothing,
      );
      expect(
        under('profile-grade-list', find.text(allTimeGrade)),
        findsNothing,
      );
      expect(
        under('profile-grade-list', find.text(allTimeCarry)),
        findsNothing,
      );
      // pw is listed first in the window. The route is the header's club.
      expect(
        under('profile-grade-list', find.byKey(ValueKey('shot-$today-1'))),
        findsOneWidget,
      );
      expect(find.byKey(ValueKey('shot-$today-2')), findsNothing);
      expect(
        under(
          'profile-grade-list',
          find.byKey(const ValueKey('drill-progress')),
        ),
        findsOneWidget,
      );
      expect(
        under(
          'profile-grade-list',
          find.byKey(const ValueKey('powder-progress')),
        ),
        findsOneWidget,
      );
      expect(core.spanStarts, [rfc3339(started), rfc3339(started)]);
      expect(core.spanEnds, hasLength(2));
      expect(counted(core, 'gradedProfile aaron'), 1);
      expect(counted(core, 'gradedProfileForSpan'), 2);
      expect(counted(core, 'listSessions'), 1);

      await tester.pageBack();
      await tester.pumpAndSettle();

      // The span is still the one the strip set. The home shows the all-time
      // cards anyway: a covered list builds no rows, so this is where they show.
      expect(find.byType(ClubGradeScreen), findsNothing);
      expect(find.byKey(const ValueKey('profile-heading')), findsNothing);
      expect(find.text(sessionGrade), findsNothing);
      // M53: the home line is the club id. The shot sentence stays on the
      // opened club.
      expect(under('profile-list', find.text(allTimeShots)), findsNothing);
      expect(under('profile-list', find.text(pwAllTime)), findsNothing);
      expect(find.byKey(const ValueKey('profile-card-7i')), findsOneWidget);
      expect(find.byKey(const ValueKey('profile-card-pw')), findsOneWidget);
      expect(under('profile-list', find.text(sessionShots)), findsNothing);
      expect(under('profile-list', find.text(pwSession)), findsNothing);
      expect(under('profile-list', find.text(playerSession)), findsNothing);
      expect(
        tester
            .widget<Text>(find.byKey(const ValueKey('profile-you-shots')))
            .data,
        playerAllTime,
      );

      await scrollToCard(tester, '7i');
      await tester.tap(find.byKey(const ValueKey('profile-card-7i')));
      await tester.pumpAndSettle();

      expect(
        tester.widget<Text>(find.byKey(const ValueKey('profile-heading'))).data,
        '7i',
      );
      expect(
        under('profile-grade-list', find.text(allTimeShots)),
        findsOneWidget,
      );
      expect(
        under('profile-grade-list', find.text(allTimeGrade)),
        findsOneWidget,
      );
      expect(
        under('profile-grade-list', find.text(allTimeCarry)),
        findsOneWidget,
      );
      expect(
        under('profile-grade-list', find.text(sessionGrade)),
        findsNothing,
      );
      expect(
        under('profile-grade-list', find.byKey(ValueKey('shot-$today-1'))),
        findsOneWidget,
      );
      expect(core.spanStarts, [rfc3339(started), rfc3339(started)]);
      expect(counted(core, 'listSessions'), 1);
    },
  );

  testWidgets('the ball opens Profile with no span', (tester) async {
    final core = prepared(window);
    final started = await storeOne(tester, core);

    await goTo(tester, 'Profile');

    expect(find.byType(ClubGradeScreen), findsNothing);
    expect(find.byKey(const ValueKey('profile-heading')), findsNothing);
    expect(find.text(sessionGrade), findsNothing);
    expect(under('profile-list', find.text(allTimeShots)), findsNothing);
    expect(find.byKey(const ValueKey('profile-card-7i')), findsOneWidget);
    expect(
      tester.widget<Text>(find.byKey(const ValueKey('profile-you-shots'))).data,
      playerAllTime,
    );
    expect(core.spanStarts, [rfc3339(started)]);
    expect(counted(core, 'gradedProfileForSpan'), 1);

    await scrollToCard(tester, '7i');
    await tester.tap(find.byKey(const ValueKey('profile-card-7i')));
    await tester.pumpAndSettle();

    expect(
      under('profile-grade-list', find.text(allTimeGrade)),
      findsOneWidget,
    );
    expect(under('profile-grade-list', find.text(sessionGrade)), findsNothing);
    expect(core.spanStarts, [rfc3339(started)]);
  });

  testWidgets(
    'a window with no row for the club draws no body and no all-time grades',
    (tester) async {
      final core = prepared(emptyWindow);
      final started = await storeOne(tester, core);

      await tester.tap(find.byKey(const ValueKey('session-strip')));
      await tester.pumpAndSettle();

      expect(find.byType(ClubGradeScreen), findsOneWidget);
      expect(find.byKey(const ValueKey('profile-heading')), findsNothing);
      expect(find.text(ProfileScreen.reading), findsNothing);
      expect(find.text(allTimeGrade), findsNothing);
      expect(find.text(olderCarry), findsNothing);
      expect(find.byKey(const ValueKey('drill-progress')), findsNothing);
      expect(find.byKey(const ValueKey('powder-progress')), findsNothing);
      expect(core.spanStarts, [rfc3339(started), rfc3339(started)]);
      expect(counted(core, 'gradedProfile aaron'), 1);

      await tester.pageBack();
      await tester.pumpAndSettle();

      expect(find.byType(ClubGradeScreen), findsNothing);
      expect(under('profile-list', find.text(allTimeShots)), findsNothing);
      expect(find.byKey(const ValueKey('profile-card-7i')), findsOneWidget);
      expect(find.text(sessionGrade), findsNothing);
    },
  );
}

/// pw first, so a route that took the window's first club would show pw.
final window = ProfileView(
  playerId: 'aaron',
  preamble: 'what a grade is, and what it leaves out',
  clubs: [
    _club(
      'pw',
      shots: 'pw session shots',
      grade: pwSession,
      center: 'pw carry',
    ),
    _club('7i', shots: sessionShots, grade: sessionGrade, center: sessionCarry),
  ],
  player: _player(playerSession),
);

final life = ProfileView(
  playerId: 'aaron',
  preamble: 'what a grade is, and what it leaves out',
  clubs: [
    _club('7i', shots: allTimeShots, grade: allTimeGrade, center: allTimeCarry),
    _club(
      'pw',
      shots: pwAllTime,
      grade: 'pw all-time grade',
      center: 'pw carry',
    ),
  ],
  player: _player(playerAllTime),
);

const emptyWindow = ProfileView(
  playerId: 'aaron',
  preamble: 'what a grade is, and what it leaves out',
  clubs: [],
);

PlayerView _player(String shots) => PlayerView(
  basis: 'each shot judged by its own club\'s criterion',
  nShots: 2,
  shots: shots,
  topics: const [],
  strengths: const [],
  weaknesses: const [],
);

ClubView _club(
  String club, {
  required String shots,
  required String grade,
  required String center,
}) => ClubView(
  club: club,
  nShots: 1,
  shots: shots,
  numbers: [
    NumberRow(
      name: 'carry_distance_yds',
      n: 1,
      center: center,
      spread: 'sd 4.2',
      withheld: false,
    ),
  ],
  topics: [
    TopicView(
      name: 'consistency',
      criterion: 'within 10% of its club\'s typical carry and line',
      grade: ShareView(percent: '58%', text: grade),
      unscored: const [],
    ),
  ],
  strengths: const [],
  weaknesses: const [],
);

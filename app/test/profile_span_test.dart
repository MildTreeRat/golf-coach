import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/screens/profile_screen.dart';
import 'package:golf_app/src/screens/record_screen.dart';

import 'fakes.dart';
import 'history_test.dart' show scrollToCard, sessionOf, shotRow, today;
import 'record_test.dart';

// Record's strip opens Profile on This day (M55 P15). The grades are This day's.
// The shot list is that same window. The session clock does not gate the strip.
// The ball's Profile starts at the saved default.

const todayShots = '3 tracked shots this day';
const allTimeShots = '12 tracked shots, all-time';
const todayGrade = 'the this day grade';
const allTimeGrade = 'the all-time grade';
const todayCarry = 'the this day carry';
const allTimeCarry = 'the all-time carry';
const pwToday = 'pw in the window';
const pwAllTime = 'pw all-time shots';
const playerToday = 'the this day across the bag';
const playerAllTime = 'all-time across the bag';
const olderCarry = 'the older 7i';
const pwCarry = 'the pw ball';
const stripTitle = 'Today’s performance';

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

FakeCore prepared(ProfileView todayView) {
  final core = recordCore()
    ..profiles['aaron'] = life
    ..windowProfiles[NamedWindow.thisDay] = todayView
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
  core.windowSessions[NamedWindow.thisDay] = [
    sessionOf(today, [shotRow('1', carry: olderCarry)]),
  ];
  core.drillClubLists['aaron'] = const [tape];
  core.powderClubLists['aaron'] = const [powder];
  return core;
}

/// Pumps Record. The strip does not wait on a stored photo.
Future<void> openRecord(WidgetTester tester, FakeCore core) async {
  await pumpRecord(tester, core, FakePhone());
}

void main() {
  testWidgets(
    'the strip shows This day with no session clock, and a tap opens Profile on This day',
    (tester) async {
      final core = prepared(window);
      await openRecord(tester, core);

      expect(
        tester.widget<RecordScreen>(find.byType(RecordScreen)).session!.started,
        isNull,
      );
      expect(find.text(stripTitle), findsOneWidget);
      expect(find.text('This session'), findsNothing);
      expect(
        tester.widget<Text>(find.byKey(const ValueKey('session-shots'))).data,
        todayShots,
      );
      expect(
        tester.widget<Text>(find.byKey(const ValueKey('grade-text'))).data,
        todayGrade,
      );
      expect(find.text(allTimeGrade), findsNothing);
      expect(counted(core, 'gradedProfileForWindow aaron thisDay'), 1);
      expect(counted(core, 'gradedProfileForSpan'), 0);
      expect(counted(core, 'listSessions'), 0);

      await tester.tap(find.byKey(const ValueKey('session-strip')));
      await tester.pumpAndSettle();

      expect(find.byType(ClubGradeScreen), findsOneWidget);
      expect(find.text(ProfileScreen.reading), findsNothing);
      expect(
        tester.widget<Text>(find.byKey(const ValueKey('profile-heading'))).data,
        '7i',
      );
      expect(
        under('profile-grade-list', find.text(todayShots)),
        findsOneWidget,
      );
      expect(
        under('profile-grade-list', find.text(todayGrade)),
        findsOneWidget,
      );
      expect(
        under('profile-grade-list', find.text(todayCarry)),
        findsOneWidget,
      );
      expect(under('profile-grade-list', find.text(pwToday)), findsNothing);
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
      expect(counted(core, 'gradedProfileForSpan'), 0);
      expect(
        core.calls.where(
          (call) => call == 'gradedProfileForWindow aaron thisDay',
        ),
        [
          'gradedProfileForWindow aaron thisDay',
          'gradedProfileForWindow aaron thisDay',
        ],
      );
      expect(
        core.calls.where((call) => call.startsWith('listSessionsForWindow')),
        ['listSessionsForWindow aaron thisDay'],
      );
      expect(
        core.calls.where((call) => call.startsWith('setTimeWindow')),
        isEmpty,
      );

      await tester.pageBack();
      await tester.pumpAndSettle();

      // The visit is still This day. The home underneath is that window too.
      expect(find.byType(ClubGradeScreen), findsNothing);
      expect(find.byKey(const ValueKey('profile-heading')), findsNothing);
      expect(under('profile-list', find.text(todayShots)), findsOneWidget);
      expect(
        under('profile-list', find.text('pw session shots')),
        findsOneWidget,
      );
      expect(under('profile-list', find.text(allTimeShots)), findsNothing);
      expect(under('profile-list', find.text(pwAllTime)), findsNothing);
      expect(
        tester
            .widget<Text>(find.byKey(const ValueKey('profile-you-shots')))
            .data,
        playerToday,
      );
      expect(
        tester
            .widget<ChoiceChip>(
              find.byKey(const ValueKey('profile-window-thisDay')),
            )
            .selected,
        isTrue,
      );

      await goTo(tester, 'Record');
      await goTo(tester, 'Profile');

      expect(find.byType(ClubGradeScreen), findsNothing);
      expect(under('profile-list', find.text(allTimeShots)), findsOneWidget);
      expect(under('profile-list', find.text(todayShots)), findsNothing);
      expect(
        tester
            .widget<Text>(find.byKey(const ValueKey('profile-you-shots')))
            .data,
        playerAllTime,
      );
      expect(
        tester
            .widget<ChoiceChip>(
              find.byKey(const ValueKey('profile-window-allTime')),
            )
            .selected,
        isTrue,
      );
    },
  );

  testWidgets('the ball opens Profile with no This day visit', (tester) async {
    final core = prepared(window);
    await openRecord(tester, core);

    await goTo(tester, 'Profile');

    expect(find.byType(ClubGradeScreen), findsNothing);
    expect(find.byKey(const ValueKey('profile-heading')), findsNothing);
    expect(find.text(todayGrade), findsNothing);
    expect(under('profile-list', find.text(allTimeShots)), findsOneWidget);
    expect(
      tester.widget<Text>(find.byKey(const ValueKey('profile-you-shots'))).data,
      playerAllTime,
    );
    expect(counted(core, 'gradedProfileForSpan'), 0);

    await scrollToCard(tester, '7i');
    await tester.tap(find.byKey(const ValueKey('profile-card-7i')));
    await tester.pumpAndSettle();

    expect(
      under('profile-grade-list', find.text(allTimeGrade)),
      findsOneWidget,
    );
    expect(under('profile-grade-list', find.text(todayGrade)), findsNothing);
  });

  testWidgets('nothing stored today hides the strip, with no session clock', (
    tester,
  ) async {
    final core = prepared(emptyWindow);
    await openRecord(tester, core);

    expect(find.byKey(const ValueKey('session-strip')), findsNothing);
    expect(find.text(stripTitle), findsNothing);
    expect(
      tester.widget<RecordScreen>(find.byType(RecordScreen)).session!.started,
      isNull,
    );
  });

  testWidgets(
    'a This day window with no row for the club draws no body and no all-time grades',
    (tester) async {
      final core = prepared(window);
      core.windowProfileAnswers[NamedWindow.thisDay] = [window, emptyWindow];
      await openRecord(tester, core);
      expect(find.byKey(const ValueKey('session-strip')), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey('session-strip')));
      await tester.pumpAndSettle();

      expect(find.byType(ClubGradeScreen), findsOneWidget);
      expect(find.byKey(const ValueKey('profile-heading')), findsNothing);
      expect(find.text(ProfileScreen.reading), findsNothing);
      expect(find.text(allTimeGrade), findsNothing);
      expect(find.text(olderCarry), findsNothing);
      expect(find.byKey(const ValueKey('drill-progress')), findsNothing);
      expect(find.byKey(const ValueKey('powder-progress')), findsNothing);
      expect(counted(core, 'gradedProfileForSpan'), 0);

      await tester.pageBack();
      await tester.pumpAndSettle();

      expect(find.byType(ClubGradeScreen), findsNothing);
      expect(find.text(todayGrade), findsNothing);
    },
  );
}

/// pw first, so a route that took the window's first club would show pw.
final window = ProfileView(
  playerId: 'aaron',
  preamble: 'what a grade is, and what it leaves out',
  clubs: [
    _club('pw', shots: 'pw session shots', grade: pwToday, center: 'pw carry'),
    _club('7i', shots: todayShots, grade: todayGrade, center: todayCarry),
  ],
  player: _player(playerToday),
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

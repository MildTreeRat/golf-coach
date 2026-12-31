import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/screens/profile_screen.dart';
import 'package:golf_app/src/screens/record_screen.dart';
import 'package:golf_app/src/ui/theme.dart';

import 'fakes.dart';
import 'history_test.dart' show scrollToCard;
import 'record_test.dart';

// Record's Today’s performance strip over fakes (M55 P15). The sentences are
// the ones the test handed the This day read. Dart shows them and does not
// format a number.

const gradeSentence =
    '58% of shots within 10% of its club\'s typical carry, 7 of 12';
const gradePercent = '58%';
const shotsSentence = '1 tracked shot photo';
const carryCenter = '152.4   95% CI 149.0 .. 155.8   (median 153.0)';
const wedgeSentence = 'the wedge sentence only pw has';
const playerSentence = 'the player sentence only the player has';

ProfileView spanOf({
  String sentence = gradeSentence,
  String percent = gradePercent,
}) => ProfileView(
  playerId: 'aaron',
  preamble: 'what a grade is, and what it leaves out',
  clubs: [
    ClubView(
      club: '7i',
      nShots: 1,
      shots: shotsSentence,
      numbers: const [
        NumberRow(
          name: 'carry_distance_yds',
          n: 1,
          center: carryCenter,
          spread: 'sd 4.2 yards, 95% CI 3.1 .. 6.4, n = 1',
          withheld: false,
        ),
      ],
      topics: [
        TopicView(
          name: 'consistency',
          criterion: 'within 10% of its club\'s typical carry and line',
          grade: ShareView(percent: percent, text: sentence),
          unscored: const [],
        ),
      ],
      strengths: const [],
      weaknesses: const [],
    ),
    const ClubView(
      club: 'pw',
      nShots: 4,
      shots: '4 tracked shot photos',
      numbers: [],
      topics: [
        TopicView(
          name: 'consistency',
          criterion: 'within 10% of its club\'s typical carry and line',
          grade: ShareView(text: wedgeSentence),
          unscored: [],
        ),
      ],
      strengths: [],
      weaknesses: [],
    ),
  ],
  player: const PlayerView(
    basis: 'each shot judged by its own club\'s criterion',
    nShots: 5,
    shots: '5 tracked shot photos across the bag',
    topics: [
      TopicView(
        name: 'consistency',
        criterion: 'within 10% of its club\'s typical carry and line',
        grade: ShareView(text: playerSentence),
        unscored: [],
      ),
    ],
    strengths: [],
    weaknesses: [],
  ),
);

void main() {
  testWidgets('with nothing stored today the strip is empty', (tester) async {
    final core = recordCore();
    await pumpRecord(tester, core, FakePhone());

    expect(find.byKey(const ValueKey('session-strip')), findsNothing);
    expect(find.text('Today’s performance'), findsNothing);
    expect(find.text('This session'), findsNothing);
    expect(core.spanStarts, isEmpty);
    expect(
      core.calls.where(
        (call) => call == 'gradedProfileForWindow aaron thisDay',
      ),
      ['gradedProfileForWindow aaron thisDay'],
    );
  });

  testWidgets('a read that stored nothing leaves the strip empty', (
    tester,
  ) async {
    final core = recordCore()
      ..recordAnswers.add(
        outcome(RecordStatus.failed, message: 'retake, in the fake\'s words'),
      );
    final phone = FakePhone(
      taken: [photo('camera-1.jpg')],
      reads: [screenRead()],
    );
    await pumpRecord(tester, core, phone);

    await tester.tap(shutter());
    await tester.pumpAndSettle();

    expect(find.text('retake, in the fake\'s words'), findsOneWidget);
    expect(find.byKey(const ValueKey('session-strip')), findsNothing);
    expect(core.spanStarts, isEmpty);
    expect(
      tester.widget<RecordScreen>(find.byType(RecordScreen)).session!.started,
      isNull,
    );
  });

  testWidgets(
    'This day sentences show with no session clock, and a later photo refreshes them',
    (tester) async {
      final core = recordCore()
        ..recordAnswers.addAll([
          outcome(RecordStatus.read, card: shotCard('1')),
          outcome(RecordStatus.read, card: shotCard('2')),
        ]);
      core.windowProfileAnswers[NamedWindow.thisDay] = [
        ProfileView(playerId: 'aaron', preamble: '', clubs: const []),
        spanOf(),
        spanOf(sentence: 'the second ball\'s sentence', percent: '40%'),
      ];
      final phone = FakePhone(
        taken: [photo('camera-1.jpg'), photo('camera-2.jpg')],
        reads: [screenRead(), screenRead()],
      );
      await pumpRecord(tester, core, phone);

      expect(find.byKey(const ValueKey('session-strip')), findsNothing);
      expect(
        tester.widget<RecordScreen>(find.byType(RecordScreen)).session!.started,
        isNull,
      );

      await tester.tap(shutter());
      await tester.pumpAndSettle();

      expect(core.spanStarts, isEmpty);
      expect(
        core.calls.where(
          (call) => call == 'gradedProfileForWindow aaron allTime',
        ),
        isEmpty,
      );

      expect(find.text('Today’s performance'), findsOneWidget);
      expect(
        tester.widget<Text>(find.byKey(const ValueKey('session-shots'))).data,
        shotsSentence,
      );
      expect(
        tester.widget<Text>(find.byKey(const ValueKey('grade-text'))).data,
        gradeSentence,
      );
      expect(
        tester.widget<Text>(find.byKey(const ValueKey('grade-percent'))).data,
        gradePercent,
      );
      expect(find.text(carryCenter), findsNothing);
      expect(find.text(wedgeSentence), findsNothing);
      expect(find.text(playerSentence), findsNothing);

      await tester.tap(shutter());
      await tester.pumpAndSettle();

      expect(core.spanStarts, isEmpty);
      expect(
        tester.widget<Text>(find.byKey(const ValueKey('grade-text'))).data,
        'the second ball\'s sentence',
      );
      expect(
        tester.widget<Text>(find.byKey(const ValueKey('grade-percent'))).data,
        '40%',
      );
    },
  );

  testWidgets('the ball opens the all-time profile', (tester) async {
    final core = recordCore()
      ..windowProfiles[NamedWindow.thisDay] = spanOf()
      ..profiles['aaron'] = twoClubs(
        sevenGrade: allTimeGrade,
        sevenCenter: allTimeCarry,
        wedgeGrade: allTimeGrade,
        wedgeCenter: allTimeCarry,
      )
      ..recordAnswers.add(outcome(RecordStatus.read, card: shotCard('1')));
    core.drillClubLists['aaron'] = const <DrillClubView>[];
    core.powderClubLists['aaron'] = const <PowderClubView>[];
    final phone = FakePhone(
      taken: [photo('camera-1.jpg')],
      reads: [screenRead()],
    );
    await pumpRecord(tester, core, phone);

    await tester.tap(shutter());
    await tester.pumpAndSettle();

    expect(find.text(gradeSentence), findsOneWidget);
    expect(find.text(carryCenter), findsNothing);
    expect(graded(core), 0);
    expect(core.spanStarts, isEmpty);

    await goTo(tester, 'Profile');

    // The home is the saved default. This day's sentences stay on the strip.
    expect(find.text("Aaron's profile"), findsOneWidget);
    expect(find.byKey(const ValueKey('profile-heading')), findsNothing);
    expect(find.text(gradeSentence), findsNothing);
    expect(find.text(carryCenter), findsNothing);
    expect(graded(core), 1);
    expect(core.spanStarts, isEmpty);

    await scrollToCard(tester, '7i');
    await tester.tap(find.byKey(const ValueKey('profile-card-7i')));
    await tester.pumpAndSettle();
    expect(heading(tester), '7i');
    expect(find.text(allTimeGrade), findsOneWidget);
    expect(find.text(allTimeCarry), findsOneWidget);
    expect(find.text(gradeSentence), findsNothing);
    expect(find.text(carryCenter), findsNothing);
    expect(graded(core), 1);
    expect(core.spanStarts, isEmpty);
  });

  testWidgets(
    'a tap on the strip opens that club on This day, and the ball starts at the saved default',
    (tester) async {
      final core = recordCore(club: 'pw')
        ..windowProfiles[NamedWindow.thisDay] = twoClubs(
          sevenGrade: sevenGrade,
          sevenCenter: sevenCarry,
          wedgeGrade: gradeSentence,
          wedgeCenter: carryCenter,
        )
        ..profiles['aaron'] = twoClubs(
          sevenGrade: allTimeGrade,
          sevenCenter: allTimeCarry,
          wedgeGrade: allTimeGrade,
          wedgeCenter: allTimeCarry,
        )
        ..recordAnswers.add(outcome(RecordStatus.read, card: shotCard('1')));
      core.drillClubLists['aaron'] = const <DrillClubView>[];
      core.powderClubLists['aaron'] = const <PowderClubView>[];
      final phone = FakePhone(
        taken: [photo('camera-1.jpg')],
        reads: [screenRead()],
      );
      await pumpRecord(tester, core, phone);

      final strip = tester.getSize(find.byKey(const ValueKey('session-strip')));
      expect(strip.width, greaterThanOrEqualTo(touchTarget));
      expect(strip.height, greaterThanOrEqualTo(touchTarget));
      expect(find.text(carryCenter), findsNothing);
      expect(graded(core), 0);
      expect(
        tester.widget<RecordScreen>(find.byType(RecordScreen)).session!.started,
        isNull,
      );

      await tester.tap(find.byKey(const ValueKey('session-strip')));
      await tester.pumpAndSettle();

      expect(find.byType(RecordScreen), findsNothing);
      expect(find.byType(ClubGradeScreen), findsOneWidget);
      expect(heading(tester), 'pw');
      expect(find.text(gradeSentence), findsOneWidget);
      expect(find.text(carryCenter), findsOneWidget);
      expect(find.text(allTimeGrade), findsNothing);
      expect(find.text(allTimeCarry), findsNothing);
      expect(find.text(sevenGrade), findsNothing);
      expect(core.spanStarts, isEmpty);
      expect(
        core.calls.where(
          (call) => call == 'gradedProfileForWindow aaron thisDay',
        ),
        isNotEmpty,
      );

      await tester.pageBack();
      await tester.pumpAndSettle();

      expect(find.byType(ClubGradeScreen), findsNothing);
      expect(find.text("Aaron's profile"), findsOneWidget);
      expect(find.byKey(const ValueKey('profile-heading')), findsNothing);
      expect(find.text(gradeSentence), findsNothing);
      expect(find.text(carryCenter), findsNothing);

      await goTo(tester, 'Record');
      await goTo(tester, 'Profile');

      await scrollToCard(tester, 'pw');
      await tester.tap(find.byKey(const ValueKey('profile-card-pw')));
      await tester.pumpAndSettle();
      expect(heading(tester), 'pw');
      expect(find.text(allTimeGrade), findsOneWidget);
      expect(find.text(allTimeCarry), findsOneWidget);
      expect(find.text(gradeSentence), findsNothing);
      expect(find.text(carryCenter), findsNothing);
      expect(graded(core), 1);
      expect(core.spanStarts, isEmpty);
    },
  );
}

const allTimeCarry = 'the all-time carry';
const allTimeGrade = 'the all-time grade';
const sevenCarry = 'the seven carry';
const sevenGrade = 'the seven sentence';

int graded(FakeCore core) => core.calls
    .where((call) => call == 'gradedProfileForWindow aaron allTime')
    .length;

String heading(WidgetTester tester) =>
    tester.widget<Text>(find.byKey(const ValueKey('profile-heading'))).data!;

/// Both bag clubs, so the one the strip opens on can be told from the first.
ProfileView twoClubs({
  required String sevenGrade,
  required String sevenCenter,
  required String wedgeGrade,
  required String wedgeCenter,
}) => ProfileView(
  playerId: 'aaron',
  preamble: 'what a grade is, and what it leaves out',
  clubs: [
    _row('7i', shots: '7i shots', grade: sevenGrade, center: sevenCenter),
    _row('pw', shots: 'pw shots', grade: wedgeGrade, center: wedgeCenter),
  ],
  player: const PlayerView(
    basis: 'each shot judged by its own club\'s criterion',
    nShots: 2,
    shots: '2 tracked shot photos across the bag',
    topics: [],
    strengths: [],
    weaknesses: [],
  ),
);

ClubView _row(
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

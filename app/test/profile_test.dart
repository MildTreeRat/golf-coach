import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/screens/drill_progress_screen.dart';
import 'package:golf_app/src/screens/history_screen.dart';
import 'package:golf_app/src/screens/powder_progress_screen.dart';
import 'package:golf_app/src/screens/profile_screen.dart';
import 'package:golf_app/src/screens/shot_detail_screen.dart';
import 'package:golf_app/src/ui/theme.dart';
import 'package:golf_app/src/widgets/blend_card.dart';
import 'package:golf_app/src/widgets/finding_list.dart';
import 'package:golf_app/src/widgets/head_still.dart';
import 'package:golf_app/src/widgets/topic_tile.dart';

import 'fakes.dart';
import 'history_test.dart'
    show pumpApp, rowFor, sessionOf, shotRow, today, yesterday;
import 'shot_detail_test.dart' show detailFor;

// The Profile tab over `ProfileView` fixtures, with no Rust and no Swift (C22). [M38 P26]
//
// Every sentence, percentage and mean here is one the test gave the fake, in the words `graded_profile`
// answered for the hand cases (`crates/app/tests/profile.rs` holds those to the reports), so a screen
// showing it is showing the facade's words. What these pin is what Dart does with them: a share's number
// only where Rust gave one, both shares on a shape topic, a projected landing marked, no blend card for
// no blend, an empty list in Rust's sentence and never a strength, and the home listing every bag
// club then a graded one the bag lacks, a graded card opening that club's body and an ungraded one an
// empty body, and a graded club's shots in the order History was handed, with another club's left out
// and a row opening the same detail.
// A club `drill_clubs` lists with a stage offers that drill's progress screen, and one with no
// stage does not. A club `powder_clubs` lists with a stage offers the powder progress screen,
// and one with no stage does not.

const preamble =
    'Each grade is the share of tracked shots that met its topic, with a 95% '
    'interval, and is withheld below 10 judged shots. Launch-monitor numbers '
    'only: mechanics is not graded here.';

const nothingListed = 'nothing is established either way yet';

/// Consistency's criterion holds a `10%` of its own, so its withheld sentence does too (P11 finding 11).
const consistencyWithheld =
    'withheld, within 10% of its club\'s typical carry and line: 6 of the 10 '
    'shots a share needs';

const consistencyGraded = ShareView(
  percent: '58%',
  text:
      '58% within 10% of its club\'s typical carry and line (7 of 12), 95% CI '
      '32% .. 81%',
);

const drawWithheld =
    'withheld, hit the draw and finished within 9 yd of the line: 3 of the 10 '
    'shots a share needs';

const drawHit = ShareView(
  percent: '75%',
  text:
      '75% hit the draw, face to path beyond -2 deg (9 of 12), 95% CI 47% .. '
      '91%',
);

const projectedLandings =
    'landings: 0 printed, 3 projected by the flight model and not printed';

const printedLandings = 'landings: 3 printed';

const noLanding =
    '3 shots with no landing, so out of the on-line share: no spin flies the '
    'ball the distance the launch monitor printed';

const notJudged =
    '1 shot not judged: the launch monitor printed nothing for this number on '
    'this shot';

const carryCenter = '149.6   95% CI 148.4 .. 150.8   (median 150.0)';

const carrySpread = 'sd 2.0 yards, 95% CI 1.4 .. 3.3, n = 13';

const spreadWithheld =
    'withheld: a claim about how repeatable this is needs 10 samples (there are '
    '6)';

TopicView consistency({ShareView? grade}) => TopicView(
  name: 'consistency',
  criterion: 'within 10% of its club\'s typical carry and line',
  grade: grade ?? const ShareView(text: consistencyWithheld),
  unscored: const [],
);

TopicView draw({
  ShareView grade = const ShareView(text: drawWithheld),
  bool projected = true,
}) => TopicView(
  name: 'draw',
  criterion: 'hit the draw and finished within 9 yd of the line',
  grade: grade,
  unscored: const [notJudged],
  shape: ShapeView(
    hitShape: drawHit,
    onLineProjected: projected,
    landings: projected ? projectedLandings : printedLandings,
    noLanding: const [noLanding],
  ),
);

const blendWithDrawLeftOut = BlendView(
  mean: '100%',
  averaged: ['consistency'],
  excluded: ['draw'],
  text:
      '100%, the equal-weight mean of consistency; left out while withheld: '
      'draw',
);

ClubView clubView(
  String club, {
  int shots = 13,
  List<NumberRow>? numbers,
  List<TopicView>? topics,
  String? noTopics,
  BlendView? blend,
  List<FindingView> strengths = const [],
  List<FindingView> weaknesses = const [],
  String? nothing = nothingListed,
}) => ClubView(
  club: club,
  nShots: shots,
  shots: '$shots tracked shot photos',
  numbers:
      numbers ??
      const [
        NumberRow(
          name: 'carry_distance_yds',
          n: 13,
          center: carryCenter,
          spread: carrySpread,
          withheld: false,
        ),
      ],
  topics: topics ?? [consistency()],
  noTopics: noTopics,
  blend: blend,
  strengths: strengths,
  weaknesses: weaknesses,
  nothingListed: nothing,
);

PlayerView playerView({
  int shots = 13,
  List<TopicView>? topics,
  BlendView? blend,
}) => PlayerView(
  basis: 'each shot judged by its own club\'s criterion',
  nShots: shots,
  shots: '$shots tracked shot photos across the bag',
  topics: topics ?? [consistency()],
  blend: blend,
  strengths: const [],
  weaknesses: const [],
  nothingListed: nothingListed,
);

ProfileView profileOf(
  List<ClubView> clubs, {
  PlayerView? player,
  bool noPlayer = false,
  String? noClubs,
  String playerId = 'aaron',
}) => ProfileView(
  playerId: playerId,
  preamble: preamble,
  noClubs: noClubs,
  clubs: clubs,
  player: noPlayer ? null : (player ?? playerView()),
);

/// A golfer whose bag holds [bag], with [profile] as `graded_profile`'s answer.
FakeCore profileCore(Object profile, {List<String> bag = const ['7i']}) {
  final core = setUpCore();
  core.bags['aaron'] = [for (final club in bag) BagSlot(club: club)];
  core.profiles['aaron'] = profile;
  // No tape or powder unless a test says so. The fake refuses a golfer with nothing set.
  core.drillClubLists['aaron'] = const <DrillClubView>[];
  core.powderClubLists['aaron'] = const <PowderClubView>[];
  return core;
}

Future<void> enterProfile(WidgetTester tester) => goTo(tester, 'Profile');

/// Offstage included: a card the viewport has not reached is still built with
/// the list, and the default finder skips it.
Finder byKey(String key) => find.byKey(ValueKey(key), skipOffstage: false);

/// The png [HeadStillView] shows once a still has arrived.
bool isHeadStill(Widget widget) {
  final key = widget.key;
  return key is ValueKey<(String, String)> && key.value.$1 == 'head-still';
}

Finder inside(String key, Finder matching) =>
    find.descendant(of: byKey(key), matching: matching);

/// The text [finder] shows: its own, or the one [Text] inside it.
String textAt(WidgetTester tester, Finder finder) => tester
    .widget<Text>(
      find.descendant(
        of: finder,
        matching: find.byType(Text, skipOffstage: false),
        matchRoot: true,
        skipOffstage: false,
      ),
    )
    .data!;

/// Scrolls the open grade body until [target] is built and on screen: the list builds only what is
/// near the screen, so a section further down is not there to find until then.
Future<void> scrollTo(WidgetTester tester, Finder target) async {
  await tester.scrollUntilVisible(
    target,
    100,
    scrollable: find.descendant(
      of: byKey('profile-grade-list'),
      matching: find.byType(Scrollable),
    ),
  );
  await tester.pumpAndSettle();
}

/// Opens [club]'s card, or the player when [key] is `pick-player`. A grade route already up is
/// popped first: it covers the home, and the ball with it.
Future<void> pick(WidgetTester tester, String key) async {
  if (find.byType(ClubGradeScreen).evaluate().isNotEmpty ||
      find.byType(PlayerGradeScreen).evaluate().isNotEmpty) {
    await tester.pageBack();
    await tester.pumpAndSettle();
  }
  if (key == 'pick-player') {
    await tester.scrollUntilVisible(
      byKey('profile-you'),
      -200,
      scrollable: find.descendant(
        of: byKey('profile-list'),
        matching: find.byType(Scrollable),
      ),
    );
    await tester.pumpAndSettle();
    await tester.ensureVisible(byKey('profile-you'));
    await tester.pumpAndSettle();
    await tester.tap(byKey('profile-you'));
    await tester.pumpAndSettle();
    return;
  }
  final club = key.substring('pick-club-'.length);
  await tester.scrollUntilVisible(
    byKey('profile-card-$club'),
    100,
    scrollable: find.descendant(
      of: byKey('profile-list'),
      matching: find.byType(Scrollable),
    ),
  );
  await tester.pumpAndSettle();
  await tester.ensureVisible(byKey('profile-card-$club'));
  await tester.pumpAndSettle();
  await tester.tap(byKey('profile-card-$club'));
  await tester.pumpAndSettle();
}

/// [keys], sorted by where each one's widget sits: by row, then along it.
List<String> inReadingOrder(WidgetTester tester, List<String> keys) {
  final at = {for (final key in keys) key: tester.getTopLeft(byKey(key))};
  return [...keys]..sort((a, b) {
    final dy = at[a]!.dy.compareTo(at[b]!.dy);
    return dy != 0 ? dy : at[a]!.dx.compareTo(at[b]!.dx);
  });
}

int reads(FakeCore core) =>
    core.calls.where((call) => call.startsWith('gradedProfile')).length;

void main() {
  group('the home', () {
    testWidgets(
      'a carried club the scene did not draw shows its words and no picture',
      (tester) async {
        var asked = 0;
        HeadStills.fake = (_) async {
          asked++;
          return null;
        };
        addTearDown(() => HeadStills.fake = null);

        final core = profileCore(
          profileOf([clubView('7i')]),
          bag: const ['7i'],
        );
        await pumpApp(tester, core);
        await enterProfile(tester);

        expect(byKey('profile-card-7i'), findsOneWidget);
        expect(
          find.descendant(
            of: byKey('profile-card-7i'),
            matching: find.text('7i', skipOffstage: false),
            skipOffstage: false,
          ),
          findsOneWidget,
        );
        expect(
          find.descendant(
            of: byKey('profile-card-7i'),
            matching: find.text('13 tracked shot photos', skipOffstage: false),
            skipOffstage: false,
          ),
          findsNothing,
        );
        expect(asked, 0);
        expect(find.byWidgetPredicate(isHeadStill), findsNothing);
      },
    );

    testWidgets(
      'lists one card per club carried, and none for a graded club the bag lacks',
      (tester) async {
        final core = profileCore(
          profileOf([
            clubView('driver'),
            clubView('7i'),
            clubView('4i'),
          ], player: playerView(blend: blendWithDrawLeftOut)),
          bag: const ['driver', '3w', '7i', 'pw'],
        );
        await pumpApp(tester, core);
        await enterProfile(tester);

        final cards = [
          'profile-card-driver',
          'profile-card-3w',
          'profile-card-7i',
          'profile-card-pw',
        ];
        for (final key in cards) {
          expect(byKey(key), findsOneWidget, reason: key);
        }
        expect(byKey('profile-card-4i'), findsNothing);
        expect(inReadingOrder(tester, cards), cards);
        expect(
          find.text(
            'Tick the clubs you carry. A loft is optional.',
            skipOffstage: false,
          ),
          findsNothing,
        );
        expect(
          find.byKey(const ValueKey('club-7i'), skipOffstage: false),
          findsNothing,
        );
        expect(
          find.byKey(const ValueKey(('in-bag', '7i')), skipOffstage: false),
          findsNothing,
        );
        expect(byKey('pick-club-driver'), findsNothing);
        expect(byKey('pick-player'), findsNothing);
        expect(byKey('profile-unhit'), findsNothing);
        expect(textAt(tester, byKey('profile-title')), "Aaron's profile");
        expect(
          find.descendant(
            of: byKey('profile-you'),
            matching: find.text('Aaron'),
          ),
          findsNothing,
        );
        expect(
          textAt(tester, byKey('profile-you-shots')),
          '13 tracked shot photos across the bag',
        );
        expect(textAt(tester, byKey('profile-you-blend')), '100%');
        expect(byKey('blend-card'), findsNothing);
        expect(find.text(blendWithDrawLeftOut.text), findsNothing);
        expect(byKey('profile-heading'), findsNothing);
        expect(byKey('profile-preamble'), findsNothing);
        expect(
          tester.getTopLeft(byKey('profile-you')).dy,
          lessThan(tester.getTopLeft(byKey('profile-card-driver')).dy),
        );
        expect(
          tester.getBottomLeft(byKey('profile-card-pw')).dy,
          lessThanOrEqualTo(
            tester
                .getTopLeft(
                  find.byKey(
                    const ValueKey(('gear', 'hand')),
                    skipOffstage: false,
                  ),
                )
                .dy,
          ),
        );
        expect(
          tester.getBottomLeft(byKey('profile-card-pw')).dy,
          lessThanOrEqualTo(
            tester
                .getTopLeft(
                  find.byKey(
                    const ValueKey(('gear', 'bag')),
                    skipOffstage: false,
                  ),
                )
                .dy,
          ),
        );
        expect(find.text("Aaron's profile"), findsOneWidget);
        expect(
          tester.getSize(byKey('profile-card-3w')).height,
          greaterThanOrEqualTo(touchTarget),
        );

        // No grade: the id, and not the scene title, the dates or a shot sentence.
        expect(
          find.descendant(
            of: byKey('profile-card-3w'),
            matching: find.text('3w', skipOffstage: false),
            skipOffstage: false,
          ),
          findsOneWidget,
        );
        expect(
          find.descendant(
            of: byKey('profile-card-3w'),
            matching: find.text('Typed in, with no loft', skipOffstage: false),
            skipOffstage: false,
          ),
          findsNothing,
        );
        expect(
          find.descendant(
            of: byKey('profile-card-3w'),
            matching: find.text(
              'In the bag since 2026-11-25',
              skipOffstage: false,
            ),
            skipOffstage: false,
          ),
          findsNothing,
        );
        expect(
          find.descendant(
            of: byKey('profile-card-3w'),
            matching: find.textContaining('tracked', skipOffstage: false),
            skipOffstage: false,
          ),
          findsNothing,
        );
        await pick(tester, 'pick-club-3w');
        expect(find.text('Typed in, with no loft'), findsOneWidget);
        expect(find.byType(ClubGradeScreen), findsOneWidget);
        expect(byKey('profile-heading'), findsNothing);
        expect(byKey('profile-shots'), findsNothing);
        expect(byKey('topic-consistency'), findsNothing);
        expect(find.text(ProfileScreen.gradesTitle), findsNothing);
        expect(find.text(ProfileScreen.numbersTitle), findsNothing);
        expect(find.text(ProfileScreen.listTitle), findsNothing);

        await pick(tester, 'pick-club-7i');
        expect(textAt(tester, byKey('profile-heading')), '7i');
        expect(byKey('topic-consistency'), findsOneWidget);
        expect(
          textAt(tester, byKey('profile-shots')),
          '13 tracked shot photos',
        );
      },
    );

    testWidgets(
      'a card opens that club\'s grades, and the header opens the player, who has no numbers',
      (tester) async {
        final core = profileCore(
          profileOf([
            clubView('driver', shots: 6),
            clubView('7i', topics: [consistency(grade: consistencyGraded)]),
          ], player: playerView(shots: 19)),
          bag: const ['driver', '7i'],
        );
        await pumpApp(tester, core);
        await enterProfile(tester);
        expect(byKey('profile-unhit'), findsNothing);
        expect(
          find.descendant(
            of: byKey('profile-card-driver'),
            matching: find.text('6 tracked shot photos', skipOffstage: false),
            skipOffstage: false,
          ),
          findsNothing,
        );
        expect(byKey('profile-card-driver-blend'), findsNothing);

        await pick(tester, 'pick-club-driver');
        expect(textAt(tester, byKey('profile-shots')), '6 tracked shot photos');

        await pick(tester, 'pick-club-7i');
        expect(textAt(tester, byKey('profile-heading')), '7i');
        expect(
          textAt(tester, byKey('profile-shots')),
          '13 tracked shot photos',
        );
        expect(
          textAt(tester, inside('topic-consistency', byKey('grade-percent'))),
          '58%',
        );
        expect(byKey('number-carry_distance_yds'), findsOneWidget);

        await pick(tester, 'pick-player');
        expect(find.byType(PlayerGradeScreen), findsOneWidget);
        expect(textAt(tester, byKey('profile-preamble')), preamble);
        expect(
          tester.getTopLeft(byKey('profile-preamble')).dy,
          lessThan(tester.getTopLeft(byKey('profile-heading')).dy),
        );
        expect(textAt(tester, byKey('profile-heading')), ProfileScreen.player);
        expect(
          textAt(tester, byKey('profile-shots')),
          '19 tracked shot photos across the bag',
        );
        expect(
          textAt(tester, byKey('profile-basis')),
          'each shot judged by its own club\'s criterion',
        );
        expect(byKey('number-carry_distance_yds'), findsNothing);
      },
    );

    testWidgets(
      'with no tracked shot the scoreboard is absent, and nothing pushes',
      (tester) async {
        const note =
            'nothing to grade yet: no tracked shot photo is on record for this '
            'golfer.';
        final core = profileCore(
          profileOf(const [], noPlayer: true, noClubs: note),
        );
        await pumpApp(tester, core);
        await enterProfile(tester);

        expect(textAt(tester, byKey('profile-no-clubs')), note);
        expect(textAt(tester, byKey('profile-title')), "Aaron's profile");
        expect(byKey('profile-you'), findsNothing);
        expect(byKey('profile-you-shots'), findsNothing);
        expect(byKey('profile-you-blend'), findsNothing);
        expect(find.text('Aaron'), findsNothing);
        expect(byKey('pick-player'), findsNothing);
        expect(byKey('profile-card-7i'), findsOneWidget);
        expect(byKey('profile-heading'), findsNothing);
        expect(byKey('topic-consistency'), findsNothing);
        expect(byKey('blend-card'), findsNothing);
        expect(byKey('profile-unhit'), findsNothing);
        expect(find.byType(PlayerGradeScreen), findsNothing);
        expect(find.byType(ClubGradeScreen), findsNothing);
        expect(byKey('profile-preamble'), findsNothing);
      },
    );

    testWidgets(
      'shots that name no club: Rust\'s note sits above the header, and the header opens the player',
      (tester) async {
        const note =
            'no shot names a club, so no club is listed: only the player\'s '
            'grades follow.';
        final core = profileCore(
          profileOf(const [], noClubs: note, player: playerView(shots: 4)),
        );
        await pumpApp(tester, core);
        await enterProfile(tester);

        expect(textAt(tester, byKey('profile-no-clubs')), note);
        expect(byKey('profile-preamble'), findsNothing);
        expect(byKey('profile-card-7i'), findsOneWidget);
        expect(byKey('profile-heading'), findsNothing);
        expect(
          tester.getTopLeft(byKey('profile-no-clubs')).dy,
          lessThan(tester.getTopLeft(byKey('profile-you')).dy),
        );
        expect(
          textAt(tester, byKey('profile-you-shots')),
          '4 tracked shot photos across the bag',
        );

        await pick(tester, 'pick-player');
        expect(textAt(tester, byKey('profile-preamble')), preamble);
        expect(
          tester.getTopLeft(byKey('profile-preamble')).dy,
          lessThan(tester.getTopLeft(byKey('profile-heading')).dy),
        );
        expect(textAt(tester, byKey('profile-heading')), ProfileScreen.player);
      },
    );

    testWidgets('a span handed to the home is not what it reads', (
      tester,
    ) async {
      final core = profileCore(
        profileOf([clubView('7i')]),
        bag: const ['7i', 'pw'],
      );
      core.spanProfile = profileOf([
        clubView('pw', shots: 4),
      ], player: playerView(shots: 4));
      final model = await pumpApp(tester, core);
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: ProfileScreen(
              model: model,
              active: true,
              span: ProfileSpanOpen(club: 'pw', id: 1),
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      expect(
        core.calls.where((call) => call.startsWith('gradedProfileForSpan')),
        isEmpty,
      );
      expect(
        core.calls.where(
          (call) => call == 'gradedProfileForWindow aaron allTime',
        ),
        ['gradedProfileForWindow aaron allTime'],
      );
      expect(byKey('profile-card-7i'), findsOneWidget);
      expect(byKey('profile-card-pw'), findsOneWidget);
      expect(find.text('4 tracked shot photos'), findsNothing);
      expect(byKey('profile-heading'), findsNothing);
    });
  });

  group('a topic', () {
    testWidgets(
      'a withheld grade shows Rust\'s sentence and no number, though the sentence holds a %',
      (tester) async {
        final core = profileCore(profileOf([clubView('7i')]));
        await pumpApp(tester, core);
        await enterProfile(tester);
        await pick(tester, 'pick-club-7i');

        expect(
          inside('topic-consistency', byKey('grade-percent')),
          findsNothing,
        );
        expect(
          textAt(tester, inside('topic-consistency', byKey('grade-text'))),
          consistencyWithheld,
        );
        expect(find.text('0%'), findsNothing);
      },
    );

    testWidgets(
      'a shape topic shows both shares, the on-line one first, each in its own state',
      (tester) async {
        final core = profileCore(
          profileOf([
            clubView(
              '7i',
              topics: [
                consistency(grade: consistencyGraded),
                draw(),
                TopicView(
                  name: 'fade',
                  criterion:
                      'hit the fade and finished within 9 yd of the line',
                  grade: const ShareView(
                    percent: '50%',
                    text:
                        '50% hit the fade and finished within 9 yd of the line '
                        '(5 of 10), 95% CI 24% .. 76%',
                  ),
                  unscored: const [],
                  shape: const ShapeView(
                    hitShape: ShareView(
                      percent: '80%',
                      text:
                          '80% hit the fade, face to path beyond 2 deg (8 of '
                          '10), 95% CI 49% .. 94%',
                    ),
                    onLineProjected: false,
                    landings: printedLandings,
                    noLanding: [],
                  ),
                ),
              ],
            ),
          ]),
        );
        await pumpApp(tester, core);
        await enterProfile(tester);
        await pick(tester, 'pick-club-7i');

        // The draw: its on-line share withheld, its hit share graded.
        expect(inside('topic-draw', byKey('grade-percent')), findsNothing);
        expect(
          textAt(tester, inside('topic-draw', byKey('grade-text'))),
          drawWithheld,
        );
        expect(
          textAt(tester, inside('topic-draw', byKey('hit-percent'))),
          '75%',
        );
        expect(
          textAt(tester, inside('topic-draw', byKey('hit-text'))),
          drawHit.text,
        );
        expect(
          textAt(tester, inside('topic-draw', byKey('no-landing'))),
          noLanding,
        );
        expect(
          textAt(tester, inside('topic-draw', byKey('unscored'))),
          notJudged,
        );

        // The fade: both graded, the on-line share above the hit share.
        await scrollTo(tester, byKey('topic-fade'));
        expect(
          textAt(tester, inside('topic-fade', byKey('grade-percent'))),
          '50%',
        );
        expect(
          textAt(tester, inside('topic-fade', byKey('hit-percent'))),
          '80%',
        );
        expect(
          tester.getTopLeft(inside('topic-fade', byKey('grade-text'))).dy,
          lessThan(
            tester.getTopLeft(inside('topic-fade', byKey('hit-text'))).dy,
          ),
        );
        // A topic with no shape has no second share.
        expect(inside('topic-consistency', byKey('hit-text')), findsNothing);
      },
    );

    testWidgets(
      'a projected landing is marked projected, and a printed one is not',
      (tester) async {
        final core = profileCore(
          profileOf([
            clubView('7i', topics: [draw()]),
            clubView('pw', topics: [draw(projected: false)]),
          ]),
          bag: const ['7i', 'pw'],
        );
        await pumpApp(tester, core);
        await enterProfile(tester);
        await pick(tester, 'pick-club-7i');

        expect(
          textAt(tester, inside('topic-draw', byKey('landings'))),
          projectedLandings,
        );
        expect(inside('topic-draw', byKey('projected')), findsOneWidget);
        expect(
          find.descendant(
            of: inside('topic-draw', byKey('projected')),
            matching: find.textContaining('projected'),
          ),
          findsOneWidget,
        );

        await pick(tester, 'pick-club-pw');
        expect(
          textAt(tester, inside('topic-draw', byKey('landings'))),
          printedLandings,
        );
        expect(byKey('projected'), findsNothing);
      },
    );

    testWidgets('no topics: Rust\'s sentence in place of the grades', (
      tester,
    ) async {
      const said =
          'no topic exists for this club yet: none of its shots printed what a '
          'topic reads';
      final core = profileCore(
        profileOf([clubView('7i', topics: const [], noTopics: said)]),
      );
      await pumpApp(tester, core);
      await enterProfile(tester);
      await pick(tester, 'pick-club-7i');

      await scrollTo(tester, byKey('no-topics'));
      expect(textAt(tester, byKey('no-topics')), said);
      expect(find.byType(TopicTile), findsNothing);
    });
  });

  group('the blend, the numbers and the list', () {
    testWidgets(
      'a blend names what it left out, and no blend is no card and never a 0',
      (tester) async {
        final core = profileCore(
          profileOf([
            clubView(
              '7i',
              topics: [
                consistency(grade: consistencyGraded),
                draw(),
              ],
              blend: blendWithDrawLeftOut,
            ),
            clubView('pw'),
          ], player: playerView()),
          bag: const ['7i', 'pw'],
        );
        await pumpApp(tester, core);
        await enterProfile(tester);
        expect(textAt(tester, byKey('profile-card-7i-blend')), '100%');
        expect(find.text(blendWithDrawLeftOut.text), findsNothing);
        await pick(tester, 'pick-club-7i');

        expect(
          textAt(tester, inside('blend-card', byKey('blend-mean'))),
          '100%',
        );
        final text = textAt(tester, inside('blend-card', byKey('blend-text')));
        expect(text, blendWithDrawLeftOut.text);
        for (final name in blendWithDrawLeftOut.excluded) {
          expect(text, contains(name));
        }

        for (final key in ['pick-club-pw', 'pick-player']) {
          await pick(tester, key);
          expect(byKey('blend-card'), findsNothing, reason: key);
          expect(byKey('blend-mean'), findsNothing, reason: key);
          expect(find.text('0%'), findsNothing, reason: key);
          expect(find.text(BlendCard.title), findsNothing, reason: key);
        }
      },
    );

    testWidgets(
      'a mean shows where Rust gives one, and a number without one shows only its spread',
      (tester) async {
        final core = profileCore(
          profileOf([
            clubView(
              '7i',
              numbers: const [
                NumberRow(
                  name: 'ball_speed_mph',
                  n: 4,
                  spread: spreadWithheld,
                  withheld: true,
                ),
                NumberRow(
                  name: 'carry_distance_yds',
                  n: 6,
                  center: carryCenter,
                  spread: spreadWithheld,
                  withheld: true,
                ),
              ],
            ),
          ]),
        );
        await pumpApp(tester, core);
        await enterProfile(tester);
        await pick(tester, 'pick-club-7i');

        expect(
          textAt(tester, inside('number-carry_distance_yds', byKey('center'))),
          carryCenter,
        );
        expect(
          textAt(tester, inside('number-carry_distance_yds', byKey('spread'))),
          spreadWithheld,
        );
        expect(inside('number-ball_speed_mph', byKey('center')), findsNothing);
        expect(
          textAt(tester, inside('number-ball_speed_mph', byKey('spread'))),
          spreadWithheld,
        );
        expect(
          inside('number-ball_speed_mph', find.text('ball_speed_mph')),
          findsOneWidget,
        );
      },
    );

    testWidgets(
      'an empty list is Rust\'s sentence, and a list shows only the sides it has',
      (tester) async {
        const strength = FindingView(
          metric: 'start_line_offline_yds',
          text:
              'strength: established inside 0 +/- 9, its nearer bound at 0.62 '
              'of the tolerance',
        );
        const weakness = FindingView(
          metric: 'carry_distance_yds',
          text: 'weakness, scatter: the sd is 2.46 times the tolerance of 5',
        );
        final core = profileCore(
          profileOf([
            clubView('7i'),
            clubView('pw', strengths: const [strength], nothing: null),
            clubView('9i', weaknesses: const [weakness], nothing: null),
          ]),
          bag: const ['7i', 'pw', '9i'],
        );
        await pumpApp(tester, core);
        await enterProfile(tester);
        await pick(tester, 'pick-club-7i');

        await scrollTo(tester, byKey('finding-list'));
        expect(textAt(tester, byKey('nothing-listed')), nothingListed);
        expect(byKey('strengths'), findsNothing);
        expect(byKey('weaknesses'), findsNothing);
        expect(find.text(FindingList.strengthsTitle), findsNothing);

        await pick(tester, 'pick-club-pw');
        await scrollTo(tester, byKey('finding-list'));
        expect(byKey('nothing-listed'), findsNothing);
        expect(
          inside('strength-start_line_offline_yds', find.text(strength.text)),
          findsOneWidget,
        );
        expect(byKey('weaknesses'), findsNothing);

        await pick(tester, 'pick-club-9i');
        await scrollTo(tester, byKey('finding-list'));
        expect(
          inside('weakness-carry_distance_yds', find.text(weakness.text)),
          findsOneWidget,
        );
        expect(byKey('strengths'), findsNothing);
        expect(find.text(FindingList.strengthsTitle), findsNothing);
      },
    );
  });

  group('reading the stores', () {
    testWidgets(
      'on entering the tab, and after a shot written while it is shown, and not while another tab is',
      (tester) async {
        final core = profileCore(profileOf([clubView('7i')]));
        final model = await pumpApp(tester, core);
        expect(reads(core), 0, reason: 'Record opens first');

        await enterProfile(tester);
        expect(reads(core), 1);
        model.shotsChanged();
        await tester.pumpAndSettle();
        expect(reads(core), 2);
        await model.editState(
          (state) => state.copyWith(mode: PracticeMode.performance),
        );
        await tester.pumpAndSettle();
        expect(reads(core), 2, reason: 'a setting reads nothing');

        await goTo(tester, 'Record');
        model.shotsChanged();
        await tester.pumpAndSettle();
        expect(reads(core), 2, reason: 'Profile is not the tab shown');

        await enterProfile(tester);
        expect(reads(core), 3);
      },
    );

    testWidgets(
      'a new answer replaces the open club, and a club that loses its grade keeps a name-only card',
      (tester) async {
        final core = profileCore(
          profileOf([clubView('driver'), clubView('7i')]),
          bag: const ['driver', '7i'],
        );
        final model = await pumpApp(tester, core);
        await enterProfile(tester);
        await pick(tester, 'pick-club-7i');
        expect(textAt(tester, byKey('profile-heading')), '7i');

        // Kept across a read that still holds it. The open route draws the new sentence.
        core.profiles['aaron'] = profileOf([
          clubView('driver'),
          clubView('7i', shots: 14),
        ]);
        model.shotsChanged();
        await tester.pumpAndSettle();
        expect(textAt(tester, byKey('profile-heading')), '7i');
        expect(
          textAt(tester, byKey('profile-shots')),
          '14 tracked shot photos',
        );

        // Its last shot retagged away. The club is still in the bag, so the card stays and the
        // body is empty: no grade is invented for it.
        core.profiles['aaron'] = profileOf([clubView('driver')]);
        model.shotsChanged();
        await tester.pumpAndSettle();
        expect(byKey('profile-heading'), findsNothing);
        expect(byKey('topic-consistency'), findsNothing);
        expect(byKey('profile-unhit'), findsNothing);
        await tester.pageBack();
        await tester.pumpAndSettle();
        expect(byKey('profile-card-7i'), findsOneWidget);
        expect(
          find.descendant(
            of: byKey('profile-card-7i'),
            matching: find.text('7i', skipOffstage: false),
            skipOffstage: false,
          ),
          findsOneWidget,
        );
        expect(
          find.descendant(
            of: byKey('profile-card-7i'),
            matching: find.text('Typed in, with no loft', skipOffstage: false),
            skipOffstage: false,
          ),
          findsNothing,
        );
        expect(
          find.descendant(
            of: byKey('profile-card-7i'),
            matching: find.textContaining('tracked', skipOffstage: false),
            skipOffstage: false,
          ),
          findsNothing,
        );

        // Gone from the bag as well: the card leaves, and the home does not open another club.
        await model.removeSlot('7i');
        await tester.pumpAndSettle();
        expect(byKey('profile-card-7i'), findsNothing);
        expect(byKey('profile-card-driver'), findsOneWidget);
        expect(find.byType(ClubGradeScreen), findsNothing);
      },
    );

    testWidgets('another golfer chosen reads theirs, under their name', (
      tester,
    ) async {
      final core = profileCore(profileOf([clubView('7i')]));
      const bea = GolferView(
        playerId: 'bea',
        displayName: 'Bea',
        handedness: Handedness.left,
      );
      core.golfers.add(bea);
      core.bags['bea'] = const [BagSlot(club: 'driver')];
      core.profiles['bea'] = profileOf([
        clubView('driver', shots: 3),
      ], playerId: 'bea');
      core.drillClubLists['bea'] = const <DrillClubView>[];
      core.powderClubLists['bea'] = const <PowderClubView>[];
      final model = await pumpApp(tester, core);
      await enterProfile(tester);
      expect(textAt(tester, byKey('profile-title')), "Aaron's profile");
      expect(
        find.descendant(of: byKey('profile-you'), matching: find.text('Aaron')),
        findsNothing,
      );
      expect(
        find.descendant(
          of: byKey('profile-card-7i'),
          matching: find.text('13 tracked shot photos', skipOffstage: false),
          skipOffstage: false,
        ),
        findsNothing,
      );

      await model.chooseGolfer('bea');
      await tester.pumpAndSettle();
      expect(textAt(tester, byKey('profile-title')), "Bea's profile");
      expect(
        find.descendant(of: byKey('profile-you'), matching: find.text('Bea')),
        findsNothing,
      );
      expect(byKey('profile-card-driver'), findsOneWidget);
      expect(
        find.descendant(
          of: byKey('profile-card-driver'),
          matching: find.text('3 tracked shot photos', skipOffstage: false),
          skipOffstage: false,
        ),
        findsNothing,
      );
      await pick(tester, 'pick-club-driver');
      expect(textAt(tester, byKey('profile-shots')), '3 tracked shot photos');
      expect(
        core.calls
            .where((call) => call.startsWith('gradedProfileForWindow'))
            .last,
        'gradedProfileForWindow bea allTime',
      );
      expect(
        core.calls
            .where((call) => call.startsWith('listSessionsForWindow'))
            .last,
        'listSessionsForWindow bea allTime',
      );
    });

    testWidgets('a refusal shows in Rust\'s words', (tester) async {
      const refused =
          'the graded profile failed its own check, GradedProfile.clubs: out of '
          'bag order. That is a bug in a builder, not a fact about the golfer.';
      final core = profileCore(refused);
      await pumpApp(tester, core);
      await enterProfile(tester);

      expect(textAt(tester, byKey('profile-problem')), refused);
      expect(byKey('profile-heading'), findsNothing);
    });
  });

  group('a club\'s shots', () {
    ShotRow tagged(
      String swing,
      String? club, {
      String session = today,
      bool untracked = false,
    }) => rowWith(
      shotRow(swing, session: session, untracked: untracked),
      club: () => club,
    );

    /// The row keys on the profile, top to bottom.
    List<String> shotKeys(WidgetTester tester) {
      final rows = find.byType(HistoryRow).evaluate().toList()
        ..sort(
          (a, b) => tester
              .getTopLeft(find.byWidget(a.widget))
              .dy
              .compareTo(tester.getTopLeft(find.byWidget(b.widget)).dy),
        );
      return [
        for (final row in rows) (row.widget.key! as ValueKey<String>).value,
      ];
    }

    testWidgets(
      'lists that club\'s shots in History\'s order, and a row opens the same detail',
      (tester) async {
        final core = profileCore(
          profileOf([clubView('7i'), clubView('pw')]),
          bag: const ['7i', 'pw', '3w'],
        );
        core.sessions['aaron'] = [
          sessionOf(today, [
            tagged('3', '7i'),
            tagged('2', 'pw'),
            tagged('6', '7i', untracked: true),
            tagged('1', '7i'),
            tagged('4', null),
          ]),
          sessionOf(yesterday, [
            tagged('9', '7i', session: yesterday),
            tagged('5', '3w', session: yesterday),
          ]),
        ];
        core.details['$today/3'] = detailFor('3');
        await pumpApp(tester, core);
        await enterProfile(tester);
        await pick(tester, 'pick-club-7i');

        await scrollTo(tester, byKey('profile-shot-list'));
        expect(shotKeys(tester), [
          'shot-$today-3',
          'shot-$today-6',
          'shot-$today-1',
          'shot-$yesterday-9',
        ]);
        expect(rowFor('2'), findsNothing);
        expect(rowFor('4'), findsNothing);
        expect(rowFor('5', session: yesterday), findsNothing);
        expect(
          find.descendant(
            of: rowFor('6'),
            matching: find.text(HistoryRow.drill),
          ),
          findsOneWidget,
        );

        final listed = core.calls
            .where((call) => call.startsWith('listSessionsForWindow'))
            .length;
        await tester.tap(rowFor('3'));
        await tester.pumpAndSettle();
        expect(find.byType(ShotDetailScreen), findsOneWidget);
        expect(find.byKey(ValueKey('card-$today-3')), findsOneWidget);
        expect(textAt(tester, byKey('detail-heading')), '10:00 · 7i');
        expect(
          core.calls
              .where((call) => call.startsWith('listSessionsForWindow'))
              .length,
          listed,
          reason: 'not while the detail is up',
        );

        await tester.pageBack();
        await tester.pumpAndSettle();
        expect(rowFor('3'), findsOneWidget);
        expect(
          core.calls
              .where((call) => call.startsWith('listSessionsForWindow'))
              .length,
          listed + 1,
          reason: 'the list is read again on the way back',
        );

        await pick(tester, 'pick-club-pw');
        await scrollTo(tester, byKey('profile-shot-list'));
        expect(shotKeys(tester), ['shot-$today-2']);

        await pick(tester, 'pick-player');
        expect(byKey('profile-shot-list'), findsNothing);
        expect(find.byType(HistoryRow), findsNothing);

        await pick(tester, 'pick-club-3w');
        expect(byKey('profile-heading'), findsNothing);
        expect(byKey('profile-shot-list'), findsNothing);
        expect(find.byType(HistoryRow), findsNothing);
      },
    );

    testWidgets('a shot outside Profile\'s window is off the club list', (
      tester,
    ) async {
      final core = profileCore(profileOf([clubView('7i')]), bag: const ['7i']);
      core.sessions['aaron'] = [
        sessionOf(today, [tagged('3', '7i')]),
        sessionOf(yesterday, [tagged('9', '7i', session: yesterday)]),
      ];
      core.windowSessions[NamedWindow.thisDay] = [
        sessionOf(today, [tagged('3', '7i')]),
      ];
      core.windowProfiles[NamedWindow.thisDay] = profileOf([
        clubView('7i', shots: 1),
      ], player: playerView(shots: 1));
      await pumpApp(tester, core);
      await enterProfile(tester);
      await pick(tester, 'pick-club-7i');

      await scrollTo(tester, byKey('profile-shot-list'));
      expect(shotKeys(tester), ['shot-$today-3', 'shot-$yesterday-9']);
      expect(
        find.descendant(
          of: find.byType(ClubGradeScreen),
          matching: find.byKey(const ValueKey('profile-window-thisDay')),
        ),
        findsNothing,
      );

      await tester.pageBack();
      await tester.pumpAndSettle();
      await tester.tap(byKey('profile-window-thisDay'));
      await tester.pumpAndSettle();
      await pick(tester, 'pick-club-7i');

      expect(
        core.calls
            .where((call) => call.startsWith('listSessionsForWindow'))
            .last,
        'listSessionsForWindow aaron thisDay',
      );
      expect(
        core.calls
            .where((call) => call.startsWith('gradedProfileForWindow'))
            .last,
        'gradedProfileForWindow aaron thisDay',
      );
      expect(textAt(tester, byKey('profile-shots')), '1 tracked shot photos');
      await scrollTo(tester, byKey('profile-shot-list'));
      expect(shotKeys(tester), ['shot-$today-3']);
      expect(rowFor('9', session: yesterday), findsNothing);
      expect(
        find.descendant(
          of: find.byType(ClubGradeScreen),
          matching: find.byKey(const ValueKey('profile-window-thisDay')),
        ),
        findsNothing,
      );
      expect(
        core.calls.where((call) => call.startsWith('setTimeWindow')),
        isEmpty,
      );
    });
  });

  group('a club\'s tape progress', () {
    const started = DrillClubView(
      club: '7i',
      category: 'mid_iron',
      categoryName: 'Mid irons',
      labelType: 'strikepro_iron',
      canStart: true,
      stage: DrillStage.ladder,
      stageName: 'Ladder',
      line: 'Level 3 of 7: 10 mm',
    );
    const quiet = DrillClubView(
      club: 'pw',
      category: 'wedge',
      categoryName: 'Wedges',
      labelType: 'strikepro_wedge',
      canStart: true,
      line: 'No level yet: the baseline sets it',
    );
    const ungraded = DrillClubView(
      club: '3w',
      category: 'wood',
      categoryName: 'Woods',
      labelType: 'strikepro_wood',
      canStart: true,
      stage: DrillStage.baseline,
      stageName: 'Baseline',
      line: 'No level yet: the baseline sets it',
    );
    const label = LabelShape(
      labelType: 'strikepro_iron',
      aspect: 1.2,
      outline: [
        LabelPoint(x: 0.2, y: 0.1),
        LabelPoint(x: 0.8, y: 0.1),
        LabelPoint(x: 0.5, y: 0.9),
      ],
      cross: LabelPoint(x: 0.5, y: 0.5),
    );
    const progress = ProgressView(
      title: '7i',
      label: label,
      leftSide: 'Toe',
      rightSide: 'Heel',
      dots: [],
      patternNeeds: 'The pattern needs 10 more strikes placed on the label.',
      heatMapNeeds: 'The heat map needs 10 more strikes placed on the label.',
      history: [],
      strikes: [],
      clubs: [],
    );

    testWidgets(
      'a club with a stored strike opens the drill progress, and one with none does not',
      (tester) async {
        final core = profileCore(
          profileOf([clubView('7i'), clubView('pw')]),
          bag: const ['7i', 'pw', '3w'],
        );
        core.drillClubLists['aaron'] = const [started, quiet, ungraded];
        core.drillProgresses['7i'] = progress;
        await pumpApp(tester, core);
        await enterProfile(tester);

        expect(
          core.calls.where((call) => call.startsWith('drillClubs')).last,
          'drillClubs aaron',
        );
        await pick(tester, 'pick-club-7i');
        expect(byKey('drill-progress'), findsOneWidget);
        expect(
          tester.getSize(byKey('drill-progress')).height,
          greaterThanOrEqualTo(touchTarget),
        );
        expect(
          tester.getSize(byKey('drill-progress')).width,
          greaterThanOrEqualTo(touchTarget),
        );

        await tester.tap(byKey('drill-progress'));
        await tester.pumpAndSettle();
        final screen = tester.widget<DrillProgressScreen>(
          find.byType(DrillProgressScreen),
        );
        expect(screen.club, started);
        expect(screen.playerId, 'aaron');
        expect(
          core.calls
              .where((call) => call.startsWith('drillProgressForWindow'))
              .last,
          'drillProgressForWindow aaron 7i allTime',
        );

        await tester.pageBack();
        await tester.pumpAndSettle();
        expect(find.byType(DrillProgressScreen), findsNothing);
        expect(find.byType(ClubGradeScreen), findsOneWidget);
        expect(find.byType(ProfileScreen, skipOffstage: false), findsOneWidget);

        await pick(tester, 'pick-club-pw');
        expect(byKey('drill-progress'), findsNothing);

        await pick(tester, 'pick-player');
        expect(byKey('drill-progress'), findsNothing);

        await pick(tester, 'pick-club-3w');
        expect(byKey('profile-heading'), findsNothing);
        expect(byKey('drill-progress'), findsNothing);
      },
    );
  });

  group('a club\'s powder progress', () {
    const started = PowderClubView(
      club: '7i',
      category: 'mid_iron',
      categoryName: 'Mid irons',
      canStart: true,
      stage: PowderStage.ladder,
      stageName: 'Ladder',
      line: 'Level 3 of 6: 2.0 in',
    );
    const quiet = PowderClubView(
      club: 'pw',
      category: 'wedge',
      categoryName: 'Wedges',
      canStart: true,
      line: 'No level yet: the baseline sets it',
    );
    const ungraded = PowderClubView(
      club: '3w',
      category: 'wood',
      categoryName: 'Woods',
      canStart: true,
      stage: PowderStage.baseline,
      stageName: 'Baseline',
      line: 'No level yet: the baseline sets it',
    );
    const strip = StripView(
      lineAt: 0.25,
      lineLabel: 'Line',
      targetSide: 'Target',
    );
    const progress = PowderProgressView(
      title: '7i',
      strip: strip,
      bars: [],
      history: [],
      clubs: [],
    );

    testWidgets(
      'a club with a stored strike opens the powder progress, and one with none does not',
      (tester) async {
        final core = profileCore(
          profileOf([clubView('7i'), clubView('pw')]),
          bag: const ['7i', 'pw', '3w'],
        );
        core.powderClubLists['aaron'] = const [started, quiet, ungraded];
        core.powderProgresses['7i'] = progress;
        await pumpApp(tester, core);
        await enterProfile(tester);
        await pick(tester, 'pick-club-7i');

        final calls = core.calls;
        final drillAt = calls.lastIndexWhere(
          (call) => call.startsWith('drillClubs'),
        );
        final powderAt = calls.lastIndexWhere(
          (call) => call.startsWith('powderClubs'),
        );
        final profileAt = calls.lastIndexWhere(
          (call) => call.startsWith('gradedProfile'),
        );
        expect(calls[powderAt], 'powderClubs aaron');
        expect(drillAt, lessThan(powderAt));
        expect(powderAt, lessThan(profileAt));
        expect(byKey('powder-progress'), findsOneWidget);
        expect(byKey('drill-progress'), findsNothing);
        expect(
          tester.getSize(byKey('powder-progress')).height,
          greaterThanOrEqualTo(touchTarget),
        );
        expect(
          tester.getSize(byKey('powder-progress')).width,
          greaterThanOrEqualTo(touchTarget),
        );
        expect(
          tester.getTopLeft(byKey('profile-heading')).dy,
          lessThan(tester.getTopLeft(byKey('powder-progress')).dy),
        );

        await tester.tap(byKey('powder-progress'));
        await tester.pumpAndSettle();
        final screen = tester.widget<PowderProgressScreen>(
          find.byType(PowderProgressScreen),
        );
        expect(screen.club, started);
        expect(screen.playerId, 'aaron');
        expect(
          core.calls
              .where((call) => call.startsWith('powderProgressForWindow'))
              .last,
          'powderProgressForWindow aaron 7i allTime',
        );

        await tester.pageBack();
        await tester.pumpAndSettle();
        expect(find.byType(PowderProgressScreen), findsNothing);
        expect(find.byType(ClubGradeScreen), findsOneWidget);
        expect(find.byType(ProfileScreen, skipOffstage: false), findsOneWidget);

        await pick(tester, 'pick-club-pw');
        expect(byKey('powder-progress'), findsNothing);

        await pick(tester, 'pick-player');
        expect(byKey('powder-progress'), findsNothing);

        await pick(tester, 'pick-club-3w');
        expect(byKey('profile-heading'), findsNothing);
        expect(byKey('powder-progress'), findsNothing);
      },
    );
  });

  group('the time window', () {
    const withheld = 'This day has 9 shots; the comparison needs 10.';

    const withheldBlend = NumberCompare(name: 'blend', withheld: withheld);

    const withheldCompare = ProfileCompareView(
      leftWindow: 'This day',
      rightWindow: 'Last week',
      blend: withheldBlend,
      topics: [],
      withheld: withheld,
    );

    bool chipSelected(WidgetTester tester, String key) =>
        tester.widget<ChoiceChip>(byKey(key)).selected;

    testWidgets('a first open is All time', (tester) async {
      final core = profileCore(profileOf([clubView('7i')]));
      await pumpApp(tester, core);
      await enterProfile(tester);

      expect(core.calls, contains('getTimeWindow'));
      expect(chipSelected(tester, 'profile-window-allTime'), isTrue);
      expect(chipSelected(tester, 'profile-window-thisDay'), isFalse);
      expect(chipSelected(tester, 'profile-window-lastWeek'), isFalse);
      expect(chipSelected(tester, 'profile-window-lastMonth'), isFalse);
      expect(
        core.calls.where((call) => call.startsWith('gradedProfileForWindow')),
        ['gradedProfileForWindow aaron allTime'],
      );
      expect(
        core.calls.where((call) => call.startsWith('setTimeWindow')),
        isEmpty,
      );
    });

    testWidgets('a visit pick does not rewrite Settings', (tester) async {
      final core = profileCore(profileOf([clubView('7i')]));
      core.windowProfiles[NamedWindow.lastWeek] = profileOf([
        clubView('7i', shots: 4),
      ], player: playerView(shots: 4));
      await pumpApp(tester, core);
      await enterProfile(tester);

      await tester.tap(byKey('profile-window-lastWeek'));
      await tester.pumpAndSettle();

      expect(chipSelected(tester, 'profile-window-lastWeek'), isTrue);
      expect(chipSelected(tester, 'profile-window-allTime'), isFalse);
      expect(
        core.calls
            .where((call) => call.startsWith('gradedProfileForWindow'))
            .last,
        'gradedProfileForWindow aaron lastWeek',
      );
      expect(
        textAt(tester, byKey('profile-you-shots')),
        '4 tracked shot photos across the bag',
      );
      expect(
        core.calls.where((call) => call.startsWith('setTimeWindow')),
        isEmpty,
      );
      expect(core.storedWindow, NamedWindow.allTime);

      await goTo(tester, 'Settings');
      await tester.scrollUntilVisible(
        byKey('time-window-allTime'),
        100,
        scrollable: find.descendant(
          of: byKey('settings-list'),
          matching: find.byType(Scrollable),
        ),
      );
      await tester.pumpAndSettle();
      expect(
        find.descendant(
          of: byKey('time-window-allTime'),
          matching: find.byIcon(Icons.check),
        ),
        findsOneWidget,
      );
      expect(core.storedWindow, NamedWindow.allTime);
    });

    testWidgets(
      'a comparison withheld below the floor shows Rust\'s sentence',
      (tester) async {
        final core = profileCore(profileOf([clubView('7i')]));
        core.profileCompareAnswer = withheldCompare;
        await pumpApp(tester, core);
        await enterProfile(tester);

        await tester.tap(byKey('profile-compare'));
        await tester.pumpAndSettle();

        expect(core.calls.where((call) => call.startsWith('profileCompare')), [
          'profileCompare aaron thisDay lastWeek',
        ]);
        expect(chipSelected(tester, 'profile-compare-left-thisDay'), isTrue);
        expect(chipSelected(tester, 'profile-compare-right-lastWeek'), isTrue);
        expect(textAt(tester, byKey('profile-compare-withheld')), withheld);
        expect(byKey('profile-compare-blend-left'), findsNothing);
        expect(find.text('0%'), findsNothing);
        expect(
          core.calls.where((call) => call.startsWith('setTimeWindow')),
          isEmpty,
        );
      },
    );
  });
}

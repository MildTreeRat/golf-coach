// What the tab showed is this test's output, read off the console and the file it writes, so it prints
// by design.
// ignore_for_file: avoid_print

import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/main.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/rust/frb_generated.dart';
import 'package:golf_app/src/screens/bag_column.dart';
import 'package:golf_app/src/screens/profile_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:golf_app/src/widgets/topic_tile.dart';
import 'package:integration_test/integration_test.dart';

import '../test/fakes.dart' show goTo;
import 'record_test.dart' show TestPhone, installId;
import 'setup_test.dart' show pumpUntil;

// The six captures' graded profile on the Profile tab, through the real bridge and real Rust. [M38 P26]
//
// The widget tests say what the tab does with each state of a `ProfileView`. This says that the view
// real Rust answers for real stores is what the home draws: the header, that club's card, and the
// grade body the card opens. Six shots of one club, recorded through the
// facade with M33's committed boxes, which P17 held to the app's own reader, so the Record tab's Vision
// is not what this tests. **With six shots of one club most grades are withheld, and that is the right
// answer on them** (P11 finding 11): every topic waits for its 10 judged shots, no blend exists, nothing
// is established, and every spread waits too, while each mean, which clears at 5, is through. Everything
// read off the captures is `provisional: pasted copies` (rule 12), and on the Simulator, not a phone.

const repo = String.fromEnvironment('GOLF_REPO');

/// The six captures with boxes, a minute apart in one session.
const captures = [
  'IMG_2889',
  'IMG_2891',
  'IMG_2892',
  'IMG_2893',
  'IMG_2894',
  '2026-10-07-1',
];

Finder byKey(String key) => find.byKey(ValueKey(key));

Finder inside(String key, Finder matching) =>
    find.descendant(of: byKey(key), matching: matching);

String textAt(WidgetTester tester, Finder finder) => tester
    .widget<Text>(
      find.descendant(of: finder, matching: find.byType(Text), matchRoot: true),
    )
    .data!;

/// The bag column's list: the shelf, the ticks and the cards. `profile-list` is the column above it.
Finder bagScroll() => find.descendant(
  of: find.byType(BagColumn),
  matching: find.byType(Scrollable),
);

/// The opened grade body. The home's bag list is a different scrollable, still mounted underneath.
Finder gradeScroll() => find.descendant(
  of: byKey('profile-grade-list'),
  matching: find.byType(Scrollable),
);

/// Scrolls [scrollable] until [target] is on screen.
Future<void> scrollTo(
  WidgetTester tester,
  Finder target,
  Finder scrollable,
) async {
  await tester.scrollUntilVisible(target, 250, scrollable: scrollable);
  await tester.pumpAndSettle();
}

/// A card that has only just entered the list sits under the nav ball, which takes the tap.
Future<void> liftClear(
  WidgetTester tester,
  Finder target,
  Finder scrollable,
) async {
  final screen = tester.view.physicalSize.height / tester.view.devicePixelRatio;
  final overflow = tester.getRect(target).bottom - (screen - 160);
  if (overflow > 0) {
    await tester.drag(scrollable, Offset(0, -(overflow + 8)));
    await tester.pumpAndSettle();
  }
}

/// Frames until [finder] hits. A scene read answers on the real clock, and mesh
/// writes can outlast the 20 s [pumpUntil] the record tab uses.
Future<void> waitFor(WidgetTester tester, Finder finder) async {
  final deadline = DateTime.now().add(const Duration(seconds: 60));
  while (finder.evaluate().isEmpty) {
    if (DateTime.now().isAfter(deadline)) {
      fail('nothing found by $finder in 60 s');
    }
    await tester.pump(const Duration(milliseconds: 50));
  }
}

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  setUpAll(() async => RustLib.init());

  testWidgets(
    'the six captures\' profile, as real Rust grades it, is what the tab draws',
    (tester) async {
      expect(repo, isNotEmpty, reason: 'run this through app/tool/sim_test.sh');
      final scratch = await Directory.systemTemp.createTemp('m38-profile-');
      addTearDown(() => scratch.delete(recursive: true));
      final root = '${scratch.path}/processed';
      const core = RustCore();

      await core.initState(root: root, installId: installId);
      final golfer = await core.createGolfer(
        root: root,
        name: 'Aaron',
        handedness: Handedness.right,
        now: now(),
      );
      // The pitching wedge is in the bag and never hit, so the home lists it as a card, the name only.
      for (final (club, loft) in [('7i', 34.0), ('pw', 46.0)]) {
        await core.setBagSlot(
          root: root,
          playerId: golfer.playerId,
          club: club,
          loftDeg: loft,
          now: now(),
        );
      }
      final state = await core.getState(root: root);
      await core.setState(
        root: root,
        state: state.copyWith(
          playerId: () => golfer.playerId,
          club: () => '7i',
        ),
      );
      for (final (index, id) in captures.indexed) {
        final copy = File('$repo/spikes/vision-ocr/captures/$id.jpg')
            .copySync('${scratch.path}/$id.jpg');
        final recorded = await core.recordPhoto(
          photo: PhotoIn(
            root: root,
            path: copy.path,
            boxesJson: File('$repo/spikes/vision-ocr/boxes/C0/raw/$id.json')
                .readAsStringSync(),
            capturedAt: '2026-11-05T10:0$index:00-05:00',
            now: now(),
          ),
        );
        expect(recorded.status, isNot(RecordStatus.failed), reason: id);
      }
      final view = await core.gradedProfile(root: root, playerId: 'aaron');
      expect(view.clubs.map((club) => club.club), ['7i']);

      final model = AppModel(core: core, phone: TestPhone(scratch.path));
      // A fresh root is unseen, and P11 would cover the shell with the clip.
      await core.markGettingStartedSeen(root: root);
      await tester.pumpWidget(GolfApp(model: model));
      await pumpUntil(tester, find.text('Aaron · 7i · Fundamentals'));
      await tester.pumpAndSettle();
      await goTo(tester, 'Profile', settle: false);
      await pumpUntil(tester, byKey('profile-you'));
      // The hand is in the scroll once the scene answers. The home builds no live view.
      await waitFor(
        tester,
        find.byKey(const ValueKey(('gear', 'hand')), skipOffstage: false),
      );
      await tester.pumpAndSettle();

      // The home: the title, the scoreboard, then the 7 iron, then the unhit wedge.
      final player = view.player!;
      expect(byKey('pick-club-7i'), findsNothing);
      expect(byKey('pick-club-pw'), findsNothing);
      expect(byKey('pick-player'), findsNothing);
      expect(byKey('profile-heading'), findsNothing);
      expect(byKey('profile-unhit'), findsNothing);
      expect(byKey('profile-preamble'), findsNothing);
      expect(textAt(tester, byKey('profile-title')), "Aaron's profile");
      expect(textAt(tester, byKey('profile-you-shots')), player.shots);
      expect(byKey('profile-you-blend'), findsNothing);
      expect(player.blend, isNull);

      final club = view.clubs.single;
      expect(club.nShots, 6);
      expect(club.blend, isNull);
      await scrollTo(tester, byKey('profile-card-7i'), bagScroll());
      expect(
        find.descendant(
          of: byKey('profile-card-7i'),
          matching: find.text('7i'),
        ),
        findsOneWidget,
      );
      expect(
        find.descendant(
          of: byKey('profile-card-7i'),
          matching: find.text(club.shots),
        ),
        findsNothing,
      );
      expect(byKey('profile-card-7i-blend'), findsNothing);
      expect(
        find.descendant(
          of: find.byKey(
            const ValueKey('profile-card-pw'),
            skipOffstage: false,
          ),
          matching: find.text('pw', skipOffstage: false),
          skipOffstage: false,
        ),
        findsOneWidget,
      );
      expect(
        find.byKey(
          const ValueKey('profile-card-pw-blend'),
          skipOffstage: false,
        ),
        findsNothing,
      );

      // The card opens the grade body: the club id, then the numbers Rust answered.
      await liftClear(tester, byKey('profile-card-7i'), bagScroll());
      await tester.tap(byKey('profile-card-7i'));
      await waitFor(tester, byKey('profile-heading'));
      await waitFor(tester, find.byKey(const ValueKey(('club', 'open-specs'))));
      await tester.pumpAndSettle();
      expect(
        find.descendant(
          of: byKey('profile-grade-list'),
          matching: byKey('profile-heading'),
        ),
        findsOneWidget,
      );
      expect(textAt(tester, byKey('profile-heading')), '7i');
      expect(textAt(tester, byKey('profile-shots')), club.shots);
      expect(byKey('blend-card'), findsNothing);
      expect(find.byKey(const ValueKey(('club', 'open-stats'))), findsNothing);
      final shown = <String>[];
      for (final row in club.numbers) {
        final key = 'number-${row.name}';
        await scrollTo(tester, byKey(key), gradeScroll());
        final center = row.center;
        expect(
          center,
          isNotNull,
          reason: '${row.name}: a mean clears at 5, and there are 6',
        );
        expect(textAt(tester, inside(key, byKey('center'))), center);
        expect(textAt(tester, inside(key, byKey('spread'))), row.spread);
        expect(
          row.withheld,
          isTrue,
          reason: '${row.name}: a spread waits for 10',
        );
        shown.add('${row.name}: $center; ${row.spread}');
      }
      expect(club.topics, isNotEmpty);
      for (final topic in club.topics) {
        final key = 'topic-${topic.name}';
        await scrollTo(tester, byKey(key), gradeScroll());
        expect(topic.grade.percent, isNull, reason: topic.name);
        expect(inside(key, byKey('grade-percent')), findsNothing);
        expect(
          textAt(tester, inside(key, byKey('grade-text'))),
          topic.grade.text,
        );
        shown.add('${topic.name}: ${topic.grade.text}');
      }
      await scrollTo(tester, byKey('nothing-listed'), gradeScroll());
      expect(club.nothingListed, isNotNull);
      expect(textAt(tester, byKey('nothing-listed')), club.nothingListed);

      // The header opens the player: the grade sentence first, then the same six, and no numbers.
      await tester.pageBack();
      await tester.pumpAndSettle();
      await tester.tap(byKey('profile-you'));
      await waitFor(tester, byKey('profile-heading'));
      await tester.pumpAndSettle();
      expect(textAt(tester, byKey('profile-preamble')), view.preamble);
      expect(
        tester.getTopLeft(byKey('profile-preamble')).dy,
        lessThan(tester.getTopLeft(byKey('profile-heading')).dy),
      );
      expect(textAt(tester, byKey('profile-heading')), ProfileScreen.player);
      expect(textAt(tester, byKey('profile-shots')), player.shots);
      expect(textAt(tester, byKey('profile-basis')), player.basis);
      expect(find.byType(TopicTile), findsWidgets);
      expect(byKey('number-carry_distance_yds'), findsNothing);
      expect(byKey('blend-card'), findsNothing);

      final report = StringBuffer()
        ..writeln('# M38 P26: the six captures on the Profile tab')
        ..writeln()
        ..writeln(
          'provisional: pasted copies. Recorded through M33\'s committed C0 '
          'boxes on the iOS Simulator, not read by a phone.',
        )
        ..writeln()
        ..writeln('- captures: ${captures.join(', ')}')
        ..writeln('- clubs: ${view.clubs.map((each) => each.club).join(', ')}')
        ..writeln('- 7i: ${club.shots}; blend ${club.blend?.mean ?? 'none'}')
        ..writeln('- player: ${player.shots}')
        ..writeln('- not in the profile: pw')
        ..writeln('- nothing listed: ${club.nothingListed}');
      for (final line in shown) {
        report.writeln('- $line');
      }
      final out = Directory('$repo/target/m38')..createSync(recursive: true);
      File('${out.path}/profile.txt').writeAsStringSync('$report');
      print(report);
    },
  );
}

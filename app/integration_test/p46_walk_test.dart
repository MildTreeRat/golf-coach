// What the walk saw is this test's output, read off the console and the files it writes.
// ignore_for_file: avoid_print

import 'dart:io';
import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/main.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/phone/phone.dart';
import 'package:golf_app/src/rust/frb_generated.dart';
import 'package:golf_app/src/screens/bag_column.dart';
import 'package:golf_app/src/screens/bag_screen.dart';
import 'package:golf_app/src/screens/club_screen.dart';
import 'package:golf_app/src/screens/gear_pick_screen.dart';
import 'package:golf_app/src/screens/profile_screen.dart';
import 'package:golf_app/src/screens/scan_screen.dart';
import 'package:golf_app/src/screens/setup_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:golf_app/src/ui/shell.dart';
import 'package:golf_app/src/widgets/gear_view.dart';
import 'package:integration_test/integration_test.dart';

import '../test/fakes.dart' show goTo;
import 'bag_screen_test.dart'
    show
        controllerOf,
        firstPicture,
        opened,
        pumpUntil,
        screenshot,
        settled,
        wait;
import 'gear_pick_test.dart' show pumpGone;
import 'test_host.dart';

// Aaron's named gear on the Simulator (M45 P46). The irons are the Takomo 201 MKII set without a
// 6 iron, and the 7 iron that left the bag is the seeded T250. The driver is the TaylorMade R9 460
// at 10.5°, already a finding. No physical bag and no ball were ever named, so this walk chooses
// neither, and it asks the lab for nothing.
//
// Run by `app/tool/p46_walk.sh` with `P46_STAGE=before`, from a data root nobody made.

const _stage = String.fromEnvironment('P46_STAGE');

const name = 'Aaron';
const playerId = 'aaron';
const setId = 'club-set-takomo-201-mkii-2026';
const retiredId = 'club-set-titleist-t250-2025';
const irons = ['4i', '5i', '7i', '8i', '9i', 'pw'];

const reportOut = 'target/m45/p46-walk.txt';

Finder byKey<T extends Object>(T key) => find.byKey(ValueKey<T>(key));

String textIn(WidgetTester tester, Finder finder) => tester
    .widget<Text>(
      find.descendant(of: finder, matching: find.byType(Text), matchRoot: true),
    )
    .data!;

bool _ticked(WidgetTester tester, String club) {
  final widget = tester.widget(byKey(('gear-club', club)));
  if (widget is CheckboxListTile) {
    return widget.value == true;
  }
  return false;
}

Future<void> _search(WidgetTester tester, String query, Finder waitFor) async {
  await tester.tap(byKey(('gear', 'find')));
  await opened(tester, GearPickScreen);
  await tester.tap(find.text('Clubs'));
  await tester.pumpAndSettle();
  await tester.enterText(byKey(('gear-search',)), query);
  await tester.testTextInput.receiveAction(TextInputAction.search);
  await pumpUntil(tester, waitFor);
}

Future<void> _tick(WidgetTester tester, String club) async {
  final box = byKey(('gear-club', club));
  await tester.ensureVisible(box);
  await tester.pumpAndSettle();
  if (!_ticked(tester, club)) {
    await tester.tap(box);
    await tester.pumpAndSettle();
  }
}

/// The bag column's list. The shell keeps every tab's list mounted, so a scroll
/// that does not name this one lands on another page.
Finder _bagList() => find
    .descendant(of: find.byType(BagColumn), matching: find.byType(Scrollable))
    .first;

/// Profile's bag, once a pick has left it.
///
/// The column is already in the tree while the picker is sliding off. The 3D
/// bag is not on the home: reaching the list's current end appends the section
/// below that end, and the next scroll onto it mounts the view. A return visit
/// is still scrolled to the bag, so the 7-iron line is waited on off screen.
/// This walk has no tracked shot, so there is no scoreboard to wait for.
Future<void> _profileBag(WidgetTester tester) async {
  final until = DateTime.now().add(const Duration(seconds: 60));
  while (find.byType(GearPickScreen).evaluate().isNotEmpty ||
      find.byType(GearFindingScreen).evaluate().isNotEmpty) {
    if (DateTime.now().isAfter(until)) {
      fail('the gear picker still covers Profile');
    }
    await tester.pump(const Duration(milliseconds: 50));
  }
  await pumpUntil(tester, find.byType(BagColumn));
  // This walk records no shot, so Rust sends no player and the scoreboard is
  // absent. The 7-iron line is the loaded home, including one built off screen
  // when a return visit is still scrolled to the bag.
  await pumpUntil(
    tester,
    find.byKey(const ValueKey('profile-card-7i'), skipOffstage: false),
  );
  final list = _bagList();
  final position = tester.state<ScrollableState>(list).position;
  // The end appends the section just below it. A drag from the list's centre
  // would land on the platform view once that section is on screen, and the
  // view keeps frames scheduled, so this moves the position and pumps.
  position.jumpTo(position.maxScrollExtent);
  await tester.pump();
  await tester.scrollUntilVisible(
    find.byKey(const ValueKey('bag-fan')),
    200,
    scrollable: list,
  );
  await pumpUntil(
    tester,
    find.descendant(
      of: find.byType(BagColumn),
      matching: find.byType(GearView),
    ),
  );
  expect(find.text('Your bag'), findsNothing);
  expect(find.byType(BagScreen), findsNothing);
}

/// Taps [row] at a point inside the bag list.
///
/// [scrollUntilVisible] stops when the first pixel is hittable, which on this
/// list is the bottom edge, under the shell's ball. The row's centre is then
/// below the list. Drag it up until the centre sits in the list, clear of the
/// ball, and tap that.
Future<void> _tapInList(WidgetTester tester, Finder row) async {
  final list = tester.getRect(_bagList());
  final screen = tester.view.physicalSize.height / tester.view.devicePixelRatio;
  final high = min(list.bottom - 24, screen - 180);
  final low = min(list.top + 24, high);
  var rect = tester.getRect(row);
  if (rect.center.dy < low || rect.center.dy > high) {
    final target = (low + high) / 2;
    await tester.drag(_bagList(), Offset(0, -(rect.center.dy - target)));
    await tester.pumpAndSettle();
    rect = tester.getRect(row);
  }
  final y = rect.center.dy.clamp(low, high).toDouble();
  await tester.tapAt(Offset(rect.center.dx, y));
}

/// Put the ticked clubs in the bag. A same-club question, when one is asked, is answered [yes].
///
/// A pick that started on setup comes back to [BagScreen]. [onProfile] is a pick
/// from Profile's search, which comes back to Profile's bag.
Future<void> _putInBag(
  WidgetTester tester, {
  required bool yes,
  bool onProfile = false,
}) async {
  await tester.tap(byKey(('gear-choose',)));
  final deadline = DateTime.now().add(const Duration(seconds: 30));
  while (DateTime.now().isBefore(deadline)) {
    await tester.pump(const Duration(milliseconds: 50));
    if (find.byType(AlertDialog).evaluate().isNotEmpty) {
      await tester.tap(
        find.text(yes ? 'Yes, the same club' : 'No, a different club'),
      );
      break;
    }
    final pickerGone = find.byType(GearPickScreen).evaluate().isEmpty;
    if (onProfile) {
      if (pickerGone && find.byType(GearFindingScreen).evaluate().isEmpty) {
        break;
      }
    } else if (pickerGone && find.byType(BagScreen).evaluate().isNotEmpty) {
      break;
    }
  }
  if (onProfile) {
    await _profileBag(tester);
    return;
  }
  await opened(tester, BagScreen);
  await pumpGone(tester, find.byType(GearPickScreen));
}

void main() {
  final binding = IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  setUpAll(() async => RustLib.init());

  Future<String> appRoot() async =>
      '${await const ChannelPhone().documentsDir()}/processed';

  testWidgets('the run names its stage', (tester) async {
    expect(['before', 'after'], contains(_stage));
    expect(repo, isNotEmpty);
  });

  if (_stage == 'before') {
    testWidgets('the named irons, the retired 7 iron, and a request for the R9', (
      tester,
    ) async {
      final report = StringBuffer()
        ..writeln('# M45 P46: Aaron\'s gear on the $hostName')
        ..writeln();
      final root = await appRoot();
      expect(Directory(root).existsSync(), isFalse);

      const core = RustCore();
      final database = await core.gearDatabase(root: root);
      expect(database.pushed, isFalse);
      report.writeln('- database: ${database.summary}');
      final model = AppModel(
        core: core,
        phone: const ChannelPhone(),
        random: Random(46),
      );
      // A fresh root is unseen, and P11 would cover setup with the clip.
      await core.markGettingStartedSeen(root: root);
      await tester.pumpWidget(GolfApp(model: model));
      await pumpUntil(tester, find.byType(SetupScreen));
      await tester.enterText(find.byType(TextField), name);
      await tester.tap(find.text('Continue'));
      await pumpUntil(tester, find.byType(BagScreen));
      expect(model.golfer!.playerId, playerId);

      // The 7 iron that left the bag, linked to the seeded T250, goes in first.
      await _search(tester, 't250', byKey(('gear-hit', retiredId)));
      await tester.tap(byKey(('gear-hit', retiredId)));
      await opened(tester, GearFindingScreen);
      await pumpUntil(tester, byKey(('gear-club', '7i')));
      await _tick(tester, '7i');
      await _putInBag(tester, yes: false);

      // The irons carried now: 4, 5, 7, 8, 9 and the pitching wedge. No 6 iron.
      await _search(tester, '201 mkii', byKey(('gear-hit', setId)));
      await tester.tap(byKey(('gear-hit', setId)));
      await opened(tester, GearFindingScreen);
      await pumpUntil(tester, byKey(('gear-club', '4i')));
      for (final club in irons) {
        if (club == '7i') continue;
        await _tick(tester, club);
      }
      await tester.ensureVisible(byKey(('gear-club', '6i')));
      expect(_ticked(tester, '6i'), isFalse, reason: 'the bag has no 6 iron');
      expect(_ticked(tester, '7i'), isTrue);
      await _putInBag(tester, yes: false);

      expect(model.bag.map((slot) => slot.club).toList(), irons);
      final scene = await core.bagScene(root: root, playerId: playerId);
      expect(scene.clubs.map((club) => club.club), irons);
      expect(scene.shelfClubs.map((club) => club.club), ['7i']);
      final current = scene.clubs.singleWhere((club) => club.club == '7i');
      final retired = scene.shelfClubs.single;
      report.writeln('- in the bag: ${current.title}');
      report.writeln('- on the shelf: ${retired.title}');
      expect(current.title, contains('201 MKII'));
      expect(retired.title, contains('T250'));
      expect(scene.ball.from, isNull, reason: 'no ball was named');
      expect(scene.bag.title, 'No bag chosen');
      report.writeln('- bag: ${scene.bag.title}');
      report.writeln('- ball row: ${scene.ball.title}');

      final bagView = find.byType(GearView).first;
      await pumpUntil(tester, bagView);
      final controller = await controllerOf(tester, bagView);
      await settled(tester, controller);
      await screenshot(tester, binding, 'p46_bag');
      final home = controller.camera;

      final rect = tester.getRect(bagView);
      final finger = await tester.startGesture(rect.center);
      await finger.moveBy(const Offset(40, 0));
      await finger.moveBy(const Offset(80, 0));
      await finger.up();
      await wait(tester, const Duration(milliseconds: 500));
      var cameras = await controller.report();
      expect(cameras.camera.yawDeg, isNot(closeTo(home.yawDeg, 0.5)));
      report.writeln(
        '- turn: yaw ${home.yawDeg.toStringAsFixed(1)} to ${cameras.camera.yawDeg.toStringAsFixed(1)}',
      );
      await screenshot(tester, binding, 'p46_turned');

      final left = await tester.startGesture(rect.center.translate(-70, 0));
      final right = await tester.startGesture(
        rect.center.translate(70, 0),
        pointer: 2,
      );
      await right.moveBy(const Offset(20, 0));
      for (var i = 0; i < 4; i++) {
        await left.moveBy(const Offset(-15, 0));
        await right.moveBy(const Offset(15, 0));
      }
      await left.up();
      await right.up();
      await wait(tester, const Duration(milliseconds: 500));
      cameras = await controller.report();
      expect(cameras.camera.zoom, greaterThan(home.zoom));
      report.writeln(
        '- zoom: ${home.zoom.toStringAsFixed(2)} to ${cameras.camera.zoom.toStringAsFixed(2)}',
      );
      await screenshot(tester, binding, 'p46_zoomed');

      await tester.tap(find.byKey(const ValueKey('bag-fan')));
      await tester.pumpAndSettle();
      await screenshot(tester, binding, 'p46_fanned');
      report.writeln('- fanned out');

      await tester.scrollUntilVisible(byKey(('in-bag', '7i')), 300);
      await tester.tap(byKey(('in-bag', '7i')));
      await opened(tester, ClubScreen);
      await firstPicture(tester, binding, 'p46_club', find.byType(GearView));
      expect(find.byKey(const ValueKey(('club', 'open-stats'))), findsNothing);
      expect(find.byKey(const ValueKey(('club', 'face-toggle'))), findsNothing);
      report.writeln('- 7 iron: no numbers drawer and no face toggle');

      await tester.tap(byKey(('club', 'open-specs')));
      await tester.pumpAndSettle();
      final specRows = find.byWidgetPredicate((widget) {
        final key = widget.key;
        return key is ValueKey<(String, String)> && key.value.$1 == 'spec';
      }, skipOffstage: false);
      final shown = <String>[];
      for (final element in specRows.evaluate()) {
        final key = element.widget.key! as ValueKey<(String, String)>;
        final row = find.byWidget(element.widget);
        final display = tester.widget<Text>(
          find.descendant(
            of: row,
            matching: find.byKey(const ValueKey('display')),
          ),
        );
        final source = tester.widget<Text>(
          find.descendant(
            of: row,
            matching: find.byKey(const ValueKey('source')),
          ),
        );
        expect(display.data!.trim(), isNotEmpty, reason: key.value.$2);
        expect(source.data!.trim(), isNotEmpty, reason: key.value.$2);
        shown.add('${key.value.$2}=${display.data}');
      }
      expect(shown, isNotEmpty);
      report.writeln('- left drawer: ${shown.join('; ')}');
      await screenshot(tester, binding, 'p46_specs');

      final prompt = byKey(('club-specs', 'scan'));
      await tester.scrollUntilVisible(
        prompt,
        200,
        scrollable: find
            .descendant(
              of: byKey(('club', 'specs-drawer')),
              matching: find.byType(Scrollable),
            )
            .first,
      );
      await tester.ensureVisible(prompt);
      await tester.tap(prompt);
      await opened(tester, ScanScreen);
      await pumpUntil(tester, byKey(('scan', 'support')));
      final support = textIn(tester, byKey(('scan', 'support')));
      final capture = tester.widget<FilledButton>(byKey(('scan', 'capture')));
      expect(capture.onPressed, isNull);
      report.writeln('- scan: "$support"');
      await screenshot(tester, binding, 'p46_scan');
      await tester.pageBack();
      await opened(tester, ClubScreen);
      await tester.pageBack();
      await opened(tester, BagScreen);

      // The shelf's 7 iron, and only its own numbers, which do not exist on a fresh root.
      final shelf = find.byWidgetPredicate((widget) {
        final key = widget.key;
        return key is ValueKey<(String, String, String?)> &&
            key.value.$1 == 'shelf' &&
            key.value.$2 == '7i';
      });
      await tester.scrollUntilVisible(shelf, 300);
      await tester.tap(shelf);
      await opened(tester, ClubScreen);
      expect(find.textContaining('T250'), findsWidgets);
      expect(find.byKey(const ValueKey(('club', 'open-stats'))), findsNothing);
      await tester.tap(byKey(('club', 'open-specs')));
      await tester.pumpAndSettle();
      expect(find.textContaining('30.5'), findsWidgets);
      await screenshot(tester, binding, 'p46_shelf');
      report.writeln('- shelf 7 iron opened, loft 30.5, no numbers drawer');
      // The open drawer covers the back button. Tap the scrim at the right edge.
      final size = tester.view.physicalSize / tester.view.devicePixelRatio;
      await tester.tapAt(Offset(size.width - 8, size.height / 2));
      await tester.pumpAndSettle();
      await tester.pageBack();
      await opened(tester, BagScreen);

      // Left-handed, long enough to see which side the club view shows, then back to right.
      await tester.scrollUntilVisible(byKey(('gear', 'hand')), -500);
      await tester.tap(
        find.descendant(
          of: byKey(('gear', 'hand')),
          matching: find.text('Left'),
        ),
      );
      await pumpUntil(tester, find.text('Clubs drawn left-handed'));
      await tester.scrollUntilVisible(byKey(('in-bag', '7i')), 300);
      await tester.tap(byKey(('in-bag', '7i')));
      await opened(tester, ClubScreen);
      await firstPicture(tester, binding, 'p46_left', find.byType(GearView));
      report.writeln('- left-handed 7 iron, from the club view\'s home camera');
      await tester.pageBack();
      await opened(tester, BagScreen);
      await tester.scrollUntilVisible(byKey(('gear', 'hand')), -500);
      await tester.tap(
        find.descendant(
          of: byKey(('gear', 'hand')),
          matching: find.text('Right'),
        ),
      );
      await pumpUntil(tester, find.text('Clubs drawn right-handed'));

      // Setup's picks returned to this screen. The driver is chosen from Profile.
      await tester.tap(find.text('Done'));
      await pumpUntil(tester, find.byType(Shell));
      await goTo(tester, 'Profile', settle: false);
      await _profileBag(tester);

      // The driver is already a finding, year 2009, with the 10.5° as a variant.
      const driverId = 'club-set-taylormade-r9-460-2009';
      await _search(tester, 'r9 460', byKey(('gear-hit', driverId)));
      await tester.tap(byKey(('gear-hit', driverId)));
      await opened(tester, GearFindingScreen);
      // The set is sold only in lofts, so nothing is ticked until one is chosen, and the
      // driver is not in the bag yet.
      final loft = find.byKey(
        const ValueKey<(String, String?)>(('gear-variant', '10-5')),
      );
      await tester.scrollUntilVisible(
        loft,
        200,
        scrollable: find.descendant(
          of: byKey(('gear-finding-list',)),
          matching: find.byType(Scrollable),
        ),
      );
      await tester.tap(loft);
      await tester.pumpAndSettle();
      await _tick(tester, 'driver');
      await _putInBag(tester, yes: false, onProfile: true);
      expect(model.bag.map((slot) => slot.club), contains('driver'));
      // Profile has no in-bag row. The card is how a carried club opens.
      // _profileBag left the list at its end, under the platform view. Back to
      // the top, then the same scroll down to the card the walk already used.
      final list = _bagList();
      tester.state<ScrollableState>(list).position.jumpTo(0);
      await tester.pump();
      final driverRow = byKey('profile-card-driver');
      await tester.scrollUntilVisible(driverRow, 200, scrollable: list);
      await tester.pumpAndSettle();
      await _tapInList(tester, driverRow);
      await opened(tester, ClubGradeScreen);
      // The line is the club id. The model and the loft stay on the opened club.
      expect(find.textContaining('R9 460'), findsWidgets);
      expect(find.textContaining('10.5'), findsWidgets);
      final driverView = find.descendant(
        of: find.byType(ClubGradeScreen),
        matching: find.byType(GearView),
      );
      await pumpUntil(tester, driverView);
      await firstPicture(tester, binding, 'p46_driver', driverView);
      await tester.tap(byKey(('club', 'open-specs')));
      await tester.pumpAndSettle();
      expect(find.text('10.5°'), findsWidgets);
      expect(find.text('45.75 in'), findsWidgets);
      await screenshot(tester, binding, 'p46_driver_specs');
      report.writeln(
        '- driver: TaylorMade R9 460 (2009), 10.5°, in the bag, chosen from Profile',
      );

      File('$repo/$reportOut').writeAsStringSync('$report');
      printReport(report);
    });
  }
}

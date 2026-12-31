// What the flow chose, stored and exported is this test's output, read off the console and the
// files it writes, so it prints by design.
// ignore_for_file: avoid_print

import 'dart:convert';
import 'dart:io';
import 'dart:math';
import 'dart:typed_data';
import 'dart:ui' as ui;

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/main.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/phone/phone.dart';
import 'package:golf_app/src/rust/frb_generated.dart';
import 'package:golf_app/src/screens/bag_column.dart';
import 'package:golf_app/src/screens/ball_screen.dart';
import 'package:golf_app/src/screens/bag_screen.dart';
import 'package:golf_app/src/screens/club_screen.dart';
import 'package:golf_app/src/screens/gear_pick_screen.dart';
import 'package:golf_app/src/screens/profile_screen.dart';
import 'package:golf_app/src/screens/record_screen.dart';
import 'package:golf_app/src/screens/review_screen.dart';
import 'package:golf_app/src/screens/scan_fit_screen.dart';
import 'package:golf_app/src/screens/scan_screen.dart';
import 'package:golf_app/src/screens/setup_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:golf_app/src/ui/shell.dart';
import 'package:golf_app/src/widgets/change_sheet.dart';
import 'package:golf_app/src/widgets/gear_view.dart';
import 'package:golf_app/src/widgets/suggestion_sheet.dart';
import 'package:golf_app/src/widgets/tape_card.dart';
import 'package:integration_test/integration_test.dart';

import '../test/fakes.dart' show goTo;
import 'bag_screen_test.dart'
    show
        controllerOf,
        opened,
        pointOn,
        pumpUntil,
        screenshot,
        settled,
        shown,
        wait;
import 'ball_screen_test.dart' show ballShown;
import 'club_screen_test.dart' show colourIn, faceImage, green;
import 'drill_flow_test.dart'
    show
        drawn,
        idle,
        ironHeightMm,
        ironWidthMm,
        photoName,
        shownOutcome,
        storedStrikes,
        waitFor;
import 'export_test.dart' show zipEntries;
import 'gear_pick_test.dart' show greyPhoto, pumpGone;
import 'record_test.dart' show storedShots;
import 'scan_fit_test.dart' show headIn, keyed;
import 'scan_test.dart' show fixture;
import 'setup_test.dart' show clubRow;
import 'test_host.dart';

// The whole gear flow on the Simulator, through the widgets, real Rust, real RealityKit and the
// app's own data root, in two launches with the lab between them (the M45 plan's P38). [M45 P38]
//
// Run twice by `app/tool/gear_flow.sh`, never alone, as `gear_push_test.dart` is:
//   - `GEAR_FLOW_STAGE=before`, the first launch, from a data root nobody made: setup, and in its
//     bag step a set, a bag and a ball picked from the database built into the app (a yes joining
//     the typed 7 iron to the set's); the six captures and their six PNG copies hit with the 7 iron,
//     read by the Simulator's Vision, so a spread is shown (ten shots), then photos of P13's iron
//     label struck with it on the Drills page until ten marks are placed, both **after**
//     the ball and the set were chosen, so the club's stint and the ball's window hold them (C8,
//     P34's finding 8); the bag opened from Settings, which is Profile's, and fanned out by a real
//     tap, the 7 iron opened from the scene by another, its specs drawer and its grade body, no
//     stats drawer, the Actual / Impact toggle on its real face map (P33's finding 9), a fixture
//     scan imported, fitted and drawn and the drawn head put back, the ball's view and its right
//     drawer, a request to the lab for a ball the database
//     lacks, with its photo, and Settings' Export, copied to `target/m45/gear-flow.zip`. The app
//     is left installed (`--no-uninstall`);
//   - the script then imports the zip at the lab into scratch directories, answers the request
//     with a finding added to a scratch copy of `gear/`, bundles that copy one revision up, and
//     pushes it with `golf-lab gear-push --simulator`;
//   - `GEAR_FLOW_STAGE=after`, the relaunch: the pushed database is read, the request shows what
//     answered it, and the golfer opens the answer from the request and plays that ball.
//
// **Every time is the clock's**, never a fixed one as the drill and record tests hand over, because
// a strike or a shot belongs to the club whose entry its time falls in, and the entries here are
// made by the flow itself, today. **It reads and writes the app's own data root**, `<Documents>/
// processed`, as `gear_push_test.dart` does and for its reason (the push lands nowhere else), and
// the script refuses a Simulator whose app holds one already. The photos are pasted copies and
// synthetic labels (`whole_flow_test.dart`, `drill_flow_test.dart`), so this says the gear chain
// composes and nothing of a reader's error.

const _stage = String.fromEnvironment('GEAR_FLOW_STAGE');

/// The registry's two prompts this flow is asked. The monitor's is From library.
/// The tape's is one photo from [GearFlowPhone.takePhoto].
const _monitorPrompt = 'Fill the frame with the tiles';
const _tapePrompt =
    'Fill the frame with the club head. Keep the hosel in view, shaft up.';

/// What the request asks for, in the golfer's words, and the finding the lab answers it with: the
/// committed Pro V1's sources under a model name no maker sells (the script's), so no real bundle
/// can hold it.
const _askMake = 'Titleist';
const _askModel = String.fromEnvironment('GEAR_FLOW_MODEL');
const _askYear = 2025;
const _answerId = String.fromEnvironment('GEAR_FLOW_FINDING');
const _revision = int.fromEnvironment('GEAR_FLOW_REVISION', defaultValue: -1);

const name = 'Aaron';
const playerId = 'aaron';
const club = '7i';

/// What the script renders and reads, below the repo.
const sceneDir = 'target/m45/gear-flow/tape-scene';
const capturesDir = 'target/m45/gear-flow/captures';
const zipOut = 'target/m45/gear-flow.zip';
const handoffOut = 'target/m45/gear-flow.json';
const reportOut = 'target/m45/gear-flow.txt';

/// The committed findings the golfer picks.
const setId = 'club-set-titleist-t150-2023';
const bagId = 'bag-ping-hoofer-14';
const ballId = 'ball-titleist-pro-v1-2025';

/// The real channel and the app's own data root, with every native picker and the share stood in
/// for, since none can be driven from a test: the launch-monitor camera's From library hands over
/// the captures, the tape's camera P13's photos in turn, the photo picker one grey PNG, the
/// document picker the fixture scan, and the share copies the zip out for the script. **Swift's
/// decode is the real channel's.** Record has no library button, so the shutter is how the
/// captures come in.
class GearFlowPhone extends ChannelPhone {
  GearFlowPhone(this.scratch);

  /// Under the container's own `tmp/`, where Swift lays out what it hands over.
  final String scratch;

  /// The files the next [pickPhotos] copies, and the tape camera's photos, in order.
  final List<String> library = [];
  final List<String> camera = [];

  /// The photo the next [pickPhoto] copies.
  String? photo;

  final List<String> shared = [];
  var _copies = 0;
  DateTime? _last;

  /// The clock, a second past the last time handed over at least, so no two photos share one.
  String stamp() {
    final now = DateTime.now();
    final last = _last;
    final at =
        last != null && !now.isAfter(last.add(const Duration(seconds: 1)))
        ? last.add(const Duration(seconds: 1))
        : now;
    _last = at;
    return rfc3339(at);
  }

  Photo _copy(String path, String named, ReadSource source, String at) {
    final dir = Directory('$scratch/picks/${_copies++}')
      ..createSync(recursive: true);
    final copy = File(path).copySync('${dir.path}/$named');
    return Photo(path: copy.path, capturedAt: at, source: source);
  }

  /// The shutter is the way in. A false answer hides it, and From library is the camera's.
  @override
  Future<bool> cameraAvailable() async => true;

  /// The launch monitor's From library, or one tape photo. Improve's shutter asks
  /// [capture] for both. [takePhoto] stays the tape camera.
  @override
  Future<CameraAnswer> capture({
    required String prompt,
    String? tutorialId,
    String? tutorialLabel,
  }) async {
    if (prompt == _monitorPrompt) {
      return CameraLibrary(await pickPhotos());
    }
    if (prompt == _tapePrompt) {
      final photo = await takePhoto(overlay: CameraOverlay.tape);
      return photo == null ? const CameraCancel() : CameraPhoto(photo);
    }
    throw StateError('this flow is not asked "$prompt"');
  }

  /// One time for the whole batch, so the captures land in one session (`whole_flow_test.dart`'s C8).
  @override
  Future<PhotoPick> pickPhotos() async {
    final at = stamp();
    final picks = [...library];
    library.clear();
    return PhotoPick(
      photos: [
        for (final path in picks)
          _copy(path, path.split('/').last, ReadSource.library_, at),
      ],
      skipped: const [],
    );
  }

  @override
  Future<Photo?> takePhoto({
    CameraOverlay overlay = CameraOverlay.screen,
  }) async {
    expect(overlay, CameraOverlay.tape, reason: 'only the drill takes one');
    final path = camera.removeAt(0);
    return _copy(path, 'IMG_TAPE_$_copies.png', ReadSource.camera, stamp());
  }

  @override
  Future<PhotoPick> pickPhoto() async => PhotoPick(
    photos: [_copy(photo!, 'IMG_3801.png', ReadSource.library_, stamp())],
    skipped: const [],
  );

  @override
  Future<String?> pickScan() async => fixture;

  @override
  Future<bool> share(String path) async {
    shared.add(path);
    File(path).copySync('$repo/$zipOut');
    return true;
  }
}

/// A key's finder by the key's own static type, since a `ValueKey` compares its type too: a record
/// key built as `ValueKey<Object>` finds nothing (the plan's P32 finding 3).
Finder byKey<T extends Object>(T key) => find.byKey(ValueKey<T>(key));

/// The shutter can take another photo. False while the captures are being read.
bool shutterIdle(WidgetTester tester) =>
    tester.widget<ButtonStyleButton>(byKey('shutter')).onPressed != null;

/// Profile's list. The shell keeps every tab mounted, so a scroll that does not
/// name this one lands on another page.
Finder profileList() => find
    .descendant(of: find.byType(BagColumn), matching: find.byType(Scrollable))
    .first;

/// Profile's bag, which Settings' row selects. [BagScreen] is setup's, and a direct pump's.
///
/// A pop leaves the screen it leaves until the slide is over, and that screen's view would pass for
/// the bag's. Wait until those routes are gone. The 3D bag is not on the home: reaching the list's
/// current end appends the section below that end, and the next scroll onto it mounts the view.
Future<void> profileBag(WidgetTester tester) async {
  final until = DateTime.now().add(const Duration(seconds: 60));
  while (find.byType(BallScreen).evaluate().isNotEmpty ||
      find.byType(ClubGradeScreen).evaluate().isNotEmpty ||
      find.byType(GearPickScreen).evaluate().isNotEmpty ||
      find.byType(ScanScreen).evaluate().isNotEmpty ||
      find.byType(ScanFitScreen).evaluate().isNotEmpty) {
    if (DateTime.now().isAfter(until)) {
      fail('a route still covers Profile');
    }
    await tester.pump(const Duration(milliseconds: 50));
  }
  await pumpUntil(tester, find.byType(BagColumn));
  // The scoreboard stays at the top. A return visit is still scrolled to the
  // bag, so the block is built and off screen.
  await pumpUntil(
    tester,
    find.byKey(const ValueKey('profile-you'), skipOffstage: false),
  );
  final list = profileList();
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

String textIn(WidgetTester tester, Finder finder) => tester
    .widget<Text>(
      find.descendant(of: finder, matching: find.byType(Text), matchRoot: true),
    )
    .data!;

/// Each line of the subtitle under a list tile, as it shows.
String subtitleOf(WidgetTester tester, Finder tile) =>
    (tester.widget<ListTile>(tile).subtitle! as Text).data!;

/// The bag screen's search, then [tab]'s results for [query], once they are listed.
Future<void> searchFor(
  WidgetTester tester,
  String tab,
  String query,
  Finder waitFor,
) async {
  await tester.tap(byKey(('gear', 'find')));
  await opened(tester, GearPickScreen);
  await tester.tap(find.text(tab));
  await tester.pumpAndSettle();
  await tester.enterText(byKey(('gear-search',)), query);
  await tester.testTextInput.receiveAction(TextInputAction.search);
  await pumpUntil(tester, waitFor);
}

/// The picker's list, which `scrollUntilVisible` has to name: the search field is a `Scrollable`
/// too (P32's finding 9).
Finder pickList() => find.descendant(
  of: byKey(('gear-list',)),
  matching: find.byType(Scrollable),
);

/// One variant of the finding open, then its button, and back on the bag screen.
Future<void> chooseVariant(
  WidgetTester tester,
  String variant,
  String button,
) async {
  await tester.tap(
    find.byKey(ValueKey<(String, String?)>(('gear-variant', variant))),
  );
  await tester.pumpAndSettle();
  await tester.tap(find.text(button));
  await opened(tester, BagScreen);
  await pumpGone(tester, find.byType(GearPickScreen));
}

/// `scan_fit_test.dart`'s `openScans`, with the prompt brought on screen before its tap. The set's
/// finding makes the drawer long, and reopened at its top the prompt at its foot lies in the list's
/// cache extent, below the screen, where `scrollUntilVisible` already finds it (the plan's P37
/// finding 6). A typed club's drawer is short enough that the original never meets this.
Future<void> openScansOnScreen(WidgetTester tester) async {
  await tester.tap(keyed('club', 'open-specs'));
  await tester.pumpAndSettle();
  final prompt = keyed('club-specs', 'scan');
  await tester.scrollUntilVisible(
    prompt,
    200,
    scrollable: find
        .descendant(
          of: keyed('club', 'specs-drawer'),
          matching: find.byType(Scrollable),
        )
        .first,
  );
  await tester.ensureVisible(prompt);
  await tester.pumpAndSettle();
  await tester.tap(prompt);
  await opened(tester, ScanScreen);
}

/// Where the pixels of [after] differ from [before] inside [view]: the dots a paint laid, found as
/// what changed rather than by a colour. In the screenshot's pixels.
Future<({int count, Rect box})> changedIn(
  WidgetTester tester,
  Uint8List before,
  Uint8List after,
  Finder view,
) async {
  Future<(ByteData, int)> pixels(Uint8List png) async {
    final codec = await ui.instantiateImageCodec(png);
    final image = (await codec.getNextFrame()).image;
    return (
      (await image.toByteData(format: ui.ImageByteFormat.rawRgba))!,
      image.width,
    );
  }

  final (a, width) = await pixels(before);
  final (b, _) = await pixels(after);
  final scale =
      width / tester.view.physicalSize.width * tester.view.devicePixelRatio;
  final rect = tester.getRect(view);
  var count = 0;
  var low = const Offset(double.infinity, double.infinity);
  var high = const Offset(-double.infinity, -double.infinity);
  for (
    var y = (rect.top * scale).ceil();
    y < (rect.bottom * scale).floor();
    y++
  ) {
    for (
      var x = (rect.left * scale).ceil();
      x < (rect.right * scale).floor();
      x++
    ) {
      final at = (y * width + x) * 4;
      var off = 0;
      for (var channel = 0; channel < 3; channel++) {
        off += (a.getUint8(at + channel) - b.getUint8(at + channel)).abs();
      }
      if (off > 60) {
        count++;
        low = Offset(min(low.dx, x.toDouble()), min(low.dy, y.toDouble()));
        high = Offset(max(high.dx, x.toDouble()), max(high.dy, y.toDouble()));
      }
    }
  }
  return (
    count: count,
    box: count == 0 ? Rect.zero : Rect.fromPoints(low, high),
  );
}

void main() {
  final binding = IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  setUpAll(() async => RustLib.init());

  Future<String> appRoot() async =>
      '${await const ChannelPhone().documentsDir()}/processed';

  testWidgets('the run names its stage, the asked model and its answer', (
    tester,
  ) async {
    expect(
      ['before', 'after'],
      contains(_stage),
      reason: 'run by app/tool/gear_flow.sh, which names the stage',
    );
    expect(repo, isNotEmpty);
    expect(_askModel, isNotEmpty);
    expect(_answerId, isNotEmpty);
  });

  if (_stage == 'before') {
    testWidgets(
      'setup with a set, a bag and a ball picked, shots and a drill with the 7 iron, the bag fanned '
      'out, the club\'s specs and grades, its face map and a scan, the ball\'s numbers, a request and an export',
      (tester) async {
        final report = StringBuffer()
          ..writeln(
            '# M45 P38: the whole gear flow on the $hostName, first launch',
          )
          ..writeln();
        final root = await appRoot();
        expect(
          Directory(root).existsSync(),
          isFalse,
          reason: 'gear_flow.sh runs this on an app with no data root',
        );
        final manifest = jsonDecode(
          File('$repo/spikes/vision-ocr/photos.json').readAsStringSync(),
        ) as Map<String, Object?>;
        final jpegs = [
          for (final capture in (manifest['captures']! as List))
            (capture as Map<String, Object?>)['path']! as String,
        ];
        expect(jpegs, hasLength(6));
        // Each capture and its PNG copy, twelve shots, since a number's spread is shown from ten and
        // the club's numbers and the ball's drawer wait for one (the script's step 1).
        final captures = [
          for (final path in jpegs) '$repo/$path',
          for (final path in jpegs)
            '$repo/$capturesDir/${path.split('/').last.replaceFirst('.jpg', '.png')}',
        ];
        for (final photo in captures) {
          expect(
            File(photo).existsSync(),
            isTrue,
            reason: '$photo is copied by app/tool/gear_flow.sh',
          );
        }
        final tape = [
          for (var n = 0; n < drawn.length; n++)
            '$repo/$sceneDir/${photoName(n)}',
        ];
        for (final photo in tape) {
          expect(
            File(photo).existsSync(),
            isTrue,
            reason: '$photo is rendered by app/tool/gear_flow.sh',
          );
        }
        expect(
          File(fixture).existsSync(),
          isTrue,
          reason: 'gear_flow.sh runs scan_fixture.sh first',
        );
        final zipFile = File('$repo/$zipOut');
        if (zipFile.existsSync()) {
          zipFile.deleteSync();
        }

        final scratch = await Directory.systemTemp.createTemp('m45-gear-flow-');
        addTearDown(() => scratch.delete(recursive: true));
        const core = RustCore();
        final database = await core.gearDatabase(root: root);
        expect(database.pushed, isFalse, reason: 'the database built in');
        report.writeln('- database: ${database.summary}');
        final phone = GearFlowPhone(scratch.path)
          ..photo = await greyPhoto(scratch);
        final model = AppModel(core: core, phone: phone, random: Random(38));
        // A fresh root is unseen, and P11 would cover setup with the clip.
        await skipGettingStarted(scratch.path);
        await tester.pumpWidget(GolfApp(model: model));

        // Setup: a golfer, and the 7 iron typed in as the usual golfer does first.
        await pumpUntil(tester, find.byType(SetupScreen));
        await tester.enterText(find.byType(TextField), name);
        await tester.tap(find.text('Continue'));
        await pumpUntil(tester, find.byType(BagScreen));
        expect(model.golfer!.playerId, playerId);
        await tester.scrollUntilVisible(clubRow(club), 200);
        await tester.tap(clubRow(club));
        await pumpUntil(
          tester,
          find.descendant(of: clubRow(club), matching: find.text('Add loft')),
        );
        // The club's own row stands above the ticks, scrolled past to reach the 7 iron's.
        await pumpUntil(tester, find.byType(GearView));
        await tester.scrollUntilVisible(byKey(('in-bag', club)), -200);
        await tester.pumpAndSettle();

        // The set, from setup's own bag step: the T150's 7, 8 and 9 irons, and a yes for the 7.
        const t150 = ('gear-hit', setId);
        await searchFor(tester, 'Clubs', 't150', byKey(t150));
        await tester.tap(byKey(t150));
        await opened(tester, GearFindingScreen);
        for (final more in ['8i', '9i']) {
          final tick = byKey(('gear-club', more));
          await tester.ensureVisible(tick);
          await tester.pumpAndSettle();
          await tester.tap(tick);
          await tester.pumpAndSettle();
        }
        await tester.tap(byKey(('gear-choose',)));
        await pumpUntil(tester, find.byType(AlertDialog));
        await tester.pumpAndSettle();
        final asked = textIn(
          tester,
          find
              .descendant(
                of: find.byType(AlertDialog),
                matching: find.byType(Text),
              )
              .first,
        );
        report.writeln('- the set asked: "$asked"');
        expect(asked, contains(club));
        await tester.tap(find.text('Yes, the same club'));
        await opened(tester, BagScreen);
        await pumpGone(tester, find.byType(GearPickScreen));
        await tester.scrollUntilVisible(byKey(('in-bag', club)), -200);
        await pumpUntil(
          tester,
          find.descendant(
            of: byKey(('in-bag', club)),
            matching: find.textContaining('Titleist T150'),
          ),
        );
        // Three irons end above the bottom of an iPhone 17, so the home never
        // scrolls and the 3D bag never mounts. Carry every club, in bag order.
        final carried = await core.allClubs();
        for (final id in carried) {
          if (model.bag.any((slot) => slot.club == id)) continue;
          await tester.scrollUntilVisible(clubRow(id), 200);
          await tester.tap(clubRow(id));
          // A tick inserts an in-bag row above this one, so "Add loft" can
          // leave the screen before a finder sees it. The bag is the record.
          final until = DateTime.now().add(const Duration(seconds: 30));
          while (!model.bag.any((slot) => slot.club == id)) {
            if (DateTime.now().isAfter(until)) {
              fail('$id was not ticked into the bag');
            }
            await tester.pump(const Duration(milliseconds: 50));
          }
        }
        expect(model.bag.map((slot) => slot.club), carried);

        // The bag in its colourway, and the ball.
        const hoofer = ('gear-hit', bagId);
        await searchFor(tester, 'Bags', '', byKey(hoofer));
        await tester.tap(byKey(hoofer));
        await opened(tester, GearFindingScreen);
        await chooseVariant(tester, 'navy-grey', 'Carry this bag');
        const proV1 = ('gear-hit', ballId);
        await searchFor(tester, 'Balls', 'pro v1', byKey(proV1));
        await tester.tap(byKey(proV1));
        await opened(tester, GearFindingScreen);
        await chooseVariant(tester, 'white', 'Play this ball');
        final choices = await core.gearChoices(root: root, playerId: playerId);
        expect(choices.bag?.variant, 'navy-grey');
        expect(choices.ball?.variant, 'white');
        final scene = await core.bagScene(root: root, playerId: playerId);
        expect(scene.shelfClubs, isEmpty, reason: 'the yes joined the 7 iron');
        final seven = scene.clubs.singleWhere((each) => each.club == club);
        final head = seven.headNode!;
        report
          ..writeln('- bag: ${scene.bag.title}')
          ..writeln('- ball: ${scene.ball.title}')
          ..writeln('- the 7 iron: ${seven.title}, ${seven.dates}');
        await tester.tap(find.text('Done'));
        await pumpUntil(tester, find.byType(Shell));

        // The captures, hit with the 7 iron once the ball was in play. From library
        // stays off this page. The launch-monitor switch makes the shutter ask the
        // camera, which answers with these copies.
        await pumpUntil(tester, find.byType(RecordScreen));
        await pumpUntil(tester, byKey('shutter'));
        expect(byKey('library'), findsNothing);
        await tester.tap(byKey('change'));
        await pumpUntil(tester, find.byType(ChangeSheet));
        await tester.pumpAndSettle();
        await tester.tap(byKey('pick-club-$club'));
        await pumpUntil(
          tester,
          find.descendant(
            of: byKey('pick-club-$club'),
            matching: find.byIcon(Icons.check),
          ),
        );
        await tester.pumpAndSettle();
        await tester.tap(find.text('Done'));
        await pumpUntil(tester, find.text('$name · $club · Fundamentals'));
        await tester.pumpAndSettle();
        await tester.tap(byKey('capture-switch-launch_monitor'));
        await tester.pumpAndSettle();
        expect(
          tester
              .widget<SwitchListTile>(byKey('capture-switch-launch_monitor'))
              .value,
          isTrue,
        );
        final capturedOn = DateTime.now();
        phone.library.addAll(captures);
        await tester.tap(byKey('shutter'));
        final reviewed = <String>{};
        final deadline = DateTime.now().add(const Duration(seconds: 240));
        var started = false;
        // A review covers the Record tab, so it is saved before the shutter, which
        // is then offstage. The shutter stays disabled from the tap until the
        // copies are in. There is no batch key.
        while (true) {
          if (DateTime.now().isAfter(deadline)) {
            fail('the batch had not finished after 240 s');
          }
          final review = find.byType(ReviewScreen);
          if (review.evaluate().isNotEmpty) {
            started = true;
            final screen = tester.widget<ReviewScreen>(review);
            if (reviewed.add(screen.card.swingId)) {
              await tester.pump(const Duration(milliseconds: 600));
              await tester.tap(byKey('review-save'));
            }
          } else if (!shutterIdle(tester)) {
            started = true;
          } else if (started) {
            break;
          }
          await tester.pump(const Duration(milliseconds: 50));
        }
        String two(int n) => n.toString().padLeft(2, '0');
        final session =
            '${capturedOn.year.toString().padLeft(4, '0')}-'
            '${two(capturedOn.month)}-${two(capturedOn.day)}-phone-'
            '${model.state.installId!}';
        expect(byKey('library'), findsNothing);
        expect(byKey('batch'), findsNothing);
        expect(byKey('landed-$session-${captures.length}'), findsOneWidget);
        final shots = storedShots(root);
        expect(shots, hasLength(captures.length));
        report.writeln(
          '- shots: ${shots.length} with the $club, ${reviewed.length} reviewed',
        );
        // The shell keeps one capture session. Left on, the monitor is asked
        // again after the first tape photo, and the tape camera is not.
        await tester.tap(byKey('capture-switch-launch_monitor'));
        await tester.pumpAndSettle();
        expect(
          tester
              .widget<SwitchListTile>(byKey('capture-switch-launch_monitor'))
              .value,
          isFalse,
        );

        // P13's photos of the iron label struck with the 7 iron, in turn and round again, until ten
        // marks are placed: a pattern needs ten (`analysis::drill`'s `PATTERN_MINIMUM`), and the
        // face map waits for one (C9). **Whatever the reader answers is
        // answered as a golfer would**, never held to `drill_flow_test.dart`'s `drawn` table: since
        // M47 P3+P4 the reader answers photo 4 where that table expects a pick, and M47's P11 is
        // where the table is re-pinned (the M47 plan's P11). A pick taps where the scene drew the
        // photo's one new mark, or the label's centre when it drew none or two.
        await tester.pumpAndSettle();
        await goTo(tester, 'Improve', settle: false);
        await waitFor(
          tester,
          () => byKey('capture-switch-impact_tape').evaluate().isNotEmpty,
        );
        await tester.pumpAndSettle();
        await tester.tap(byKey('capture-switch-impact_tape'));
        await waitFor(tester, () => byKey('drill-block').evaluate().isNotEmpty);
        // No strikes file until the drill's first strike is stored.
        final strikesFile = File(
          '$root/drills/$playerId/impact/strike_tape/strikes.jsonl',
        );
        int placedSoFar() => !strikesFile.existsSync()
            ? 0
            : storedStrikes(root)
                  .where((strike) => strike['offset_h_mm'] != null)
                  .length;
        var taken = 0;
        while (placedSoFar() < 10) {
          expect(taken, lessThan(3 * drawn.length), reason: 'ten marks placed');
          final n = taken++ % drawn.length;
          phone.camera.add(tape[n]);
          final before = placedSoFar();
          await tester.tap(byKey('shutter'));
          await tester.pump();
          // A pick or a miss keeps its card up and the shutter off. A read that
          // stored itself leaves the shutter idle and no card.
          var reading = false;
          await waitFor(tester, () {
            if (find.byType(TapeCardView).evaluate().isNotEmpty) return true;
            if (placedSoFar() > before) return true;
            if (!idle(tester)) {
              reading = true;
              return false;
            }
            return reading;
          }, what: 'photo $n');
          final first = shownOutcome(tester);
          if (first == null) {
            report.writeln('  - tape photo $n: stored');
          } else {
            report.writeln('  - tape photo $n: ${first.status.name}');
            if (first.status == TapeStatus.needsPick) {
              final label = byKey('tape-label');
              await tester.ensureVisible(label);
              await tester.pump();
              final box = tester.getRect(label);
              final (h, v) = drawn[n].marks.length == 1
                  ? drawn[n].marks.single
                  : (0.0, 0.0);
              final cross = first.label.cross;
              await tester.tapAt(
                box.topLeft +
                    Offset(
                      box.width * (cross.x - h / ironWidthMm),
                      box.height * (cross.y - v / ironHeightMm),
                    ),
              );
              await tester.pump();
              await waitFor(
                tester,
                () =>
                    find.byType(TapeCardView).evaluate().isEmpty &&
                    idle(tester),
                what: 'the pick',
              );
            } else if (first.status == TapeStatus.noNewMark) {
              final missed = byKey('missed-tape');
              await tester.ensureVisible(missed);
              await tester.pump();
              await tester.tap(missed);
              await tester.pump();
              await waitFor(
                tester,
                () =>
                    find.byType(TapeCardView).evaluate().isEmpty &&
                    idle(tester),
                what: 'the miss',
              );
            } else {
              fail('photo $n left ${first.status.name} on the card');
            }
          }
          // The sheet is posted once the walk is idle and the ladder has been
          // read again. Most photos judge nothing.
          final sheetBy = DateTime.now().add(const Duration(seconds: 2));
          while (find.byType(BlockEndSheet).evaluate().isEmpty) {
            if (DateTime.now().isAfter(sheetBy)) break;
            await tester.pump(const Duration(milliseconds: 50));
          }
          if (find.byType(BlockEndSheet).evaluate().isNotEmpty) {
            await tester.pumpAndSettle();
            final decline = byKey('block-decline');
            await tester.tap(
              decline.evaluate().isNotEmpty ? decline : byKey('block-continue'),
            );
            await tester.pump();
            await waitFor(
              tester,
              () =>
                  find.byType(BlockEndSheet).evaluate().isEmpty && idle(tester),
              what: 'the sheet to close',
            );
            await tester.pumpAndSettle();
          }
        }
        final strikes = storedStrikes(root);
        final placed = [
          for (final strike in strikes)
            if (strike['offset_h_mm'] case final num h)
              (h.toDouble(), (strike['offset_v_mm']! as num).toDouble()),
        ];
        expect(placed.length, greaterThanOrEqualTo(10), reason: 'a pattern');
        report.writeln(
          '- drill: ${strikes.length} strikes stored, ${placed.length} placed',
        );

        // The bag, from Settings, as a golfer goes back to it.
        await goTo(tester, 'Settings', settle: false);
        await waitFor(
          tester,
          () => byKey('settings-list').evaluate().isNotEmpty,
        );
        await tester.pumpAndSettle();
        await tester.tap(byKey('bag-row'));
        await profileBag(tester);
        final bagView = find.byType(GearView).first;
        var view = await controllerOf(tester, bagView);
        final size = tester.getSize(bagView);
        final inBag = await settled(tester, view);
        expect(inBag.nodes.where((node) => node.error != null), isEmpty);
        await screenshot(tester, binding, 'gear_flow_bag');

        // Fanned out by a real tap on the bag, and the 7 iron opened by a real tap on it in the row.
        final (onBag, _) = await pointOn(
          view,
          size,
          (node) => node == scene.bag.node,
        );
        await tester.tapAt(tester.getTopLeft(bagView) + onBag);
        await wait(tester, const Duration(milliseconds: 400));
        final fanned = await settled(tester, view);
        expect(fanned.camera, BagColumn.fanCamera);
        expect(shown(fanned), {for (final node in inBag.nodes) node.name});
        expect(find.text('Back in the bag'), findsOneWidget);
        await screenshot(tester, binding, 'gear_flow_fanned');
        final (onSeven, _) = await pointOn(
          view,
          size,
          (node) => node == head || node == seven.shaftNode,
        );
        await tester.tapAt(tester.getTopLeft(bagView) + onSeven);
        await opened(tester, ClubGradeScreen);
        expect(find.text(seven.title), findsOneWidget);
        final clubView = find.descendant(
          of: find.byType(ClubGradeScreen),
          matching: find.byType(GearView),
        );
        await pumpUntil(tester, clubView);
        view = await controllerOf(tester, clubView);
        await settled(tester, view);

        // The left drawer: every row the finding and the bag know, none blank, each with its source.
        await tester.tap(byKey(('club', 'open-specs')));
        await tester.pumpAndSettle();
        final specsDrawer = byKey(('club', 'specs-drawer'));
        await pumpUntil(tester, specsDrawer);
        final specs = await core.clubViewSpecs(
          root: root,
          playerId: playerId,
          club: club,
          recordedAt: seven.recordedAt,
        );
        final rows = [for (final section in specs.sections) ...section.rows];
        expect(rows, isNotEmpty);
        for (final row in rows) {
          expect(row.display.trim(), isNotEmpty, reason: row.field);
          expect(row.source.trim(), isNotEmpty, reason: row.field);
        }
        // The set's own shaft, a row the typed 7 iron had not, below what a drawer shows at once.
        final shaft = find.descendant(
          of: specsDrawer,
          matching: byKey(('spec', 'shaft_model')),
        );
        await tester.scrollUntilVisible(
          shaft,
          100,
          scrollable: find
              .descendant(of: specsDrawer, matching: find.byType(Scrollable))
              .first,
        );
        await tester.pumpAndSettle();
        expect(shaft, findsOneWidget);
        report
          ..writeln(
            '- left drawer: ${rows.length} rows, ${specs.drawingNote ?? 'no typical value drawn'}',
          )
          ..writeln(
            '  - ${[for (final row in rows) '${row.field} ${row.display}'].join('; ')}',
          );
        await screenshot(tester, binding, 'gear_flow_specs');
        final screenSize =
            tester.view.physicalSize / tester.view.devicePixelRatio;
        await tester.tapAt(
          Offset(screenSize.width - 10, screenSize.height / 2),
        );
        await tester.pumpAndSettle();

        // The grade body under the drawing. There is no stats drawer: impact is the
        // face toggle, and a low point is not a section of this list.
        expect(byKey(('club', 'open-stats')), findsNothing);
        expect(byKey(('club', 'stats-drawer')), findsNothing);
        final gradeList = byKey('profile-grade-list');
        await pumpUntil(tester, gradeList);
        final heading = textIn(tester, byKey('profile-heading'));
        final shotsLine = textIn(tester, byKey('profile-shots'));
        expect(heading, club);
        final numbers = find.descendant(
          of: gradeList,
          matching: find.text(ProfileScreen.numbersTitle),
        );
        await tester.scrollUntilVisible(
          numbers,
          150,
          scrollable: find
              .descendant(of: gradeList, matching: find.byType(Scrollable))
              .first,
        );
        await tester.pumpAndSettle();
        final grades = find.descendant(
          of: gradeList,
          matching: find.text(ProfileScreen.gradesTitle),
        );
        await tester.scrollUntilVisible(
          grades,
          150,
          scrollable: find
              .descendant(of: gradeList, matching: find.byType(Scrollable))
              .first,
        );
        await tester.pumpAndSettle();
        expect(grades, findsOneWidget);
        report.writeln('- grade body: $heading, $shotsLine; no stats drawer');
        await screenshot(tester, binding, 'gear_flow_grades');

        // Impact: Rust's face map of the ten placed strikes, laid on the drawn face.
        await pumpUntil(tester, byKey(('club', 'face-toggle')));
        final face = (await core.faceMap(
          root: root,
          playerId: playerId,
          club: club,
          recordedAt: seven.recordedAt,
        ))!;
        expect(face.dots, hasLength(placed.length));
        // Each dot where its strike was stored: `u` runs toe to heel, so a strike toward the toe
        // has the smaller `u`, at the face's own millimetres; `v` runs up the face.
        final us = [
          for (final (i, dot) in face.dots.indexed)
            dot.uv[0] + placed[i].$1 / face.widthMm,
        ];
        final vs = [
          for (final (i, dot) in face.dots.indexed)
            dot.uv[1] - placed[i].$2 / face.heightMm,
        ];
        double spread(List<double> each) => each.reduce(max) - each.reduce(min);
        report.writeln(
          '- face map: ${face.dots.length} dots, ${face.widthMm.toStringAsFixed(1)} by '
          '${face.heightMm.toStringAsFixed(1)} mm, u + h/width spread '
          '${spread(us).toStringAsFixed(4)}, v - v/height spread ${spread(vs).toStringAsFixed(4)}',
        );
        expect(spread(us), lessThan(0.01), reason: 'toe at the low u');
        expect(spread(vs), lessThan(0.01), reason: 'high at the high v');
        await tester.tap(
          find.descendant(
            of: byKey(('club', 'face-toggle')),
            matching: find.text(ClubScreen.impactLabel),
          ),
        );
        await tester.pumpAndSettle();
        final impact = await settled(tester, view);
        expect(impact.framed, [head]);
        expect(impact.nodes.singleWhere((node) => node.name == head).painted, [
          face.group,
        ]);
        final dotted = await screenshot(tester, binding, 'gear_flow_impact');
        // Seen square from the target, a right-handed club's toe is on the left (P33's finding 3),
        // so the dots reach both halves of the face, as the ten strikes landed toe and heel.
        await view.paint(head, face.group, null);
        final plain = await screenshot(tester, binding, 'gear_flow_impact_off');
        await view.paint(
          head,
          face.group,
          faceImage([0, 200, 0], (x, y) => true),
        );
        final whole = await colourIn(
          tester,
          await screenshot(tester, binding, 'gear_flow_impact_face'),
          clubView,
          green,
        );
        await view.paint(head, face.group, face.dotsImage);
        final dots = await changedIn(tester, plain, dotted, clubView);
        report.writeln(
          '- dots: ${dots.count} pixels changed in ${dots.box}, the face ${whole.box}',
        );
        expect(dots.count, greaterThan(50));
        expect(dots.box.left, lessThan(whole.box.center.dx));
        expect(dots.box.right, greaterThan(whole.box.center.dx));
        await tester.tap(
          find.descendant(
            of: byKey(('club', 'face-toggle')),
            matching: find.text(ClubScreen.actualLabel),
          ),
        );
        await tester.pumpAndSettle();
        final actual = await settled(tester, view);
        expect(actual.framed, isNull);
        expect(
          actual.nodes.singleWhere((node) => node.name == head).painted,
          isEmpty,
        );

        // A scan: the Simulator's sentence, the fixture imported, fitted and drawn, the toggle
        // gone while the head is a scan, and the drawn head put back.
        await openScansOnScreen(tester);
        expect(textIn(tester, keyed('scan', 'support')), contains('LiDAR'));
        await tester.tap(keyed('scan', 'import'));
        await tester.pumpAndSettle();
        final scans = await core.clubScans(
          root: root,
          playerId: playerId,
          club: club,
          recordedAt: seven.recordedAt,
        );
        final scanId = scans.scans.single.scanId;
        await tester.tap(byKey(('scan', scanId)));
        await opened(tester, ScanFitScreen);
        await pumpUntil(
          tester,
          find.byWidgetPredicate(
            (widget) =>
                widget.key == const ValueKey(('fit', 'draw')) ||
                widget.key == const ValueKey(('fit', 'problem')),
            skipOffstage: false,
          ),
        );
        expect(keyed('fit', 'problem'), findsNothing);
        await tester.ensureVisible(keyed('fit', 'draw'));
        await tester.tap(keyed('fit', 'draw'));
        await pumpUntil(tester, keyed('fit', 'use-drawn'));
        await tester.pageBack();
        await opened(tester, ScanScreen);
        await tester.pageBack();
        await opened(tester, ClubGradeScreen);
        final (_, scanned) = await headIn(tester, head);
        expect(scanned.scan?.placed, isTrue);
        expect(scanned.scan?.error, isNull);
        expect(byKey(('club', 'face-toggle')), findsNothing);
        await screenshot(tester, binding, 'gear_flow_scan');
        await openScansOnScreen(tester);
        await pumpUntil(tester, keyed('scan', 'use-drawn'));
        await tester.ensureVisible(keyed('scan', 'use-drawn'));
        await tester.tap(keyed('scan', 'use-drawn'));
        await tester.pumpAndSettle();
        await tester.pageBack();
        await opened(tester, ClubGradeScreen);
        final (_, restored) = await headIn(tester, head);
        expect(restored.scan, isNull);
        await pumpUntil(tester, byKey(('club', 'face-toggle')));
        report.writeln('- scan: $scanId imported, fitted, drawn and put back');

        // The ball's view, whose right drawer holds the 7 iron's numbers with it.
        await tester.pageBack();
        await profileBag(tester);
        final ballRow = byKey(('gear', 'ball'));
        // profileBag left the list at its end, under the platform view. Back to
        // the top, then the same scroll down to the ball the walk already used.
        final list = profileList();
        tester.state<ScrollableState>(list).position.jumpTo(0);
        await tester.pump();
        await tester.scrollUntilVisible(ballRow, 200, scrollable: list);
        await tester.pumpAndSettle();
        await tester.tap(ballRow);
        await ballShown(tester);
        await tester.tap(byKey(('ball', 'open-stats')));
        await tester.pumpAndSettle();
        final withBall = byKey(('ball-stats', club, seven.recordedAt));
        await pumpUntil(tester, withBall);
        await screenshot(tester, binding, 'gear_flow_ball_stats');
        report.writeln(
          '- ball view: the $club\'s numbers with ${scene.ball.title}',
        );
        await tester.tapAt(const Offset(10, 300));
        await tester.pumpAndSettle();
        await tester.pageBack();
        await profileBag(tester);

        // A ball the database lacks, asked of the lab with a photo, and waiting.
        await searchFor(
          tester,
          'Balls',
          _askModel,
          find.text('Nothing in the gear database matches.'),
        );
        await tester.tap(find.text("Can't find it? Ask the lab"));
        await opened(tester, AskLabScreen);
        await tester.enterText(byKey(('gear-ask-make',)), _askMake);
        await tester.enterText(byKey(('gear-ask-model',)), _askModel);
        await tester.enterText(byKey(('gear-ask-year',)), '$_askYear');
        await tester.tap(find.text('Add a photo from your library'));
        await pumpUntil(tester, find.text('IMG_3801.png'));
        await tester.tap(find.text('Send to the lab'));
        await opened(tester, GearPickScreen);
        final requests = await core.gearRequests(
          root: root,
          playerId: playerId,
        );
        final request = requests.single;
        final row = byKey(('gear-request', request.requestId));
        await tester.scrollUntilVisible(row, 200, scrollable: pickList());
        expect(subtitleOf(tester, row), contains('waiting for the lab'));
        expect(request.found, isEmpty);
        report.writeln(
          '- request ${request.requestId}: ${request.title}, "${request.status}"',
        );
        await tester.pageBack();
        await profileBag(tester);
        await goTo(tester, 'Settings', settle: false);
        await waitFor(
          tester,
          () => byKey('settings-list').evaluate().isNotEmpty,
        );
        await tester.pumpAndSettle();

        // Settings' Export, which carries the gear file, the request with its photo and the scan.
        await tester.scrollUntilVisible(
          byKey('export-button'),
          100,
          scrollable: find.descendant(
            of: byKey('settings-list'),
            matching: find.byType(Scrollable),
          ),
        );
        await tester.pumpAndSettle();
        await tester.tap(byKey('export-button'));
        await waitFor(
          tester,
          () => find.textContaining('Last export ').evaluate().isNotEmpty,
          what: 'the export',
        );
        await tester.pumpAndSettle();
        expect(phone.shared, hasLength(1));
        final names = {
          for (final entry in zipEntries(zipFile.readAsBytesSync())) entry.name,
        };
        final requestPhoto = request.photo!.split('/').last;
        expect(
          names,
          containsAll([
            'golfers/$playerId.gear.json',
            'gear/requests/${request.requestId}.json',
            'gear/requests/$requestPhoto',
            'gear/scans/$scanId.usdz',
            'drills/$playerId/impact/strike_tape/strikes.jsonl',
          ]),
        );
        expect(
          names.where((name) => name.startsWith('gear/findings')),
          isEmpty,
          reason: 'the pushed database stays home',
        );

        // Nothing went wrong, so nothing says it did.
        await model.eventsWritten;
        final errors = [
          for (final line in File(
            '$root/.app/events.jsonl',
          ).readAsLinesSync().where((line) => line.isNotEmpty))
            for (final event in [jsonDecode(line) as Map<String, Object?>])
              if (event['kind'] == 'error') event['detail'],
        ];
        expect(errors, isEmpty);

        File('$repo/$handoffOut').writeAsStringSync(
          '${jsonEncode({'player_id': playerId, 'request_id': request.requestId, 'request_photo': requestPhoto, 'scan_id': scanId, 'club': club, 'recorded_at': seven.recordedAt, 'revision': database.revision})}\n',
        );
        report.writeln(
          '- zip: ${names.length} entries, copied to $zipOut; handoff $handoffOut',
        );
        File('$repo/$reportOut').writeAsStringSync('$report');
        printReport(report);
      },
    );
  }

  if (_stage == 'after') {
    testWidgets('the relaunch reads the pushed database, the request shows its answer, and the golfer opens '
        'it from the request and plays that ball', (tester) async {
      final handoff = jsonDecode(
        File('$repo/$handoffOut').readAsStringSync(),
      ) as Map<String, Object?>;
      final requestId = handoff['request_id']! as String;
      const core = RustCore();
      final root = await appRoot();
      final database = await core.gearDatabase(root: root);
      print('gear_flow after: ${database.summary}');
      expect(database.pushed, isTrue);
      expect(database.revision, _revision);
      expect(database.revision, (handoff['revision']! as int) + 1);

      final request = (await core.gearRequests(
        root: root,
        playerId: playerId,
      )).single;
      expect(request.requestId, requestId);
      expect(request.found.map((hit) => hit.findingId), [_answerId]);
      print('gear_flow after: "${request.status}"');

      final model = AppModel(
        core: core,
        phone: const ChannelPhone(),
        random: Random(38),
      );
      await model.start();
      expect(model.root, root);
      expect(model.golfer?.playerId, playerId);
      await tester.pumpWidget(MaterialApp(home: BagScreen(model: model)));
      // The 7 iron is the fifteenth carried club, below this screen's fold.
      // The row is built; it does not have to be on screen to know the bag loaded.
      await pumpUntil(
        tester,
        find.byKey(const ValueKey(('in-bag', club)), skipOffstage: false),
      );
      await tester.tap(byKey(('gear', 'find')));
      await opened(tester, GearPickScreen);
      await tester.tap(find.text('Balls'));
      await tester.pumpAndSettle();
      final row = byKey(('gear-request', requestId));
      // The database line is the list's last child. A long ball list does not build it until the
      // list is scrolled, so waiting for it in place never sees it.
      await tester.scrollUntilVisible(
        find.text(database.summary),
        400,
        scrollable: pickList(),
      );
      await tester.scrollUntilVisible(row, -400, scrollable: pickList());
      final status = subtitleOf(tester, row);
      expect(status, startsWith('In the gear database now: '));
      expect(status, isNot(contains('waiting')));
      final answer = byKey(('gear-request-hit', requestId, _answerId));
      await tester.scrollUntilVisible(answer, 100, scrollable: pickList());
      final title = textIn(
        tester,
        find.descendant(of: answer, matching: find.byType(Text)).first,
      );
      expect(title, contains(_askModel));
      await tester.tap(answer);
      await opened(tester, GearFindingScreen);
      await chooseVariant(tester, 'white', 'Play this ball');
      final choices = await core.gearChoices(root: root, playerId: playerId);
      expect(choices.ball?.findingId, _answerId);
      final ballRow = byKey(('gear', 'ball'));
      await tester.scrollUntilVisible(ballRow, 200);
      await pumpUntil(
        tester,
        find.descendant(of: ballRow, matching: find.textContaining(title)),
      );
      await screenshot(tester, binding, 'gear_flow_answered');
      print(
        'gear_flow after: "$title" answered, opened from the request, and played',
      );
    });
  }
}

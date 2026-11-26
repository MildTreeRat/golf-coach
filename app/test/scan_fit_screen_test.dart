import 'dart:math';
import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/screens/club_screen.dart';
import 'package:golf_app/src/screens/scan_fit_screen.dart';
import 'package:golf_app/src/screens/scan_screen.dart';
import 'package:golf_app/src/state/app_model.dart';

import 'fakes.dart';

// The fit screen over the fake, with Swift's half mocked (the M45 plan's C15), and what the scan
// screen and the club's view do around it. [M45 P37]
//
// Every number and line here is one the test gave the fake or the mock, in Rust's shapes and
// Swift's. What these pin is what Dart does with them: the scan laid over the head node alone, a
// scan not fitted measured and the box handed to Rust's fit unparsed, Rust's fit sent to Swift as it
// came, each nudge button handed back as it came with the framing left still, the draw and the drawn
// head asked for with the right key, a refusal shown in Rust's words; the scan screen opening a fit
// and offering the drawn head back; and the club's view drawn again once uncovered, a scanned head
// with Rust's line and no Actual / Impact toggle. That Swift reads the fixture, measures it, and
// draws it on the shaft is `integration_test/scan_test.dart`.

const recordedAt = '2026-11-04T09:00:00Z';
const scanId = '20261125-014100-aaron-7i';
const head = 'club.7i.head';
const shaft = 'club.7i.shaft';

const club = SceneClubView(
  club: '7i',
  recordedAt: recordedAt,
  title: 'Titleist T150 (2023), 4-PW',
  dates: 'In the bag since 2026-11-04',
  headNode: head,
  shaftNode: shaft,
);

GearNodeView node(String name, {GearScanView? scan}) => GearNodeView(
  name: name,
  gmesh: '/root/.app/meshes/1/$name.gmesh',
  paints: const [],
  words: const [],
  scan: scan,
);

final nodes = [node(head), node(shaft)];

final fitMatrix = Float64List.fromList([
  for (var i = 0; i < 16; i++) i == 15 ? 1.0 : i / 10,
]);
final nudgedMatrix = Float64List.fromList([
  for (var i = 0; i < 16; i++) i == 15 ? 1.0 : i / 20,
]);

ScanView scanView({bool fitted = false, bool drawn = false}) => ScanView(
  scanId: scanId,
  usdz: '/root/gear/scans/$scanId.usdz',
  capturedAt: '2026-11-25T01:41:00Z',
  images: 0,
  fitted: fitted,
  drawn: drawn,
  title: 'Imported on 2026-11-25 at 01:41',
  status: drawn
      ? 'Fitted, and shown in place of the drawn head.'
      : fitted
      ? 'Fitted. The drawn head is shown.'
      : 'Not fitted yet, so the drawn head is shown.',
);

const controls = [
  ScanControlView(
    name: 'Face angle',
    steps: [
      ScanStepView(nudge: ScanNudge.faceAngle, by: -90, label: 'Shut 90°'),
      ScanStepView(nudge: ScanNudge.faceAngle, by: -2, label: 'Shut 2°'),
      ScanStepView(nudge: ScanNudge.faceAngle, by: 2, label: 'Open 2°'),
      ScanStepView(nudge: ScanNudge.faceAngle, by: 90, label: 'Open 90°'),
    ],
  ),
];

ScanFitView fitView({Float64List? fit, bool drawn = false}) => ScanFitView(
  club: '7i',
  recordedAt: recordedAt,
  scan: scanView(fitted: fit != null, drawn: drawn),
  model: GearScanView(usdz: '/root/gear/scans/$scanId.usdz', fit: fit),
  how: fit == null ? 'Not fitted yet.' : 'Fitted from its size alone.',
  controls: fit == null ? const [] : controls,
);

ClubScansView scansOf(List<ScanView> scans) => ClubScansView(
  club: '7i',
  recordedAt: recordedAt,
  about: 'What a scan is.',
  scans: scans,
);

/// One view's Swift half: what it was made with, and each call sent to it, in order.
class MockView {
  MockView(this.id, this.params);

  final int id;
  final Map<Object?, Object?> params;
  final List<(String, Object?)> calls = [];

  List<Map<Object?, Object?>> nodes() =>
      (params['nodes']! as List<Object?>).cast<Map<Object?, Object?>>();
}

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  final messenger =
      TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger;

  /// Every view Flutter makes, each answering `measure` with [box].
  List<MockView> mockViews({
    List<double> box = const [0, 0, 0, 0.07, 0.05, 0.03],
  }) {
    final views = <MockView>[];
    messenger.setMockMethodCallHandler(SystemChannels.platform_views, (
      call,
    ) async {
      if (call.method != 'create') {
        return null;
      }
      final arguments = call.arguments as Map<Object?, Object?>;
      final params = Uint8List.fromList(arguments['params']! as Uint8List);
      final view = MockView(
        arguments['id']! as int,
        const StandardMessageCodec().decodeMessage(
              ByteData.sublistView(params),
            )!
            as Map<Object?, Object?>,
      );
      views.add(view);
      final channel = MethodChannel('golf/gear-view/${view.id}');
      messenger.setMockMethodCallHandler(channel, (call) async {
        view.calls.add((call.method, call.arguments));
        return call.method == 'measure' ? box : null;
      });
      addTearDown(() => messenger.setMockMethodCallHandler(channel, null));
      return null;
    });
    addTearDown(
      () => messenger.setMockMethodCallHandler(
        SystemChannels.platform_views,
        null,
      ),
    );
    return views;
  }

  Future<(FakeCore, AppModel)> pumpFit(
    WidgetTester tester,
    FakeCore core,
  ) async {
    tester.view
      ..physicalSize = const Size(1206, 2622)
      ..devicePixelRatio = 3;
    addTearDown(tester.view.reset);
    final model = AppModel(
      core: core,
      phone: FakePhone(camera: false),
      random: Random(1),
    );
    await model.start();
    await tester.pumpWidget(
      MaterialApp(
        home: ScanFitScreen(
          model: model,
          playerId: 'aaron',
          club: club,
          scanId: scanId,
          nodes: nodes,
        ),
      ),
    );
    await tester.pumpAndSettle();
    return (core, model);
  }

  Finder fitKey(String name) => find.byKey(ValueKey(('fit', name)));

  Finder stepKey(String nudge, int by) =>
      find.byKey(ValueKey(('fit', nudge, by)));

  testWidgets(
    'a scan not fitted is laid over the head alone, measured, fitted by Rust from the box unparsed, sent to Swift as Rust answered, and framed on the head',
    (tester) async {
      final views = mockViews();
      final core = setUpCore()
        ..scanFits['7i $recordedAt $scanId'] = fitView()
        ..scansFitted.add(fitView(fit: fitMatrix));
      await pumpFit(tester, core);

      final view = views.single;
      final drawn = view.nodes();
      expect(drawn.map((node) => node['name']), [head, shaft]);
      expect(drawn[0]['scan'], {
        'usdz': '/root/gear/scans/$scanId.usdz',
        'fit': null,
      });
      expect(drawn[1].containsKey('scan'), isFalse, reason: 'only the head');
      expect(core.calls.where((call) => call.contains(scanId)), [
        'scanFit 7i $recordedAt $scanId',
        'fitScan 7i $recordedAt $scanId [0.0, 0.0, 0.0, 0.07, 0.05, 0.03]',
      ]);
      expect(view.calls.map((call) => call.$1), ['measure', 'fit', 'frame']);
      expect(view.calls[0].$2, {'node': head});
      expect(view.calls[1].$2, {
        'node': head,
        'matrix': [...fitMatrix],
      });
      expect((view.calls[2].$2! as Map)['nodes'], [head]);
      expect(find.text('Fitted from its size alone.'), findsOneWidget);
      expect(find.text('Open 2°'), findsOneWidget);
      expect(fitKey('draw'), findsOneWidget);
    },
  );

  testWidgets(
    'each of Rust\'s buttons is handed back to nudge_scan as it came, and its fit sent with the framing left still',
    (tester) async {
      final views = mockViews();
      final core = setUpCore()
        ..scanFits['7i $recordedAt $scanId'] = fitView(fit: fitMatrix)
        ..scansFitted.add(fitView(fit: nudgedMatrix));
      await pumpFit(tester, core);
      final view = views.single;
      expect(view.nodes()[0]['scan'], {
        'usdz': '/root/gear/scans/$scanId.usdz',
        'fit': [...fitMatrix],
      });
      expect(
        view.calls.map((call) => call.$1),
        ['frame'],
        reason: 'a fitted scan is framed from the first, and not fitted again',
      );

      await tester.tap(stepKey('faceAngle', 2));
      await tester.pumpAndSettle();
      expect(core.calls.last, 'nudgeScan 7i $recordedAt $scanId faceAngle 2');
      expect(view.calls.map((call) => call.$1), ['frame', 'fit']);
      expect(view.calls.last.$2, {
        'node': head,
        'matrix': [...nudgedMatrix],
      });
    },
  );

  testWidgets(
    'use this head draws the scan and use the drawn head puts it back, each read again for Rust\'s status',
    (tester) async {
      mockViews();
      final core = setUpCore()
        ..scanFits['7i $recordedAt $scanId'] = fitView(fit: fitMatrix)
        ..scansDrawn.addAll([
          scansOf([scanView(fitted: true, drawn: true)]),
          scansOf([scanView(fitted: true)]),
        ]);
      await pumpFit(tester, core);
      expect(fitKey('use-drawn'), findsNothing);

      core.scanFits['7i $recordedAt $scanId'] = fitView(
        fit: fitMatrix,
        drawn: true,
      );
      await tester.tap(fitKey('draw'));
      await tester.pumpAndSettle();
      expect(core.calls.sublist(core.calls.length - 2), [
        'drawScan 7i $recordedAt $scanId',
        'scanFit 7i $recordedAt $scanId',
      ]);
      expect(fitKey('draw'), findsNothing);
      expect(
        find.text('Fitted, and shown in place of the drawn head.'),
        findsOneWidget,
      );

      core.scanFits['7i $recordedAt $scanId'] = fitView(fit: fitMatrix);
      await tester.ensureVisible(fitKey('use-drawn'));
      await tester.tap(fitKey('use-drawn'));
      await tester.pumpAndSettle();
      expect(core.calls.sublist(core.calls.length - 2), [
        'drawScan 7i $recordedAt none',
        'scanFit 7i $recordedAt $scanId',
      ]);
      expect(fitKey('draw'), findsOneWidget);
    },
  );

  testWidgets(
    'a fit Rust refuses is shown in its words, and nothing is sent to Swift',
    (tester) async {
      final views = mockViews(box: const [0, 0, 0, 0, 0, 0]);
      final core = setUpCore()
        ..scanFits['7i $recordedAt $scanId'] = fitView()
        ..scansFitted.add('the scan has no size to be fitted by');
      await pumpFit(tester, core);
      expect(
        tester.widget<Text>(fitKey('problem')).data,
        'the scan has no size to be fitted by',
      );
      expect(views.single.calls.map((call) => call.$1), ['measure']);
    },
  );

  group('the scan screen', () {
    Future<FakeCore> pumpScans(
      WidgetTester tester,
      List<ScanView> scans, {
      List<GearNodeView>? drawn,
    }) async {
      mockViews();
      final core = setUpCore()
        ..scanLists['7i $recordedAt'] = scansOf(scans)
        ..scanFits['7i $recordedAt $scanId'] = fitView(fit: fitMatrix);
      final model = AppModel(
        core: core,
        phone: FakePhone(camera: false),
        random: Random(1),
      );
      await model.start();
      await tester.pumpWidget(
        MaterialApp(
          home: ScanScreen(
            model: model,
            playerId: 'aaron',
            club: club,
            nodes: drawn ?? nodes,
          ),
        ),
      );
      await tester.pumpAndSettle();
      return core;
    }

    testWidgets(
      'a kept scan opens its fit screen with the club\'s nodes, and the list is read again on the way back',
      (tester) async {
        final core = await pumpScans(tester, [scanView(fitted: true)]);
        await tester.tap(find.byKey(const ValueKey(('scan', scanId))));
        await tester.pumpAndSettle();
        final screen = tester.widget<ScanFitScreen>(find.byType(ScanFitScreen));
        expect(screen.scanId, scanId);
        expect(screen.nodes, nodes);
        final reads = core.calls.where((call) => call.startsWith('clubScans'));
        expect(reads, hasLength(1));

        await tester.pageBack();
        await tester.pumpAndSettle();
        expect(
          core.calls.where((call) => call.startsWith('clubScans')),
          hasLength(2),
        );
      },
    );

    testWidgets('with no head drawn a scan opens nothing', (tester) async {
      await pumpScans(tester, [scanView()], drawn: const []);
      await tester.tap(find.byKey(const ValueKey(('scan', scanId))));
      await tester.pumpAndSettle();
      expect(find.byType(ScanFitScreen), findsNothing);
    });

    testWidgets('use the drawn head is not offered while no scan is drawn', (
      tester,
    ) async {
      await pumpScans(tester, [scanView(fitted: true)]);
      expect(find.byKey(const ValueKey(('scan', 'use-drawn'))), findsNothing);
    });

    testWidgets(
      'use the drawn head is offered once a scan is drawn, and asks for no scan',
      (tester) async {
        final core = await pumpScans(tester, [
          scanView(fitted: true, drawn: true),
        ]);
        core.scansDrawn.add(scansOf([scanView(fitted: true)]));
        await tester.tap(find.byKey(const ValueKey(('scan', 'use-drawn'))));
        await tester.pumpAndSettle();
        expect(core.calls.last, 'drawScan 7i $recordedAt none');
        expect(find.byKey(const ValueKey(('scan', 'use-drawn'))), findsNothing);
      },
    );
  });

  group('the club\'s view', () {
    testWidgets(
      'is drawn again from read_again once uncovered, and a scanned head has Rust\'s line and no toggle',
      (tester) async {
        tester.view
          ..physicalSize = const Size(1206, 2622)
          ..devicePixelRatio = 3;
        addTearDown(tester.view.reset);
        final views = mockViews();
        final core = setUpCore()
          ..faceMaps['7i $recordedAt'] = FaceMapView(
            club: '7i',
            recordedAt: recordedAt,
            group: 'face',
            widthMm: 75,
            heightMm: 54,
            frame: Float64List(16),
            dots: const [],
            dotsImage: FaceImageView(width: 1, height: 1, rgba: Uint8List(4)),
          );
        final model = AppModel(
          core: core,
          phone: FakePhone(camera: false),
          random: Random(1),
        );
        await model.start();
        const line = 'Its head is your scan, imported on 2026-11-25 at 01:41.';
        final scanned = node(
          head,
          scan: GearScanView(
            usdz: '/root/gear/scans/$scanId.usdz',
            fit: fitMatrix,
          ),
        );
        var reads = 0;
        final navigator = GlobalKey<NavigatorState>();
        await tester.pumpWidget(
          MaterialApp(navigatorKey: navigator, home: const SizedBox()),
        );
        navigator.currentState!.push(
          MaterialPageRoute<void>(
            builder: (_) => ClubScreen(
              model: model,
              playerId: 'aaron',
              club: club,
              nodes: nodes,
              readAgain: () async {
                reads++;
                return (
                  club: const SceneClubView(
                    club: '7i',
                    recordedAt: recordedAt,
                    title: 'Titleist T150 (2023), 4-PW',
                    dates: 'In the bag since 2026-11-04',
                    headNode: head,
                    shaftNode: shaft,
                    scan: line,
                  ),
                  nodes: [scanned, node(shaft)],
                );
              },
            ),
          ),
        );
        await tester.pumpAndSettle();
        expect(views, hasLength(1));
        expect(
          find.byKey(const ValueKey(('club', 'face-toggle'))),
          findsOneWidget,
        );
        expect(reads, 0);

        navigator.currentState!.push(
          MaterialPageRoute<void>(builder: (_) => const Scaffold()),
        );
        await tester.pumpAndSettle();
        navigator.currentState!.pop();
        await tester.pumpAndSettle();

        expect(reads, 1);
        expect(
          views,
          hasLength(2),
          reason: 'a new view for the club drawn again',
        );
        expect(views.last.nodes()[0]['scan'], {
          'usdz': '/root/gear/scans/$scanId.usdz',
          'fit': [...fitMatrix],
        });
        expect(find.textContaining(line), findsOneWidget);
        expect(
          find.byKey(const ValueKey(('club', 'face-toggle'))),
          findsNothing,
          reason: 'the strikes are painted on the drawn head only',
        );
      },
    );
  });
}

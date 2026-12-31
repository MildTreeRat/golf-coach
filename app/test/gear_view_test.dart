import 'dart:typed_data' hide Int64List;

import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated.dart'
    show Int64List;
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/widgets/gear_view.dart';

// `GearView` and its controller against mocked channels, with no Swift: what crosses when the view is
// made, and what each of Swift's answers becomes in Dart. [M45 P28]
//
// The other half, that Swift reads what crosses and RealityKit draws it, is
// `integration_test/gear_view_test.dart` on the Simulator. P29 added each node's paints and words,
// and the report's account of each group as drawn. P30 added the gestures, each pinned here to the
// camera it sends, on the test's 800 by 600 view, and the tap's question.

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  final messenger =
      TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger;

  /// Every `create` Flutter sends for a platform view, with its parameters decoded as Swift's
  /// factory decodes them.
  List<Map<Object?, Object?>> mockCreate() {
    final made = <Map<Object?, Object?>>[];
    messenger.setMockMethodCallHandler(SystemChannels.platform_views, (
      call,
    ) async {
      if (call.method == 'create') {
        final arguments = call.arguments as Map<Object?, Object?>;
        // Copied to a buffer of its own: the codec reads a Float64List in place, so its offset in
        // the buffer must be a multiple of 8, which the bytes handed over here are not held to.
        final params = Uint8List.fromList(arguments['params']! as Uint8List);
        made.add({
          'viewType': arguments['viewType'],
          'id': arguments['id'],
          ...const StandardMessageCodec().decodeMessage(
                ByteData.sublistView(params),
              )!
              as Map<Object?, Object?>,
        });
      }
      return null;
    });
    addTearDown(
      () => messenger.setMockMethodCallHandler(
        SystemChannels.platform_views,
        null,
      ),
    );
    return made;
  }

  // Rust's numbers for a placement, which no Dart code reads.
  final placement = Float64List.fromList([
    1, 0, 0, 12.5, //
    0, 1, 0, -3.25,
    0, 0, 1, 0.1,
    0, 0, 0, 1,
  ]);

  testWidgets(
    'the view is made as gear-view with each node\'s path and Rust\'s 16 numbers as they stand',
    (tester) async {
      final made = mockCreate();
      GearViewController? controller;

      await tester.pumpWidget(
        Directionality(
          textDirection: TextDirection.ltr,
          child: GearView(
            nodes: [
              const GearViewNode(
                name: 'club.7i.head',
                gmesh: '/root/.app/meshes/1/a b.gmesh',
              ),
              GearViewNode(
                name: 'club.7i.shaft',
                gmesh: '/root/x.gmesh',
                matrix: placement,
              ),
            ],
            background: const Color(0xFF1B3A2A),
            camera: const GearCamera(yawDeg: -35, pitchDeg: 15),
            onCreated: (made) => controller = made,
          ),
        ),
      );

      final view = made.single;
      expect(view['viewType'], 'gear-view');
      expect(view['nodes'], [
        {
          'name': 'club.7i.head',
          'gmesh': '/root/.app/meshes/1/a b.gmesh',
          'matrix': null,
        },
        {
          'name': 'club.7i.shaft',
          'gmesh': '/root/x.gmesh',
          'matrix': placement,
        },
      ]);
      expect(view['camera'], {
        'yawDeg': -35.0,
        'pitchDeg': 15.0,
        'zoom': 1.0,
        'panX': 0.0,
        'panY': 0.0,
      });
      expect(view['background'], 0xFF1B3A2A);
      expect(view.keys, hasLength(5));
      expect(controller!.channel.name, 'golf/gear-view/${view['id']}');
    },
  );

  test('the controller sends the camera and reads Swift\'s report, a refused node with it', () async {
    final controller = GearViewController(7);
    final calls = <MethodCall>[];
    messenger.setMockMethodCallHandler(controller.channel, (call) async {
      calls.add(call);
      return switch (call.method) {
        'camera' => null,
        'report' => {
          'drawn': true,
          'nodes': [
            {
              'name': 'club.7i.head',
              'vertexCount': 2970,
              'indexCount': 11640,
              'groups': ['face', 'body', 'grooves'],
              'materials': ['face', 'head', 'groove'],
            },
            {'name': 'broken', 'error': '/x is not a .gmesh file: …'},
          ],
          'fps': 60.0,
          'frames': 300,
          'box': [-40.5, 0, -12, 38, 71.25, 20],
          'camera': {
            'yawDeg': 0.0,
            'pitchDeg': 30.0,
            'zoom': 2.0,
            'panX': 0.0,
            'panY': 0.5,
          },
        },
        _ => throw MissingPluginException(call.method),
      };
    });
    addTearDown(
      () => messenger.setMockMethodCallHandler(controller.channel, null),
    );

    await controller.setCamera(const GearCamera(pitchDeg: 120, zoom: 2));
    final report = await controller.report();

    expect(calls.first.method, 'camera');
    expect(calls.first.arguments, {
      'yawDeg': 0.0,
      'pitchDeg': 120.0,
      'zoom': 2.0,
      'panX': 0.0,
      'panY': 0.0,
    });
    expect(report.drawn, isTrue);
    expect(report.fps, 60);
    expect(report.frames, 300);
    expect(report.box, [-40.5, 0, -12, 38, 71.25, 20]);
    expect(report.camera, const GearCamera(pitchDeg: 30, zoom: 2, panY: 0.5));
    final [head, broken] = report.nodes;
    expect(head.groups, ['face', 'body', 'grooves']);
    expect(head.materials, ['face', 'head', 'groove']);
    expect(head.indexCount, 11640);
    expect(head.error, isNull);
    expect(broken.vertexCount, isNull);
    expect(broken.groups, isEmpty);
    expect(broken.materials, isEmpty);
    expect(broken.error, startsWith('/x is not a .gmesh file'));
  });

  test('place sends each node\'s 16 numbers by name with the seconds, and the report says what is shown and whether it moves', () async {
    final controller = GearViewController(8);
    final calls = <MethodCall>[];
    messenger.setMockMethodCallHandler(controller.channel, (call) async {
      calls.add(call);
      return switch (call.method) {
        'place' => null,
        'report' => {
          'drawn': true,
          'nodes': [
            {'name': 'bag', 'vertexCount': 3, 'indexCount': 3, 'shown': true},
            {'name': 'club.driver.head', 'shown': false},
            {'name': 'broken', 'error': 'no file'},
          ],
          'fps': 60.0,
          'frames': 10,
          'box': [0, 0, 0, 1, 1, 1],
          'camera': GearCamera.home.toMap(),
          'moving': true,
        },
        _ => throw MissingPluginException(call.method),
      };
    });
    addTearDown(
      () => messenger.setMockMethodCallHandler(controller.channel, null),
    );

    await controller.place({
      'bag': placement,
    }, duration: const Duration(milliseconds: 600));
    final report = await controller.report();

    expect(calls.first.method, 'place');
    expect(calls.first.arguments, {
      'placements': [
        {'name': 'bag', 'matrix': placement},
      ],
      'seconds': 0.6,
    });
    expect(report.moving, isTrue);
    expect([for (final node in report.nodes) node.shown], [true, false, null]);
  });

  testWidgets(
    'a hidden node crosses as hidden, and a shown one leaves the key out',
    (tester) async {
      final made = mockCreate();
      await tester.pumpWidget(
        Directionality(
          textDirection: TextDirection.ltr,
          child: GearView(
            nodes: [
              GearViewNode(
                name: 'bag',
                gmesh: '/root/bag.gmesh',
                matrix: placement,
              ),
              const GearViewNode(
                name: 'club.driver.head',
                gmesh: '/root/head.gmesh',
                hidden: true,
              ),
            ],
            background: const Color(0xFF1B3A2A),
          ),
        ),
      );

      final [bag, head] = (made.single['nodes']! as List<Object?>)
          .cast<Map<Object?, Object?>>();
      expect(bag.containsKey('hidden'), isFalse);
      expect(head['hidden'], isTrue);
      expect(head['matrix'], isNull);
    },
  );
  testWidgets(
    'a node\'s paints and words cross as Rust gave them, typed lists as plain ones and a finish by name',
    (tester) async {
      final made = mockCreate();
      // Rust's typed lists, which the codec would read in place were they sent as they are.
      final node = GearNodeView(
        name: 'club.7i.head',
        gmesh: '/root/head.gmesh',
        paints: [
          GearPaintView(
            material: 'head',
            rgb: Int64List.fromList([180, 186, 194]),
            finish: GearFinish.satin,
          ),
          const GearPaintView(material: 'groove'),
        ],
        words: [
          GearWordsView(
            group: 'badge-lettering',
            text: 'T150',
            uvMin: Float64List.fromList([0, 0]),
            uvMax: Float64List.fromList([1, 1]),
            widthMm: 30,
            heightMm: 9,
          ),
        ],
        inBag: placement,
      );

      await tester.pumpWidget(
        Directionality(
          textDirection: TextDirection.ltr,
          child: GearView(
            nodes: [GearViewNode.of(node, matrix: node.inBag)],
            background: const Color(0xFF1B3A2A),
          ),
        ),
      );

      expect(made.single['nodes'], [
        {
          'name': 'club.7i.head',
          'gmesh': '/root/head.gmesh',
          'matrix': placement,
          'paints': [
            {
              'material': 'head',
              'rgb': [180, 186, 194],
              'finish': 'satin',
            },
            {'material': 'groove', 'rgb': null, 'finish': null},
          ],
          'words': [
            {
              'group': 'badge-lettering',
              'text': 'T150',
              'rgb': null,
              'uvMin': [0.0, 0.0],
              'uvMax': [1.0, 1.0],
              'widthMm': 30.0,
              'heightMm': 9.0,
            },
          ],
        },
      ]);
      final paints = (made.single['nodes']! as List<Object?>).single! as Map;
      expect((paints['paints'] as List).first['rgb'], isNot(isA<TypedData>()));
      expect((paints['words'] as List).first['uvMin'], isNot(isA<TypedData>()));
    },
  );

  test('each group\'s account in the report reads back, words and all, and a node with none reads as none', () async {
    final controller = GearViewController(8);
    messenger.setMockMethodCallHandler(controller.channel, (call) async {
      return {
        'drawn': true,
        'environment': true,
        'nodes': [
          {
            'name': 'club.7i.head',
            'vertexCount': 3,
            'indexCount': 6,
            'groups': ['face', 'badge-lettering'],
            'materials': ['face', 'badge'],
            'surfaces': [
              {
                'group': 'face',
                'material': 'face',
                'from': 'sent',
                'finish': 'satin',
                'rgb': [180, 186, 194],
                'metallic': 1.0,
                'roughness': 0.3,
                'words': null,
                'ink': null,
                'texture': null,
                'error': null,
              },
              {
                'group': 'badge-lettering',
                'material': 'badge',
                'from': 'default',
                'finish': null,
                'rgb': [180, 184, 190],
                'metallic': 1.0,
                'roughness': 0.35,
                'words': 'T150',
                'ink': [24, 24, 24],
                'texture': [600, 180],
                'error': null,
              },
            ],
          },
          {'name': 'broken', 'error': '/x is not a .gmesh file: …'},
        ],
        'fps': 60.0,
        'frames': 1,
        'box': [0, 0, 0, 1, 1, 1],
        'camera': {
          'yawDeg': 0.0,
          'pitchDeg': 0.0,
          'zoom': 1.0,
          'panX': 0.0,
          'panY': 0.0,
        },
      };
    });
    addTearDown(
      () => messenger.setMockMethodCallHandler(controller.channel, null),
    );

    final report = await controller.report();

    expect(report.environment, isTrue);
    final [head, broken] = report.nodes;
    expect(head.surfaces.map((surface) => surface.group), head.groups);
    final face = head.surface('face');
    expect(face.from, 'sent');
    expect(face.finish, 'satin');
    expect(face.rgb, [180, 186, 194]);
    expect(face.roughness, 0.3);
    expect(face.words, isNull);
    expect(face.texture, isNull);
    final badge = head.surface('badge-lettering');
    expect(badge.from, 'default');
    expect(badge.finish, isNull);
    expect(badge.words, 'T150');
    expect(badge.ink, [24, 24, 24]);
    expect(badge.texture, [600, 180]);
    expect(broken.surfaces, isEmpty);
  });

  /// The view filling the test's 800 by 600 screen, Swift's half mocked: each camera sent, in
  /// order, and each tap's question, answered by [answer]. [M45 P30]
  Future<(GearViewController, List<GearCamera>, List<Offset>)> gestured(
    WidgetTester tester, {
    GearCamera camera = GearCamera.home,
    ValueChanged<GearPick>? onPick,
    Map<String, Object?> Function(Offset at)? answer,
  }) async {
    mockCreate();
    final sent = <GearCamera>[];
    final asked = <Offset>[];
    GearViewController? controller;
    await tester.pumpWidget(
      Directionality(
        textDirection: TextDirection.ltr,
        child: GearView(
          nodes: const [
            GearViewNode(name: 'club.7i.head', gmesh: '/root/head.gmesh'),
          ],
          background: const Color(0xFF1B3A2A),
          camera: camera,
          onPick: onPick,
          onCreated: (made) {
            controller = made;
            messenger.setMockMethodCallHandler(made.channel, (call) async {
              final arguments = call.arguments as Map<Object?, Object?>;
              switch (call.method) {
                case 'camera':
                  sent.add(GearCamera.fromMap(arguments));
                  return null;
                case 'hit':
                  final at = Offset(
                    arguments['x']! as double,
                    arguments['y']! as double,
                  );
                  asked.add(at);
                  return answer!(at);
              }
              throw MissingPluginException(call.method);
            });
            addTearDown(
              () => messenger.setMockMethodCallHandler(made.channel, null),
            );
          },
        ),
      ),
    );
    await tester.pump();
    expect(tester.getSize(find.byType(GearView)), const Size(800, 600));
    return (controller!, sent, asked);
  }

  /// Fingers put down at [at], one each, and the first moved by [start], past the slop that tells
  /// a gesture from a tap: the camera then, which each expectation counts from. Whether that first
  /// move itself moves the camera is Flutter's to say, and it differs (for one finger it does, for
  /// a pinch it takes as one by its spread it does not), so no test leans on it.
  Future<(List<TestGesture>, GearCamera)> begin(
    WidgetTester tester,
    GearViewController controller,
    List<Offset> at,
    Offset start,
  ) async {
    final fingers = [
      for (final (i, point) in at.indexed)
        await tester.startGesture(point, pointer: 10 + i),
    ];
    await fingers.first.moveBy(start);
    return (fingers, controller.camera);
  }

  /// Every finger lifted, and the time a double tap's timers take, which any finger put down
  /// starts, let pass.
  Future<void> lift(WidgetTester tester, List<TestGesture> fingers) async {
    for (final finger in fingers) {
      await finger.up();
    }
    await tester.pump(const Duration(milliseconds: 500));
  }

  /// One finger dragged: put down at [at], past the slop by [start], then by each of [moves].
  /// Answers the camera after [start].
  Future<GearCamera> drag(
    WidgetTester tester,
    GearViewController controller,
    Offset at,
    List<Offset> moves, {
    Offset start = const Offset(40, 0),
  }) async {
    final (fingers, started) = await begin(tester, controller, [at], start);
    for (final move in moves) {
      await fingers.single.moveBy(move);
    }
    await lift(tester, fingers);
    return started;
  }

  testWidgets(
    'a one-finger drag turns what is drawn with the finger, half a turn across the view\'s width, and the pitch stops at 30° with nothing to undo',
    (tester) async {
      final (controller, sent, _) = await gestured(tester);

      // 180° over 800 is 0.225° a pixel: right is the eye toward `-x`, so the face turns right.
      var started = await drag(tester, controller, const Offset(400, 300), [
        const Offset(60, 0),
        const Offset(60, 0),
      ]);
      expect(sent.last, GearCamera(yawDeg: started.yawDeg - 27));
      final yaw = sent.last.yawDeg;

      // Down tips the top toward the viewer at a third of that rate, 0.075° a pixel, and stops
      // 30° from level.
      await drag(tester, controller, const Offset(400, 100), [
        for (var i = 0; i < 6; i++) const Offset(0, 100),
      ], start: const Offset(0, 40));
      expect(sent.last, GearCamera(yawDeg: yaw, pitchDeg: 30));
      // Back up 100 pixels is 7.5° from wherever the finger started, 30° at most: the drag past
      // the stop was not kept.
      started = await drag(tester, controller, const Offset(400, 300), [
        const Offset(0, -60),
        const Offset(0, -40),
      ], start: const Offset(0, -40));
      expect(started.pitchDeg, lessThanOrEqualTo(30));
      expect(
        sent.last,
        GearCamera(yawDeg: yaw, pitchDeg: started.pitchDeg - 7.5),
      );
    },
  );

  testWidgets(
    'two fingers spreading to twice their span zoom by two about themselves, and moving together pan by the view\'s height',
    (tester) async {
      final (controller, sent, _) = await gestured(tester);

      // The left finger's first 20 pixels start the pinch with the fingers' midpoint at 390, 10
      // left of the centre, and 110 from each. Then they spread to 220 from it, each moving alone,
      // so the midpoint wanders half a step and ends at the centre.
      var (fingers, started) = await begin(tester, controller, const [
        Offset(300, 300),
        Offset(500, 300),
      ], const Offset(-20, 0));
      await fingers.last.moveBy(const Offset(20, 0));
      for (var i = 0; i < 5; i++) {
        await fingers.first.moveBy(const Offset(-20, 0));
        await fingers.last.moveBy(const Offset(20, 0));
      }
      await lift(tester, fingers);
      expect(sent.last.zoom, closeTo(2 * started.zoom, 1e-9));
      // What was under the fingers then, 10 pixels left of the centre, is under them at the end,
      // at the centre, with twice the zoom: so the pan is twice its distance from them.
      expect(sent.last.panX, closeTo(-2 * (-10 / 600 - started.panX), 1e-9));
      expect(sent.last.panY, closeTo(-2 * (0 - started.panY), 1e-9));
      expect(sent.last.yawDeg, 0);
      expect(sent.last.pitchDeg, 0);

      // Both up in turn: the left finger's first 80 pixels start it, with the fingers' span at its
      // widest, and it ends after the left finger's second, at the same span. So the zoom is where
      // it started, and the midpoint has risen 80 pixels: 80 / 600 of the view's height.
      (fingers, started) = await begin(tester, controller, const [
        Offset(300, 300),
        Offset(500, 300),
      ], const Offset(0, -80));
      await fingers.last.moveBy(const Offset(0, -80));
      await fingers.first.moveBy(const Offset(0, -80));
      await lift(tester, fingers);
      expect(sent.last.zoom, closeTo(started.zoom, 1e-9));
      expect(sent.last.panX, closeTo(started.panX, 1e-9));
      expect(sent.last.panY, closeTo(started.panY + 80 / 600, 1e-9));
    },
  );

  test('a pinch keeps what was under the fingers under them, wherever the camera was panned and zoomed', () {
    const size = Size(402, 874);
    const camera = GearCamera(yawDeg: 12, zoom: 1.5, panX: 0.1, panY: -0.2);
    const from = Offset(120, 300);
    const to = Offset(150, 280);
    final pinched = camera.pinchedBy(from: from, to: to, factor: 2, size: size);
    // Where a point stands, in the view's heights right and up of its centre, is the camera's pan
    // plus its own offset times the zoom: so the offset of the one under `from` before...
    final fromX = (from.dx - size.width / 2) / size.height;
    final fromY = (size.height / 2 - from.dy) / size.height;
    final offsetX = (fromX - camera.panX) / camera.zoom;
    final offsetY = (fromY - camera.panY) / camera.zoom;
    // ...puts it under `to` after.
    expect(
      pinched.panX + offsetX * pinched.zoom,
      closeTo((to.dx - size.width / 2) / size.height, 1e-12),
    );
    expect(
      pinched.panY + offsetY * pinched.zoom,
      closeTo((size.height / 2 - to.dy) / size.height, 1e-12),
    );
    expect(pinched.zoom, 3);
    expect(pinched.yawDeg, 12);
    // And the zoom stays between its stops, the pan then keeping the same point under them.
    expect(
      camera.pinchedBy(from: from, to: from, factor: 100, size: size).zoom,
      GearCamera.maxZoom,
    );
    expect(
      camera.pinchedBy(from: from, to: from, factor: 0.01, size: size).zoom,
      GearCamera.minZoom,
    );
  });

  testWidgets(
    'a double tap takes the eye back to where it started, and is not taken for a tap',
    (tester) async {
      const start = GearCamera(yawDeg: -35, pitchDeg: 15);
      final picks = <GearPick>[];
      final (controller, sent, asked) = await gestured(
        tester,
        camera: start,
        onPick: picks.add,
        answer: (_) => {'node': null, 'group': null},
      );
      expect(controller.camera, start);

      await drag(tester, controller, const Offset(400, 300), const [
        Offset(80, 40),
      ]);
      expect(sent.last, isNot(start));
      await tester.tap(find.byType(GearView));
      await tester.pump(const Duration(milliseconds: 100));
      await tester.tap(find.byType(GearView));
      await tester.pump(const Duration(milliseconds: 500));

      expect(sent.last, start);
      expect(controller.camera, start);
      expect(asked, isEmpty);
      expect(picks, isEmpty);
    },
  );

  testWidgets(
    'a tap asks Swift what is under it, at the view\'s own point, and hands the answer to onPick, nothing included',
    (tester) async {
      final picks = <GearPick>[];
      final (_, sent, asked) = await gestured(
        tester,
        onPick: picks.add,
        answer: (at) => at.dx < 400
            ? {'node': 'club.7i.head', 'group': 'face'}
            : {'node': null, 'group': null},
      );

      await tester.tapAt(const Offset(250, 320));
      // A tap is answered once a double tap's window has passed.
      await tester.pump(const Duration(milliseconds: 500));
      await tester.tapAt(const Offset(600, 100));
      await tester.pump(const Duration(milliseconds: 500));

      expect(asked, const [Offset(250, 320), Offset(600, 100)]);
      expect(picks, const [
        GearPick(node: 'club.7i.head', group: 'face'),
        GearPick(),
      ]);
      expect(sent, isEmpty, reason: 'a tap moves no camera');
    },
  );

  testWidgets(
    'a gesture carries on from the camera setCamera last sent, not from where the view started',
    (tester) async {
      final (controller, sent, _) = await gestured(tester);
      await controller.setCamera(const GearCamera(yawDeg: 90, zoom: 3));
      expect(controller.camera, const GearCamera(yawDeg: 90, zoom: 3));

      final started = await drag(tester, controller, const Offset(400, 300), [
        const Offset(-60, 0),
      ], start: const Offset(-40, 0));
      // From 90°, plus the start's 9° where Flutter turned by it.
      expect(started.yawDeg, anyOf(90, 99));
      expect(sent.last, GearCamera(yawDeg: started.yawDeg + 13.5, zoom: 3));
      expect(controller.camera, sent.last);
    },
  );

  test('paint sends Rust\'s image as it stands, or none to take it off, and frame the nodes it holds the framing to with the seconds', () async {
    final controller = GearViewController(9);
    final calls = <MethodCall>[];
    messenger.setMockMethodCallHandler(controller.channel, (call) async {
      calls.add(call);
      return null;
    });
    addTearDown(
      () => messenger.setMockMethodCallHandler(controller.channel, null),
    );
    // The bytes say which image they are, and no Dart code reads them.
    final rgba = Uint8List.fromList([for (var i = 0; i < 24; i++) i * 10]);

    await controller.paint(
      'club.7i.head',
      'face',
      FaceImageView(width: 3, height: 2, rgba: rgba),
    );
    await controller.paint('club.7i.head', 'face', null);
    await controller.frame([
      'club.7i.head',
    ], duration: const Duration(milliseconds: 400));
    await controller.frame(null);

    expect(
      [for (final call in calls) call.method],
      ['paint', 'paint', 'frame', 'frame'],
    );
    expect(calls[0].arguments, {
      'node': 'club.7i.head',
      'group': 'face',
      'image': {'width': 3, 'height': 2, 'rgba': rgba},
    });
    expect(calls[1].arguments, {
      'node': 'club.7i.head',
      'group': 'face',
      'image': null,
    });
    expect(calls[2].arguments, {
      'nodes': ['club.7i.head'],
      'seconds': 0.4,
    });
    expect(calls[3].arguments, {'nodes': null, 'seconds': 0.0});
  });

  test('the report says which groups are painted, which nodes the framing is held to, and why a waiting paint was not laid', () async {
    final controller = GearViewController(10);
    messenger.setMockMethodCallHandler(controller.channel, (call) async {
      return {
        'drawn': true,
        'nodes': [
          {
            'name': 'club.7i.head',
            'vertexCount': 3,
            'indexCount': 3,
            'shown': true,
            'painted': ['face'],
          },
          {'name': 'club.7i.shaft', 'shown': true, 'painted': <String>[]},
        ],
        'fps': 60.0,
        'frames': 10,
        'box': [0, 0, 0, 1, 1, 1],
        'camera': const GearCamera().toMap(),
        'moving': true,
        'framed': ['club.7i.head'],
        'paintErrors': ['no group sole of a node club.7i.head is drawn'],
      };
    });
    addTearDown(
      () => messenger.setMockMethodCallHandler(controller.channel, null),
    );

    final report = await controller.report();
    expect(report.nodes.first.painted, ['face']);
    expect(report.nodes.last.painted, isEmpty);
    expect(report.framed, ['club.7i.head']);
    expect(report.moving, isTrue);
    expect(report.paintErrors, [
      'no group sole of a node club.7i.head is drawn',
    ]);

    // P28's report, which says none of it, reads as nothing painted and nothing held.
    messenger.setMockMethodCallHandler(controller.channel, (call) async {
      return {
        'drawn': true,
        'nodes': [
          {'name': 'club.7i.head', 'shown': true},
        ],
        'fps': 60.0,
        'frames': 10,
        'box': [0, 0, 0, 1, 1, 1],
        'camera': const GearCamera().toMap(),
      };
    });
    final plain = await controller.report();
    expect(plain.nodes.single.painted, isEmpty);
    expect(plain.framed, isNull);
    expect(plain.paintErrors, isEmpty);
  });
}

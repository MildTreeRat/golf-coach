import 'dart:typed_data';

import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/widgets/gear_view.dart';

// `GearView` and its controller against mocked channels, with no Swift: what crosses when the view is
// made, and what each of Swift's answers becomes in Dart. [M45 P28]
//
// The other half, that Swift reads what crosses and RealityKit draws it, is
// `integration_test/gear_view_test.dart` on the Simulator.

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
            'pitchDeg': 89.0,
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
    expect(report.camera, const GearCamera(pitchDeg: 89, zoom: 2, panY: 0.5));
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
}

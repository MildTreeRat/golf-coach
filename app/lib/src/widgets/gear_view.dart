import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';

/// The golfer's gear in 3D: `GearView.swift`'s RealityKit view, shown through Flutter's own platform
/// view, so no plugin (the M45 plan's C1). [M45 P28]
///
/// Rust makes every mesh and every placement and Swift draws them (C2), so this file holds no
/// geometry: it passes each node's `.gmesh` path and its 16 numbers as Rust wrote them (rule 9), and
/// the camera as gestures leave it (C3), which is a view's state measured in turns and fractions of
/// the view, never in millimetres.

/// One mesh to draw: what a tap's hit-test will answer, the file Rust wrote, and where it stands.
@immutable
class GearViewNode {
  const GearViewNode({required this.name, required this.gmesh, this.matrix});

  /// A node's name, unique in the view.
  final String name;

  /// The `.gmesh` file's path, passed to Swift unread.
  final String gmesh;

  /// Rust's placement, 16 numbers row by row in millimetres (`GearNodeView`'s `in_bag`, `fanned` or
  /// `shelved`). `null` draws the mesh where it was made, which for a club is its own address frame:
  /// how the club view shows it alone.
  final List<double>? matrix;

  Map<String, Object?> toMap() => {
    'name': name,
    'gmesh': gmesh,
    'matrix': matrix,
  };
}

/// Where the eye is (C3), as Swift reads it: turns about what is drawn, a zoom over the distance
/// that frames it all, and a pan in fractions of the view's height.
@immutable
class GearCamera {
  const GearCamera({
    this.yawDeg = 0,
    this.pitchDeg = 0,
    this.zoom = 1,
    this.panX = 0,
    this.panY = 0,
  });

  /// Straight in front of what is drawn, framing all of it: for a club, looking at its face from the
  /// target.
  static const home = GearCamera();

  /// The eye turned about the vertical through the centre, positive toward `+x` (a right-handed
  /// club's heel).
  final double yawDeg;

  /// The eye raised above the centre, positive looking down. Swift stops it at 89° either way.
  final double pitchDeg;

  /// 1 frames everything drawn, and 2 is twice as close. Swift keeps it above zero.
  final double zoom;

  /// What is drawn moved right and up by these fractions of the view's height, so a finger dragged
  /// the view's height moves it one unit.
  final double panX;
  final double panY;

  Map<String, Object?> toMap() => {
    'yawDeg': yawDeg,
    'pitchDeg': pitchDeg,
    'zoom': zoom,
    'panX': panX,
    'panY': panY,
  };

  /// The camera as Swift reports it, which may differ from the one sent where Swift clamped it.
  factory GearCamera.fromMap(Map<Object?, Object?> map) => GearCamera(
    yawDeg: (map['yawDeg']! as num).toDouble(),
    pitchDeg: (map['pitchDeg']! as num).toDouble(),
    zoom: (map['zoom']! as num).toDouble(),
    panX: (map['panX']! as num).toDouble(),
    panY: (map['panY']! as num).toDouble(),
  );

  @override
  bool operator ==(Object other) =>
      other is GearCamera &&
      other.yawDeg == yawDeg &&
      other.pitchDeg == pitchDeg &&
      other.zoom == zoom &&
      other.panX == panX &&
      other.panY == panY;

  @override
  int get hashCode => Object.hash(yawDeg, pitchDeg, zoom, panX, panY);

  @override
  String toString() =>
      'GearCamera(yaw $yawDeg°, pitch $pitchDeg°, zoom $zoom, pan $panX, $panY)';
}

/// What Swift made of one node: the mesh's counts and groups, or why it is not drawn.
@immutable
class GearNodeReport {
  const GearNodeReport({
    required this.name,
    this.vertexCount,
    this.indexCount,
    this.groups = const [],
    this.materials = const [],
    this.error,
  });

  final String name;
  final int? vertexCount;
  final int? indexCount;

  /// The mesh's groups by name, in the file's order.
  final List<String> groups;

  /// Each group's material, in the same order: what P29 paints by.
  final List<String> materials;

  /// Swift's sentence for a file it would not draw. The view's other nodes are drawn regardless.
  final String? error;

  factory GearNodeReport.fromMap(Map<Object?, Object?> map) => GearNodeReport(
    name: map['name']! as String,
    vertexCount: map['vertexCount'] as int?,
    indexCount: map['indexCount'] as int?,
    groups: (map['groups'] as List<Object?>? ?? const []).cast<String>(),
    materials: (map['materials'] as List<Object?>? ?? const []).cast<String>(),
    error: map['error'] as String?,
  );
}

/// The view's own account of itself, for a test to read back.
@immutable
class GearViewReport {
  const GearViewReport({
    required this.drawn,
    required this.nodes,
    required this.fps,
    required this.frames,
    required this.camera,
    required this.box,
  });

  /// True once every node's file has been read and drawn or refused.
  final bool drawn;

  /// One per node, in the order given, once [drawn].
  final List<GearNodeReport> nodes;

  /// RealityKit's updates in the last second: the frame rate, as an indication (C19).
  final double fps;

  /// Every update since the view was made.
  final int frames;

  final GearCamera camera;

  /// The box round every vertex drawn, placed, in the view's millimetres: low `x`, `y`, `z`, then
  /// high. What zoom 1 frames, and where a test sees that a placement landed.
  final List<double> box;

  factory GearViewReport.fromMap(Map<Object?, Object?> map) => GearViewReport(
    drawn: map['drawn']! as bool,
    nodes: [
      for (final node in map['nodes']! as List<Object?>)
        GearNodeReport.fromMap(node! as Map<Object?, Object?>),
    ],
    fps: (map['fps']! as num).toDouble(),
    frames: map['frames']! as int,
    camera: GearCamera.fromMap(map['camera']! as Map<Object?, Object?>),
    box: [
      for (final value in map['box']! as List<Object?>)
        (value! as num).toDouble(),
    ],
  );
}

/// One view's channel, `golf/gear-view/<view id>`, opened when Flutter has made the view.
class GearViewController {
  GearViewController(int viewId)
    : channel = MethodChannel('golf/gear-view/$viewId');

  final MethodChannel channel;

  /// Moves the eye. Swift clamps what would leave no picture, and [report] says what it took.
  Future<void> setCamera(GearCamera camera) =>
      channel.invokeMethod<void>('camera', camera.toMap());

  Future<GearViewReport> report() async {
    final answer = await channel.invokeMapMethod<Object?, Object?>('report');
    return GearViewReport.fromMap(answer!);
  }
}

/// The view itself. Its [nodes] are drawn for the view's life: Flutter hands a platform view its
/// creation parameters once, so a different set of meshes is a new view (a new key).
class GearView extends StatelessWidget {
  const GearView({
    super.key,
    required this.nodes,
    required this.background,
    this.camera = GearCamera.home,
    this.onCreated,
  });

  static const viewType = 'gear-view';

  final List<GearViewNode> nodes;

  /// What is behind the meshes, the screen's own colour.
  final Color background;

  /// Where the eye starts. Later moves go through [GearViewController.setCamera].
  final GearCamera camera;

  final ValueChanged<GearViewController>? onCreated;

  /// The creation parameters as `GearView.swift` reads them.
  @visibleForTesting
  Map<String, Object?> get creationParams => {
    'nodes': [for (final node in nodes) node.toMap()],
    'camera': camera.toMap(),
    'background': background.toARGB32(),
  };

  @override
  Widget build(BuildContext context) => UiKitView(
    viewType: viewType,
    creationParams: creationParams,
    creationParamsCodec: const StandardMessageCodec(),
    onPlatformViewCreated: (id) => onCreated?.call(GearViewController(id)),
  );
}

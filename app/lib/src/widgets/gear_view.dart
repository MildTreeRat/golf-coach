import 'package:flutter/rendering.dart' show PlatformViewHitTestBehavior;
import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';

import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated.dart'
    show Int64List;

import '../core/core_api.dart';

/// The golfer's gear in 3D: `GearView.swift`'s RealityKit view, shown through Flutter's own platform
/// view, so no plugin (the M45 plan's C1). [M45 P28]
///
/// Rust makes every mesh and every placement and Swift draws them (C2), so this file holds no
/// geometry: it passes each node's `.gmesh` path and its 16 numbers as Rust wrote them (rule 9), and
/// the camera as gestures leave it (C3), which is a view's state measured in turns and fractions of
/// the view, never in millimetres. Since P29 it passes each node's paints and words the same way,
/// and `GearLook.swift` draws a material Rust sent nothing for from its own table.
///
/// Since P30 the view answers Flutter's own gestures (C3), since Flutter's integration tests can
/// drive those and cannot drive a native recognizer under a platform view: one finger turns what is
/// drawn, two pinch and pan it, a double tap goes back to where the eye started, and a tap asks
/// Swift what it landed on. The platform view itself takes no pointer (`transparent`), so no tap is
/// lost to it in Flutter's arena.
///
/// Since P31 a view's nodes can move after it is made: [GearViewController.place] sends each node
/// a new placement of Rust's (the bag scene's `in_bag` or `fanned`), and Swift moves them there and
/// draws the eye back to frame them, so the clubs fan out of the bag in one view rather than a new
/// one reading every file again (P28's finding 7). A node can start [GearViewNode.hidden], made but
/// not shown until a placement names it.
///
/// Since P33 an image can be laid over one group of a node ([GearViewController.paint]): the club
/// view's face map, Rust's dots or heat as raw RGBA, passed to Swift as Rust made it, which Swift
/// composites over the group's own surface. And the framing can be held to some of the nodes
/// ([GearViewController.frame]), so the eye can look a club's face in the eye rather than at the
/// whole club.
///
/// Since P37 a head node can carry the golfer's scan ([GearViewNode.scan], C15), which Swift draws
/// in the head's place, inside the node by Rust's fit, or the head's own mesh when the scan will not
/// load. A scan not fitted yet is read and not shown: [GearViewController.measure] answers the box
/// round it, which Rust fits it by, and [GearViewController.fit] sets each fit Rust answers.

/// One mesh to draw: what a tap's hit-test will answer, the file Rust wrote, where it stands, and
/// what it is drawn in.
@immutable
class GearViewNode {
  const GearViewNode({
    required this.name,
    required this.gmesh,
    this.matrix,
    this.paints = const [],
    this.words = const [],
    this.hidden = false,
    this.scan,
  });

  /// Rust's node as it stands in one of its states, [matrix] being that state's placement (or
  /// `null`, a club's own address frame), with its paints and words. [M45 P29] [hidden] for a node
  /// the state has no placement for, such as a club the bag has no opening for. [M45 P31]
  /// [scan] in place of the node's own, for the fit screen's scan on a club whose head draws
  /// another or none. [M45 P37]
  factory GearViewNode.of(
    GearNodeView node, {
    List<double>? matrix,
    bool hidden = false,
    GearScanView? scan,
  }) => GearViewNode(
    name: node.name,
    gmesh: node.gmesh,
    matrix: matrix,
    paints: node.paints,
    words: node.words,
    hidden: hidden,
    scan: scan ?? node.scan,
  );

  /// A node's name, unique in the view.
  final String name;

  /// The `.gmesh` file's path, passed to Swift unread.
  final String gmesh;

  /// Rust's placement, 16 numbers row by row in millimetres (`GearNodeView`'s `in_bag`, `fanned` or
  /// `shelved`). `null` draws the mesh where it was made, which for a club is its own address frame:
  /// how the club view shows it alone.
  final List<double>? matrix;

  /// Rust's colour and finish per material, where a finding gave them (`GearNodeView.paints`).
  final List<GearPaintView> paints;

  /// Rust's words per lettering region (C4), which Swift letters with CoreText.
  final List<GearWordsView> words;

  /// Read and made, but neither drawn, framed nor tapped until [GearViewController.place] names it:
  /// a node the view's first state does not show and a later one does. [M45 P31]
  final bool hidden;

  /// The golfer's scan, drawn in this head's place, or none (`GearNodeView.scan`). [M45 P37]
  final GearScanView? scan;

  /// The bridge's `Int64List` holds `BigInt`s, which the codec cannot send, so a colour crosses as
  /// plain integers.
  static List<int>? _channels(Int64List? rgb) =>
      rgb == null ? null : [for (final channel in rgb) channel.toInt()];

  /// As Swift reads it. A node with no paints or no words leaves the key out, which Swift reads as
  /// none, and so does a node shown, which Swift reads as not hidden. Rust's typed lists cross as plain lists, which the codec reads at any offset (P28's
  /// finding 9), and a finish as its name.
  Map<String, Object?> toMap() => {
    'name': name,
    'gmesh': gmesh,
    'matrix': matrix,
    if (paints.isNotEmpty)
      'paints': [
        for (final paint in paints)
          {
            'material': paint.material,
            'rgb': _channels(paint.rgb),
            'finish': paint.finish?.name,
          },
      ],
    if (words.isNotEmpty)
      'words': [
        for (final these in words)
          {
            'group': these.group,
            'text': these.text,
            'rgb': _channels(these.rgb),
            'uvMin': [...these.uvMin],
            'uvMax': [...these.uvMax],
            'widthMm': these.widthMm,
            'heightMm': these.heightMm,
          },
      ],
    if (hidden) 'hidden': true,
    if (scan case final scan?)
      'scan': {
        'usdz': scan.usdz,
        'fit': switch (scan.fit) {
          final fit? => [...fit],
          null => null,
        },
      },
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

  /// The eye raised above the centre, positive looking down. A turntable: Swift stops it 30° from
  /// level, either way.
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

  /// How far a one-finger drag spins the eye about the vertical: across the view's width is half a
  /// turn, and the picture turns with the finger. P30's, by feel: about half a degree a point on a
  /// phone held upright, as product viewers turn. Pitch tilts at a third of this rate.
  static const degreesPerWidth = 180.0;

  /// The turntable's tilt stop, the same one `GearView.Camera` applies. Kept here so a drag past
  /// it builds up no tilt Swift would not show, which the finger would have to undo before the
  /// picture moved again.
  static const maxPitchDeg = 30.0;

  /// The zooms a pinch stays between: from half the size that frames everything to close enough
  /// that, with a whole club framed, its head is several times a phone's width and a strike on its
  /// face can be told from its neighbour (P33's face map). P30's, estimated from a club's length
  /// against its head's and not measured on a face map, so P33 or P46 revises it.
  static const minZoom = 0.5;
  static const maxZoom = 25.0;

  GearCamera _with({
    double? yawDeg,
    double? pitchDeg,
    double? zoom,
    double? panX,
    double? panY,
  }) => GearCamera(
    yawDeg: yawDeg ?? this.yawDeg,
    pitchDeg: pitchDeg ?? this.pitchDeg,
    zoom: zoom ?? this.zoom,
    panX: panX ?? this.panX,
    panY: panY ?? this.panY,
  );

  /// A point of a view of [size], in logical pixels from its top left, as a pan reads it: right and
  /// up of the view's centre, in the view's heights.
  static Offset _inHeights(Offset at, Size size) => Offset(
    (at.dx - size.width / 2) / size.height,
    (size.height / 2 - at.dy) / size.height,
  );

  /// One finger moved [delta] logical pixels over a view of [size]: a turntable. A finger moving
  /// right turns the face to the right, so the eye goes the other way (yaw toward `-x`). A finger
  /// moving down tips the top toward the viewer, so the eye rises, at a third of that rate, and
  /// the tilt stops at [maxPitchDeg].
  GearCamera turnedBy(Offset delta, Size size) {
    final rate = degreesPerWidth / size.width;
    return _with(
      yawDeg: yawDeg - delta.dx * rate,
      pitchDeg: (pitchDeg + delta.dy * rate / 3).clamp(
        -maxPitchDeg,
        maxPitchDeg,
      ),
    );
  }

  /// Two fingers whose midpoint moved from [from] to [to] (logical pixels from the view's top left)
  /// while they spread by [factor]: what was under the fingers stays under them. So the zoom is
  /// about the fingers and not the view's centre, and fingers that move together and do not spread
  /// pan by P28's rule, a view's height of finger one unit of pan.
  ///
  /// A pan is where the centre of what is drawn stands, in the view's heights, and any point of it
  /// at that depth stands its own offset times the zoom from there. So the point under [from] is
  /// under [to] after the zoom grows by `s` when the pan becomes `to - s * (from - pan)`. Exact at
  /// that depth, and near enough nearer and further for a finger not to feel it.
  GearCamera pinchedBy({
    required Offset from,
    required Offset to,
    required double factor,
    required Size size,
  }) {
    final zoomed = (zoom * factor).clamp(minZoom, maxZoom);
    final s = zoomed / zoom;
    final before = _inHeights(from, size);
    final after = _inHeights(to, size);
    return _with(
      zoom: zoomed,
      panX: after.dx - s * (before.dx - panX),
      panY: after.dy - s * (before.dy - panY),
    );
  }
}

/// What a tap landed on (C3): the node drawn nearest the eye under the finger and the group of it,
/// as Swift found them. Neither where the tap met only the background.
@immutable
class GearPick {
  const GearPick({this.node, this.group});

  /// The node's name, as Rust named it (`GearNodeView.name`).
  final String? node;

  /// The group of the node's mesh the tap met: `face`, `body`, `grip` and the like.
  final String? group;

  factory GearPick.fromMap(Map<Object?, Object?> map) =>
      GearPick(node: map['node'] as String?, group: map['group'] as String?);

  @override
  bool operator ==(Object other) =>
      other is GearPick && other.node == node && other.group == group;

  @override
  int get hashCode => Object.hash(node, group);

  @override
  String toString() => 'GearPick($node, $group)';
}

/// One group of a node as Swift drew it (P29): its surface, where that came from, and its words.
@immutable
class GearSurfaceReport {
  const GearSurfaceReport({
    required this.group,
    required this.material,
    required this.from,
    this.finish,
    required this.rgb,
    required this.metallic,
    required this.roughness,
    this.words,
    this.ink,
    this.texture,
    this.error,
  });

  final String group;
  final String material;

  /// `sent` where Rust sent the material's colour, `finish` where it sent a finish alone, `default`
  /// where Swift's table drew it, and `fallback` for a material the table has no row for.
  final String from;

  /// The finish drawn, where Rust sent one Swift knows.
  final String? finish;

  /// The colour drawn, sRGB 0 to 255.
  final List<int> rgb;
  final double metallic;
  final double roughness;

  /// The words lettered on the group, and their ink, where Rust sent words for it.
  final String? words;
  final List<int>? ink;

  /// The lettering texture's width and height in pixels.
  final List<int>? texture;

  /// Why the words were not lettered: the group is drawn plain.
  final String? error;

  static List<int>? _ints(Object? value) =>
      value == null ? null : (value as List<Object?>).cast<int>();

  factory GearSurfaceReport.fromMap(Map<Object?, Object?> map) =>
      GearSurfaceReport(
        group: map['group']! as String,
        material: map['material']! as String,
        from: map['from']! as String,
        finish: map['finish'] as String?,
        rgb: _ints(map['rgb'])!,
        metallic: (map['metallic']! as num).toDouble(),
        roughness: (map['roughness']! as num).toDouble(),
        words: map['words'] as String?,
        ink: _ints(map['ink']),
        texture: _ints(map['texture']),
        error: map['error'] as String?,
      );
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
    this.surfaces = const [],
    this.shown,
    this.painted = const [],
    this.error,
    this.scan,
  });

  final String name;
  final int? vertexCount;
  final int? indexCount;

  /// The mesh's groups by name, in the file's order.
  final List<String> groups;

  /// Each group's material, in the same order: what P29 paints by.
  final List<String> materials;

  /// Each group as drawn, in the same order (P29).
  final List<GearSurfaceReport> surfaces;

  /// The one group named [group].
  GearSurfaceReport surface(String group) =>
      surfaces.singleWhere((surface) => surface.group == group);

  /// Whether it is shown now: false for a node made [GearViewNode.hidden], or hidden by the last
  /// [GearViewController.place]. `null` for a node Swift would not draw. [M45 P31]
  final bool? shown;

  /// The groups an image is laid over now ([GearViewController.paint]), sorted. [M45 P33]
  final List<String> painted;

  /// Swift's sentence for a file it would not draw. The view's other nodes are drawn regardless.
  final String? error;

  /// For a node sent with a scan, what became of it. [M45 P37]
  final GearScanReport? scan;

  factory GearNodeReport.fromMap(Map<Object?, Object?> map) => GearNodeReport(
    name: map['name']! as String,
    vertexCount: map['vertexCount'] as int?,
    indexCount: map['indexCount'] as int?,
    groups: (map['groups'] as List<Object?>? ?? const []).cast<String>(),
    materials: (map['materials'] as List<Object?>? ?? const []).cast<String>(),
    surfaces: [
      for (final surface in map['surfaces'] as List<Object?>? ?? const [])
        GearSurfaceReport.fromMap(surface! as Map<Object?, Object?>),
    ],
    shown: map['shown'] as bool?,
    painted: (map['painted'] as List<Object?>? ?? const []).cast<String>(),
    error: map['error'] as String?,
    scan: switch (map['scan']) {
      final Map<Object?, Object?> scan => GearScanReport.fromMap(scan),
      _ => null,
    },
  );
}

/// A scan as Swift drew it over a head node, or why it drew the head's own mesh. [M45 P37]
@immutable
class GearScanReport {
  const GearScanReport({
    required this.usdz,
    this.box,
    this.placed = false,
    this.vertexCount,
    this.error,
  });

  final String usdz;

  /// The box round its vertices in its own units, low corner then high: what
  /// [GearViewController.measure] answers. `null` when it did not load.
  final List<double>? box;

  /// Shown, by a fit: false for a scan not fitted yet, which is read and not shown.
  final bool placed;

  final int? vertexCount;

  /// Why it did not load, in which case the head's own mesh is drawn.
  final String? error;

  factory GearScanReport.fromMap(Map<Object?, Object?> map) => GearScanReport(
    usdz: map['usdz']! as String,
    box: switch (map['box']) {
      final List<Object?> box => [for (final v in box) (v! as num).toDouble()],
      _ => null,
    },
    placed: map['placed'] as bool? ?? false,
    vertexCount: map['vertexCount'] as int?,
    error: map['error'] as String?,
  );
}

/// The view's own account of itself, for a test to read back.
@immutable
class GearViewReport {
  const GearViewReport({
    required this.drawn,
    this.environment = false,
    this.environmentNote,
    required this.nodes,
    required this.fps,
    required this.frames,
    required this.camera,
    required this.box,
    this.moving = false,
    this.framed,
    this.paintErrors = const [],
  });

  /// True once every node's file has been read and drawn or refused.
  final bool drawn;

  /// True when the view is lit by `GearLook.swift`'s studio, which iOS 18 and later can make, and
  /// false where only the lights that travel with the eye light it (P29).
  final bool environment;

  /// Why there is no studio, where there is none.
  final String? environmentNote;

  /// One per node, in the order given, once [drawn].
  final List<GearNodeReport> nodes;

  /// RealityKit's updates in the last second: the frame rate, as an indication (C19).
  final double fps;

  /// Every update since the view was made.
  final int frames;

  final GearCamera camera;

  /// The box round every vertex drawn, placed, in the view's millimetres: low `x`, `y`, `z`, then
  /// high. What zoom 1 frames, and where a test sees that a placement landed. While [moving], the
  /// box on its way.
  final List<double> box;

  /// True from a [GearViewController.place] until the framing has reached the box round what it
  /// shows, which is when the models have reached their placements too. [M45 P31] And from a
  /// [GearViewController.frame] until it has reached its box. [M45 P33]
  final bool moving;

  /// The nodes the framing is held to by the last [GearViewController.frame], sorted, or `null`
  /// for everything shown. [M45 P33]
  final List<String>? framed;

  /// Why a [GearViewController.paint] sent before the view had drawn could not be laid once it
  /// had: one sent after is refused at once instead. [M45 P33]
  final List<String> paintErrors;

  factory GearViewReport.fromMap(Map<Object?, Object?> map) => GearViewReport(
    drawn: map['drawn']! as bool,
    environment: map['environment'] as bool? ?? false,
    environmentNote: map['environmentNote'] as String?,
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
    moving: map['moving'] as bool? ?? false,
    framed: (map['framed'] as List<Object?>?)?.cast<String>(),
    paintErrors: (map['paintErrors'] as List<Object?>? ?? const [])
        .cast<String>(),
  );
}

/// One view's channel, `golf/gear-view/<view id>`, opened when Flutter has made the view.
class GearViewController {
  GearViewController(int viewId, {this._camera = GearCamera.home})
    : channel = MethodChannel('golf/gear-view/$viewId');

  final MethodChannel channel;

  GearCamera _camera;

  /// The camera last sent, or the one the view started with: where the next gesture starts from,
  /// so that a gesture after a [setCamera] carries on from it. As sent, which Swift may have
  /// clamped; [report] says what it took. [M45 P30]
  GearCamera get camera => _camera;

  /// Moves the eye. Swift clamps what would leave no picture, and [report] says what it took.
  Future<void> setCamera(GearCamera camera) {
    _camera = camera;
    return channel.invokeMethod<void>('camera', camera.toMap());
  }

  /// What is drawn at [at], in logical pixels from the view's top left: Swift casts the eye's ray
  /// through it. [M45 P30]
  Future<GearPick> hit(Offset at) async {
    final answer = await channel.invokeMapMethod<Object?, Object?>('hit', {
      'x': at.dx,
      'y': at.dy,
    });
    return GearPick.fromMap(answer!);
  }

  /// Moves each node named in [placements] to its 16 numbers (Rust's, row by row, as a node's
  /// `matrix`) over [duration] and shows it, and hides every node not named; the framing follows to
  /// the box round what is then shown. **The camera stays as it was**: zoom 1 then frames the new
  /// box, and a screen that wants its own starting eye for the new state sends it. Sent before the
  /// view has drawn, it is applied once it has, at once. [M45 P31]
  Future<void> place(
    Map<String, List<double>> placements, {
    Duration duration = Duration.zero,
  }) => channel.invokeMethod<void>('place', {
    'placements': [
      for (final MapEntry(:key, :value) in placements.entries)
        {'name': key, 'matrix': value},
    ],
    'seconds': duration.inMicroseconds / Duration.microsecondsPerSecond,
  });

  /// Lays [image] over [group] of the node named [node], composited over the group's own surface,
  /// or with `null` draws the group as it was made again. The image is Rust's, passed as it stands
  /// (rule 9): RGBA8 with straight alpha over the group's whole UV square, row 0 its top (`v = 1`),
  /// which is how `face_map` paints a face. Refused (a `PlatformException`) for an image whose bytes
  /// are not its size, or a node or group the view did not draw; sent before the view has drawn, it
  /// is laid once it has, and a failure then is in [GearViewReport.paintErrors]. [M45 P33]
  Future<void> paint(String node, String group, FaceImageView? image) =>
      channel.invokeMethod<void>('paint', {
        'node': node,
        'group': group,
        'image': image == null
            ? null
            : {
                'width': image.width.toInt(),
                'height': image.height.toInt(),
                'rgba': image.rgba,
              },
      });

  /// Holds the framing to the nodes named, moving it there over [duration], or with `null` to
  /// everything shown again. It holds through every later [place] until the next call, and zoom 1
  /// then frames those nodes alone, seen from the front. **The camera stays as it was**, as after
  /// a [place]. Sent before the view has drawn, the first box is the held one. [M45 P33]
  Future<void> frame(
    List<String>? nodes, {
    Duration duration = Duration.zero,
  }) => channel.invokeMethod<void>('frame', {
    'nodes': nodes,
    'seconds': duration.inMicroseconds / Duration.microsecondsPerSecond,
  });

  /// The box round the scan drawn over [node], in the scan's own units, low corner then high: six
  /// numbers to hand Rust's `fit_scan` unparsed. Asked before the view has drawn, it answers once it
  /// has. Refused (a `PlatformException`) for a node with no scan, or one whose scan did not load.
  /// [M45 P37]
  Future<List<double>> measure(String node) async {
    final answer = await channel.invokeListMethod<Object?>('measure', {
      'node': node,
    });
    return [for (final v in answer!) (v! as num).toDouble()];
  }

  /// Sets the scan drawn over [node] to Rust's [matrix] (a `GearScanView.fit`, 16 numbers row by row
  /// inside the node) and shows it. **The framing stays as it was**, so a nudge is seen as the head
  /// moving on the shaft; [frame] moves it. Refused for a node with no scan. [M45 P37]
  Future<void> fit(String node, List<double> matrix) =>
      channel.invokeMethod<void>('fit', {
        'node': node,
        'matrix': [...matrix],
      });

  Future<GearViewReport> report() async {
    final answer = await channel.invokeMapMethod<Object?, Object?>('report');
    return GearViewReport.fromMap(answer!);
  }
}

/// The view itself. Its [nodes] are drawn for the view's life: Flutter hands a platform view its
/// creation parameters once, so a different set of meshes is a new view (a new key). The same
/// meshes placed differently are [GearViewController.place] (P31).
class GearView extends StatefulWidget {
  const GearView({
    super.key,
    required this.nodes,
    required this.background,
    this.camera = GearCamera.home,
    this.onCreated,
    this.onPick,
  });

  static const viewType = 'gear-view';

  final List<GearViewNode> nodes;

  /// What is behind the meshes, the screen's own colour.
  final Color background;

  /// Where the eye starts, and where a double tap takes it back to. Later moves go through
  /// [GearViewController.setCamera], which gestures call too.
  final GearCamera camera;

  final ValueChanged<GearViewController>? onCreated;

  /// What a tap landed on, once Swift has answered. With none, a tap does nothing. With one, a tap
  /// is asked about once a double tap's window has passed, so a double tap is never taken for two.
  /// [M45 P30]
  final ValueChanged<GearPick>? onPick;

  /// The creation parameters as `GearView.swift` reads them.
  @visibleForTesting
  Map<String, Object?> get creationParams => {
    'nodes': [for (final node in nodes) node.toMap()],
    'camera': camera.toMap(),
    'background': background.toARGB32(),
  };

  @override
  State<GearView> createState() => _GearViewState();
}

/// The gestures (C3), each a new camera sent over the view's channel, and the tap's question.
/// [M45 P30]
class _GearViewState extends State<GearView> {
  GearViewController? _controller;

  /// The pinch's spread at its last update: Flutter's `scale` runs from the gesture's start, and a
  /// finger lifted or added starts it again, so each update applies its own step.
  double _lastScale = 1;

  void _created(int id) {
    final controller = GearViewController(id, camera: widget.camera);
    _controller = controller;
    widget.onCreated?.call(controller);
  }

  void _started(ScaleStartDetails details) => _lastScale = 1;

  void _moved(ScaleUpdateDetails details) {
    final controller = _controller;
    final size = context.size;
    if (controller == null || size == null || size.isEmpty) {
      return;
    }
    final camera = controller.camera;
    if (details.pointerCount < 2) {
      controller.setCamera(camera.turnedBy(details.focalPointDelta, size));
      return;
    }
    final factor = details.scale / _lastScale;
    _lastScale = details.scale;
    controller.setCamera(
      camera.pinchedBy(
        from: details.localFocalPoint - details.focalPointDelta,
        to: details.localFocalPoint,
        factor: factor,
        size: size,
      ),
    );
  }

  void _home() => _controller?.setCamera(widget.camera);

  Future<void> _tapped(TapUpDetails details) async {
    final controller = _controller;
    final onPick = widget.onPick;
    if (controller == null || onPick == null) {
      return;
    }
    final hit = await controller.hit(details.localPosition);
    if (mounted) {
      onPick(hit);
    }
  }

  @override
  Widget build(BuildContext context) => GestureDetector(
    behavior: HitTestBehavior.opaque,
    onScaleStart: _started,
    onScaleUpdate: _moved,
    onDoubleTap: _home,
    onTapUp: widget.onPick == null ? null : _tapped,
    child: UiKitView(
      viewType: GearView.viewType,
      creationParams: widget.creationParams,
      creationParamsCodec: const StandardMessageCodec(),
      // Flutter's gestures above are the view's only ones. Hit, the platform view would join each
      // pointer's arena ahead of them, and win every tap the arena's sweep decides.
      hitTestBehavior: PlatformViewHitTestBehavior.transparent,
      onPlatformViewCreated: _created,
    ),
  );
}

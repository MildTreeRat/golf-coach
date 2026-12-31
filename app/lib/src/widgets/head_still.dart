import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

/// A PNG of one head mesh, drawn by `HeadStill.swift` from that mesh's `.gmesh`.
///
/// The cache key is the file's path: [path] is that file plus `.png`, and a second ask returns the
/// same file. [rendered] is false when the png was already there. A left-handed mesh is already
/// mirrored in the file, so the still is not mirrored again.
class HeadStill {
  const HeadStill({required this.path, required this.rendered});

  /// The PNG.
  final String path;

  /// Whether this ask drew it. False when the cached file was returned.
  final bool rendered;
}

/// What a widget test sets in place of the Simulator, which has no part in the widget suite.
typedef HeadStillFake = Future<HeadStill?> Function(String gmesh);

/// The still of a head mesh. A widget test sets [fake]; the app leaves it null and asks Swift.
class HeadStills {
  static const channel = MethodChannel('golf/head-still');

  /// Set by a widget test. While it is set, [of] does not ask Swift.
  static HeadStillFake? fake;

  /// The still of [gmesh], or null when there is no mesh, the file is missing, or it is not a
  /// mesh. A null or empty path is a node with no mesh, and it does not ask [fake] or Swift.
  static Future<HeadStill?> of(String? gmesh) async {
    if (gmesh == null || gmesh.isEmpty) return null;
    final fake = HeadStills.fake;
    if (fake != null) return fake(gmesh);
    final answer = await channel.invokeMapMethod<String, Object?>('still', {
      'gmesh': gmesh,
    });
    if (answer == null) return null;
    final path = answer['path'];
    if (path is! String || path.isEmpty) return null;
    return HeadStill(path: path, rendered: answer['rendered'] == true);
  }
}

/// The head still, once [HeadStills.of] has answered.
///
/// The list that holds this builds without waiting: the first frame has no picture, and the png
/// is shown when the future completes. A null or empty [gmesh] is a club with no head node, which
/// is no picture and does not ask. A missing file is omitted, the same as no picture.
///
/// [size] is the square, [side] unless a caller passes another. A past-club still keeps [side].
/// A club line passes [rowSide]. [padding] sits outside the picture and is omitted with it, so a
/// line with no head has no gap where the picture was. The past-club still keeps the gap under
/// the picture. [M53 P2]
class HeadStillView extends StatefulWidget {
  const HeadStillView({
    super.key,
    required this.gmesh,
    this.size = side,
    this.padding = const EdgeInsets.only(bottom: 8),
  });

  /// The head's `.gmesh`, or null when the scene drew no head.
  final String? gmesh;

  /// Square, like the picture `HeadStill.swift` draws. [side] for a past club, [rowSide] on a line.
  final double size;

  /// Outside the picture. Omitted when there is no picture.
  final EdgeInsets padding;

  /// The past-club still, large enough to read the head.
  static const side = 96.0;

  /// The club line's still (M53 D3).
  static const rowSide = 40.0;

  @override
  State<HeadStillView> createState() => _HeadStillViewState();
}

class _HeadStillViewState extends State<HeadStillView> {
  String? _path;
  int _ask = 0;

  @override
  void initState() {
    super.initState();
    _load();
  }

  @override
  void didUpdateWidget(HeadStillView oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.gmesh != widget.gmesh) {
      // The previous head must not stay up while the next png is asked for.
      _path = null;
      _load();
    }
  }

  Future<void> _load() async {
    final ask = ++_ask;
    final still = await HeadStills.of(widget.gmesh);
    if (!mounted || ask != _ask) return;
    final path = still?.path;
    final next = path == null || path.isEmpty ? null : path;
    if (next == _path) return;
    setState(() => _path = next);
  }

  @override
  Widget build(BuildContext context) {
    final path = _path;
    if (path == null) return const SizedBox.shrink();
    return Padding(
      padding: widget.padding,
      child: Image.file(
        File(path),
        key: ValueKey(('head-still', path)),
        width: widget.size,
        height: widget.size,
        fit: BoxFit.contain,
        gaplessPlayback: true,
        // A png that cannot be shown is omitted. The words around it stay.
        errorBuilder: (context, error, _) => const SizedBox.shrink(),
      ),
    );
  }
}

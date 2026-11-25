import 'package:flutter/material.dart';

import '../core/core_api.dart';
import '../widgets/gear_view.dart';

/// One club alone, as the bag screen opens it from the fanned row, its row in the list, or the
/// past-clubs shelf (the M45 plan's D7 and D14). [M45 P31]
///
/// **The frame the club view is built in, and only that**: Rust's words for the club and its head
/// and shaft drawn where they were made, in the club's own address frame (`GearViewNode.matrix`
/// `null`), so it stands as at address with its face toward the eye. P33 adds the two drawers and
/// the Actual / Impact toggle (D8 to D10) here, opened with [club]'s `club` and `recorded_at` as the
/// facade's `club_view_specs`, `club_view_stats` and `face_map` take them.
///
/// A club Rust did not draw has no node, and the screen shows its words alone: its row's line says
/// why it is not drawn.
class ClubScreen extends StatelessWidget {
  const ClubScreen({super.key, required this.club, required this.nodes});

  /// The club as the bag scene named it, in the bag or on the shelf.
  final SceneClubView club;

  /// Its head and shaft as the bag scene made them, none when it is not drawn.
  final List<GearNodeView> nodes;

  /// Where the eye starts: round toward the toe and a little above, so the head reads as a shape
  /// and the face is still in view. The view of a head P29's and P30's tests drew, chosen by eye.
  static const camera = GearCamera(yawDeg: -35, pitchDeg: 15);

  @override
  Widget build(BuildContext context) {
    final background = Theme.of(context).colorScheme.surfaceContainer;
    return Scaffold(
      appBar: AppBar(title: Text(club.club)),
      body: SafeArea(
        child: Column(
          children: [
            ListTile(
              title: Text(club.title),
              subtitle: Text([club.dates, ?club.note].join('\n')),
            ),
            if (nodes.isNotEmpty)
              Expanded(
                child: GearView(
                  nodes: [for (final node in nodes) GearViewNode.of(node)],
                  background: background,
                  camera: camera,
                ),
              ),
          ],
        ),
      ),
    );
  }
}

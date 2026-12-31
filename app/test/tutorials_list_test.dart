import 'dart:io';

import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/rust/frb_generated.dart';

import 'challenge_test.dart' show hostBridge;

// The phone reads P1's table through `listTutorials`. Titles come from the rows,
// and Dart under `lib/` (generated bindings aside) holds no second list of them
// (the M56 plan's D14 and C8). [M56 P2]

/// Titles that already appear as screen copy on this clone, so their presence
/// in `lib/` is not a second tutorial list.
const _titlesAlreadyOnScreen = {
  'Who is swinging',
  'Your bag',
  'Launch monitor',
  'Impact tape',
  'Foot powder',
  'Towel',
  'Tempo',
  'Scoreboard',
  'Club grades',
  'Bag, ball, and gear',
};

void main() {
  setUpAll(
    () async => RustLib.init(externalLibrary: ExternalLibrary.open(hostBridge)),
  );

  test('listTutorials returns the sixteen rows, and Dart holds no second list of titles', () async {
    const core = RustCore();
    final rows = await core.listTutorials();

    expect(rows, hasLength(16));
    expect(
      [for (final row in rows) row.id],
      [
        'getting_started',
        'setup_golfer',
        'setup_bag',
        'launch_monitor',
        'impact_tape',
        'foot_powder',
        'towel',
        'low_point_method',
        'record_session',
        'tempo',
        'improve_ladder',
        'skip_library',
        'profile_scoreboard',
        'club_grades',
        'bag_ball_gear',
        'settings_export_golfers',
      ],
    );
    for (final row in rows) {
      expect(row.clip, '${row.id}.mp4');
      expect(row.title, isNotEmpty);
      expect(row.group, isNotEmpty);
    }
    expect(rows.first.title, 'Getting started');
    expect(rows.first.group, 'Getting started');
    expect(rows.first.clip, 'getting_started.mp4');

    final dart = StringBuffer();
    await for (final entity in Directory('lib').list(recursive: true)) {
      if (entity is! File || !entity.path.endsWith('.dart')) continue;
      if (entity.path.contains(
            '${Platform.pathSeparator}rust${Platform.pathSeparator}',
          ) ||
          entity.path.contains('/rust/')) {
        continue;
      }
      dart.write(await entity.readAsString());
    }
    final source = dart.toString();
    for (final row in rows) {
      expect(
        source.contains(row.clip),
        isFalse,
        reason: 'Dart holds a second copy of ${row.clip}',
      );
      if (_titlesAlreadyOnScreen.contains(row.title)) continue;
      expect(
        source.contains("'${row.title}'") || source.contains('"${row.title}"'),
        isFalse,
        reason: 'Dart holds a second copy of the title ${row.title}',
      );
    }
  });
}

import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/widgets/head_still.dart';

// `HeadStills` against the fake a widget test sets, with no Swift and no Simulator. The render,
// the cache and a missing file are `integration_test/head_still_test.dart`.

void main() {
  tearDown(() => HeadStills.fake = null);

  test('a node with no mesh is no path, and the fake is not asked', () async {
    var asked = 0;
    HeadStills.fake = (gmesh) async {
      asked++;
      return HeadStill(path: '$gmesh.png', rendered: true);
    };

    expect(await HeadStills.of(null), isNull);
    expect(await HeadStills.of(''), isNull);
    expect(asked, 0);
  });

  test('the fake answers, so a widget test needs no Simulator', () async {
    HeadStills.fake = (gmesh) async =>
        HeadStill(path: '$gmesh.png', rendered: true);

    final still = await HeadStills.of('/meshes/head.gmesh');

    expect(still?.path, '/meshes/head.gmesh.png');
    expect(still?.rendered, isTrue);
  });

  test('a fake with no still answers no path', () async {
    HeadStills.fake = (_) async => null;

    expect(await HeadStills.of('/missing.gmesh'), isNull);
  });
}

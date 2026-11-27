import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/widgets/finding_list.dart';

// `FindingList` alone, over findings worded as `golf_core::reports::profile` words them. [M45 P38]
//
// The whole gear flow on the Simulator (the M45 plan's P38 finding 2) was the first to list one metric
// twice: twelve shots of the 7 iron established a bias in `face_to_path_deg` and its scatter, and the
// list's build threw on the two entries' one key. Rust ranks a metric's bias before its scatter, so
// the first keeps the key every other test finds it by, and the second is `-2`.

void main() {
  const bias = FindingView(
    metric: 'face_to_path_deg',
    text: 'weakness, bias: the mean is off target by 2.10 times the tolerance of 1.5',
  );
  const scatter = FindingView(
    metric: 'face_to_path_deg',
    text: 'weakness, scatter: the sd is 1.40 times the tolerance of 1.5',
  );
  const carry = FindingView(
    metric: 'carry_distance_yds',
    text: 'weakness, scatter: the sd is 1.20 times the tolerance of 5',
  );

  Future<void> pump(WidgetTester tester, List<FindingView> weaknesses) =>
      tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: FindingList(strengths: const [], weaknesses: weaknesses),
          ),
        ),
      );

  Finder inside(String key, Finder what) =>
      find.descendant(of: find.byKey(ValueKey(key)), matching: what);

  testWidgets('a metric listed twice draws both entries, the first under the metric\'s key and the second '
      'under -2, in Rust\'s order', (tester) async {
    await pump(tester, const [bias, scatter, carry]);
    expect(tester.takeException(), isNull);
    expect(
      inside('weakness-face_to_path_deg', find.text(bias.text)),
      findsOneWidget,
    );
    expect(
      inside('weakness-face_to_path_deg-2', find.text(scatter.text)),
      findsOneWidget,
    );
    expect(
      inside('weakness-carry_distance_yds', find.text(carry.text)),
      findsOneWidget,
    );
    expect(
      tester.getTopLeft(find.text(bias.text)).dy,
      lessThan(tester.getTopLeft(find.text(scatter.text)).dy),
    );
  });

  testWidgets('a metric listed once keeps the key it always had', (
    tester,
  ) async {
    await pump(tester, const [carry]);
    expect(find.byKey(const ValueKey('weakness-carry_distance_yds')), findsOne);
    expect(
      find.byKey(const ValueKey('weakness-carry_distance_yds-2')),
      findsNothing,
    );
  });
}

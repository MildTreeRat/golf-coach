import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/phone/phone.dart';
import 'package:golf_app/src/ui/theme.dart';

import 'fakes.dart';
import 'record_test.dart';

// The Tempo bar on Record (M51 P5, D2, D6, D7).
//
// The button sits between the scrolling cap and the capture frame. On, the
// same bar offers Generic, Yours when the schedule says it exists, and
// Slower and Faster. A refused pace tap leaves the count. The click is not
// logged: Record is shown, so the settle elapses the start beep, and a line
// in `calls` would fail the assertion (P6). Nothing is stored.

Finder tempo() => find.byKey(const ValueKey('tempo'));

Finder word(String key) => find.byKey(ValueKey('tempo-$key'));

/// The bar is the column's middle child: under the cap, over the frame, and
/// in neither of them.
void expectBetween(WidgetTester tester) {
  final cap = tester.getRect(find.byKey(const ValueKey('record-cap')));
  final bar = tester.getRect(find.byKey(const ValueKey('tempo-bar')));
  final frame = tester.getRect(find.byKey(const ValueKey('capture-page')));
  expect(bar.top, closeTo(cap.bottom, 0.5));
  expect(frame.top, closeTo(bar.bottom, 0.5));
  expect(bar.height, greaterThanOrEqualTo(touchTarget));
  expect(
    find.descendant(
      of: find.byKey(const ValueKey('record-cap')),
      matching: tempo(),
    ),
    findsNothing,
  );
  expect(
    find.descendant(
      of: find.byKey(const ValueKey('capture-page')),
      matching: tempo(),
    ),
    findsNothing,
  );
  expect(tester.getRect(shutter()).top, greaterThan(bar.bottom));
}

void expectTarget(WidgetTester tester, String key) {
  final size = tester.getSize(find.byKey(ValueKey(key)));
  expect(size.width, greaterThanOrEqualTo(touchTarget), reason: key);
  expect(size.height, greaterThanOrEqualTo(touchTarget), reason: key);
}

void expectEditorGone() {
  expect(word('generic'), findsNothing);
  expect(word('yours'), findsNothing);
  expect(word('slower'), findsNothing);
  expect(word('faster'), findsNothing);
}

/// Holds the shutter's camera open, which is a photo in flight.
class _HeldCamera extends FakePhone {
  final Completer<Photo?> gate = Completer<Photo?>();

  @override
  Future<Photo?> takePhoto({CameraOverlay overlay = CameraOverlay.screen}) {
    calls.add('takePhoto ${overlay.name}');
    return gate.future;
  }
}

void main() {
  testWidgets(
    'the button sits between the cap and the frame, and off has no editor',
    (tester) async {
      final core = recordCore();
      await pumpRecord(tester, core, FakePhone());

      expectBetween(tester);
      expectTarget(tester, 'tempo');
      expect(tester.widget(tempo()), isA<TextButton>());
      expectEditorGone();
      expect(find.text('Tempo'), findsOneWidget);
      // Not asked until the golfer turns it on, and not a fourth capture.
      expect(core.tempoAsked, isEmpty);
      expect(
        find.descendant(
          of: find.byKey(const ValueKey('record-cap')),
          matching: find.byType(SwitchListTile),
        ),
        findsNWidgets(3),
      );
      expect(
        find.descendant(
          of: find.byKey(const ValueKey('capture-shutter')),
          matching: shutter(),
        ),
        findsOneWidget,
      );
      expect(tester.getSize(shutter()).width, greaterThanOrEqualTo(88));
      expect(find.byKey(const ValueKey('session-strip')), findsNothing);
    },
  );

  testWidgets('the bar stays put while the cap scrolls', (tester) async {
    final core = recordCore();
    core.captures = [
      for (var i = 0; i < 12; i++)
        CaptureView(
          id: 'c$i',
          label: 'Capture $i',
          prompt: 'Prompt $i',
          rank: i,
        ),
    ];
    await pumpRecord(tester, core, FakePhone());

    expectBetween(tester);
    final bar = tester.getRect(find.byKey(const ValueKey('tempo-bar')));
    final header = tester.getTopLeft(
      find.byKey(const ValueKey('record-header')),
    );
    await tester.drag(
      find.byKey(const ValueKey('record-header')),
      const Offset(0, -80),
    );
    await tester.pump();

    expect(tester.getRect(find.byKey(const ValueKey('tempo-bar'))), bar);
    expect(
      tester.getTopLeft(find.byKey(const ValueKey('record-header'))).dy,
      lessThan(header.dy),
    );
    expectBetween(tester);
  });

  testWidgets('each tap flips it, including while a photo is in flight', (
    tester,
  ) async {
    final core = recordCore();
    final phone = _HeldCamera();
    await pumpRecord(tester, core, phone);
    final before = List.of(phone.calls);

    await tester.tap(tempo());
    await tester.pumpAndSettle();
    expect(tester.widget(tempo()), isA<FilledButton>());
    expect(word('generic'), findsOneWidget);
    expect(word('slower'), findsOneWidget);
    expect(word('faster'), findsOneWidget);
    expect(word('yours'), findsNothing);
    expect(find.byKey(const ValueKey('session-strip')), findsNothing);
    expect(phone.calls, before);

    await tester.tap(tempo());
    await tester.pumpAndSettle();
    expect(tester.widget(tempo()), isA<TextButton>());
    expectEditorGone();

    // The switches and the shutter are held for the photo. Tempo is not.
    await tester.tap(shutter());
    await tester.pump();
    expect(buttonAt(tester, shutter()).onPressed, isNull);
    expect(
      tester
          .widget<SwitchListTile>(
            find.byKey(const ValueKey('capture-switch-launch_monitor')),
          )
          .onChanged,
      isNull,
    );
    expect(buttonAt(tester, tempo()).onPressed, isNotNull);

    await tester.tap(tempo());
    await tester.pumpAndSettle();
    expect(word('generic'), findsOneWidget);
    expect(buttonAt(tester, shutter()).onPressed, isNull);
    // The camera is the only new line in `calls`. The click is not logged.
    expect(phone.calls, [...before, 'takePhoto screen']);

    phone.gate.complete(null);
    await tester.pumpAndSettle();
  });

  testWidgets(
    'Yours follows yoursExists, and a refused pace tap leaves the count',
    (tester) async {
      const cycle = TempoBeeps(
        startMs: 0,
        topMs: 800,
        contactMs: 1100,
        pauseMs: 3000,
      );
      final core = recordCore();
      core.tempoPatternAnswer = const TempoPattern(
        yoursExists: false,
        beeps: cycle,
      );
      final phone = FakePhone();
      await pumpRecord(tester, core, phone);
      final before = List.of(phone.calls);

      await tester.tap(tempo());
      await tester.pumpAndSettle();
      expect(core.tempoAsked.single, (
        playerId: 'aaron',
        source: TempoSource.generic,
        steps: 0,
      ));

      core.tempoAnswers.add(
        const TempoPattern(yoursExists: false, beeps: cycle),
      );
      await tester.tap(word('slower'));
      await tester.pumpAndSettle();
      expect(core.tempoAsked.last.steps, 1);

      // The step was asked and refused. The choice appears anyway, and the
      // count stays at the step that was armed.
      core.tempoAnswers.add(const TempoPattern(beeps: null, yoursExists: true));
      await tester.tap(word('slower'));
      await tester.pumpAndSettle();
      expect(core.tempoAsked.last, (
        playerId: 'aaron',
        source: TempoSource.generic,
        steps: 2,
      ));
      expect(word('yours'), findsOneWidget);
      expect(tester.widget(word('generic')), isA<FilledButton>());
      expect(tester.widget(word('yours')), isA<TextButton>());

      // Later answers keep the choice. The default from here is a cycle.
      core.tempoPatternAnswer = const TempoPattern(
        yoursExists: true,
        beeps: cycle,
      );
      await tester.tap(word('faster'));
      await tester.pumpAndSettle();
      expect(core.tempoAsked.last.steps, 0);

      core.tempoAnswers.add(
        const TempoPattern(yoursExists: true, beeps: cycle),
      );
      await tester.tap(word('yours'));
      await tester.pumpAndSettle();
      expect(core.tempoAsked.last, (
        playerId: 'aaron',
        source: TempoSource.yours,
        steps: 0,
      ));
      expect(tester.widget(word('yours')), isA<FilledButton>());
      expect(tester.widget(word('generic')), isA<TextButton>());

      for (final key in [
        'tempo',
        'tempo-generic',
        'tempo-yours',
        'tempo-slower',
        'tempo-faster',
      ]) {
        expectTarget(tester, key);
      }

      core.tempoAnswers.add(
        const TempoPattern(yoursExists: true, beeps: cycle),
      );
      await tester.tap(word('slower'));
      await tester.pumpAndSettle();
      expect(core.tempoAsked.last, (
        playerId: 'aaron',
        source: TempoSource.yours,
        steps: 1,
      ));

      final asked = core.tempoAsked.length;
      await tester.tap(tempo());
      await tester.pumpAndSettle();
      expectEditorGone();
      expect(core.tempoAsked, hasLength(asked));

      // Off kept the aim, so coming back does not ask again, and the next
      // pace tap is still Yours at the count that survived.
      await tester.tap(tempo());
      await tester.pumpAndSettle();
      expect(tester.widget(word('yours')), isA<FilledButton>());
      expect(core.tempoAsked, hasLength(asked));

      await tester.tap(word('faster'));
      await tester.pumpAndSettle();
      expect(core.tempoAsked.last, (
        playerId: 'aaron',
        source: TempoSource.yours,
        steps: 0,
      ));

      await tester.tap(word('generic'));
      await tester.pumpAndSettle();
      expect(core.tempoAsked.last.source, TempoSource.generic);
      expect(core.tempoAsked.last.steps, 0);
      expect(tester.widget(word('generic')), isA<FilledButton>());

      expect(
        find.descendant(
          of: find.byKey(const ValueKey('record-cap')),
          matching: find.byType(SwitchListTile),
        ),
        findsNWidgets(3),
      );
      expect(buttonAt(tester, shutter()).onPressed, isNotNull);
      expect(find.byKey(const ValueKey('session-strip')), findsNothing);
      expect(core.recorded, isEmpty);
      expect(phone.calls, before);
      expectBetween(tester);
    },
  );
}

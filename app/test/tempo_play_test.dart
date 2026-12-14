import 'dart:async';
import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/phone/phone.dart';
import 'package:golf_app/src/screens/record_screen.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:golf_app/src/ui/shell.dart';
import 'package:golf_app/src/ui/theme.dart';

import 'fakes.dart';
import 'record_test.dart';
import 'tempo_toggle_test.dart';

// Tempo plays on Record and pauses on leaving (M51 P6, D8, D9).
//
// The shell says whether Record is the page shown. On, and showing, the
// clock calls the sink: three offsets, the pause, then the start again.
// The camera opening does not stop it. Another tab does. The toggle, the
// source and the pace survive that tab and die with the shell. Nothing is
// stored. The sink is the list this file passes in.

const _cycle = TempoBeeps(
  startMs: 0,
  topMs: 800,
  contactMs: 1100,
  pauseMs: 3000,
);

/// 800 ms, as the clock arms it: one millisecond, once, in microseconds.
const _topUs = 800000;
const _contactUs = 1100000;
const _repeatUs = 4100000;

class _HeldCamera extends FakePhone {
  final Completer<Photo?> gate = Completer<Photo?>();

  @override
  Future<Photo?> takePhoto({CameraOverlay overlay = CameraOverlay.screen}) {
    calls.add('takePhoto ${overlay.name}');
    return gate.future;
  }
}

Future<AppModel> _show(
  WidgetTester tester,
  FakeCore core,
  FakePhone phone,
  void Function() onBeep,
) async {
  tester.view
    ..physicalSize = const Size(1170, 2532)
    ..devicePixelRatio = 3;
  addTearDown(tester.view.reset);
  final model = AppModel(core: core, phone: phone, random: Random(1));
  await model.start();
  await _shell(tester, model, onBeep);
  return model;
}

Future<void> _shell(
  WidgetTester tester,
  AppModel model,
  void Function() onBeep,
) async {
  await tester.pumpWidget(
    MaterialApp(
      theme: golfTheme(Brightness.light),
      darkTheme: golfTheme(Brightness.dark),
      themeMode: ThemeMode.dark,
      home: Shell(model: model, onTempoBeep: onBeep),
    ),
  );
  await tester.pumpAndSettle();
}

RecordScreen _record(WidgetTester tester) => tester.widget<RecordScreen>(
  find.byType(RecordScreen, skipOffstage: false),
);

void main() {
  testWidgets(
    'plays while Record is shown, keeps going with the camera open, and pauses on another tab',
    (tester) async {
      final beeps = <int>[];
      final core = recordCore();
      core.tempoPatternAnswer = const TempoPattern(
        yoursExists: false,
        beeps: _cycle,
      );
      final phone = _HeldCamera();
      await _show(tester, core, phone, () {
        beeps.add(tester.binding.clock.now().microsecondsSinceEpoch);
      });
      expect(_record(tester).active, isTrue);

      await tester.tap(tempo());
      await tester.pumpAndSettle();
      expect(beeps, isNotEmpty, reason: 'the start beep, once armed');

      // Off and straight back on, so this cycle starts at the tap rather
      // than during the settle that fetched the pattern.
      await tester.tap(tempo());
      await tester.pump();
      beeps.clear();
      await tester.tap(tempo());
      await tester.pump(const Duration(milliseconds: 4200));

      expect(beeps.length, greaterThanOrEqualTo(4));
      final origin = beeps.first;
      expect(beeps[1] - origin, _topUs);
      expect(beeps[2] - origin, _contactUs);
      expect(beeps[3] - origin, _repeatUs);

      final duringCamera = beeps.length;
      await tester.tap(shutter());
      await tester.pump();
      await tester.pump(const Duration(seconds: 5));
      expect(beeps.length, greaterThan(duringCamera + 2));
      expect(phone.calls, contains('takePhoto screen'));
      expect(_record(tester).active, isTrue);
      expect(tester.widget(tempo()), isA<FilledButton>());

      phone.gate.complete(null);
      await tester.pumpAndSettle();

      await goTo(tester, 'Improve');
      expect(_record(tester).active, isFalse);
      final paused = beeps.length;
      await tester.pump(const Duration(seconds: 10));
      expect(beeps, hasLength(paused), reason: 'another tab pauses');

      await goTo(tester, 'Record');
      expect(_record(tester).active, isTrue);
      expect(beeps.length, greaterThan(paused), reason: 'a fresh cycle');
      expect(tester.widget(tempo()), isA<FilledButton>());
      expect(tester.widget(word('generic')), isA<FilledButton>());
    },
  );

  testWidgets('the source and the pace survive the tab and die with the shell', (
    tester,
  ) async {
    final beeps = <int>[];
    final core = recordCore();
    core.tempoPatternAnswer = const TempoPattern(yoursExists: true, beeps: _cycle);
    final phone = FakePhone();
    final model = await _show(tester, core, phone, () => beeps.add(0));
    final before = List.of(phone.calls);

    await tester.tap(tempo());
    await tester.pumpAndSettle();
    await tester.tap(word('yours'));
    await tester.pumpAndSettle();
    await tester.tap(word('slower'));
    await tester.pumpAndSettle();
    expect(core.tempoAsked.last, (
      playerId: 'aaron',
      source: TempoSource.yours,
      steps: 1,
    ));
    final asked = core.tempoAsked.length;

    await goTo(tester, 'Improve');
    await goTo(tester, 'Record');
    expect(core.tempoAsked, hasLength(asked));
    expect(tester.widget(tempo()), isA<FilledButton>());
    expect(tester.widget(word('yours')), isA<FilledButton>());
    expect(tester.widget(word('generic')), isA<TextButton>());
    expect(phone.calls, before);

    await tester.tap(word('slower'));
    await tester.pumpAndSettle();
    expect(core.tempoAsked.last, (
      playerId: 'aaron',
      source: TempoSource.yours,
      steps: 2,
    ));
    expect(core.calls.where((call) => call.startsWith('setState')), isEmpty);

    final remembered = core.tempoAsked.length;
    final sounding = beeps.length;
    expect(sounding, greaterThan(0));
    await tester.pumpWidget(const SizedBox.shrink());
    await _shell(tester, model, () => beeps.add(0));
    expect(tester.widget(tempo()), isA<TextButton>());
    expectEditorGone();
    expect(core.tempoAsked, hasLength(remembered));
    await tester.pump(const Duration(seconds: 5));
    expect(beeps, hasLength(sounding), reason: 'the new shell is off');
  });

  testWidgets(
    'a missing pattern plays nothing, Yours absent stops the cycle, and a refused pace does not',
    (tester) async {
      final beeps = <int>[];
      final core = recordCore();
      core.tempoPatternAnswer = const TempoPattern(
        beeps: null,
        yoursExists: false,
      );
      await _show(tester, core, FakePhone(), () {
        beeps.add(tester.binding.clock.now().microsecondsSinceEpoch);
      });

      await tester.tap(tempo());
      await tester.pumpAndSettle();
      await tester.pump(const Duration(seconds: 5));
      expect(beeps, isEmpty, reason: 'no distribution, no schedule');
      expect(tester.widget(tempo()), isA<FilledButton>());

      // A running cycle, then Yours answers nothing. The old top must not fire.
      // The missing answer left an aim, so the next ask is Generic, not the toggle.
      const far = TempoBeeps(
        startMs: 0,
        topMs: 5000,
        contactMs: 8000,
        pauseMs: 3000,
      );
      core.tempoPatternAnswer = const TempoPattern(
        yoursExists: true,
        beeps: far,
      );
      await tester.tap(word('generic'));
      await tester.pumpAndSettle();
      beeps.clear();
      await tester.tap(tempo());
      await tester.pump();
      await tester.tap(tempo());
      // A zero delay does not flush until time moves.
      await tester.pump(const Duration(milliseconds: 1));
      expect(
        beeps,
        hasLength(1),
        reason: 'the start of the cycle Yours will stop',
      );

      core.tempoAnswers.add(const TempoPattern(beeps: null, yoursExists: false));
      await tester.tap(word('yours'));
      await tester.pumpAndSettle();
      final stopped = beeps.length;
      await tester.pump(const Duration(seconds: 6));
      expect(beeps, hasLength(stopped));
      expect(word('yours'), findsNothing);

      // Back to a cycle whose top is far enough that settling cannot reach it.
      // A refused Slower leaves that cycle running.
      const slow = TempoBeeps(
        startMs: 0,
        topMs: 4000,
        contactMs: 5000,
        pauseMs: 3000,
      );
      core.tempoPatternAnswer = const TempoPattern(
        yoursExists: false,
        beeps: slow,
      );
      await tester.tap(word('generic'));
      await tester.pumpAndSettle();
      beeps.clear();
      await tester.tap(tempo());
      await tester.pump();
      await tester.tap(tempo());
      await tester.pump(const Duration(milliseconds: 1));
      expect(beeps, hasLength(1));
      final origin = beeps.single;

      core.tempoAnswers.add(const TempoPattern(beeps: null, yoursExists: true));
      await tester.tap(word('slower'));
      await tester.pumpAndSettle();
      expect(beeps, hasLength(1), reason: 'a refused step does not restart');
      await tester.pump(const Duration(milliseconds: 4000));
      expect(beeps.length, greaterThan(1));
      expect(beeps[1] - origin, 4000000);

      await tester.tap(word('faster'));
      await tester.pumpAndSettle();
      expect(core.tempoAsked.last, (
        playerId: 'aaron',
        source: TempoSource.generic,
        steps: -1,
      ));
    },
  );
}

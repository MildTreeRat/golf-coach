import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/ui/golf_nav.dart';
import 'package:golf_app/src/ui/theme.dart';

// The golf-ball navigation as a widget on its own, before it touches the shell (the M46 plan's C18).
// [M46 P26]
//
// Every green is reached by its semantics label, as the shell's tests will reach a page at P27. The
// host holds the page shown, as the shell will, so a selection moves the marked flag. Under the ball
// sits a page with a button of its own, which is what says the ball takes no touch it should not.

const pages = ['Record', 'Improve', 'Profile', 'Settings'];

/// D6's five, Tutorials between Profile and Settings. The shell has these five since P8; this
/// widget was measured for five on its own (M56 C4).
const fivePages = ['Record', 'Improve', 'Profile', 'Tutorials', 'Settings'];

const pageButton = 'On the page';

/// The ball and a page under it, in the shell's arrangement: the page first, the ball over it.
class Host extends StatefulWidget {
  const Host({
    super.key,
    required this.current,
    required this.log,
    required this.pages,
  });

  final int current;
  final Log log;
  final List<String> pages;

  @override
  State<Host> createState() => _HostState();
}

class Log {
  final chosen = <int>[];
  var pageTaps = 0;
}

class _HostState extends State<Host> {
  late var _current = widget.current;

  @override
  Widget build(BuildContext context) => Scaffold(
    body: Stack(
      children: [
        Align(
          alignment: Alignment.topCenter,
          child: TextButton(
            onPressed: () => widget.log.pageTaps++,
            child: const Text(pageButton),
          ),
        ),
        GolfNav(
          pages: widget.pages,
          current: _current,
          onSelected: (index) {
            widget.log.chosen.add(index);
            setState(() => _current = index);
          },
        ),
      ],
    ),
  );
}

/// The host on a screen of [size] points, with [bottom] points of safe area under it.
Future<Log> pumpNav(
  WidgetTester tester, {
  int current = 0,
  Size size = const Size(375, 812),
  double bottom = 34,
  List<String> shown = pages,
}) async {
  tester.view
    ..physicalSize = size * 3
    ..devicePixelRatio = 3
    ..padding = FakeViewPadding(bottom: bottom * 3);
  addTearDown(tester.view.reset);
  final log = Log();
  await tester.pumpWidget(
    MaterialApp(
      theme: golfTheme(Brightness.dark),
      home: Host(current: current, log: log, pages: shown),
    ),
  );
  return log;
}

Finder get ball => find.bySemanticsLabel(GolfNav.ballLabel);

Finder green(String page) => find.bySemanticsLabel(page);

Offset ballCentre(WidgetTester tester) =>
    tester.getCenter(find.byKey(const ValueKey('golf-nav-ball')));

Future<void> open(WidgetTester tester) async {
  await tester.tap(ball);
  await tester.pumpAndSettle();
}

void main() {
  testWidgets(
    'closed, the ball is the one control, it rests at the foot above the safe area, and the page under it takes its own taps',
    (tester) async {
      final log = await pumpNav(tester);

      expect(ball, findsOneWidget);
      expect(
        tester.getSemantics(ball),
        isSemantics(
          label: GolfNav.ballLabel,
          isButton: true,
          hasTapAction: true,
        ),
      );
      for (final page in pages) {
        expect(green(page), findsNothing);
      }
      final rest = ballCentre(tester);
      expect(rest.dx, 375 / 2);
      expect(
        tester.getRect(find.byKey(const ValueKey('golf-nav-ball'))).bottom,
        812 - 34 - (GolfNav.clearance - touchTarget) / 2,
      );

      await tester.tap(find.text(pageButton));
      await tester.pump();
      expect(log.pageTaps, 1);
    },
  );

  testWidgets(
    'tapping the ball fans one green per page, left to right, each a button with its flag, and the current page\'s marked',
    (tester) async {
      await pumpNav(tester, current: 1);
      await open(tester);

      final centres = [for (final page in pages) tester.getCenter(green(page))];
      for (var i = 1; i < centres.length; i++) {
        expect(centres[i].dx, greaterThan(centres[i - 1].dx));
      }
      // An arc: the inner greens highest and level, the outer two lowest and level.
      expect(centres[1].dy, lessThan(centres[0].dy));
      expect(centres[2].dy, centres[1].dy);
      expect(centres[3].dy, centres[0].dy);

      for (final (i, page) in pages.indexed) {
        expect(
          tester.getSemantics(green(page)),
          isSemantics(
            label: page,
            isButton: true,
            isSelected: i == 1,
            hasTapAction: true,
          ),
          reason: page,
        );
        expect(
          find.descendant(of: green(page), matching: find.text(page)),
          findsOneWidget,
          reason: '$page\'s flag',
        );
      }
      final marked = tester.widget<Text>(
        find.descendant(of: green('Improve'), matching: find.text('Improve')),
      );
      final plain = tester.widget<Text>(
        find.descendant(of: green('Profile'), matching: find.text('Profile')),
      );
      expect(marked.style?.fontWeight, FontWeight.w800);
      expect(plain.style?.fontWeight, FontWeight.w500);
    },
  );

  testWidgets(
    'a tap outside the arc closes it, the page under the scrim is not touched, and nothing is chosen',
    (tester) async {
      final log = await pumpNav(tester);
      await open(tester);

      await tester.tap(find.text(pageButton), warnIfMissed: false);
      await tester.pumpAndSettle();

      expect(log.pageTaps, 0);
      expect(log.chosen, isEmpty);
      for (final page in pages) {
        expect(green(page), findsNothing);
      }

      await tester.tap(find.text(pageButton));
      await tester.pump();
      expect(log.pageTaps, 1);
    },
  );

  testWidgets('the ball closes the arc it opened, with nothing chosen', (
    tester,
  ) async {
    final log = await pumpNav(tester);
    await open(tester);
    expect(green('Profile'), findsOneWidget);

    await tester.tap(ball);
    await tester.pumpAndSettle();

    expect(green('Profile'), findsNothing);
    expect(log.chosen, isEmpty);
  });

  testWidgets(
    'while the arc is open the page is out of the semantics tree, so a label finds only its green, and VoiceOver\'s activate works the ball and a green',
    (tester) async {
      // The tree itself, not `bySemanticsLabel`: that reads each render object's own node, which a
      // blocked page keeps while it is out of the tree.
      final onPage = find.semantics.byLabel(pageButton);
      final log = await pumpNav(tester);
      expect(onPage, findsOne);

      tester.semantics.tap(find.semantics.byLabel(GolfNav.ballLabel));
      await tester.pumpAndSettle();
      expect(onPage, findsNothing);
      expect(find.semantics.byLabel('Profile'), findsOne);

      tester.semantics.tap(find.semantics.byLabel('Profile'));
      await tester.pumpAndSettle();
      expect(log.chosen, [2]);
      expect(onPage, findsOne);
      expect(find.semantics.byLabel('Profile'), findsNothing);
    },
  );

  testWidgets(
    'a green rolls the ball toward its cup, and the page is chosen only once the roll is over',
    (tester) async {
      final log = await pumpNav(tester);
      await open(tester);
      final rest = ballCentre(tester);
      final settings = tester.getCenter(green('Settings'));

      await tester.tap(green('Settings'));
      await tester.pump();
      await tester.pump(GolfNav.rollDuration ~/ 2);

      expect(log.chosen, isEmpty);
      final halfway = ballCentre(tester);
      expect(halfway.dx, greaterThan(rest.dx));
      expect(halfway.dx, lessThan(settings.dx));
      expect(halfway.dy, lessThan(rest.dy));
      expect(green('Settings'), findsOneWidget);

      // One frame past the duration, since a controller is done only once time has passed its end.
      await tester.pump(
        GolfNav.rollDuration ~/ 2 + const Duration(milliseconds: 16),
      );
      expect(log.chosen, [3]);

      await tester.pumpAndSettle();
      expect(green('Settings'), findsNothing);
      expect(ballCentre(tester), rest);

      await open(tester);
      expect(
        tester.getSemantics(green('Settings')),
        isSemantics(isSelected: true),
      );
      expect(
        tester.getSemantics(green('Record')),
        isSemantics(isSelected: false),
      );
    },
  );

  testWidgets(
    'once the ball is rolling, another green, the scrim and the ball are not answered, and the arc stays open under it',
    (tester) async {
      final log = await pumpNav(tester);
      await open(tester);

      await tester.tap(green('Settings'));
      await tester.pump(GolfNav.rollDuration ~/ 4);
      await tester.tap(green('Record'));
      await tester.tapAt(const Offset(10, 10));
      await tester.tap(ball, warnIfMissed: false);
      await tester.pump();
      expect(find.semantics.byLabel('Settings'), findsOne);
      expect(log.chosen, isEmpty);
      await tester.pumpAndSettle();

      expect(log.chosen, [3]);
      expect(log.pageTaps, 0);
    },
  );

  for (final (flag, features) in [
    (
      'disableAnimations, the flag C18 names',
      const FakeAccessibilityFeatures(disableAnimations: true),
    ),
    (
      'reduceMotion, the flag iOS Reduce Motion sets',
      const FakeAccessibilityFeatures(reduceMotion: true),
    ),
  ]) {
    testWidgets(
      'under $flag, the arc opens at once and a green opens its page at once, with no roll',
      (tester) async {
        tester.platformDispatcher.accessibilityFeaturesTestValue = features;
        addTearDown(
          tester.platformDispatcher.clearAccessibilityFeaturesTestValue,
        );
        final log = await pumpNav(tester);

        await tester.tap(ball);
        await tester.pump();
        expect(tester.hasRunningAnimations, isFalse);
        expect(green('Profile'), findsOneWidget);

        await tester.tap(green('Profile'));
        expect(log.chosen, [2]);
        await tester.pump();
        expect(tester.hasRunningAnimations, isFalse);
        expect(green('Profile'), findsNothing);

        await tester.tap(ball);
        await tester.pump();
        await tester.tapAt(const Offset(10, 10));
        await tester.pump();
        expect(tester.hasRunningAnimations, isFalse);
        expect(green('Profile'), findsNothing);
      },
    );
  }

  for (final (width, height, bottom) in [
    (320.0, 568.0, 0.0),
    (375.0, 812.0, 34.0),
    (430.0, 932.0, 34.0),
  ]) {
    testWidgets(
      'at $width points wide, the open arc overflows nothing, and every green is a whole touch target on the screen, clear of the others and of the ball',
      (tester) async {
        await pumpNav(tester, size: Size(width, height), bottom: bottom);
        await open(tester);
        expect(tester.takeException(), isNull);

        final screen = Offset.zero & Size(width, height - bottom);
        final ballBox = tester.getRect(
          find.byKey(const ValueKey('golf-nav-ball')),
        );
        expect(screen.contains(ballBox.bottomRight), isTrue);
        final boxes = [for (final page in pages) tester.getRect(green(page))];
        for (final (i, box) in boxes.indexed) {
          expect(box.width, greaterThanOrEqualTo(touchTarget), reason: '$i');
          expect(box.height, greaterThanOrEqualTo(touchTarget), reason: '$i');
          expect(box.left, greaterThanOrEqualTo(0), reason: '$i');
          expect(box.right, lessThanOrEqualTo(width), reason: '$i');
          expect(box.top, greaterThanOrEqualTo(0), reason: '$i');
          expect(box.overlaps(ballBox), isFalse, reason: '$i and the ball');
          for (final other in boxes.skip(i + 1)) {
            expect(box.overlaps(other), isFalse, reason: '$i and another');
          }
        }
      },
    );
  }

  testWidgets(
    'at 320 points wide and twice the text size, the flags shrink their names rather than overflow',
    (tester) async {
      tester.platformDispatcher.textScaleFactorTestValue = 2;
      addTearDown(tester.platformDispatcher.clearTextScaleFactorTestValue);
      await pumpNav(tester, size: const Size(320, 568), bottom: 0);
      await open(tester);

      expect(tester.takeException(), isNull);
      for (final page in pages) {
        expect(
          tester.getRect(find.text(page)).width,
          lessThanOrEqualTo(tester.getRect(green(page)).width),
          reason: page,
        );
      }
    },
  );

  testWidgets(
    'five greens fan left to right, each a button VoiceOver names, and a tap on each chooses that page',
    (tester) async {
      final log = await pumpNav(tester, shown: fivePages, current: 3);
      await open(tester);

      final centres = [
        for (final page in fivePages) tester.getCenter(green(page)),
      ];
      for (var i = 1; i < centres.length; i++) {
        expect(centres[i].dx, greaterThan(centres[i - 1].dx));
      }
      // An arc: the middle green highest, the pair beside it level, the outer two lowest and level.
      expect(centres[2].dy, lessThan(centres[1].dy));
      expect(centres[1].dy, lessThan(centres[0].dy));
      expect(centres[3].dy, centres[1].dy);
      expect(centres[4].dy, centres[0].dy);

      for (final (i, page) in fivePages.indexed) {
        expect(
          tester.getSemantics(green(page)),
          isSemantics(
            label: page,
            isButton: true,
            isSelected: i == 3,
            hasTapAction: true,
          ),
          reason: page,
        );
        expect(
          find.descendant(of: green(page), matching: find.text(page)),
          findsOneWidget,
          reason: '$page\'s flag',
        );
      }

      for (final (i, page) in fivePages.indexed) {
        if (i > 0) {
          await open(tester);
        }
        await tester.tap(green(page));
        await tester.pumpAndSettle();
        expect(log.chosen.last, i, reason: page);
        expect(green(page), findsNothing);
      }
      expect(log.chosen, [0, 1, 2, 3, 4]);
    },
  );

  testWidgets(
    'while five greens are open, VoiceOver finds each page name on its green and not on the page under the scrim',
    (tester) async {
      final onPage = find.semantics.byLabel(pageButton);
      await pumpNav(tester, shown: fivePages);
      expect(onPage, findsOne);

      tester.semantics.tap(find.semantics.byLabel(GolfNav.ballLabel));
      await tester.pumpAndSettle();
      expect(onPage, findsNothing);
      for (final page in fivePages) {
        expect(find.semantics.byLabel(page), findsOne, reason: page);
      }
    },
  );

  for (final (width, height, bottom) in [
    (320.0, 568.0, 0.0),
    (375.0, 812.0, 34.0),
    (430.0, 932.0, 34.0),
  ]) {
    testWidgets(
      'at $width points wide, five greens overflow nothing, and every green is a whole touch target on the screen, clear of the others and of the ball',
      (tester) async {
        await pumpNav(
          tester,
          size: Size(width, height),
          bottom: bottom,
          shown: fivePages,
        );
        await open(tester);
        expect(tester.takeException(), isNull);

        final screen = Offset.zero & Size(width, height - bottom);
        final ballBox = tester.getRect(
          find.byKey(const ValueKey('golf-nav-ball')),
        );
        expect(screen.contains(ballBox.bottomRight), isTrue);
        final boxes = [
          for (final page in fivePages) tester.getRect(green(page)),
        ];
        for (final (i, box) in boxes.indexed) {
          expect(box.width, greaterThanOrEqualTo(touchTarget), reason: '$i');
          expect(box.height, greaterThanOrEqualTo(touchTarget), reason: '$i');
          expect(box.left, greaterThanOrEqualTo(0), reason: '$i');
          expect(box.right, lessThanOrEqualTo(width), reason: '$i');
          expect(box.top, greaterThanOrEqualTo(0), reason: '$i');
          expect(box.overlaps(ballBox), isFalse, reason: '$i and the ball');
          for (final other in boxes.skip(i + 1)) {
            expect(box.overlaps(other), isFalse, reason: '$i and another');
          }
        }
      },
    );
  }

  testWidgets(
    'at 320 points wide, twice the text size, and five greens, the flags shrink their names rather than overflow',
    (tester) async {
      tester.platformDispatcher.textScaleFactorTestValue = 2;
      addTearDown(tester.platformDispatcher.clearTextScaleFactorTestValue);
      await pumpNav(
        tester,
        size: const Size(320, 568),
        bottom: 0,
        shown: fivePages,
      );
      await open(tester);

      expect(tester.takeException(), isNull);
      for (final page in fivePages) {
        expect(
          tester.getRect(find.text(page)).width,
          lessThanOrEqualTo(tester.getRect(green(page)).width),
          reason: page,
        );
      }
    },
  );

  group('the painters', () {
    test('the ball repaints when it turns or shrinks, and not otherwise', () {
      const still = BallPainter();
      expect(still.shouldRepaint(const BallPainter()), isFalse);
      expect(still.shouldRepaint(const BallPainter(turn: 1)), isTrue);
      expect(still.shouldRepaint(const BallPainter(scale: 0.5)), isTrue);
    });
  });
}

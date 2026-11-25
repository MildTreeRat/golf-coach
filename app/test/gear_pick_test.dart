import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/phone/phone.dart';
import 'package:golf_app/src/screens/bag_screen.dart';
import 'package:golf_app/src/screens/gear_pick_screen.dart';
import 'package:golf_app/src/state/app_model.dart';

import 'fakes.dart';

// The gear picker over the fake: the search by kind, a finding chosen from, the questions a choice
// asks, and a request to the lab. [M45 P32]
//
// Every title, detail, variant name, question and status on screen is the test's own, given in Rust's
// shapes, so a word found is a word passed through. That Rust's search finds what it should, and that a
// choice writes the bag and the gear file, is `crates/app/tests/gear_choose.rs` and
// `gear_request.rs`; that the whole path runs through real Rust on the phone is
// `integration_test/gear_pick_test.dart`.

const t150 = GearHit(
  findingId: 'club-set-titleist-t150-2023',
  kind: GearKind.clubSet,
  title: 'Titleist T150 (2023)',
  detail: '7 clubs: 4i, 5i, 6i, 7i, 8i, 9i, pw',
);

const r9 = GearHit(
  findingId: 'club-set-taylormade-r9-460-2009',
  kind: GearKind.clubSet,
  title: 'TaylorMade R9 460 (2009)',
  detail: '1 club: driver, in 4 variants',
);

const hoofer = GearHit(
  findingId: 'bag-ping-hoofer-14',
  kind: GearKind.bag,
  title: 'PING Hoofer 14',
  detail: 'Stand bag, in 2 colourways',
);

const proV1 = GearHit(
  findingId: 'ball-titleist-pro-v1-2025',
  kind: GearKind.ball,
  title: 'Titleist Pro V1 (2025)',
  detail: '3-piece, urethane, in 2 colours',
);

const t150Finding = GearFindingView(
  findingId: 'club-set-titleist-t150-2023',
  kind: GearKind.clubSet,
  title: 'Titleist T150 (2023)',
  make: 'Titleist',
  model: 'T150',
  modelYear: 2023,
  clubs: ['4i', '5i', '6i', '7i', '8i', '9i', 'pw'],
  variants: [
    GearVariantView(
      id: 'strong',
      name: 'Strong lofts',
      clubs: ['5i', '6i', '7i'],
    ),
  ],
);

const r9Finding = GearFindingView(
  findingId: 'club-set-taylormade-r9-460-2009',
  kind: GearKind.clubSet,
  title: 'TaylorMade R9 460 (2009)',
  make: 'TaylorMade',
  model: 'R9 460',
  modelYear: 2009,
  clubs: [],
  variants: [
    GearVariantView(id: '9-5', name: '9.5°', clubs: ['driver']),
    GearVariantView(id: '10-5', name: '10.5°', clubs: ['driver']),
  ],
);

const hooferFinding = GearFindingView(
  findingId: 'bag-ping-hoofer-14',
  kind: GearKind.bag,
  title: 'PING Hoofer 14',
  make: 'PING',
  model: 'Hoofer 14',
  clubs: [],
  variants: [
    GearVariantView(id: 'black', name: 'Black', clubs: []),
    GearVariantView(id: 'navy-grey', name: 'Navy/Grey', clubs: []),
  ],
);

const proV1Finding = GearFindingView(
  findingId: 'ball-titleist-pro-v1-2025',
  kind: GearKind.ball,
  title: 'Titleist Pro V1 (2025)',
  make: 'Titleist',
  model: 'Pro V1',
  modelYear: 2025,
  clubs: [],
  variants: [
    GearVariantView(id: 'white', name: 'White', clubs: []),
    GearVariantView(id: 'high-optic-yellow', name: 'Yellow', clubs: []),
  ],
);

/// A choice's answer, with [ask] its questions.
GearChoices answered({List<SameClubQuestion> ask = const []}) =>
    GearChoices(playerId: 'aaron', clubs: const [], ask: ask);

const sameSeven = SameClubQuestion(
  club: '7i',
  earlier: '2026-11-04T09:00:00.000000-06:00',
  question: 'Is this 7i the 7i that was already in your bag, the one at 34°?',
  explanation: 'Yes keeps their shots as one club. No puts the earlier one on the shelf.',
  yes: 'Yes, the same club',
  no: 'No, a different club',
);

/// The golfer of `setUpCore` with a driver, a 7 iron and a pitching wedge in the bag, the T150 and
/// the R9 found among the sets, the Hoofer among the bags and the Pro V1 among the balls.
FakeCore gearCore() {
  final core = setUpCore();
  core.bags['aaron'] = const [
    BagSlot(club: 'driver'),
    BagSlot(club: '7i', loftDeg: 34, loftDisplay: '34°'),
    BagSlot(club: 'pw'),
  ];
  core.gearSearches
    ..['clubSet '] = const [r9, t150]
    ..['clubSet t150'] = const [t150]
    ..['bag '] = const [hoofer]
    ..['ball '] = const [proV1];
  core.gearFindings
    ..[t150.findingId] = t150Finding
    ..[r9.findingId] = r9Finding
    ..[hoofer.findingId] = hooferFinding
    ..[proV1.findingId] = proV1Finding;
  return core;
}

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  /// The bag screen over [core], as Settings opens it, with a phone whose library answers [picks].
  Future<AppModel> pumpBag(
    WidgetTester tester,
    FakeCore core, {
    List<PhotoPick>? picks,
  }) async {
    tester.view
      ..physicalSize = const Size(1170, 2532)
      ..devicePixelRatio = 3;
    addTearDown(tester.view.reset);
    final model = AppModel(
      core: core,
      phone: FakePhone(camera: false, picks: picks),
      random: Random(32),
    );
    await model.start();
    await tester.pumpWidget(MaterialApp(home: BagScreen(model: model)));
    await tester.pumpAndSettle();
    return model;
  }

  /// The picker, opened from the bag screen's search as the golfer opens it.
  Future<void> openPicker(WidgetTester tester) async {
    await tester.tap(find.byKey(const ValueKey(('gear', 'find'))));
    await tester.pumpAndSettle();
  }

  Finder hit(String findingId) => find.byKey(ValueKey(('gear-hit', findingId)));

  Finder club(String club) => find.byKey(ValueKey(('gear-club', club)));

  Finder variant(String? id) => find.byKey(ValueKey(('gear-variant', id)));

  Finder chooseButton() => find.byKey(const ValueKey(('gear-choose',)));

  bool ticked(WidgetTester tester, String name) =>
      tester.widget<CheckboxListTile>(club(name)).value!;

  /// The facade calls made since [from], with the reads the bag screen makes on its own left out.
  List<String> callsSince(FakeCore core, int from) =>
      core.calls.sublist(from).where((call) => call != 'gearDatabase').toList();

  testWidgets('the search in the bar opens the picker on club sets, every one listed for the empty query in '
      'Rust\'s words, and a search sent once typing rests', (tester) async {
    final core = gearCore();
    core.gearChoiceViews['aaron'] = const GearChoices(
      playerId: 'aaron',
      clubs: [
        ChosenClub(
          club: '7i',
          chosen: ChosenView(
            findingId: 'club-set-titleist-t150-2023',
            title: 'Titleist T150 (2023)',
          ),
        ),
      ],
      ask: [],
    );
    await pumpBag(tester, core);
    await openPicker(tester);

    expect(find.byType(GearPickScreen), findsOneWidget);
    expect(core.calls, contains('gearSearch clubSet '));
    expect(find.text('TaylorMade R9 460 (2009)'), findsOneWidget);
    expect(find.text('1 club: driver, in 4 variants'), findsOneWidget);
    expect(find.text('7 clubs: 4i, 5i, 6i, 7i, 8i, 9i, pw'), findsOneWidget);
    // The set a club in the bag was chosen from is marked as the golfer's, by its id alone.
    expect(
      find.descendant(
        of: hit(t150.findingId),
        matching: find.byIcon(Icons.check),
      ),
      findsOneWidget,
    );
    expect(
      find.descendant(
        of: hit(r9.findingId),
        matching: find.byIcon(Icons.check),
      ),
      findsNothing,
    );
    expect(
      find.text('Gear database revision 3, built into the app, 15 findings'),
      findsOneWidget,
    );

    final before = core.calls.length;
    await tester.enterText(find.byKey(const ValueKey(('gear-search',))), 't15');
    await tester.pump(GearPickScreen.searchRest ~/ 2);
    await tester.enterText(
      find.byKey(const ValueKey(('gear-search',))),
      't150',
    );
    await tester.pump(GearPickScreen.searchRest ~/ 2);
    expect(callsSince(core, before), isEmpty, reason: 'still typing');
    await tester.pump(GearPickScreen.searchRest);
    await tester.pumpAndSettle();
    expect(callsSince(core, before), ['gearSearch clubSet t150']);
    expect(hit(t150.findingId), findsOneWidget);
    expect(hit(r9.findingId), findsNothing);

    // Another tab searches that kind for what is typed.
    await tester.tap(find.text('Bags'));
    await tester.pumpAndSettle();
    expect(core.calls.last, 'gearSearch bag t150');
  });

  testWidgets(
    'a set opens with the clubs the bag holds ticked, several ticked are one choose_set in Rust\'s '
    'order, its question is asked at once, and a yes is sent before the bag shows the choice',
    (tester) async {
      final core = gearCore();
      final model = await pumpBag(tester, core);
      await openPicker(tester);
      await tester.tap(hit(t150.findingId));
      await tester.pumpAndSettle();

      expect(find.byType(GearFindingScreen), findsOneWidget);
      // The base, since the set sells clubs with no variant chosen, and Rust's name for the other.
      expect(
        tester
            .widget<RadioGroup<({String? id})>>(
              find.byType(RadioGroup<({String? id})>),
            )
            .groupValue,
        (id: null),
      );
      expect(find.text('Strong lofts'), findsOneWidget);
      expect(ticked(tester, '7i'), isTrue);
      expect(ticked(tester, 'pw'), isTrue);
      expect(ticked(tester, '8i'), isFalse);
      expect(
        find.descendant(
          of: club('7i'),
          matching: find.text('In your bag, typed in'),
        ),
        findsOneWidget,
      );

      await tester.tap(club('8i'));
      await tester.pump();
      core.choiceAnswers.add(() {
        core.bags['aaron'] = const [
          BagSlot(club: 'driver'),
          BagSlot(club: '7i', loftDeg: 33, loftDisplay: '33°'),
          BagSlot(club: '8i', loftDeg: 37, loftDisplay: '37°'),
          BagSlot(club: 'pw', loftDeg: 47, loftDisplay: '47°'),
        ];
        return answered(ask: const [sameSeven]);
      });
      core.choiceAnswers.add(answered());
      final bagBefore = model.bag;
      final read = core.scenesRead.length;
      await tester.tap(chooseButton());
      await tester.pumpAndSettle();

      expect(
        core.calls,
        contains('chooseSet club-set-titleist-t150-2023 null 7i,8i,pw'),
      );
      expect(find.text(sameSeven.question), findsOneWidget);
      expect(find.text(sameSeven.explanation), findsOneWidget);
      expect(find.text(sameSeven.no), findsOneWidget);
      await tester.tap(find.text(sameSeven.yes));
      await tester.pumpAndSettle();

      expect(core.calls.where((call) => call.startsWith('confirmSameClub')), [
        'confirmSameClub 7i 2026-11-04T09:00:00.000000-06:00',
      ]);
      // Back on the bag, read again after each write, so the scene is read again too.
      expect(find.byType(GearPickScreen), findsNothing);
      expect(find.byType(BagScreen), findsOneWidget);
      expect(model.bag, isNot(same(bagBefore)));
      expect(model.bag.map((slot) => slot.club), ['driver', '7i', '8i', 'pw']);
      expect(core.scenesRead.length, greaterThan(read));
      expect(core.nows, everyElement(matches(RegExp(r'[+-]\d\d:\d\d$'))));
    },
  );

  testWidgets(
    'a set sold only in variants offers no base and chooses nothing until one is picked, and one '
    'club ticked is choose_club, whose question a no leaves unanswered',
    (tester) async {
      final core = gearCore();
      await pumpBag(tester, core);
      await openPicker(tester);
      await tester.tap(hit(r9.findingId));
      await tester.pumpAndSettle();

      expect(variant(null), findsNothing);
      expect(club('driver'), findsNothing);
      expect(
        find.text('Choose which one is yours to see its clubs.'),
        findsOneWidget,
      );
      expect(tester.widget<FilledButton>(chooseButton()).onPressed, isNull);

      await tester.tap(variant('10-5'));
      await tester.pumpAndSettle();
      expect(ticked(tester, 'driver'), isTrue);

      core.choiceAnswers.add(
        answered(
          ask: const [
            SameClubQuestion(
              club: 'driver',
              earlier: '2026-11-04T09:00:00.000000-06:00',
              question:
                  'Is this driver the driver that was already in your bag?',
              explanation: 'x',
              yes: 'Yes, the same club',
              no: 'No, a different club',
            ),
          ],
        ),
      );
      await tester.tap(chooseButton());
      await tester.pumpAndSettle();
      expect(
        core.calls,
        contains('chooseClub driver club-set-taylormade-r9-460-2009 10-5'),
      );
      await tester.tap(find.text('No, a different club'));
      await tester.pumpAndSettle();

      expect(
        core.calls.where((call) => call.startsWith('confirmSameClub')),
        isEmpty,
      );
      expect(find.byType(BagScreen), findsOneWidget);
      expect(find.byType(GearPickScreen), findsNothing);
    },
  );

  testWidgets('a bag is carried in the colourway picked, and a refused choice shows Rust\'s sentence, logs '
      'it, and leaves the golfer where they were', (tester) async {
    final core = gearCore();
    await pumpBag(tester, core);
    await openPicker(tester);
    await tester.tap(find.text('Bags'));
    await tester.pumpAndSettle();
    await tester.tap(hit(hoofer.findingId));
    await tester.pumpAndSettle();

    // A bag's base is offered, and nothing is chosen for the golfer.
    expect(find.text('Colourway'), findsOneWidget);
    expect(find.text('Not sure which colourway'), findsOneWidget);
    expect(tester.widget<FilledButton>(chooseButton()).onPressed, isNull);
    await tester.tap(variant('navy-grey'));
    await tester.pumpAndSettle();

    core.choiceAnswers.add('refused by the fake: the gear file does not read');
    await tester.tap(find.text('Carry this bag'));
    await tester.pumpAndSettle();
    expect(core.calls, contains('chooseBag bag-ping-hoofer-14 navy-grey'));
    expect(
      find.text('refused by the fake: the gear file does not read'),
      findsOneWidget,
    );
    expect(find.byType(GearFindingScreen), findsOneWidget);
    await tester.pump();
    expect(
      core.eventsOf(EventKind.error),
      contains('gear: refused by the fake: the gear file does not read'),
    );

    core.choiceAnswers.add(answered());
    await tester.tap(find.text('Carry this bag'));
    await tester.pumpAndSettle();
    expect(find.byType(BagScreen), findsOneWidget);
  });

  testWidgets(
    'a ball opens on the colour chosen from it before, and is put in play in it',
    (tester) async {
      final core = gearCore();
      core.gearChoiceViews['aaron'] = const GearChoices(
        playerId: 'aaron',
        ball: ChosenView(
          findingId: 'ball-titleist-pro-v1-2025',
          variant: 'high-optic-yellow',
          title: 'Titleist Pro V1 (2025)',
          variantName: 'Yellow',
        ),
        clubs: [],
        ask: [],
      );
      await pumpBag(tester, core);
      await openPicker(tester);
      await tester.tap(find.text('Balls'));
      await tester.pumpAndSettle();
      await tester.tap(hit(proV1.findingId));
      await tester.pumpAndSettle();

      expect(
        tester
            .widget<RadioGroup<({String? id})>>(
              find.byType(RadioGroup<({String? id})>),
            )
            .groupValue,
        (id: 'high-optic-yellow'),
      );
      core.choiceAnswers.add(answered());
      await tester.tap(find.text('Play this ball'));
      await tester.pumpAndSettle();
      expect(
        core.calls,
        contains('chooseBall ball-titleist-pro-v1-2025 high-optic-yellow'),
      );
    },
  );

  testWidgets('a search with no match offers to ask the lab, and the request is sent as typed with its photo '
      'and shows as waiting in Rust\'s words', (tester) async {
    final core = gearCore();
    final photo = Photo(
      path: '/m45-p32-nowhere/library/c3-1/IMG_3001.heic',
      capturedAt: '2026-11-25T14:30:00-06:00',
      source: ReadSource.library_,
    );
    final model = await pumpBag(
      tester,
      core,
      picks: [
        PhotoPick(photos: [photo], skipped: const []),
      ],
    );
    await openPicker(tester);
    await tester.enterText(
      find.byKey(const ValueKey(('gear-search',))),
      'rocket',
    );
    await tester.testTextInput.receiveAction(TextInputAction.search);
    await tester.pumpAndSettle();

    expect(find.text('Nothing in the gear database matches.'), findsOneWidget);
    await tester.tap(find.text("Can't find it? Ask the lab"));
    await tester.pumpAndSettle();
    expect(find.byType(AskLabScreen), findsOneWidget);
    expect(find.text('Ask the lab for clubs'), findsOneWidget);

    await tester.enterText(
      find.byKey(const ValueKey(('gear-ask-make',))),
      ' Acme ',
    );
    await tester.enterText(
      find.byKey(const ValueKey(('gear-ask-model',))),
      'Rocket',
    );
    await tester.enterText(
      find.byKey(const ValueKey(('gear-ask-year',))),
      'twenty',
    );
    await tester.enterText(
      find.byKey(const ValueKey(('gear-ask-notes',))),
      'Blue badge on the back',
    );
    await tester.tap(find.text('Send to the lab'));
    await tester.pumpAndSettle();
    expect(find.text('Type the year as a number, like 2024.'), findsOneWidget);
    expect(core.asked, isEmpty);

    await tester.enterText(
      find.byKey(const ValueKey(('gear-ask-year',))),
      '2024',
    );
    await tester.tap(find.text('Add a photo from your library'));
    await tester.pumpAndSettle();
    expect((model.phone as FakePhone).calls, contains('pickPhoto'));
    expect(find.text('IMG_3001.heic'), findsOneWidget);

    core.requestAnswers.add(
      const GearRequestView(
        requestId: '20261125-143000-aaron',
        kind: GearKind.clubSet,
        title: 'Acme Rocket (2024)',
        notes: 'Blue badge on the back',
        photo: '/fake/Documents/processed/gear/requests/20261125-143000-aaron.heic',
        requestedAt: '2026-11-25T14:30:00-06:00',
        status: 'Asked 2026-11-25 14:30, waiting for the lab',
        found: [],
      ),
    );
    await tester.tap(find.text('Send to the lab'));
    await tester.pumpAndSettle();

    final ask = core.asked.single;
    expect(ask.kind, GearKind.clubSet);
    expect(ask.playerId, 'aaron');
    expect(ask.make, ' Acme ', reason: 'passed through as typed');
    expect(ask.model, 'Rocket');
    expect(ask.modelYear, 2024);
    expect(ask.notes, 'Blue badge on the back');
    expect(ask.photo, photo.path);
    expect(ask.root, '${FakePhone.documents}/processed');

    expect(find.byType(AskLabScreen), findsNothing);
    expect(find.text('Asked of the lab'), findsOneWidget);
    expect(find.text('Acme Rocket (2024)'), findsOneWidget);
    expect(
      find.text(
        'Asked 2026-11-25 14:30, waiting for the lab\nBlue badge on the back',
      ),
      findsOneWidget,
    );
  });

  testWidgets(
    'a request that asks for nothing is refused in Rust\'s words, and nothing leaves the form',
    (tester) async {
      final core = gearCore();
      await pumpBag(tester, core);
      await openPicker(tester);
      await tester.tap(find.text("Can't find it? Ask the lab"));
      await tester.pumpAndSettle();

      core.requestAnswers.add(
        'refused by the fake: a request has to ask for something',
      );
      await tester.tap(find.text('Send to the lab'));
      await tester.pumpAndSettle();

      expect(core.asked.single.make, '');
      expect(core.asked.single.modelYear, isNull);
      expect(core.asked.single.photo, isNull);
      expect(
        find.text('refused by the fake: a request has to ask for something'),
        findsOneWidget,
      );
      expect(find.byType(AskLabScreen), findsOneWidget);
    },
  );

  testWidgets('a request the database now holds a finding for lists it under the request, and it opens to '
      'be chosen', (tester) async {
    final core = gearCore();
    core.gearRequestLists['aaron'] = const [
      GearRequestView(
        requestId: '20261120-100000-aaron',
        kind: GearKind.clubSet,
        title: 'Titleist T150 (2023)',
        notes: '',
        requestedAt: '2026-11-20T10:00:00-06:00',
        status: 'In the gear database now: Titleist T150 (2023)',
        found: [t150],
      ),
      GearRequestView(
        requestId: '20261119-100000-aaron',
        kind: GearKind.bag,
        title: 'A bag, from your photo',
        notes: '',
        requestedAt: '2026-11-19T10:00:00-06:00',
        status: 'Asked 2026-11-19 10:00, waiting for the lab',
        found: [],
      ),
    ];
    await pumpBag(tester, core);
    await openPicker(tester);

    expect(
      find.text('In the gear database now: Titleist T150 (2023)'),
      findsOneWidget,
    );
    // A bag's request is listed with the bags.
    expect(find.text('A bag, from your photo'), findsNothing);
    await tester.tap(
      find.byKey(
        const ValueKey((
          'gear-request-hit',
          '20261120-100000-aaron',
          'club-set-titleist-t150-2023',
        )),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.byType(GearFindingScreen), findsOneWidget);
    await tester.pageBack();
    await tester.pumpAndSettle();

    await tester.tap(find.text('Bags'));
    await tester.pumpAndSettle();
    expect(find.text('A bag, from your photo'), findsOneWidget);
  });
}

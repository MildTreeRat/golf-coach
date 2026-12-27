import 'dart:ui' show PlatformDispatcher;

import 'package:flutter/material.dart';
import 'package:golf_app/src/core/core_api.dart';
import 'package:golf_app/src/phone/phone.dart';
import 'package:golf_app/src/rust/frb_generated.dart';
import 'package:golf_app/src/state/app_model.dart';
import 'package:golf_app/src/ui/shell.dart';
import 'package:golf_app/src/ui/theme.dart';
import 'package:golf_app/src/widgets/tutorial_player.dart';

/// The app's navigator, so the camera overlay mark can open a clip after
/// the native camera has gone (M56 P17). The walk's own context is not
/// the one to push from: the camera was presented over it.
final golfNavigatorKey = GlobalKey<NavigatorState>();

Future<void> main() async {
  await RustLib.init();
  final model = AppModel(core: const RustCore(), phone: const ChannelPhone());
  logUncaughtErrors(model);
  runApp(GolfApp(model: model));
}

/// Send every error nothing caught to `.app/events.jsonl` as an `error` (D16), and then on to whatever
/// had it before, so the console, and a test's harness, still see it as they did. [M38 P30b]
///
/// **Two handlers, because an error goes uncaught two ways.** One thrown while building, laying out or
/// painting, or in a gesture's callback, reaches [FlutterError.onError]. One from a future nothing
/// awaited reaches [PlatformDispatcher.onError]. Before this there was neither (the plan's P30 finding
/// 13), so an error at the bay left no trace once the screen moved on.
///
/// **Neither throws**, since [AppModel.logError] does not. The second answers what the handler before
/// it would have, and with none `false`, so an error that went unhandled before is still reported as
/// unhandled: logging it is not handling it. An error before [AppModel.start] has found the data root
/// has nowhere to go, and goes only where it went before.
void logUncaughtErrors(AppModel model) {
  final presented = FlutterError.onError;
  FlutterError.onError = (details) {
    model.logError(
      details.exceptionAsString(),
      details.stack,
      context: details.context?.toString(),
    );
    presented?.call(details);
  };
  final dispatcher = PlatformDispatcher.instance;
  final reported = dispatcher.onError;
  dispatcher.onError = (error, stack) {
    model.logError(error, stack);
    return reported?.call(error, stack) ?? false;
  };
}

/// The app: the theme the settings ask for, and the screen [AppModel.stage] says to open on. [M38 P19]
///
/// The model is handed in rather than made here, so that a widget test runs the whole app over fakes
/// with no Rust and no Swift (C22), and an integration test over the real ones with a scratch root.
class GolfApp extends StatefulWidget {
  const GolfApp({super.key, required this.model});

  final AppModel model;

  @override
  State<GolfApp> createState() => _GolfAppState();
}

class _GolfAppState extends State<GolfApp> {
  @override
  void initState() {
    super.initState();
    // Swift calls Dart when the overlay mark is tapped (M56 P17, C5).
    ChannelPhone.listenForCameraTutorial(
      core: widget.model.core,
      navigator: golfNavigatorKey,
    );
    widget.model.start();
  }

  @override
  Widget build(BuildContext context) {
    final model = widget.model;
    return ListenableBuilder(
      listenable: model,
      builder: (context, _) => MaterialApp(
        navigatorKey: golfNavigatorKey,
        title: 'Golf Coach',
        theme: golfTheme(Brightness.light),
        darkTheme: golfTheme(Brightness.dark),
        // Dark until the state is read, since that is the default it holds (D13).
        themeMode: model.stage == Stage.loading || model.stage == Stage.failed
            ? ThemeMode.dark
            : themeModeOf(model.state.appearance),
        home: _Home(model: model),
      ),
    );
  }
}

/// The root route's screen, which follows the stage. A [ListenableBuilder] of its own, so that it
/// rebuilds whatever the navigator has cached of the route.
class _Home extends StatelessWidget {
  const _Home({required this.model});

  final AppModel model;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: model,
      builder: (context, _) => switch (model.stage) {
        Stage.loading => const Scaffold(
          body: Center(child: CircularProgressIndicator()),
        ),
        Stage.failed => _Failed(failure: model.failure ?? ''),
        // Setup is no longer a lone screen: the shell and the ball are up, and
        // Tutorials opens (D12). The name-and-hand screen is still reachable
        // on the shell. [M56 P9]
        // Getting-started plays full screen before that shell, once, even if
        // a golfer already exists (D5). [M56 P11]
        Stage.golfer => _FirstLaunch(model: model),
        Stage.bag => _FirstLaunch(model: model),
        Stage.ready => _FirstLaunch(model: model),
      },
    );
  }
}

/// Plays getting-started once on an unseen phone, then the shell (D5). [M56 P11]
///
/// Unseen is [GolfCore.gettingStartedSeen] answering `false`. Skip or Close
/// writes C2, and a later launch that reads `true` does not auto-play. A
/// refused file is a [Refusal], not unseen: this does not guess, and does
/// not rewrite until Skip or Close (P3). The Tutorials tab can still play
/// the clip after it has been seen.
class _FirstLaunch extends StatefulWidget {
  const _FirstLaunch({required this.model});

  final AppModel model;

  @override
  State<_FirstLaunch> createState() => _FirstLaunchState();
}

class _FirstLaunchState extends State<_FirstLaunch> {
  var _ready = false;
  var _started = false;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addPostFrameCallback((_) => _open());
  }

  Future<void> _open() async {
    if (_started) return;
    _started = true;
    final model = widget.model;
    try {
      final seen = await model.core.gettingStartedSeen(root: model.root);
      if (!seen && mounted) {
        final rows = await model.core.listTutorials();
        TutorialView? row;
        for (final candidate in rows) {
          if (candidate.id == 'getting_started') {
            row = candidate;
            break;
          }
        }
        if (row != null && mounted) {
          await openTutorialPlayer(context, tutorial: row, offerSkip: true);
          try {
            await model.core.markGettingStartedSeen(root: model.root);
          } on Refusal {
            // The clip was dismissed. A failed write leaves the next launch
            // unseen rather than guessing that it was stored.
          }
        }
      }
    } on Refusal {
      // A refused seen-file is not unseen. Do not auto-play, and do not
      // rewrite (P3).
    }
    if (mounted) setState(() => _ready = true);
  }

  @override
  Widget build(BuildContext context) {
    if (!_ready) {
      return const Scaffold(body: Center(child: CircularProgressIndicator()));
    }
    return Shell(model: widget.model);
  }
}

/// The data root could not be opened. Nothing the app does works without it, so it says why and stops.
class _Failed extends StatelessWidget {
  const _Failed({required this.failure});

  final String failure;

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      body: SafeArea(
        child: Padding(
          padding: const EdgeInsets.all(24),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(
                'Golf Coach could not open its data.',
                style: Theme.of(context).textTheme.headlineSmall,
              ),
              const SizedBox(height: 16),
              SelectableText(failure),
            ],
          ),
        ),
      ),
    );
  }
}

import 'package:flutter/material.dart';
import 'package:video_player/video_player.dart';

import '../core/core_api.dart';
import '../ui/theme.dart';

/// One caption, as the player overlays it. [start] is when it becomes current.
///
/// The sentences and times live on the Rust table (D14). This widget draws
/// whatever it was given (C8).
class TutorialCaption {
  const TutorialCaption({required this.start, required this.text});

  final Duration start;
  final String text;
}

/// The row's captions, as the player overlays them. Dart holds no golf
/// sentence of its own (C8).
List<TutorialCaption> captionsOf(TutorialView tutorial) => [
  for (final caption in tutorial.captions)
    TutorialCaption(
      start: Duration(milliseconds: caption.startMs),
      text: caption.text,
    ),
];

/// Where a row's clip lives once P19 adds the files. The name is the row's
/// `clip`, never a second copy in Dart (C3, C8).
String tutorialAssetPath(TutorialView tutorial) =>
    'assets/tutorials/${tutorial.clip}';

/// The caption that belongs at [position]: the last whose [TutorialCaption.start]
/// is at or before it. Before the first start, the first caption, so the
/// overlay is never blank while a clip is up.
String? captionAt(Duration position, List<TutorialCaption> captions) {
  if (captions.isEmpty) return null;
  var current = captions.first;
  for (final caption in captions) {
    if (caption.start > position) break;
    current = caption;
  }
  return current.text;
}

/// Push the player full screen. Completes when Close pops it, or Skip when
/// [offerSkip] is set.
///
/// Later phases open a clip this way: P6 from the Tutorials page, P11 on
/// first launch, P12 from a question mark. Writing C2 stays with those
/// callers (D5). First launch offers Skip beside Close; a replay from the
/// Tutorials tab does not, because that phone has already seen the clip.
Future<void> openTutorialPlayer(
  BuildContext context, {
  required TutorialView tutorial,
  List<TutorialCaption>? captions,
  bool offerSkip = false,
}) {
  return Navigator.of(context).push<void>(
    MaterialPageRoute(
      fullscreenDialog: true,
      builder: (_) => TutorialPlayer(
        tutorial: tutorial,
        captions: captions ?? captionsOf(tutorial),
        offerSkip: offerSkip,
      ),
    ),
  );
}

/// One clip, full screen, looping until Close (D8). [M56 P5]
///
/// Close, Replay, and a scrubber. Captions sit over the picture and change
/// with the playhead. The caption is a live region, so VoiceOver reads the
/// sentence that is current and hears the next one when the playhead moves
/// (D8, P38). The clip is silent: words are the captions, not a
/// soundtrack. Reduce Motion still plays it — the clip is the lesson, and
/// stilling it would hide the steps. iOS reports that setting as
/// `reduceMotion`, Android as `disableAnimations`; neither is read here,
/// because either one leaving the player paused would be the same miss.
///
/// The title is the row's. Captions are the list the caller passed, or the
/// row's when [openTutorialPlayer] filled them in. This widget holds layout
/// and the control words Close and Replay, and no golf (C8).
class TutorialPlayer extends StatefulWidget {
  const TutorialPlayer({
    super.key = const ValueKey('tutorial-player'),
    required this.tutorial,
    this.captions = const [],
    this.offerSkip = false,
  });

  final TutorialView tutorial;
  final List<TutorialCaption> captions;

  /// First launch offers Skip as well as Close (D5). A replay does not.
  final bool offerSkip;

  static const closeLabel = 'Close';
  static const skipLabel = 'Skip';
  static const replayLabel = 'Replay';

  @override
  State<TutorialPlayer> createState() => _TutorialPlayerState();
}

class _TutorialPlayerState extends State<TutorialPlayer> {
  late final VideoPlayerController _controller;
  var _ready = false;

  @override
  void initState() {
    super.initState();
    _controller = VideoPlayerController.asset(
      tutorialAssetPath(widget.tutorial),
    );
    _controller.addListener(_onTick);
    _open();
  }

  Future<void> _open() async {
    try {
      await _controller.initialize();
      if (!mounted) return;
      await _controller.setVolume(0);
      await _controller.setLooping(true);
      await _controller.play();
      if (!mounted) return;
      setState(() => _ready = true);
    } catch (_) {
      // A missing clip (P19 has not landed) still leaves Close on screen.
      if (mounted) setState(() {});
    }
  }

  void _onTick() {
    if (mounted) setState(() {});
  }

  Future<void> _replay() async {
    await _controller.seekTo(Duration.zero);
    await _controller.play();
  }

  void _close() {
    Navigator.of(context).maybePop();
  }

  @override
  void dispose() {
    _controller.removeListener(_onTick);
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final caption = captionAt(_controller.value.position, widget.captions);
    final aspect = _controller.value.isInitialized
        ? _controller.value.aspectRatio
        : 1.0;
    return Scaffold(
      backgroundColor: Colors.black,
      body: SafeArea(
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Row(
              children: [
                TextButton(
                  key: const ValueKey('tutorial-close'),
                  onPressed: _close,
                  child: const Text(TutorialPlayer.closeLabel),
                ),
                if (widget.offerSkip)
                  TextButton(
                    key: const ValueKey('tutorial-skip'),
                    onPressed: _close,
                    child: const Text(TutorialPlayer.skipLabel),
                  ),
              ],
            ),
            Expanded(
              child: Center(
                child: _ready
                    ? AspectRatio(
                        aspectRatio: aspect == 0 ? 1.0 : aspect,
                        child: VideoPlayer(_controller),
                      )
                    : const SizedBox.shrink(),
              ),
            ),
            if (caption != null)
              Padding(
                padding: const EdgeInsets.fromLTRB(16, 8, 16, 8),
                child: Semantics(
                  // A live region: VoiceOver reads this sentence, and the
                  // next one when the playhead moves it. The key stays on
                  // the Text so a test still finds `tutorial-caption`.
                  liveRegion: true,
                  child: Text(
                    caption,
                    key: const ValueKey('tutorial-caption'),
                    textAlign: TextAlign.center,
                    style: captureType.copyWith(color: Colors.white),
                  ),
                ),
              ),
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 0, 16, 8),
              child: VideoProgressIndicator(
                _controller,
                key: const ValueKey('tutorial-scrubber'),
                allowScrubbing: true,
                padding: const EdgeInsets.symmetric(vertical: 16),
                colors: const VideoProgressColors(
                  playedColor: Colors.white,
                  bufferedColor: Colors.white24,
                  backgroundColor: Colors.white10,
                ),
              ),
            ),
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 0, 16, 16),
              child: FilledButton(
                key: const ValueKey('tutorial-replay'),
                onPressed: _ready ? _replay : null,
                child: const Text(TutorialPlayer.replayLabel),
              ),
            ),
          ],
        ),
      ),
    );
  }
}

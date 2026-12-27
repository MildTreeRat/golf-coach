import 'package:flutter/material.dart';

import '../core/core_api.dart';
import '../state/app_model.dart';
import '../widgets/tutorial_mark.dart';

/// First-run setup's first step: who is swinging. [M38 P19]
///
/// **The name is not checked here.** `create_golfer` is what decides whether a name can key a golfer,
/// and its refusal is shown under the field as Rust wrote it, so this screen holds no copy of the slug
/// rule to drift from (rule 8). A name that folds to a known golfer is that golfer, and the bag screen
/// says so if the stored handedness is not the one ticked here.
///
/// **Settings' Add a golfer is this screen too** (P27), pushed over the tabs with its own [create], so
/// the name and the hand are asked one way wherever a golfer is made.
class SetupScreen extends StatefulWidget {
  const SetupScreen({super.key, required this.model, this.create});

  final AppModel model;

  /// What Continue does with the name and the hand: setup's own step, [AppModel.createGolfer], when
  /// none is given. It throws [Refusal] to keep the screen up with Rust's sentence under the field.
  final Future<void> Function(String name, Handedness handedness)? create;

  @override
  State<SetupScreen> createState() => _SetupScreenState();
}

class _SetupScreenState extends State<SetupScreen> {
  final _name = TextEditingController();
  Handedness _handedness = Handedness.right;
  String? _refusal;
  bool _busy = false;

  @override
  void dispose() {
    _name.dispose();
    super.dispose();
  }

  Future<void> _continue() async {
    setState(() {
      _busy = true;
      _refusal = null;
    });
    try {
      final create = widget.create ?? widget.model.createGolfer;
      await create(_name.text, _handedness);
    } on Refusal catch (refusal) {
      widget.model.logProblem('setup', refusal.message);
      if (mounted) {
        setState(() => _refusal = refusal.message);
      }
    } finally {
      if (mounted) {
        setState(() => _busy = false);
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    return Scaffold(
      appBar: AppBar(title: const Text('Golf Coach')),
      body: SafeArea(
        child: ListView(
          padding: const EdgeInsets.all(24),
          children: [
            const PeelyWelcome(),
            Text('Who is swinging?', style: text.headlineSmall),
            const SizedBox(height: 24),
            // The mark sits beside Name, the first of name and hand (D7). The
            // field is already a tap target tall, so the mark does not push
            // Continue under the keyboard Peely left ten points of clearance for.
            Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Expanded(
                  child: TextField(
                    controller: _name,
                    autofocus: true,
                    textCapitalization: TextCapitalization.words,
                    textInputAction: TextInputAction.done,
                    onSubmitted: _busy ? null : (_) => _continue(),
                    decoration: InputDecoration(
                      labelText: 'Name',
                      border: const OutlineInputBorder(),
                      errorText: _refusal,
                      errorMaxLines: 3,
                    ),
                  ),
                ),
                TutorialMark(
                  core: widget.model.core,
                  tutorialId: 'setup_golfer',
                  label: 'Who is swinging?',
                ),
              ],
            ),
            const SizedBox(height: 24),
            Text('Swings', style: text.titleMedium),
            const SizedBox(height: 8),
            SegmentedButton<Handedness>(
              segments: const [
                ButtonSegment(
                  value: Handedness.right,
                  label: Text('Right-handed'),
                ),
                ButtonSegment(
                  value: Handedness.left,
                  label: Text('Left-handed'),
                ),
              ],
              selected: {_handedness},
              onSelectionChanged: (picked) =>
                  setState(() => _handedness = picked.single),
            ),
            const SizedBox(height: 32),
            FilledButton(
              onPressed: _busy ? null : _continue,
              child: const Text('Continue'),
            ),
          ],
        ),
      ),
    );
  }
}

/// Peely waving above the question, the first thing a new golfer sees, here and in Settings' Add a
/// golfer alike (the M48 plan's D4). A picture and no words, so it is hidden from semantics. [M48 P4]
///
/// **A clone that never fetched him draws nothing, and leaves no gap** (D6). The picture is Epic
/// Games' art in a public repo, so `app/tool/peely_fetch.sh` writes it into a git-ignored directory
/// (D5) and the asset may simply be missing: [Image.errorBuilder] then draws nothing. The space below
/// the picture is drawn by [Image.frameBuilder] rather than by a box beside it, because a failed load
/// never reaches the frame builder, so the question sits at the top exactly as it did before M48. A
/// box beside it would outlive the picture as a gap.
///
/// While the picture is still decoding the frame builder already holds its height, so a fetched
/// clone's question never jumps down as Peely arrives; only a clone with no Peely sees the space
/// close, once, when the load fails.
class PeelyWelcome extends StatelessWidget {
  const PeelyWelcome({super.key});

  /// Where `app/tool/peely_fetch.sh` writes the picture, under the asset directory `pubspec.yaml`
  /// names, which its committed `.gitignore` keeps present in every clone.
  static const asset = 'assets/peely/welcome.png';

  /// How tall Peely is drawn, in points: as tall as leaves the Name field and Continue above the
  /// keyboard, which `autofocus` raises at once, on the iPhone 17 Simulator `sim_test.sh` runs, the
  /// smallest screen the repo tests on (P4). Measured there from screenshots: the list starts at 118
  /// of 874 points and the keyboard's top is at 540, and from the question's top to Continue's bottom
  /// is 324, the field, the hand and Continue each at the theme's 56-point `touchTarget`
  /// (`ui/theme.dart`). With the list's 24 of padding that leaves 74 for Peely and [gap]. The plan's
  /// 160 put all of Continue under the keyboard, and 72 still hid its lower 22 points. At 48
  /// Continue's bottom edge sits at 530, ten points clear. The user's iPhone 15 Pro Max is taller,
  /// so it has room to spare.
  ///
  /// The manifest's `welcome.derived.size` is three times this, the pixels a 3x screen draws, and a
  /// test pins the two together.
  static const height = 48.0;

  /// The space between Peely and the question: 16 rather than the list's 24, since every point of
  /// it is a point Peely cannot have.
  static const gap = 16.0;

  @override
  Widget build(BuildContext context) => Center(
    child: Image.asset(
      asset,
      key: const ValueKey('peely-welcome'),
      height: height,
      excludeFromSemantics: true,
      frameBuilder: (_, image, _, _) => Padding(
        padding: const EdgeInsets.only(bottom: gap),
        child: image,
      ),
      errorBuilder: (_, _, _) => const SizedBox.shrink(),
    ),
  );
}

/// How a handedness reads in a sentence.
String handednessWord(Handedness handedness) => switch (handedness) {
  Handedness.right => 'right-handed',
  Handedness.left => 'left-handed',
};

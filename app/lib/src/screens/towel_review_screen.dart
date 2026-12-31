import 'package:flutter/material.dart';

import '../core/core_api.dart';
import '../state/app_model.dart';
import '../widgets/towel_review.dart';

/// Push the review of a stored towel clip over whatever is showing. [M54 P15]
///
/// The clip played is `towel_clip_path`'s file. A change of flag or inches calls
/// `rewrite_towel_strike` and shows what that answers. It does not call `store_towel_clip`:
/// that call refuses an id already held.
Future<void> showTowelReview(
  BuildContext context,
  AppModel model,
  TowelStored stored,
) async {
  final playerId = model.golfer?.playerId;
  if (playerId == null) return;
  await Navigator.of(context).push<void>(
    MaterialPageRoute(
      fullscreenDialog: true,
      builder: (_) => TowelReviewScreen(
        core: model.core,
        root: model.root,
        playerId: playerId,
        stored: stored,
      ),
    ),
  );
}

/// The review of one stored clip: the sentence, the flag, the inches, and playback. [M54 P15]
///
/// A new flag is written with no inches. The field is how a number is set, and an empty field
/// is no number, not zero. Unclear is written with none. A refusal stays on screen and the
/// strike stays as it was.
class TowelReviewScreen extends StatefulWidget {
  const TowelReviewScreen({
    super.key,
    required this.core,
    required this.root,
    required this.playerId,
    required this.stored,
  });

  final GolfCore core;
  final String root;
  final String playerId;
  final TowelStored stored;

  @override
  State<TowelReviewScreen> createState() => _TowelReviewScreenState();
}

class _TowelReviewScreenState extends State<TowelReviewScreen> {
  late TowelStored _stored;
  String? _clip;
  String? _note;
  bool _busy = false;

  @override
  void initState() {
    super.initState();
    _stored = widget.stored;
    _loadClip();
  }

  Future<void> _loadClip() async {
    try {
      final path = await widget.core.towelClipPath(
        root: widget.root,
        playerId: widget.playerId,
        strikeId: widget.stored.strikeId,
      );
      if (!mounted) return;
      setState(() => _clip = path);
    } on Refusal catch (error) {
      if (!mounted) return;
      setState(() => _note = error.message);
    }
  }

  /// A different flag, with no inches carried over and none invented.
  Future<void> _flag(TowelFlag flag) async {
    if (flag == _stored.flag) return;
    await _write(flag, null);
  }

  /// The inches field as typed. Empty is absent. A word that is not a number goes to Rust as
  /// not-a-number, which it refuses, rather than being turned into zero here.
  Future<void> _inches(String text) async {
    if (_stored.flag == TowelFlag.unclear) return;
    final trimmed = text.trim();
    final inches = trimmed.isEmpty
        ? null
        : double.tryParse(trimmed) ?? double.nan;
    await _write(_stored.flag, inches);
  }

  Future<void> _write(TowelFlag flag, double? inches) async {
    setState(() {
      _busy = true;
      _note = null;
    });
    try {
      final stored = await widget.core.rewriteTowelStrike(
        edit: TowelRewrite(
          root: widget.root,
          playerId: widget.playerId,
          strikeId: _stored.strikeId,
          flag: flag,
          lowPointIn: inches,
        ),
      );
      if (!mounted) return;
      setState(() => _stored = stored);
    } on Refusal catch (error) {
      if (!mounted) return;
      setState(() => _note = error.message);
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Towel')),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          TowelReview(
            stored: _stored,
            clipPath: _clip,
            note: _note,
            onFlag: _busy ? null : _flag,
            onInches: _busy ? null : _inches,
          ),
        ],
      ),
    );
  }
}

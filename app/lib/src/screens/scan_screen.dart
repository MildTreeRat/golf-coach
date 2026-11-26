import 'package:flutter/material.dart';
import 'package:flutter/services.dart' show PlatformException;

import '../core/core_api.dart';
import '../phone/phone.dart';
import '../state/app_model.dart';

/// One club's head scanned, or a scan of it imported (the M45 plan's D3 and C14), and the scans the
/// club already holds. Opened from the scan prompt at the foot of the club view's left drawer.
/// [M45 P36]
///
/// **Scanning sits behind the phone's own check** ([Phone.scanSupport]): iOS 17 or later and a
/// LiDAR camera, as Object Capture asks. Where it cannot, the button is shown and cannot be tapped,
/// and Swift's sentence says why under it, which on the Simulator is that it has no LiDAR camera.
/// **The import is offered everywhere**, since a USDZ made on another phone or a Mac is a scan all
/// the same, and it is how the Simulator tests a scan at all.
///
/// A capture is three calls in one order (`crate::scan`'s module doc): Rust's `begin_scan` mints the
/// scan and makes the folders, Swift's capture writes every image and the model there, and Rust's
/// `keep_scan` records it only once both are. So a capture cancelled, or one that fails, keeps its
/// photos for the next export and records nothing, and this screen says nothing of a cancel, since
/// the golfer chose it. What a kept scan is, and what is kept of it, is Rust's words; the buttons'
/// labels and the list's heading are Dart's, under rule 8 as P33 read it.
///
/// **A scan is not drawn yet**: Rust keeps it unfitted, and fitting it onto the drawn shaft is the
/// plan's P37 (C15), so the club's view is as it was when this screen is closed.
class ScanScreen extends StatefulWidget {
  const ScanScreen({
    super.key,
    required this.model,
    required this.playerId,
    required this.club,
  });

  final AppModel model;

  /// The golfer whose bag the scene was read for.
  final String playerId;

  /// The club as the bag scene named it, whose `club` and `recordedAt` every call is made with.
  final SceneClubView club;

  /// Dart's words for the controls (C14's for the import).
  static const captureLabel = 'Scan the head';
  static const importLabel = 'Import a scan (USDZ)';
  static const keptHeading = 'Kept scans';

  @override
  State<ScanScreen> createState() => _ScanScreenState();
}

class _ScanScreenState extends State<ScanScreen> {
  /// Rust's list, and its refusal, once in.
  ClubScansView? _scans;
  String? _listProblem;

  /// Swift's answer, once in.
  ScanSupport? _support;

  /// A capture or an import under way.
  bool _busy = false;

  /// What the last capture or import was refused with, or failed with.
  String? _problem;

  AppModel get _model => widget.model;

  @override
  void initState() {
    super.initState();
    _read();
    _checkSupport();
  }

  Future<void> _read() async {
    try {
      final scans = await _model.core.clubScans(
        root: _model.root,
        playerId: widget.playerId,
        club: widget.club.club,
        recordedAt: widget.club.recordedAt,
      );
      if (mounted) {
        setState(() => _scans = scans);
      }
    } on Refusal catch (refusal) {
      _model.logProblem('scan', refusal.message);
      if (mounted) {
        setState(() => _listProblem = refusal.message);
      }
    }
  }

  Future<void> _checkSupport() async {
    ScanSupport support;
    try {
      support = await _model.phone.scanSupport();
    } on PlatformException catch (failure) {
      support = ScanSupport(
        supported: false,
        reason: failure.message ?? failure.code,
      );
    }
    if (mounted) {
      setState(() => _support = support);
    }
  }

  /// [action] with the buttons held, its answer shown as the list, and a refusal or a failure as
  /// [_problem]. A `null` answer is the golfer's cancel, which changes nothing.
  Future<void> _run(Future<ClubScansView?> Function() action) async {
    setState(() {
      _busy = true;
      _problem = null;
    });
    ClubScansView? scans;
    String? problem;
    try {
      scans = await action();
    } on Refusal catch (refusal) {
      problem = refusal.message;
    } on PlatformException catch (failure) {
      problem = failure.message ?? failure.code;
    }
    if (problem != null) {
      _model.logProblem('scan', problem);
    }
    if (mounted) {
      setState(() {
        _busy = false;
        _problem = problem;
        if (scans != null) {
          _scans = scans;
        }
      });
    }
  }

  Future<void> _capture() => _run(() async {
    final club = widget.club;
    final slot = await _model.core.beginScan(
      root: _model.root,
      playerId: widget.playerId,
      club: club.club,
      recordedAt: club.recordedAt,
      now: _model.now(),
    );
    final captured = await _model.phone.captureScan(
      imagesDir: slot.imagesDir,
      usdz: slot.usdz,
    );
    if (captured == null) {
      return null;
    }
    return _model.core.keepScan(
      root: _model.root,
      playerId: widget.playerId,
      club: club.club,
      recordedAt: club.recordedAt,
      scanId: slot.scanId,
      capturedAt: slot.capturedAt,
      now: _model.now(),
    );
  });

  Future<void> _import() => _run(() async {
    final picked = await _model.phone.pickScan();
    if (picked == null) {
      return null;
    }
    return _model.core.importScan(
      root: _model.root,
      playerId: widget.playerId,
      club: widget.club.club,
      recordedAt: widget.club.recordedAt,
      usdz: picked,
      now: _model.now(),
    );
  });

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final club = widget.club;
    final scans = _scans;
    final support = _support;
    final open = scans != null && !_busy;
    final reason = support?.reason;
    final problem = _problem;
    return Scaffold(
      appBar: AppBar(title: Text(club.club)),
      body: SafeArea(
        child: ListView(
          padding: const EdgeInsets.only(bottom: 24),
          children: [
            ListTile(
              key: const ValueKey(('scan', 'club')),
              title: Text(club.title),
              subtitle: scans == null ? null : Text(scans.about),
            ),
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 8, 16, 0),
              child: FilledButton.icon(
                key: const ValueKey(('scan', 'capture')),
                icon: const Icon(Icons.view_in_ar_outlined),
                label: const Text(ScanScreen.captureLabel),
                onPressed: open && support?.supported == true ? _capture : null,
              ),
            ),
            if (reason != null)
              Padding(
                padding: const EdgeInsets.fromLTRB(16, 8, 16, 0),
                child: Text(
                  reason,
                  key: const ValueKey(('scan', 'support')),
                  style: theme.textTheme.bodySmall,
                ),
              ),
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 12, 16, 0),
              child: OutlinedButton.icon(
                key: const ValueKey(('scan', 'import')),
                icon: const Icon(Icons.file_open_outlined),
                label: const Text(ScanScreen.importLabel),
                onPressed: open ? _import : null,
              ),
            ),
            if (_busy)
              const Padding(
                padding: EdgeInsets.fromLTRB(16, 16, 16, 0),
                child: LinearProgressIndicator(key: ValueKey(('scan', 'busy'))),
              ),
            if (problem != null)
              Padding(
                padding: const EdgeInsets.fromLTRB(16, 12, 16, 0),
                child: Text(
                  problem,
                  key: const ValueKey(('scan', 'problem')),
                  style: theme.textTheme.bodyMedium?.copyWith(
                    color: theme.colorScheme.error,
                  ),
                ),
              ),
            const SizedBox(height: 16),
            const Divider(height: 1),
            ListTile(
              title: Text(
                ScanScreen.keptHeading,
                style: theme.textTheme.titleSmall,
              ),
            ),
            ..._kept(scans),
          ],
        ),
      ),
    );
  }

  List<Widget> _kept(ClubScansView? scans) {
    final listProblem = _listProblem;
    if (listProblem != null) {
      return [
        ListTile(
          key: const ValueKey(('scan', 'list-problem')),
          title: Text(listProblem),
        ),
      ];
    }
    if (scans == null) {
      return const [];
    }
    return [
      if (scans.none case final none?)
        ListTile(key: const ValueKey(('scan', 'none')), title: Text(none)),
      for (final scan in scans.scans)
        ListTile(
          key: ValueKey(('scan', scan.scanId)),
          leading: Icon(
            scan.images > 0
                ? Icons.photo_camera_outlined
                : Icons.insert_drive_file_outlined,
          ),
          title: Text(scan.title),
          subtitle: Text(scan.status),
        ),
    ];
  }
}

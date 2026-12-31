import 'package:flutter/material.dart';

import '../state/app_model.dart';
import 'bag_column.dart';

/// Clubs and balls that have left the bag. Settings opens this. Profile does not
/// list them.
class PastClubsScreen extends StatelessWidget {
  const PastClubsScreen({super.key, required this.model});

  final AppModel model;

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Past clubs')),
      body: SafeArea(
        child: BagColumn(
          model: model,
          editing: false,
          onlyPast: true,
          shown: true,
        ),
      ),
    );
  }
}

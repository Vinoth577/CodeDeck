import 'package:material_ui/material_ui.dart';

@immutable
class ContinuePracticeAttempt {
  const ContinuePracticeAttempt({
    required this.problemNumber,
    required this.title,
    required this.difficulty,
    required this.relativeTime,
  });

  final String problemNumber;
  final String title;
  final String? difficulty;
  final String? relativeTime;
}

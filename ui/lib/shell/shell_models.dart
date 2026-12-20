import 'package:material_ui/material_ui.dart';

enum WorkspaceDestination {
  home('HOME', 'Home'),
  practice('PRACTICE', 'Practice'),
  progress('PROGRESS', 'Progress'),
  compete('COMPETE', 'Compete'),
  profile('PROFILE', 'Profile');

  const WorkspaceDestination(this.label, this.title);

  /// Uppercase label rendered in the navigation rail.
  final String label;

  /// Human-readable destination name for tooltips and notices.
  final String title;

  static const primary = [home, practice, progress, compete];
}

enum ConnectivityStatus { online, offline }

@immutable
class ShellStatus {
  const ShellStatus({
    required this.connectivity,
    this.streakCount,
    this.syncLabel,
  });

  /// Honest live placeholder until streak, sync, and connectivity are wired.
  static const unavailable = ShellStatus(
    connectivity: ConnectivityStatus.offline,
  );

  final ConnectivityStatus connectivity;

  /// Streak day count, or null when no account data exists yet.
  final int? streakCount;

  /// Relative sync label such as `SYNCED 4m`, or null before any sync.
  final String? syncLabel;
}

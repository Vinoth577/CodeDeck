import '../design/tokens.dart';

/// Shell measurements from `ui/specs/app_shell.md`.
abstract final class ShellMetrics {
  static const double sidebarCollapsedWidth = 64;
  static const double sidebarExpandedWidth = CodeDeckLayout.railWidth;
  static const double topRowHeight = 64;
  static const double searchWidth = 240;
  static const double searchHeight = 34;
  static const double searchRadius = CodeDeckRadius.control;
  static const double searchIconSize = 16;
  static const double headerLeftGap = 20;
  static const double headerRightGap = 18;
  static const double headerHorizontalPadding = CodeDeckSpace.xl;
  static const double logoMarkSize = 28;
  static const double toggleButtonSize = 36;
  static const double navItemSize = 40;
  static const double navHorizontalPadding = CodeDeckSpace.md;
  static const double navListTopPadding = CodeDeckSpace.md;
  static const double navGap = CodeDeckSpace.xs;
  static const double navIconSize = 18;
  static const double navIconGap = CodeDeckSpace.md;
  static const double toggleIconSize = 18;
  static const double headerGlyphSize = 18;
  static const double syncGlyphSize = 16;
  static const double pillGlyphSize = 14;
  static const double wordmarkHeight = CodeDeckFontSize.brand;
  static const double pillRadius = 999;
  static const double pillHorizontalPadding = CodeDeckSpace.md;
  static const double pillVerticalPadding = 6;
  static const double tooltipOffset = CodeDeckSpace.sm;
}

/// Fixed shell copy; account values are supplied by the caller.
abstract final class ShellStrings {
  static const String searchPlaceholder = 'Search (Ctrl + K)';
  static const String openSidebar = 'Open sidebar';
  static const String closeSidebar = 'Close sidebar';
  static const String online = 'ONLINE';
  static const String offline = 'OFFLINE';
  static const String streakPlaceholder = '--';
  static const String syncPlaceholder = 'NOT SYNCED';
}

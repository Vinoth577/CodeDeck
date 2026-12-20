import 'shell_models.dart';

ShellGlyphKind destinationGlyph(WorkspaceDestination destination) {
  return switch (destination) {
    WorkspaceDestination.home => ShellGlyphKind.home,
    WorkspaceDestination.practice => ShellGlyphKind.practice,
    WorkspaceDestination.progress => ShellGlyphKind.progress,
    WorkspaceDestination.compete => ShellGlyphKind.compete,
    WorkspaceDestination.profile => ShellGlyphKind.profile,
  };
}

enum ShellGlyphKind {
  search,
  flame,
  refresh,
  cloud,
  cloudOff,
  panelOpen,
  panelClose,
  panelRest,
  home,
  practice,
  progress,
  compete,
  profile,
}

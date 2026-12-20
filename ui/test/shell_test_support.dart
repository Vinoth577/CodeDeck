import 'package:codedeck/design/background.dart';
import 'package:codedeck/design/theme.dart';
import 'package:codedeck/shell/app_shell.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

const onlineStatus = ShellStatus(
  streakCount: 12,
  syncLabel: 'SYNCED 4m',
  connectivity: ConnectivityStatus.online,
);

Future<void> pumpShell(
  WidgetTester tester, {
  bool collapsed = false,
  WorkspaceDestination selected = WorkspaceDestination.home,
  ShellStatus status = onlineStatus,
  VoidCallback? onToggle,
  ValueChanged<WorkspaceDestination>? onDestination,
}) async {
  tester.view.devicePixelRatio = 1;
  tester.view.physicalSize = const Size(1280, 800);
  addTearDown(tester.view.reset);
  await tester.pumpWidget(
    MaterialApp(
      theme: buildCodeDeckTheme(Brightness.dark),
      home: Scaffold(
        body: CodeDeckBackground(
          child: AppShell(
            status: status,
            collapsed: collapsed,
            selected: selected,
            onToggleSidebar: onToggle ?? () {},
            onDestination: onDestination ?? (_) {},
            child: const SizedBox.expand(),
          ),
        ),
      ),
    ),
  );
  await tester.pumpAndSettle();
}

Text textWidget(WidgetTester tester, String text) =>
    tester.widget<Text>(find.text(text));

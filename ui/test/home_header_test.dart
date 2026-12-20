import 'package:codedeck/design/theme.dart';
import 'package:codedeck/design/tokens.dart';
import 'package:codedeck/home/home_header.dart';
import 'package:codedeck/shell/connectivity_status_pill.dart';
import 'package:codedeck/shell/shell_models.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

Future<void> _pumpHeader(
  WidgetTester tester, {
  required ConnectivityStatus connectivity,
  int streakDays = 12,
  double width = 390,
}) async {
  tester.view.devicePixelRatio = 1;
  tester.view.physicalSize = Size(width, 844);
  addTearDown(tester.view.reset);
  await tester.pumpWidget(
    MaterialApp(
      theme: buildCodeDeckTheme(Brightness.dark),
      home: Scaffold(
        body: HomeHeader(
          streakDays: streakDays,
          connectivity: connectivity,
          compact: true,
        ),
      ),
    ),
  );
  await tester.pumpAndSettle();
}

void main() {
  testWidgets('mobile header shows online status instead of search', (
    tester,
  ) async {
    await _pumpHeader(tester, connectivity: ConnectivityStatus.online);

    expect(find.text('CodeDeck'), findsOneWidget);
    expect(find.text('12'), findsOneWidget);
    expect(find.byType(ConnectivityStatusPill), findsOneWidget);
    expect(find.text('ONLINE'), findsOneWidget);
    expect(find.text('OFFLINE'), findsNothing);
    expect(
      tester.widget<Text>(find.text('ONLINE')).style?.color,
      CodeDeckPalette.dark.pass,
    );
    expect(find.text('Search problems'), findsNothing);
    expect(find.text('Search (Ctrl + K)'), findsNothing);
  });

  testWidgets('mobile header shows offline status from its input', (
    tester,
  ) async {
    await _pumpHeader(
      tester,
      connectivity: ConnectivityStatus.offline,
      width: 320,
    );

    expect(tester.takeException(), isNull);
    expect(find.text('OFFLINE'), findsOneWidget);
    expect(find.text('ONLINE'), findsNothing);
    expect(
      tester.widget<Text>(find.text('OFFLINE')).style?.color,
      CodeDeckPalette.dark.fail,
    );
  });
}

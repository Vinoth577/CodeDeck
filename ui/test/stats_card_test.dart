import 'package:codedeck/design/theme.dart';
import 'package:codedeck/design/tokens.dart';
import 'package:codedeck/home/stats/stats_card.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

const _stats = StatsSnapshot(
  solved: 24,
  attempted: 38,
  accuracy: 63.2,
  easySolved: 12,
  mediumSolved: 8,
  hardSolved: 4,
  attemptedThisWeek: 3,
  accuracyChange: 2.4,
);

void main() {
  testWidgets('renders populated stats and the difficulty color segments', (
    tester,
  ) async {
    await tester.pumpWidget(_statsApp());

    expect(find.text('STATS'), findsOneWidget);
    expect(find.text('24'), findsOneWidget);
    expect(find.text('Easy 12 · Med 8 · Hard 4'), findsOneWidget);
    expect(find.text('38'), findsOneWidget);
    expect(find.text('+3 this week'), findsOneWidget);
    expect(find.text('63.2%'), findsOneWidget);
    expect(find.text('↑ +2.4%'), findsOneWidget);

    final palette = CodeDeckPalette.dark;
    final segments = tester.widgetList<ColoredBox>(find.byType(ColoredBox));
    expect(
      segments.map((segment) => segment.color).where((color) => color.a > 0),
      [palette.progressEasy, palette.progressMedium, palette.progressHard],
    );
  });

  testWidgets('keeps the solved tile wide on mobile with populated values', (
    tester,
  ) async {
    tester.view.physicalSize = const Size(390, 844);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    await tester.pumpWidget(_statsApp());

    final solved = tester.getRect(find.text('Easy 12 · Med 8 · Hard 4'));
    final attempted = tester.getRect(find.text('ATTEMPTED'));
    final accuracy = tester.getRect(find.text('ACCURACY'));
    expect(solved.width, greaterThan(attempted.width));
    expect(attempted.top, accuracy.top);
  });
}

Widget _statsApp() => MaterialApp(
  theme: buildCodeDeckTheme(Brightness.dark),
  home: const Scaffold(
    body: Center(child: StatsCard(stats: _stats)),
  ),
);

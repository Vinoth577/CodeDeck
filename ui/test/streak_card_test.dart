import 'package:codedeck/design/theme.dart';
import 'package:codedeck/home/streak/streak_card.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

const _days = [
  StreakDay(label: 'M', state: StreakDayState.completed),
  StreakDay(label: 'T', state: StreakDayState.completed),
  StreakDay(label: 'W', state: StreakDayState.completed),
  StreakDay(label: 'T', state: StreakDayState.today),
  StreakDay(label: 'F', state: StreakDayState.inactive),
  StreakDay(label: 'S', state: StreakDayState.inactive),
  StreakDay(label: 'S', state: StreakDayState.inactive),
];

void main() {
  testWidgets('renders passed streak metrics and day states', (tester) async {
    await tester.pumpWidget(
      _app(
        const StreakSnapshot(
          hasAttempts: true,
          currentStreak: 7,
          bestStreak: 14,
          days: _days,
        ),
      ),
    );

    expect(find.text('STREAK'), findsOneWidget);
    expect(find.text('BEST: 14D · 7-DAY ACTIVITY'), findsOneWidget);
    expect(find.text('7 day streak', findRichText: true), findsOneWidget);
    expect(find.text('Active today'), findsNothing);
    expect(find.byType(StreakFlameIcon), findsNWidgets(2));
    expect(find.byType(StreakCheckIcon), findsNWidgets(3));
  });

  testWidgets('shows honest first-run message and inactive day tiles', (
    tester,
  ) async {
    await tester.pumpWidget(
      _app(const StreakSnapshot(hasAttempts: false, days: _days)),
    );

    expect(
      find.text('Complete your first practice to start a streak.'),
      findsOneWidget,
    );
    expect(find.text('7'), findsNothing);
    expect(find.byType(StreakCheckIcon), findsNothing);
    expect(find.byType(StreakFlameIcon), findsNothing);
  });

  testWidgets('shows unknown metrics without treating them as first run', (
    tester,
  ) async {
    await tester.pumpWidget(
      _app(const StreakSnapshot(hasAttempts: true, days: _days)),
    );

    expect(find.text('BEST: UNKNOWN · 7-DAY ACTIVITY'), findsOneWidget);
    expect(find.text('unknown'), findsOneWidget);
    expect(
      find.text('Complete your first practice to start a streak.'),
      findsNothing,
    );
  });
}

Widget _app(StreakSnapshot snapshot) => MaterialApp(
  theme: buildCodeDeckTheme(Brightness.dark),
  home: Scaffold(
    body: Center(child: StreakCard(snapshot: snapshot)),
  ),
);

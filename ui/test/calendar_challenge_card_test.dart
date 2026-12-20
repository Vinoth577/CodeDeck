import 'package:codedeck/design/theme.dart';
import 'package:codedeck/home/calendar_challenge/calendar_challenge_card.dart';
import 'package:codedeck/home/calendar_challenge/calendar_math.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  test('month grid lists every calendar day exactly once', () {
    final dates = calendarMonthGrid(DateTime(2026, 11));
    final days = dates
        .where((date) => date.month == 11)
        .map((date) => date.day);
    expect(days, List.generate(30, (index) => index + 1));
  });

  testWidgets('shows monthly calendar and unavailable challenge recovery', (
    tester,
  ) async {
    var retries = 0;
    DateTime? selectedDate;
    await tester.pumpWidget(
      _app(
        challenge: null,
        unavailableMessage: 'Challenge data is offline.',
        onRetry: () => retries++,
        onSelectDate: (date) => selectedDate = date,
      ),
    );

    expect(find.text('CALENDAR'), findsOneWidget);
    expect(find.text('December 2026'), findsOneWidget);
    expect(find.text('4 active days this month'), findsOneWidget);
    expect(find.text('Challenge data is offline.'), findsOneWidget);
    await tester.tap(find.text('Retry'));
    expect(retries, 1);
    await tester.tap(find.text('15').first);
    expect(selectedDate, DateTime(2026, 12, 15));
  });

  testWidgets('renders provided challenge fields and actions', (tester) async {
    var solves = 0;
    var bookmarks = 0;
    var stars = 0;
    await tester.pumpWidget(
      _app(
        challenge: const CalendarChallengeData(
          title: 'Pair Sum',
          summary: 'Find the requested pair in a list of values.',
          difficulty: ChallengeDifficulty.medium,
          difficultyLabel: 'Medium',
          topic: 'Arrays',
          countdown: '14h 22m left',
        ),
        onSolve: () => solves++,
        onBookmark: () => bookmarks++,
        onStar: () => stars++,
      ),
    );

    expect(find.text('Pair Sum'), findsOneWidget);
    expect(
      find.text('Find the requested pair in a list of values.'),
      findsOneWidget,
    );
    expect(find.text('Medium'), findsOneWidget);
    expect(find.text('Arrays'), findsOneWidget);
    expect(find.text('14h 22m left'), findsOneWidget);
    await tester.tap(find.text('Solve Challenge'));
    await tester.tap(find.byTooltip('Bookmark challenge'));
    await tester.tap(find.byTooltip('Star challenge'));
    expect(solves, 1);
    expect(bookmarks, 1);
    expect(stars, 1);
  });
}

Widget _app({
  required CalendarChallengeData? challenge,
  String? unavailableMessage,
  VoidCallback? onRetry,
  VoidCallback? onSolve,
  VoidCallback? onBookmark,
  VoidCallback? onStar,
  ValueChanged<DateTime>? onSelectDate,
}) => MaterialApp(
  theme: buildCodeDeckTheme(Brightness.dark),
  home: Scaffold(
    body: SingleChildScrollView(
      padding: const EdgeInsets.all(16),
      child: CalendarChallengeCard(
        state: CalendarChallengeViewState(
          month: DateTime(2026, 12),
          today: DateTime(2026, 12, 19),
          selectedDate: DateTime(2026, 12, 19),
          activeDates: {DateTime(2026, 12, 14), DateTime(2026, 12, 15)},
          activeDayCount: 4,
          challenge: challenge,
          unavailableMessage: unavailableMessage,
        ),
        actions: CalendarChallengeActions(
          onPreviousMonth: () {},
          onNextMonth: () {},
          onSelectDate: onSelectDate ?? (_) {},
          onRetry: onRetry,
          onSolve: onSolve,
          onBookmark: onBookmark,
          onStar: onStar,
        ),
      ),
    ),
  ),
);

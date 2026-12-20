import 'package:codedeck/design/theme.dart';
import 'package:codedeck/home/continue_practice/continue_practice_card.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  testWidgets('empty state browses problems', (tester) async {
    var browsed = false;
    await tester.pumpWidget(
      _app(
        ContinuePracticeCard(
          attempts: const [],
          onBrowse: () => browsed = true,
        ),
      ),
    );

    expect(find.text('No recent attempts'), findsOneWidget);
    await tester.tap(find.text('Browse problems'));
    expect(browsed, isTrue);
  });

  testWidgets('shows at most three rows and resumes selected attempt', (
    tester,
  ) async {
    final attempts = List.generate(
      4,
      (index) => ContinuePracticeAttempt(
        problemNumber: '00$index',
        title: 'Problem $index',
        difficulty: 'Easy',
        relativeTime: '14m ago',
      ),
    );
    ContinuePracticeAttempt? resumed;
    await tester.pumpWidget(
      _app(
        ContinuePracticeCard(
          attempts: attempts,
          onBrowse: () {},
          onResume: (attempt) => resumed = attempt,
        ),
      ),
    );

    expect(find.textContaining('Problem 0'), findsOneWidget);
    expect(find.textContaining('Problem 2'), findsOneWidget);
    expect(find.textContaining('Problem 3'), findsNothing);
    await tester.tap(find.byIcon(Icons.arrow_forward).first);
    expect(resumed, attempts.first);
  });

  testWidgets('mobile uses compact arrow and does not overflow', (
    tester,
  ) async {
    tester.view.devicePixelRatio = 1;
    tester.view.physicalSize = const Size(390, 280);
    addTearDown(tester.view.reset);
    await tester.pumpWidget(
      _app(
        ContinuePracticeCard(
          attempts: const [
            ContinuePracticeAttempt(
              problemNumber: '042',
              title:
                  'A very long problem title that should truncate in this row',
              difficulty: 'Medium',
              relativeTime: '14m ago',
            ),
          ],
          onBrowse: () {},
          onResume: (_) {},
        ),
      ),
    );

    expect(find.byIcon(Icons.arrow_forward), findsOneWidget);
    expect(tester.takeException(), isNull);
  });
}

Widget _app(Widget child) => MaterialApp(
  theme: buildCodeDeckTheme(Brightness.dark),
  home: Scaffold(body: Center(child: child)),
);

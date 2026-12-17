import 'package:codedeck/app.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  testWidgets('renders mobile shell and navigates between tabs', (
    tester,
  ) async {
    await tester.pumpWidget(const CodeDeckApp());

    expect(find.text('DAILY CHALLENGE'), findsOneWidget);
    expect(find.text('STREAK INSTRUMENT'), findsOneWidget);
    expect(find.textContaining('STRK 0'), findsOneWidget);
    expect(find.text('PRACTICE'), findsOneWidget);

    await tester.tap(find.text('PRACTICE'));
    await tester.pump();

    expect(
      find.text('This screen is scaffolded, not wired yet.'),
      findsOneWidget,
    );
  });

  testWidgets('desktop layout shows the 240px rail', (tester) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.resetPhysicalSize);
    addTearDown(tester.view.resetDevicePixelRatio);

    await tester.pumpWidget(const CodeDeckApp());

    expect(find.text('CODEDECK'), findsOneWidget);
    expect(find.text('CORE v0.1.0'), findsOneWidget);
    expect(find.text('Your next rep.'), findsOneWidget);

    final rail = tester.widget<Container>(
      find
          .ancestor(of: find.text('CODEDECK'), matching: find.byType(Container))
          .last,
    );
    expect(rail.constraints?.maxWidth, 240);
  });
}

import 'package:codedeck/app.dart';
import 'package:codedeck/design/background.dart';
import 'package:codedeck/design/tokens.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  testWidgets('app boots onto the single dark background canvas', (
    tester,
  ) async {
    await tester.pumpWidget(const CodeDeckApp());
    await tester.pump();

    expect(tester.takeException(), isNull);
    expect(find.byType(CodeDeckBackground), findsOneWidget);
    final context = tester.element(find.byType(CodeDeckBackground));
    expect(Theme.of(context).brightness, Brightness.dark);
    expect(Theme.of(context).scaffoldBackgroundColor, CodeDeckPalette.dark.bg);
    expect(
      Theme.of(context).textTheme.bodyLarge?.fontFamily,
      CodeDeckFonts.sans,
    );
    expect(
      Theme.of(context).textTheme.headlineLarge?.fontFamily,
      CodeDeckFonts.mono,
    );
  });

  testWidgets('light appearance renders the light canvas', (tester) async {
    await tester.pumpWidget(const CodeDeckApp(brightness: Brightness.light));
    await tester.pump();

    final context = tester.element(find.byType(CodeDeckBackground));
    expect(Theme.of(context).brightness, Brightness.light);
    expect(Theme.of(context).scaffoldBackgroundColor, CodeDeckPalette.light.bg);
  });
}

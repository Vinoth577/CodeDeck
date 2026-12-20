import 'package:codedeck/design/theme.dart';
import 'package:codedeck/design/tokens.dart';
import 'package:codedeck/shell/sidebar_tooltip.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  testWidgets('inserts and updates overlay when initially visible and message '
      'changes', (tester) async {
    Widget build(String message) => MaterialApp(
      theme: buildCodeDeckTheme(Brightness.dark),
      home: Scaffold(
        body: Center(
          child: SidebarTooltip(
            message: message,
            visible: true,
            child: const SizedBox.square(dimension: 40),
          ),
        ),
      ),
    );

    await tester.pumpWidget(build('First'));
    await tester.pumpAndSettle();

    expect(find.text('First'), findsOneWidget);
    expect(tester.getSize(find.text('First')).height, lessThan(30));
    for (final element in find.byType(Container).evaluate()) {
      final container = element.widget as Container;
      final decoration = container.decoration;
      if (decoration is BoxDecoration &&
          decoration.color == CodeDeckPalette.dark.surfaceRaised) {
        final size = (element.renderObject! as RenderBox).size;
        expect(size.width, lessThan(260));
        expect(size.height, lessThan(60));
      }
    }

    await tester.pumpWidget(build('Second'));
    await tester.pumpAndSettle();

    expect(find.text('Second'), findsOneWidget);
    expect(find.text('First'), findsNothing);
  });
}

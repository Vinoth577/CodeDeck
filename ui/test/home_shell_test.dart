import 'package:codedeck/app.dart';
import 'package:codedeck/home/home_header.dart';
import 'package:codedeck/shell/app_shell.dart';
import 'package:codedeck/shell/mobile_navigation.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('Home shell integration', () {
    testWidgets('desktop Home uses the shell with honest placeholders and no '
        'footer or grid', (tester) async {
      tester.view.devicePixelRatio = 1;
      tester.view.physicalSize = const Size(1600, 1000);
      addTearDown(tester.view.reset);
      await tester.pumpWidget(const CodeDeckApp());
      await tester.pumpAndSettle();

      expect(find.byType(AppShell), findsOneWidget);
      expect(find.text('--'), findsOneWidget);
      expect(find.text('NOT SYNCED'), findsOneWidget);
      expect(find.text('OFFLINE'), findsOneWidget);
      expect(find.textContaining('938 PROBLEMS'), findsNothing);
    });

    testWidgets('narrow Home keeps compact header and bottom navigation', (
      tester,
    ) async {
      tester.view.devicePixelRatio = 1;
      tester.view.physicalSize = const Size(390, 844);
      addTearDown(tester.view.reset);
      await tester.pumpWidget(const CodeDeckApp());
      await tester.pumpAndSettle();

      expect(find.byType(AppShell), findsNothing);
      expect(find.byType(HomeHeader), findsOneWidget);
      expect(find.byType(MobileNavigation), findsOneWidget);
    });
  });
}

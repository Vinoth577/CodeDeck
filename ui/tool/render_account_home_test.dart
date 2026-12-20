import 'dart:io';
import 'dart:ui' as ui;

import 'package:codedeck/design/theme.dart';
import 'package:codedeck/home/calendar_challenge/calendar_challenge_card.dart';
import 'package:codedeck/home/continue_practice/continue_practice_card.dart';
import 'package:codedeck/home/home_content_layout.dart';
import 'package:codedeck/home/stats/stats_card.dart';
import 'package:codedeck/home/streak/streak_card.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

const _accountStats = StatsSnapshot(solved: 623, accuracy: 83.9);

Future<void> _loadFonts() async {
  for (final (family, path) in const [
    ('Geist', 'assets/fonts/Geist-Variable.ttf'),
    ('JetBrains Mono', 'assets/fonts/JetBrainsMono-Variable.ttf'),
  ]) {
    final loader = FontLoader(family)..addFont(rootBundle.load(path));
    await loader.load();
  }
}

Future<void> _render(
  WidgetTester tester, {
  required String filename,
  required Size size,
  required bool mobile,
}) async {
  await _loadFonts();
  tester.view.devicePixelRatio = 1;
  tester.view.physicalSize = size;
  addTearDown(tester.view.reset);
  final key = GlobalKey();
  await tester.pumpWidget(
    RepaintBoundary(
      key: key,
      child: MaterialApp(
        theme: buildCodeDeckTheme(Brightness.dark),
        home: Scaffold(
          body: SingleChildScrollView(
            padding: const EdgeInsets.all(16),
            child: HomeContentLayout(
              mobile: mobile,
              stats: const StatsCard(stats: _accountStats),
              streak: const StreakCard(
                snapshot: StreakSnapshot(
                  hasAttempts: false,
                  days: [
                    StreakDay(label: 'M', state: StreakDayState.inactive),
                    StreakDay(label: 'T', state: StreakDayState.inactive),
                    StreakDay(label: 'W', state: StreakDayState.inactive),
                    StreakDay(label: 'T', state: StreakDayState.inactive),
                    StreakDay(label: 'F', state: StreakDayState.inactive),
                    StreakDay(label: 'S', state: StreakDayState.inactive),
                    StreakDay(label: 'S', state: StreakDayState.inactive),
                  ],
                ),
              ),
              calendarChallenge: CalendarChallengeCard(
                state: CalendarChallengeViewState(
                  month: DateTime(2026, 12),
                  today: DateTime(2026, 12, 20),
                  selectedDate: DateTime(2026, 12, 20),
                  activeDates: const {},
                  activeDayCount: 0,
                  challenge: null,
                  unavailableMessage: 'Challenge data is not available.',
                ),
                actions: CalendarChallengeActions(
                  onPreviousMonth: () {},
                  onNextMonth: () {},
                  onSelectDate: (_) {},
                  onRetry: () {},
                  onSolve: () {},
                  onBookmark: () {},
                  onStar: () {},
                ),
              ),
              continuePractice: ContinuePracticeCard(
                attempts: const [],
                onBrowse: () {},
              ),
            ),
          ),
        ),
      ),
    ),
  );
  await tester.pump();
  expect(find.text('623'), findsOneWidget);
  expect(find.text('83.9%'), findsOneWidget);
  final boundary =
      key.currentContext!.findRenderObject()! as RenderRepaintBoundary;
  final data = await tester.runAsync<ByteData>(() async {
    final image = await boundary.toImage();
    final bytes = await image.toByteData(format: ui.ImageByteFormat.png);
    image.dispose();
    return bytes!;
  });
  final path = '/tmp/opencode/codedeck-preview/$filename';
  File(path).parent.createSync(recursive: true);
  File(path).writeAsBytesSync(data!.buffer.asUint8List());
  stdout.writeln('preview: $path');
}

void main() {
  testWidgets('renders desktop with account stats', (tester) async {
    await _render(
      tester,
      filename: 'home_account_desktop.png',
      size: const Size(1440, 900),
      mobile: false,
    );
  });
  testWidgets('renders mobile with account stats', (tester) async {
    await _render(
      tester,
      filename: 'home_account_mobile.png',
      size: const Size(390, 844),
      mobile: true,
    );
  });
}

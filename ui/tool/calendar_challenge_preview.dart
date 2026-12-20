import 'dart:io';
import 'dart:ui' as ui;

import 'package:codedeck/design/theme.dart';
import 'package:codedeck/home/calendar_challenge/calendar_challenge_card.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

Future<void> loadCalendarPreviewFonts() async {
  for (final (family, path) in const [
    ('Geist', 'assets/fonts/Geist-Variable.ttf'),
    ('JetBrains Mono', 'assets/fonts/JetBrainsMono-Variable.ttf'),
  ]) {
    final loader = FontLoader(family)..addFont(rootBundle.load(path));
    await loader.load();
  }
}

Future<void> renderCalendarChallenge(
  WidgetTester tester, {
  required String name,
  required Size size,
  required double pixelRatio,
  required String directory,
}) async {
  await loadCalendarPreviewFonts();
  tester.view.devicePixelRatio = pixelRatio;
  tester.view.physicalSize = size * pixelRatio;
  addTearDown(tester.view.reset);
  final key = GlobalKey();
  await tester.pumpWidget(
    RepaintBoundary(
      key: key,
      child: MaterialApp(
        debugShowCheckedModeBanner: false,
        theme: buildCodeDeckTheme(Brightness.dark),
        home: Scaffold(
          body: SingleChildScrollView(
            padding: const EdgeInsets.all(16),
            child: CalendarChallengeCard(
              month: DateTime(2026, 12),
              today: DateTime(2026, 12, 19),
              selectedDate: DateTime(2026, 12, 19),
              activeDates: {
                DateTime(2026, 12, 14),
                DateTime(2026, 12, 15),
                DateTime(2026, 12, 16),
              },
              activeDayCount: 3,
              challenge: const CalendarChallengeData(
                title: 'Pair Sum',
                summary: 'Find the requested pair in a list of values.',
                difficulty: ChallengeDifficulty.medium,
                difficultyLabel: 'Medium',
                topic: 'Arrays',
                countdown: '14h 22m left',
              ),
              unavailableMessage: null,
              onPreviousMonth: () {},
              onNextMonth: () {},
              onSelectDate: (_) {},
              onRetry: () {},
              onSolve: () {},
              bookmarked: false,
              starred: false,
              onBookmark: () {},
              onStar: () {},
            ),
          ),
        ),
      ),
    ),
  );
  await tester.pump();
  final boundary =
      key.currentContext!.findRenderObject()! as RenderRepaintBoundary;
  final data = await tester.runAsync<ByteData>(() async {
    final image = await boundary.toImage(pixelRatio: pixelRatio);
    final bytes = await image.toByteData(format: ui.ImageByteFormat.png);
    image.dispose();
    return bytes!;
  });
  final file = File('$directory/$name');
  file.parent.createSync(recursive: true);
  file.writeAsBytesSync(data!.buffer.asUint8List());
  stdout.writeln(
    'preview: ${file.path} (${size.width * pixelRatio}x${size.height * pixelRatio})',
  );
}

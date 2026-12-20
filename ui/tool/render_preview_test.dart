import 'dart:io';
import 'dart:ui' as ui;

import 'package:codedeck/app.dart';
import 'package:codedeck/design/theme.dart';
import 'package:codedeck/home/stats/stats_card.dart';
import 'package:codedeck/home/streak/streak_card.dart';
import 'package:codedeck/home/continue_practice/continue_practice_card.dart';
import 'package:codedeck/shell/app_shell.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'app_shell_preview.dart';
import 'calendar_challenge_preview.dart';

const _previewStats = StatsSnapshot(
  solved: 24,
  attempted: 38,
  accuracy: 63.2,
  easySolved: 12,
  mediumSolved: 8,
  hardSolved: 4,
  attemptedThisWeek: 3,
  accuracyChange: 2.4,
);

const _previewStreak = StreakSnapshot(
  hasAttempts: true,
  currentStreak: 7,
  bestStreak: 14,
  days: [
    StreakDay(label: 'M', state: StreakDayState.completed),
    StreakDay(label: 'T', state: StreakDayState.completed),
    StreakDay(label: 'W', state: StreakDayState.completed),
    StreakDay(label: 'T', state: StreakDayState.today),
    StreakDay(label: 'F', state: StreakDayState.inactive),
    StreakDay(label: 'S', state: StreakDayState.inactive),
    StreakDay(label: 'S', state: StreakDayState.inactive),
  ],
);

Future<void> _render(
  WidgetTester tester, {
  required String name,
  required Size size,
  required double pixelRatio,
  required Brightness brightness,
  required String directory,
}) async {
  await _loadPreviewFonts();
  tester.view.devicePixelRatio = pixelRatio;
  tester.view.physicalSize = size * pixelRatio;
  addTearDown(tester.view.reset);

  final key = GlobalKey();
  await tester.pumpWidget(
    RepaintBoundary(
      key: key,
      child: CodeDeckApp(brightness: brightness),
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

Future<void> _renderStats(
  WidgetTester tester, {
  required String name,
  required Size size,
  required double pixelRatio,
  required String directory,
}) async {
  await _loadPreviewFonts();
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
          body: Center(
            child: SingleChildScrollView(
              padding: const EdgeInsets.all(16),
              child: SizedBox(
                width: size.width - 32,
                child: const StatsCard(stats: _previewStats),
              ),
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

Future<void> _renderStreak(
  WidgetTester tester, {
  required String name,
  required Size size,
  required String directory,
}) async {
  await _loadPreviewFonts();
  tester.view.devicePixelRatio = 1;
  tester.view.physicalSize = size;
  addTearDown(tester.view.reset);
  final key = GlobalKey();
  await tester.pumpWidget(
    RepaintBoundary(
      key: key,
      child: MaterialApp(
        debugShowCheckedModeBanner: false,
        theme: buildCodeDeckTheme(Brightness.dark),
        home: Scaffold(
          body: Center(
            child: SingleChildScrollView(
              padding: const EdgeInsets.all(16),
              child: SizedBox(
                width: size.width - 32,
                child: const StreakCard(snapshot: _previewStreak),
              ),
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
    final image = await boundary.toImage();
    final bytes = await image.toByteData(format: ui.ImageByteFormat.png);
    image.dispose();
    return bytes!;
  });
  final file = File('$directory/$name');
  file.parent.createSync(recursive: true);
  file.writeAsBytesSync(data!.buffer.asUint8List());
  stdout.writeln('preview: ${file.path} (${size.width}x${size.height})');
}

Future<void> _loadPreviewFonts() async {
  for (final (family, path) in const [
    ('Geist', 'assets/fonts/Geist-Variable.ttf'),
    ('JetBrains Mono', 'assets/fonts/JetBrainsMono-Variable.ttf'),
  ]) {
    final loader = FontLoader(family)..addFont(rootBundle.load(path));
    await loader.load();
  }
}

void main() {
  final directory =
      Platform.environment['PREVIEW_DIR'] ??
      '${Directory.systemTemp.path}/codedeck_preview';

  testWidgets('desktop dark background preview', (tester) async {
    await _render(
      tester,
      name: 'background_desktop_dark.png',
      size: const Size(1440, 900),
      pixelRatio: 1,
      brightness: Brightness.dark,
      directory: directory,
    );
  });

  testWidgets('desktop light background preview', (tester) async {
    await _render(
      tester,
      name: 'background_desktop_light.png',
      size: const Size(1440, 900),
      pixelRatio: 1,
      brightness: Brightness.light,
      directory: directory,
    );
  });

  testWidgets('phone dark background preview', (tester) async {
    await _render(
      tester,
      name: 'background_phone_dark.png',
      size: const Size(390, 844),
      pixelRatio: 2,
      brightness: Brightness.dark,
      directory: directory,
    );
  });

  testWidgets('phone light background preview', (tester) async {
    await _render(
      tester,
      name: 'background_phone_light.png',
      size: const Size(390, 844),
      pixelRatio: 2,
      brightness: Brightness.light,
      directory: directory,
    );
  });

  testWidgets('stats desktop preview', (tester) async {
    await _renderStats(
      tester,
      name: 'stats_desktop.png',
      size: const Size(1200, 360),
      pixelRatio: 1,
      directory: directory,
    );
  });

  testWidgets('streak desktop preview', (tester) async {
    await _renderStreak(
      tester,
      name: 'streak_desktop.png',
      size: const Size(720, 300),
      directory: directory,
    );
  });

  testWidgets('streak phone preview', (tester) async {
    await _renderStreak(
      tester,
      name: 'streak_mobile.png',
      size: const Size(390, 280),
      directory: directory,
    );
  });

  testWidgets('stats mobile preview', (tester) async {
    await _renderStats(
      tester,
      name: 'stats_mobile.png',
      size: const Size(390, 600),
      pixelRatio: 2,
      directory: directory,
    );
  });

  testWidgets('continue practice desktop preview', (tester) async {
    await _renderContinuePractice(
      tester,
      name: 'continue_practice_desktop.png',
      size: const Size(720, 320),
      pixelRatio: 1,
      directory: directory,
    );
  });

  testWidgets('continue practice mobile preview', (tester) async {
    await _renderContinuePractice(
      tester,
      name: 'continue_practice_mobile.png',
      size: const Size(390, 340),
      pixelRatio: 2,
      directory: directory,
    );
  });

  testWidgets('calendar challenge desktop preview', (tester) async {
    await renderCalendarChallenge(
      tester,
      name: 'calendar_challenge_desktop.png',
      size: const Size(720, 760),
      pixelRatio: 1,
      directory: directory,
    );
  });

  testWidgets('calendar challenge mobile preview', (tester) async {
    await renderCalendarChallenge(
      tester,
      name: 'calendar_challenge_mobile.png',
      size: const Size(390, 844),
      pixelRatio: 2,
      directory: directory,
    );
  });

  testWidgets('app shell expanded preview', (tester) async {
    await renderAppShellPreview(
      tester,
      name: 'app_shell_expanded.png',
      size: const Size(1440, 900),
      pixelRatio: 1,
      directory: directory,
      collapsed: false,
      selected: WorkspaceDestination.practice,
      status: const ShellStatus(
        streakCount: 12,
        syncLabel: 'SYNCED 4m',
        connectivity: ConnectivityStatus.online,
      ),
    );
  });

  testWidgets('app shell collapsed preview', (tester) async {
    await renderAppShellPreview(
      tester,
      name: 'app_shell_collapsed.png',
      size: const Size(1440, 900),
      pixelRatio: 1,
      directory: directory,
      collapsed: true,
      selected: WorkspaceDestination.practice,
      status: const ShellStatus(
        streakCount: 12,
        syncLabel: 'SYNCED 4m',
        connectivity: ConnectivityStatus.online,
      ),
    );
  });

  testWidgets('app shell header online preview', (tester) async {
    await renderAppHeaderPreview(
      tester,
      name: 'app_shell_header_online.png',
      size: const Size(1000, 64),
      pixelRatio: 1,
      directory: directory,
      status: const ShellStatus(
        streakCount: 12,
        syncLabel: 'SYNCED 4m',
        connectivity: ConnectivityStatus.online,
      ),
    );
  });

  testWidgets('app shell header offline preview', (tester) async {
    await renderAppHeaderPreview(
      tester,
      name: 'app_shell_header_offline.png',
      size: const Size(1000, 64),
      pixelRatio: 1,
      directory: directory,
      status: const ShellStatus(
        streakCount: 12,
        syncLabel: 'SYNCED 4m',
        connectivity: ConnectivityStatus.offline,
      ),
    );
  });

  testWidgets('app shell header placeholders preview', (tester) async {
    await renderAppHeaderPreview(
      tester,
      name: 'app_shell_header_placeholders.png',
      size: const Size(1000, 64),
      pixelRatio: 1,
      directory: directory,
      status: ShellStatus.unavailable,
    );
  });
}

Future<void> _renderContinuePractice(
  WidgetTester tester, {
  required String name,
  required Size size,
  required double pixelRatio,
  required String directory,
}) async {
  await _loadPreviewFonts();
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
          body: Center(
            child: SingleChildScrollView(
              padding: const EdgeInsets.all(16),
              child: SizedBox(
                width: size.width - 32,
                child: ContinuePracticeCard(
                  attempts: [
                    ContinuePracticeAttempt(
                      problemNumber: '042',
                      title: 'Merge Intervals',
                      difficulty: 'Medium',
                      relativeTime: '14m ago',
                    ),
                    ContinuePracticeAttempt(
                      problemNumber: '017',
                      title: 'Two Sum',
                      difficulty: 'Easy',
                      relativeTime: 'Yesterday',
                    ),
                  ],
                  onBrowse: () {},
                  onResume: (_) {},
                ),
              ),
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
  stdout.writeln('preview: ${file.path}');
}

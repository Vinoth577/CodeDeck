import 'package:material_ui/material_ui.dart';

import '../design/background.dart';
import '../design/tokens.dart';
import 'app_shell.dart';
import 'calendar_challenge/calendar_challenge_card.dart';
import 'continue_practice/continue_practice_card.dart';
import 'home_header.dart';
import 'home_content_layout.dart';
import 'stats/stats_card.dart';
import 'streak/streak_card.dart';

class CodeDeckHomePage extends StatefulWidget {
  const CodeDeckHomePage({super.key});

  @override
  State<CodeDeckHomePage> createState() => _CodeDeckHomePageState();
}

class _CodeDeckHomePageState extends State<CodeDeckHomePage> {
  bool _railCollapsed = false;

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (context, constraints) {
        final mobile = constraints.maxWidth < CodeDeckLayout.desktopBreakpoint;
        return Scaffold(
          backgroundColor: Colors.transparent,
          body: CodeDeckBackground(
            child: Row(
              children: [
                if (!mobile)
                  WorkspaceRail(
                    collapsed: _railCollapsed,
                    onToggle: () =>
                        setState(() => _railCollapsed = !_railCollapsed),
                    onDestination: _onDestination,
                  ),
                Expanded(
                  child: Column(
                    children: [
                      HomeHeader(streakDays: 0, compact: mobile),
                      Expanded(
                        child: _HomeBody(
                          mobile: mobile,
                          onBrowse: () =>
                              _onDestination(WorkspaceDestination.practice),
                        ),
                      ),
                      const _HomeFooter(),
                    ],
                  ),
                ),
              ],
            ),
          ),
          bottomNavigationBar: mobile
              ? MobileNavigation(onDestination: _onDestination)
              : null,
        );
      },
    );
  }

  void _onDestination(WorkspaceDestination destination) {
    if (destination == WorkspaceDestination.home) return;
    final label = switch (destination) {
      WorkspaceDestination.home => 'Home',
      WorkspaceDestination.practice => 'Practice',
      WorkspaceDestination.progress => 'Progress',
      WorkspaceDestination.compete => 'Compete',
    };
    ScaffoldMessenger.of(context)
      ..hideCurrentSnackBar()
      ..showSnackBar(
        SnackBar(content: Text('$label will be added in a later UI slice.')),
      );
  }
}

class _HomeBody extends StatelessWidget {
  const _HomeBody({required this.mobile, required this.onBrowse});

  final bool mobile;
  final VoidCallback onBrowse;

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (context, constraints) {
        final stacked = constraints.maxWidth < 1080;
        return SingleChildScrollView(
          padding: EdgeInsets.all(mobile ? 16 : 28),
          child: Center(
            child: ConstrainedBox(
              constraints: const BoxConstraints(maxWidth: 1440),
              child: stacked
                  ? _HomeContent(mobile: true, onBrowse: onBrowse)
                  : _HomeContent(mobile: false, onBrowse: onBrowse),
            ),
          ),
        );
      },
    );
  }
}

class _HomeContent extends StatelessWidget {
  const _HomeContent({required this.mobile, required this.onBrowse});

  final bool mobile;
  final VoidCallback onBrowse;

  @override
  Widget build(BuildContext context) {
    return HomeContentLayout(
      mobile: mobile,
      stats: const StatsCard(),
      streak: const StreakCard(
        snapshot: StreakSnapshot(
          hasAttempts: false,
          currentStreak: null,
          bestStreak: null,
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
      calendarChallenge: const _UnavailableCalendarChallenge(),
      continuePractice: ContinuePracticeCard(
        attempts: const [],
        onBrowse: onBrowse,
      ),
    );
  }
}

class _UnavailableCalendarChallenge extends StatefulWidget {
  const _UnavailableCalendarChallenge();

  @override
  State<_UnavailableCalendarChallenge> createState() =>
      _UnavailableCalendarChallengeState();
}

class _UnavailableCalendarChallengeState
    extends State<_UnavailableCalendarChallenge> {
  late DateTime _month = DateTime(DateTime.now().year, DateTime.now().month);

  @override
  Widget build(BuildContext context) {
    final today = DateTime.now();
    return CalendarChallengeCard(
      month: _month,
      today: today,
      activeDates: const {},
      activeDayCount: 0,
      challenge: null,
      unavailableMessage: 'Daily challenges are not available yet.',
      onPreviousMonth: () =>
          setState(() => _month = DateTime(_month.year, _month.month - 1)),
      onNextMonth: () =>
          setState(() => _month = DateTime(_month.year, _month.month + 1)),
      onSelectDate: (_) {},
      onRetry: () {},
      onSolve: () {},
      bookmarked: false,
      starred: false,
      onBookmark: () {},
      onStar: () {},
    );
  }
}

class _HomeFooter extends StatelessWidget {
  const _HomeFooter();

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Container(
      height: 32,
      padding: const EdgeInsets.symmetric(horizontal: 24),
      decoration: BoxDecoration(
        color: palette.surface,
        border: Border(top: BorderSide(color: palette.border)),
      ),
      alignment: Alignment.centerLeft,
      child: Text(
        '938 PROBLEMS IN THE BUNDLED CORPUS',
        style: TextStyle(
          color: palette.text3,
          fontFamily: CodeDeckFonts.mono,
          fontSize: CodeDeckFontSize.eyebrow,
          letterSpacing: 0.45,
        ),
      ),
    );
  }
}

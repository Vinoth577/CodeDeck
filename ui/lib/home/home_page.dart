import 'package:material_ui/material_ui.dart';

import '../design/background.dart';
import '../design/tokens.dart';
import '../shell/app_shell.dart';
import '../shell/mobile_navigation.dart';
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
        const status = ShellStatus.unavailable;
        final body = _HomeBody(
          mobile: mobile,
          onBrowse: () => _onDestination(WorkspaceDestination.practice),
        );
        return Scaffold(
          backgroundColor: Colors.transparent,
          body: CodeDeckBackground(
            child: mobile
                ? Column(
                    children: [
                      HomeHeader(
                        streakDays: null,
                        connectivity: status.connectivity,
                        compact: true,
                      ),
                      Expanded(child: body),
                    ],
                  )
                : AppShell(
                    status: status,
                    collapsed: _railCollapsed,
                    selected: WorkspaceDestination.home,
                    onToggleSidebar: () =>
                        setState(() => _railCollapsed = !_railCollapsed),
                    onDestination: _onDestination,
                    child: body,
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
    ScaffoldMessenger.of(context)
      ..hideCurrentSnackBar()
      ..showSnackBar(
        SnackBar(
          content: Text(
            '${destination.title} will be added in a later UI slice.',
          ),
        ),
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
              child: _HomeContent(mobile: stacked, onBrowse: onBrowse),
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
  late DateTime _month;
  late DateTime _selectedDate;

  @override
  void initState() {
    super.initState();
    final now = DateTime.now();
    _month = DateTime(now.year, now.month);
    _selectedDate = DateTime(now.year, now.month, now.day);
  }

  String get _message {
    final now = DateTime.now();
    final isToday =
        _selectedDate.year == now.year &&
        _selectedDate.month == now.month &&
        _selectedDate.day == now.day;
    if (isToday) {
      return 'Daily challenges are not available yet.';
    }
    return 'No challenge available for '
        '${_selectedDate.day}.${_selectedDate.month}.${_selectedDate.year}.';
  }

  @override
  Widget build(BuildContext context) {
    final today = DateTime.now();
    return CalendarChallengeCard(
      month: _month,
      today: today,
      selectedDate: _selectedDate,
      activeDates: const {},
      activeDayCount: 0,
      challenge: null,
      unavailableMessage: _message,
      onPreviousMonth: () =>
          setState(() => _month = DateTime(_month.year, _month.month - 1)),
      onNextMonth: () =>
          setState(() => _month = DateTime(_month.year, _month.month + 1)),
      onSelectDate: (date) => setState(() => _selectedDate = date),
      onRetry: null,
      onSolve: () {},
      bookmarked: false,
      starred: false,
      onBookmark: () {},
      onStar: () {},
    );
  }
}

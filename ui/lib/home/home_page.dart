import 'package:material_ui/material_ui.dart';

import '../design/background.dart';
import '../design/tokens.dart';
import '../shell/app_shell.dart';
import '../shell/mobile_navigation.dart';
import 'calendar_challenge/calendar_challenge_card.dart';
import 'continue_practice/continue_practice_card.dart';
import 'home_header.dart';
import 'home_content_layout.dart';
import 'home_controller.dart';
import 'stats/stats_card.dart';
import 'streak/streak_card.dart';

class CodeDeckHomePage extends StatefulWidget {
  const CodeDeckHomePage({super.key});

  @override
  State<CodeDeckHomePage> createState() => _CodeDeckHomePageState();
}

class _CodeDeckHomePageState extends State<CodeDeckHomePage> {
  final HomeController _controller = HomeController();

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: _controller,
      builder: (context, _) => LayoutBuilder(
        builder: (context, constraints) {
          final mobile =
              constraints.maxWidth < CodeDeckLayout.desktopBreakpoint;
          const status = ShellStatus.unavailable;
          final body = _HomeBody(
            mobile: mobile,
            controller: _controller,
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
                      collapsed: _controller.railCollapsed,
                      selected: WorkspaceDestination.home,
                      onToggleSidebar: _controller.toggleRail,
                      onDestination: _onDestination,
                      child: body,
                    ),
            ),
            bottomNavigationBar: mobile
                ? MobileNavigation(onDestination: _onDestination)
                : null,
          );
        },
      ),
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
  const _HomeBody({
    required this.mobile,
    required this.controller,
    required this.onBrowse,
  });

  final bool mobile;
  final HomeController controller;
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
              child: _HomeContent(
                mobile: stacked,
                controller: controller,
                onBrowse: onBrowse,
              ),
            ),
          ),
        );
      },
    );
  }
}

class _HomeContent extends StatelessWidget {
  const _HomeContent({
    required this.mobile,
    required this.controller,
    required this.onBrowse,
  });

  final bool mobile;
  final HomeController controller;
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
      calendarChallenge: _UnavailableCalendarChallenge(controller: controller),
      continuePractice: ContinuePracticeCard(
        attempts: const [],
        onBrowse: onBrowse,
      ),
    );
  }
}

class _UnavailableCalendarChallenge extends StatelessWidget {
  const _UnavailableCalendarChallenge({required this.controller});

  final HomeController controller;

  String get _message {
    final now = DateTime.now();
    final selected = controller.selectedDate;
    final isToday =
        selected.year == now.year &&
        selected.month == now.month &&
        selected.day == now.day;
    if (isToday) {
      return 'Daily challenges are not available yet.';
    }
    return 'No challenge available for '
        '${selected.day}.${selected.month}.${selected.year}.';
  }

  @override
  Widget build(BuildContext context) {
    return CalendarChallengeCard(
      state: CalendarChallengeViewState(
        month: controller.month,
        today: controller.today,
        selectedDate: controller.selectedDate,
        activeDates: const {},
        activeDayCount: 0,
        unavailableMessage: _message,
      ),
      actions: CalendarChallengeActions(
        onPreviousMonth: controller.previousMonth,
        onNextMonth: controller.nextMonth,
        onSelectDate: controller.selectDate,
      ),
    );
  }
}

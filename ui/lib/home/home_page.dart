import 'package:material_ui/material_ui.dart';

import '../design/background.dart';
import '../design/tokens.dart';
import 'app_shell.dart';
import 'challenge_calendar_card.dart';
import 'continue_practice/continue_practice_card.dart';
import 'home_cards.dart';
import 'home_header.dart';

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
                  ? _StackedHome(onBrowse: onBrowse)
                  : _DesktopHome(onBrowse: onBrowse),
            ),
          ),
        );
      },
    );
  }
}

class _StackedHome extends StatelessWidget {
  const _StackedHome({required this.onBrowse});

  final VoidCallback onBrowse;

  @override
  Widget build(BuildContext context) {
    return Column(
      children: [
        const HomeStatsCard(),
        const SizedBox(height: 16),
        const ChallengeCalendarCard(),
        const SizedBox(height: 16),
        ContinuePracticeCard(attempts: const [], onBrowse: onBrowse),
      ],
    );
  }
}

class _DesktopHome extends StatelessWidget {
  const _DesktopHome({required this.onBrowse});

  final VoidCallback onBrowse;

  @override
  Widget build(BuildContext context) {
    return Row(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Expanded(
          flex: 7,
          child: Column(
            children: [
              const HomeStatsCard(),
              const SizedBox(height: 16),
              ContinuePracticeCard(attempts: const [], onBrowse: onBrowse),
            ],
          ),
        ),
        const SizedBox(width: 20),
        const SizedBox(width: 360, child: ChallengeCalendarCard()),
      ],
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

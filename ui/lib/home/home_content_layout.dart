import 'package:material_ui/material_ui.dart';

/// Responsive container for the four Home content panels.
class HomeContentLayout extends StatelessWidget {
  const HomeContentLayout({
    required this.stats,
    required this.streak,
    required this.calendarChallenge,
    required this.continuePractice,
    required this.mobile,
    super.key,
  });

  final Widget stats;
  final Widget streak;
  final Widget calendarChallenge;
  final Widget continuePractice;
  final bool mobile;

  @override
  Widget build(BuildContext context) {
    if (mobile) {
      return Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          stats,
          const SizedBox(height: 12),
          streak,
          const SizedBox(height: 12),
          calendarChallenge,
          const SizedBox(height: 12),
          continuePractice,
        ],
      );
    }

    // Intrinsic sizing is required for the equal-height desktop layout, so
    // children must not use LayoutBuilder (it cannot return intrinsics).
    return IntrinsicHeight(
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Expanded(
            flex: 70,
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                stats,
                const SizedBox(height: 16),
                Expanded(
                  child: Row(
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: [
                      Expanded(child: streak),
                      const SizedBox(width: 16),
                      Expanded(child: continuePractice),
                    ],
                  ),
                ),
              ],
            ),
          ),
          const SizedBox(width: 16),
          Expanded(flex: 30, child: calendarChallenge),
        ],
      ),
    );
  }
}

import 'package:material_ui/material_ui.dart';

import '../../design/panel.dart';
import '../../design/tokens.dart';
import 'calendar_challenge_models.dart';
import 'calendar_month_view.dart';
import 'challenge_section.dart';

export 'calendar_challenge_models.dart';

/// Monthly calendar plus today's challenge, as one panel.
class CalendarChallengeCard extends StatelessWidget {
  const CalendarChallengeCard({
    required this.state,
    required this.actions,
    super.key,
  });

  final CalendarChallengeViewState state;
  final CalendarChallengeActions actions;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return CodeDeckPanel(
      clipBehavior: Clip.antiAlias,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Padding(
            padding: const EdgeInsets.all(CodeDeckSpace.lg),
            child: CalendarMonthView(
              month: state.month,
              today: state.today,
              selectedDate: state.selectedDate,
              activeDates: state.activeDates,
              activeDayCount: state.activeDayCount,
              onPreviousMonth: actions.onPreviousMonth,
              onNextMonth: actions.onNextMonth,
              onSelectDate: actions.onSelectDate,
            ),
          ),
          Divider(height: 1, thickness: 1, color: palette.border),
          Padding(
            padding: const EdgeInsets.all(CodeDeckSpace.lg),
            child: ChallengeSection(state: state, actions: actions),
          ),
        ],
      ),
    );
  }
}

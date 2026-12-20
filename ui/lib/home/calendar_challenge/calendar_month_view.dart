import 'package:material_ui/material_ui.dart';

import '../../design/tokens.dart';
import 'calendar_challenge_glyph.dart';
import 'calendar_date_grid.dart';

class CalendarMonthView extends StatelessWidget {
  const CalendarMonthView({
    super.key,
    required this.month,
    required this.today,
    required this.selectedDate,
    required this.activeDates,
    required this.activeDayCount,
    required this.onPreviousMonth,
    required this.onNextMonth,
    required this.onSelectDate,
  });

  final DateTime month;
  final DateTime today;
  final DateTime selectedDate;
  final Set<DateTime> activeDates;
  final int activeDayCount;
  final VoidCallback onPreviousMonth;
  final VoidCallback onNextMonth;
  final ValueChanged<DateTime> onSelectDate;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final compact = MediaQuery.sizeOf(context).width < 480;
    final dates = calendarMonthGrid(month);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Row(
          children: [
            Text(
              'CALENDAR',
              style: TextStyle(
                color: palette.text2,
                fontFamily: CodeDeckFonts.mono,
                fontSize: CodeDeckFontSize.eyebrow,
                letterSpacing: 0.4,
              ),
            ),
          ],
        ),
        if (compact) ...[
          const SizedBox(height: CodeDeckSpace.xs),
          _MonthControls(
            month: month,
            onPrevious: onPreviousMonth,
            onNext: onNextMonth,
            compact: true,
          ),
        ] else ...[
          const SizedBox(height: CodeDeckSpace.sm),
          _MonthControls(
            month: month,
            onPrevious: onPreviousMonth,
            onNext: onNextMonth,
          ),
        ],
        const SizedBox(height: CodeDeckSpace.md),
        const CalendarWeekdayHeader(),
        const SizedBox(height: CodeDeckSpace.xs),
        for (var row = 0; row < dates.length ~/ 7; row++)
          Row(
            children: [
              for (var column = 0; column < 7; column++)
                Expanded(
                  child: CalendarDateCell(
                    date: dates[row * 7 + column],
                    inMonth: dates[row * 7 + column].month == month.month,
                    active: calendarIsActive(
                      dates[row * 7 + column],
                      activeDates,
                    ),
                    today: calendarSameDate(dates[row * 7 + column], today),
                    selected: calendarSameDate(
                      dates[row * 7 + column],
                      selectedDate,
                    ),
                    bandStart:
                        column == 0 ||
                        !calendarIsActive(
                          dates[row * 7 + column - (column > 0 ? 1 : 0)],
                          activeDates,
                        ),
                    bandEnd:
                        column == 6 ||
                        !calendarIsActive(
                          dates[row * 7 + column + (column < 6 ? 1 : 0)],
                          activeDates,
                        ),
                    compact: compact,
                    onTap: () => onSelectDate(dates[row * 7 + column]),
                  ),
                ),
            ],
          ),
        const SizedBox(height: CodeDeckSpace.md),
        Row(
          children: [
            Container(
              width: 6,
              height: 6,
              decoration: BoxDecoration(
                color: palette.pass,
                shape: BoxShape.circle,
              ),
            ),
            const SizedBox(width: CodeDeckSpace.sm),
            Text(
              compact
                  ? '$activeDayCount active days'
                  : '$activeDayCount active days this month',
              style: TextStyle(
                color: palette.text2,
                fontSize: CodeDeckFontSize.caption,
              ),
            ),
          ],
        ),
      ],
    );
  }
}

class _MonthControls extends StatelessWidget {
  const _MonthControls({
    required this.month,
    required this.onPrevious,
    required this.onNext,
    this.compact = false,
  });

  final DateTime month;
  final VoidCallback onPrevious;
  final VoidCallback onNext;
  final bool compact;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Row(
      children: [
        if (!compact)
          Expanded(
            child: Text(
              '${_monthNames[month.month - 1]} ${month.year}',
              style: TextStyle(
                color: palette.text,
                fontFamily: CodeDeckFonts.mono,
                fontSize: CodeDeckFontSize.h4,
                fontWeight: FontWeight.w600,
              ),
            ),
          )
        else
          Text(
            '${_monthNames[month.month - 1]} ${month.year}',
            style: TextStyle(
              color: palette.text,
              fontFamily: CodeDeckFonts.mono,
              fontSize: CodeDeckFontSize.caption,
              fontWeight: FontWeight.w600,
            ),
          ),
        _IconAction(
          kind: CalendarChallengeGlyphKind.chevronLeft,
          tooltip: 'Previous month',
          onPressed: onPrevious,
        ),
        _IconAction(
          kind: CalendarChallengeGlyphKind.chevronRight,
          tooltip: 'Next month',
          onPressed: onNext,
        ),
      ],
    );
  }
}

const _monthNames = [
  'January',
  'February',
  'March',
  'April',
  'May',
  'June',
  'July',
  'August',
  'September',
  'October',
  'November',
  'December',
];
List<DateTime> calendarMonthGrid(DateTime month) {
  final first = DateTime(month.year, month.month);
  final start = first.subtract(Duration(days: (first.weekday % 7)));
  final dayCount = DateTime(month.year, month.month + 1, 0).day;
  final cellCount = ((first.weekday % 7) + dayCount > 35) ? 42 : 35;
  return List.generate(
    cellCount,
    (index) => DateTime(start.year, start.month, start.day + index),
  );
}

class _IconAction extends StatelessWidget {
  const _IconAction({
    required this.kind,
    required this.tooltip,
    required this.onPressed,
  });

  final CalendarChallengeGlyphKind kind;
  final String tooltip;
  final VoidCallback onPressed;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return IconButton(
      tooltip: tooltip,
      onPressed: onPressed,
      icon: CalendarChallengeGlyph(kind: kind, color: palette.text2, size: 20),
      color: palette.text2,
      visualDensity: VisualDensity.compact,
      constraints: const BoxConstraints.tightFor(width: 36, height: 36),
    );
  }
}

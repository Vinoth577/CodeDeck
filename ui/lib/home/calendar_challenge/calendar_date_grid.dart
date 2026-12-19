import 'package:material_ui/material_ui.dart';

import '../../design/tokens.dart';

const _weekdayNames = ['S', 'M', 'T', 'W', 'T', 'F', 'S'];

class CalendarWeekdayHeader extends StatelessWidget {
  const CalendarWeekdayHeader({super.key});

  @override
  Widget build(BuildContext context) {
    final color = context.palette.text3;
    return Row(
      children: [
        for (final day in _weekdayNames)
          Expanded(
            child: Center(
              child: Text(
                day,
                style: TextStyle(
                  color: color,
                  fontFamily: CodeDeckFonts.mono,
                  fontSize: CodeDeckFontSize.eyebrow,
                ),
              ),
            ),
          ),
      ],
    );
  }
}

class CalendarDateCell extends StatelessWidget {
  const CalendarDateCell({
    super.key,
    required this.date,
    required this.inMonth,
    required this.active,
    required this.today,
    required this.bandStart,
    required this.bandEnd,
    required this.compact,
    required this.onTap,
  });

  final DateTime date;
  final bool inMonth;
  final bool active;
  final bool today;
  final bool bandStart;
  final bool bandEnd;
  final bool compact;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final radius = BorderRadius.horizontal(
      left: bandStart
          ? const Radius.circular(CodeDeckRadius.control)
          : Radius.zero,
      right: bandEnd
          ? const Radius.circular(CodeDeckRadius.control)
          : Radius.zero,
    );
    return Semantics(
      button: true,
      label: '${calendarWeekdayNamesLong[date.weekday - 1]}, ${date.day}',
      child: InkWell(
        onTap: onTap,
        borderRadius: radius,
        child: SizedBox(
          height: compact ? 30 : 34,
          child: Center(
            child: Container(
              width: today ? 32 : double.infinity,
              height: 30,
              alignment: Alignment.center,
              decoration: BoxDecoration(
                color: today
                    ? palette.progressEasy.withValues(alpha: 0.38)
                    : active
                    ? palette.progressEasy
                    : Colors.transparent,
                borderRadius: today ? BorderRadius.circular(999) : radius,
                border: today
                    ? Border.all(color: palette.pass, width: 1.5)
                    : null,
              ),
              child: Text(
                '${date.day}',
                style: TextStyle(
                  color: today || active
                      ? palette.pass
                      : inMonth
                      ? palette.text
                      : palette.text3,
                  fontFamily: CodeDeckFonts.mono,
                  fontSize: CodeDeckFontSize.caption,
                  fontWeight: today ? FontWeight.w700 : FontWeight.normal,
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}

const calendarWeekdayNamesLong = [
  'Monday',
  'Tuesday',
  'Wednesday',
  'Thursday',
  'Friday',
  'Saturday',
  'Sunday',
];

DateTime calendarDateOnly(DateTime date) =>
    DateTime(date.year, date.month, date.day);

bool calendarSameDate(DateTime first, DateTime second) =>
    first.year == second.year &&
    first.month == second.month &&
    first.day == second.day;

bool calendarIsActive(DateTime date, Set<DateTime> activeDates) =>
    activeDates.contains(calendarDateOnly(date));

import 'package:material_ui/material_ui.dart';

import '../design/tokens.dart';

class CalendarDayCell extends StatelessWidget {
  const CalendarDayCell({
    required this.date,
    required this.selected,
    required this.active,
    required this.onTap,
    super.key,
  });

  final DateTime date;
  final bool selected;
  final bool active;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    const weekdays = ['M', 'T', 'W', 'T', 'F', 'S', 'S'];
    return Semantics(
      button: true,
      selected: selected,
      label: '${weekdayLong(date.weekday)}, ${date.day}',
      child: InkWell(
        onTap: onTap,
        borderRadius: BorderRadius.circular(CodeDeckRadius.control),
        child: Padding(
          padding: const EdgeInsets.symmetric(vertical: 5),
          child: Column(
            children: [
              Text(
                weekdays[date.weekday - 1],
                style: TextStyle(
                  color: palette.text3,
                  fontFamily: CodeDeckFonts.mono,
                  fontSize: CodeDeckFontSize.eyebrow,
                ),
              ),
              const SizedBox(height: 8),
              Container(
                width: 30,
                height: 30,
                alignment: Alignment.center,
                decoration: BoxDecoration(
                  shape: BoxShape.circle,
                  color: active
                      ? palette.streak.withValues(alpha: 0.16)
                      : selected
                      ? palette.surfaceRaised
                      : Colors.transparent,
                  border: Border.all(
                    color: active
                        ? palette.streak
                        : selected
                        ? palette.text2
                        : palette.borderStrong,
                  ),
                ),
                child: Text(
                  '${date.day}',
                  style: TextStyle(
                    color: selected ? palette.text : palette.text2,
                    fontFamily: CodeDeckFonts.mono,
                    fontSize: CodeDeckFontSize.caption,
                  ),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

DateTime dateOnly(DateTime date) => DateTime(date.year, date.month, date.day);

List<DateTime> lastSevenDays(DateTime today) =>
    List.generate(7, (index) => today.subtract(Duration(days: 6 - index)));

bool sameDate(DateTime first, DateTime second) =>
    first.year == second.year &&
    first.month == second.month &&
    first.day == second.day;

String weekdayLong(int weekday) => const [
  'Monday',
  'Tuesday',
  'Wednesday',
  'Thursday',
  'Friday',
  'Saturday',
  'Sunday',
][weekday - 1];

//! Pure calendar/date helpers shared by the calendar challenge widgets.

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

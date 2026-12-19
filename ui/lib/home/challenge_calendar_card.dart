import 'package:material_ui/material_ui.dart';

import '../design/tokens.dart';
import 'calendar_days.dart';
import 'home_cards.dart';

class ChallengeCalendarCard extends StatefulWidget {
  const ChallengeCalendarCard({
    this.streakDays = 0,
    this.activeDates = const {},
    super.key,
  });

  final int streakDays;
  final Set<DateTime> activeDates;

  @override
  State<ChallengeCalendarCard> createState() => _ChallengeCalendarCardState();
}

class _ChallengeCalendarCardState extends State<ChallengeCalendarCard> {
  late DateTime _selectedDate;
  late List<DateTime> _dates;

  @override
  void initState() {
    super.initState();
    _selectedDate = dateOnly(DateTime.now());
    _dates = lastSevenDays(_selectedDate);
  }

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return HomePanel(
      title: 'THIS WEEK',
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Row(
            children: [
              Icon(
                Icons.local_fire_department,
                color: palette.streak,
                size: 19,
              ),
              const SizedBox(width: 8),
              Text(
                '${widget.streakDays}',
                style: TextStyle(
                  color: palette.text,
                  fontFamily: CodeDeckFonts.mono,
                  fontSize: CodeDeckFontSize.h2,
                  fontWeight: FontWeight.w700,
                ),
              ),
              const Spacer(),
              Text(
                'LAST 7 DAYS',
                style: TextStyle(
                  color: palette.text3,
                  fontFamily: CodeDeckFonts.mono,
                  fontSize: CodeDeckFontSize.eyebrow,
                  letterSpacing: 0.4,
                ),
              ),
            ],
          ),
          const SizedBox(height: 14),
          if (widget.streakDays == 0)
            Center(
              child: Column(
                children: [
                  Icon(
                    Icons.local_fire_department_outlined,
                    color: palette.text3,
                    size: 31,
                  ),
                  const SizedBox(height: 5),
                  Text(
                    'No active streak yet',
                    style: TextStyle(
                      color: palette.text,
                      fontSize: CodeDeckFontSize.body,
                      fontWeight: FontWeight.w500,
                    ),
                  ),
                ],
              ),
            ),
          const SizedBox(height: 14),
          Row(
            children: [
              for (final date in _dates)
                Expanded(
                  child: CalendarDayCell(
                    date: date,
                    selected: sameDate(date, _selectedDate),
                    active: widget.activeDates.any(
                      (day) => sameDate(day, date),
                    ),
                    onTap: () => setState(() => _selectedDate = date),
                  ),
                ),
            ],
          ),
          const SizedBox(height: 12),
          if (widget.streakDays == 0)
            Text(
              'A day becomes active when you record an attempt.',
              textAlign: TextAlign.center,
              style: TextStyle(color: palette.text2, fontSize: 12),
            ),
          const SizedBox(height: 18),
          Divider(height: 1, color: palette.border),
          const SizedBox(height: 16),
          Row(
            children: [
              Icon(Icons.today_outlined, color: palette.text2, size: 18),
              const SizedBox(width: 8),
              Expanded(
                child: Text(
                  _selectedDateLabel,
                  style: TextStyle(
                    color: palette.text,
                    fontFamily: CodeDeckFonts.mono,
                    fontSize: CodeDeckFontSize.body,
                    fontWeight: FontWeight.w600,
                  ),
                ),
              ),
              Text(
                'CHALLENGE',
                style: TextStyle(
                  color: palette.text3,
                  fontFamily: CodeDeckFonts.mono,
                  fontSize: CodeDeckFontSize.eyebrow,
                ),
              ),
            ],
          ),
          const SizedBox(height: 14),
          Container(
            padding: const EdgeInsets.all(14),
            decoration: BoxDecoration(
              color: palette.surfaceInset,
              border: Border.all(color: palette.border),
              borderRadius: BorderRadius.circular(CodeDeckRadius.control),
            ),
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Icon(Icons.lock_outline, color: palette.text3, size: 18),
                const SizedBox(width: 10),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        'Not available yet',
                        style: TextStyle(
                          color: palette.text,
                          fontWeight: FontWeight.w600,
                        ),
                      ),
                      const SizedBox(height: 4),
                      Text(
                        'Daily challenges need the live SkillRack service.',
                        style: TextStyle(
                          color: palette.text2,
                          fontSize: CodeDeckFontSize.caption,
                          height: 1.4,
                        ),
                      ),
                    ],
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  String get _selectedDateLabel {
    const weekdays = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];
    const months = [
      'Jan',
      'Feb',
      'Mar',
      'Apr',
      'May',
      'Jun',
      'Jul',
      'Aug',
      'Sep',
      'Oct',
      'Nov',
      'Dec',
    ];
    final weekday = weekdays[_selectedDate.weekday - 1];
    final month = months[_selectedDate.month - 1];
    final today = sameDate(_selectedDate, dateOnly(DateTime.now()));
    return today
        ? 'Today · $weekday, $month ${_selectedDate.day}'
        : '$weekday, $month ${_selectedDate.day}';
  }
}

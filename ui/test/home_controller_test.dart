import 'package:codedeck/home/home_controller.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('month navigation rolls over years and notifies per change', () {
    final controller = HomeController();
    addTearDown(controller.dispose);
    var notifications = 0;
    controller.addListener(() => notifications++);
    final start = controller.month;

    controller.previousMonth();
    expect(controller.month, DateTime(start.year, start.month - 1));
    controller.nextMonth();
    expect(controller.month, DateTime(start.year, start.month));
    expect(notifications, 2);
  });

  test('selecting a date and toggling the rail update state', () {
    final controller = HomeController();
    addTearDown(controller.dispose);
    final date = DateTime(2026, 12, 15);

    controller.selectDate(date);
    expect(controller.selectedDate, date);

    final collapsed = controller.railCollapsed;
    controller.toggleRail();
    expect(controller.railCollapsed, !collapsed);
  });
}

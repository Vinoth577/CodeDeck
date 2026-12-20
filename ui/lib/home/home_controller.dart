import 'package:material_ui/material_ui.dart';

/// Owns Home's local UI state: the sidebar rail, calendar month and the
/// selected calendar date. Widgets stay presentational and rebuild through
/// [ListenableBuilder].
class HomeController extends ChangeNotifier {
  HomeController() {
    final now = DateTime.now();
    _month = DateTime(now.year, now.month);
    _selectedDate = DateTime(now.year, now.month, now.day);
  }

  late DateTime _month;
  late DateTime _selectedDate;
  bool _railCollapsed = false;

  DateTime get today => DateTime.now();
  DateTime get month => _month;
  DateTime get selectedDate => _selectedDate;
  bool get railCollapsed => _railCollapsed;

  void toggleRail() {
    _railCollapsed = !_railCollapsed;
    notifyListeners();
  }

  void previousMonth() {
    _month = DateTime(_month.year, _month.month - 1);
    notifyListeners();
  }

  void nextMonth() {
    _month = DateTime(_month.year, _month.month + 1);
    notifyListeners();
  }

  void selectDate(DateTime date) {
    _selectedDate = date;
    notifyListeners();
  }
}

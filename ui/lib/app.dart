import 'package:material_ui/material_ui.dart';

import 'design/theme.dart';
import 'home/home_page.dart';

/// CodeDeck application root.
class CodeDeckApp extends StatelessWidget {
  const CodeDeckApp({this.brightness = Brightness.dark, super.key});

  /// Appearance override; settings (`system` / `light` / `dark`, C14) will
  /// drive this after settings are connected.
  final Brightness brightness;

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'CodeDeck',
      debugShowCheckedModeBanner: false,
      theme: buildCodeDeckTheme(Brightness.light),
      darkTheme: buildCodeDeckTheme(Brightness.dark),
      themeMode: brightness == Brightness.dark
          ? ThemeMode.dark
          : ThemeMode.light,
      home: const CodeDeckHomePage(),
    );
  }
}

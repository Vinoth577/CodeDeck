import 'package:material_ui/material_ui.dart';

import 'design/background.dart';
import 'design/theme.dart';

/// CodeDeck application root.
class CodeDeckApp extends StatelessWidget {
  const CodeDeckApp({this.brightness = Brightness.dark, super.key});

  /// Appearance override. The approved Practice reference is dark; settings
  /// (`system` / `light` / `dark`, C14) will drive this once screens land.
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
      home: const CodeDeckCanvas(),
    );
  }
}

/// The app background alone; screens will mount their content above it.
class CodeDeckCanvas extends StatelessWidget {
  const CodeDeckCanvas({super.key});

  @override
  Widget build(BuildContext context) {
    return const Scaffold(
      backgroundColor: Colors.transparent,
      body: CodeDeckBackground(child: SizedBox.expand()),
    );
  }
}

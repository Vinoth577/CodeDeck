import 'package:material_ui/material_ui.dart';

import 'design/theme.dart';
import 'shell/app_shell.dart';

/// Root widget for CodeDeck.
class CodeDeckApp extends StatelessWidget {
  const CodeDeckApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'CodeDeck',
      debugShowCheckedModeBanner: false,
      theme: buildCodeDeckTheme(Brightness.light),
      darkTheme: buildCodeDeckTheme(Brightness.dark),
      themeMode: ThemeMode.dark,
      home: const AppShell(),
    );
  }
}

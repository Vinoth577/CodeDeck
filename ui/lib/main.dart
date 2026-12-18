import 'package:material_ui/material_ui.dart';

import 'app.dart';
import 'data/native_bridge.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  await initializeRustBridge();
  runApp(const CodeDeckApp());
}

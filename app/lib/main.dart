import 'package:material_ui/material_ui.dart';
import 'ffi/ganaka_bridge.dart';
import 'privacy/history_store.dart';
import 'state/calculator_prefs.dart';
import 'ui/calculator_screen.dart';

void main() {
  WidgetsFlutterBinding.ensureInitialized();
  runApp(const GanakaApp());
}

class GanakaApp extends StatefulWidget {
  const GanakaApp({super.key});

  @override
  State<GanakaApp> createState() => _GanakaAppState();
}

class _GanakaAppState extends State<GanakaApp> {
  final HistoryStore _historyStore = HistoryStore();
  GanakaBridge? _bridge;
  ThemeMode _themeMode = ThemeMode.system;

  GanakaBridge get _orCreateBridge => _bridge ??= GanakaBridge();

  void _toggleThemeMode() {
    setState(() {
      _themeMode = switch (_themeMode) {
        ThemeMode.dark => ThemeMode.light,
        ThemeMode.light => ThemeMode.dark,
        ThemeMode.system => ThemeMode.dark,
      };
    });
  }

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'Ganaka',
      debugShowCheckedModeBanner: false,
      themeMode: _themeMode,
      theme: ThemeData(
        colorScheme: ColorScheme.fromSeed(
          seedColor: const Color(0xFF2F4858),
          brightness: Brightness.light,
        ),
        useMaterial3: true,
      ),
      darkTheme: ThemeData(
        colorScheme: ColorScheme.fromSeed(
          seedColor: const Color(0xFF4C84A8),
          brightness: Brightness.dark,
        ),
        useMaterial3: true,
      ),
      home: CalculatorScreen(
        bridge: _orCreateBridge,
        historyStore: _historyStore,
        initialPrefs: const CalculatorPrefs(historyEnabled: false),
        isDarkTheme: _themeMode == ThemeMode.dark,
        onToggleTheme: _toggleThemeMode,
      ),
    );
  }
}

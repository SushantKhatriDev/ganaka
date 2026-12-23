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

  GanakaBridge get _orCreateBridge => _bridge ??= GanakaBridge();

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'Ganaka',
      debugShowCheckedModeBanner: false,
      theme: ThemeData(
        colorScheme: ColorScheme.fromSeed(seedColor: const Color(0xFF2F4858)),
        useMaterial3: true,
      ),
      home: CalculatorScreen(
        bridge: _orCreateBridge,
        historyStore: _historyStore,
        initialPrefs: const CalculatorPrefs(historyEnabled: false),
      ),
    );
  }
}

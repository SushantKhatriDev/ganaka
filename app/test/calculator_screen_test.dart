import 'package:material_ui/material_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:ganaka/ffi/ganaka_bridge.dart';
import 'package:ganaka/privacy/history_store.dart';
import 'package:ganaka/state/calculator_prefs.dart';
import 'package:ganaka/ui/calculator_screen.dart';

Future<void> _tapKey(WidgetTester tester, String label) async {
  final finder = find.widgetWithText(FilledButton, label).first;
  await tester.scrollUntilVisible(finder, 120);
  await tester.tap(finder);
  await tester.pump();
}

class _TestGanakaBridge implements GanakaBridge {
  _TestGanakaBridge(this._handler);

  final String Function(String expr, GanakaDisplayMode mode) _handler;

  @override
  String evaluate(
    String expression, {
    GanakaDisplayMode mode = GanakaDisplayMode.norm1,
    int sciDigits = 3,
    bool useComma = false,
    bool allowFractions = false,
  }) {
    return _handler(expression, mode);
  }

  @override
  void dispose() {}
}

Future<void> _pumpScreen(
  WidgetTester tester, {
  CalculatorPrefs initialPrefs = const CalculatorPrefs(historyEnabled: false),
  HistoryStore? historyStore,
  GanakaBridge? bridge,
}) async {
  final store = historyStore ?? HistoryStore();
  await tester.pumpWidget(
    MaterialApp(
      home: CalculatorScreen(
        bridge: bridge ?? _TestGanakaBridge((expr, mode) => '0'),
        historyStore: store,
        initialPrefs: initialPrefs,
      ),
    ),
  );
}

void main() {
  testWidgets('CalculatorScreen renders display, keypad, and off-by-default history switch',
      (WidgetTester tester) async {
    final historyStore = HistoryStore();

    await _pumpScreen(tester, historyStore: historyStore);

    expect(find.text('GANAKA · FX-991ES PLUS'), findsOneWidget);
    expect(find.text('History'), findsOneWidget);
    expect(
      find.text('PRIVATE MODE · NO COOKIES · NO TRACKING · OPT-IN HISTORY'),
      findsOneWidget,
    );

    final switchFinder = find.byType(Switch);
    expect(switchFinder, findsOneWidget);
    expect(tester.widget<Switch>(switchFinder).value, isFalse);
    expect(historyStore.enabled, isFalse);

    await tester.tap(switchFinder);
    await tester.pump();

    expect(tester.widget<Switch>(switchFinder).value, isTrue);
    expect(historyStore.enabled, isTrue);
  });

  testWidgets('Keypad token insertion, DEL, and AC update expression display',
      (WidgetTester tester) async {
    await _pumpScreen(tester);

    await _tapKey(tester, '1');
    await _tapKey(tester, '2');
    await _tapKey(tester, '+');
    await _tapKey(tester, '3');

    expect(find.text('12+3'), findsOneWidget);

    await _tapKey(tester, 'DEL');
    expect(find.text('12+'), findsOneWidget);

    await _tapKey(tester, 'AC');
    expect(find.text('0'), findsNWidgets(2));
  });

  testWidgets('Scientific keys append mapped tokens and MODE/SETUP cycle indicators',
      (WidgetTester tester) async {
    await _pumpScreen(tester);

    await _tapKey(tester, 'sin');
    await _tapKey(tester, '4');
    await _tapKey(tester, '5');
    await _tapKey(tester, ')');

    expect(find.text('sin(45)'), findsOneWidget);

    await _tapKey(tester, 'MODE');
    expect(find.text('NORM2'), findsOneWidget);

    await _tapKey(tester, 'MODE');
    expect(find.text('SCI'), findsOneWidget);

    await _tapKey(tester, 'SETUP');
    expect(find.text('R'), findsOneWidget);
  });
  testWidgets('Equals evaluates expression and respects opt-in history',
      (WidgetTester tester) async {
    final historyStore = HistoryStore();
    final bridge = _TestGanakaBridge((expr, mode) => expr == '12+3' ? '15' : '0');

    await tester.pumpWidget(
      MaterialApp(
        home: CalculatorScreen(
          bridge: bridge,
          historyStore: historyStore,
          initialPrefs: const CalculatorPrefs(historyEnabled: false),
        ),
      ),
    );

    await _tapKey(tester, '1');
    await _tapKey(tester, '2');
    await _tapKey(tester, '+');
    await _tapKey(tester, '3');
    await _tapKey(tester, '=');

    expect(find.text('15'), findsOneWidget);
    expect(historyStore.entries, isEmpty);

    await tester.tap(find.byType(Switch));
    await tester.pump();
    await _tapKey(tester, '=');

    expect(historyStore.entries.length, 1);
  });

  testWidgets('Equals displays bridge StateError message on invalid input',
      (WidgetTester tester) async {
    final bridge = _TestGanakaBridge(
      (expr, mode) => throw StateError('Syntax error'),
    );

    await tester.pumpWidget(
      MaterialApp(
        home: CalculatorScreen(
          bridge: bridge,
          historyStore: HistoryStore(),
        ),
      ),
    );

    await _tapKey(tester, '1');
    await _tapKey(tester, '+');
    await _tapKey(tester, '=');

    expect(find.textContaining('Syntax error'), findsOneWidget);
  });


}



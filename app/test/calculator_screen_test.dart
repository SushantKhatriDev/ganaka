import 'package:flutter/material.dart';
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

Future<void> _pumpScreen(
  WidgetTester tester, {
  CalculatorPrefs initialPrefs = const CalculatorPrefs(historyEnabled: false),
  HistoryStore? historyStore,
}) async {
  final store = historyStore ?? HistoryStore();
  await tester.pumpWidget(
    MaterialApp(
      home: CalculatorScreen(
        bridge: GanakaBridge(library: DynamicLibrary.process()),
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
}

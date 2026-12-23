import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:ganaka/ffi/ganaka_bridge.dart';
import 'package:ganaka/privacy/history_store.dart';
import 'package:ganaka/state/calculator_prefs.dart';
import 'package:ganaka/ui/calculator_screen.dart';

void main() {
  testWidgets('CalculatorScreen renders display, keypad, and off-by-default history switch',
      (WidgetTester tester) async {
    final historyStore = HistoryStore();
    final bridge = GanakaBridge(library: DynamicLibrary.process());

    await tester.pumpWidget(
      MaterialApp(
        home: CalculatorScreen(
          bridge: bridge,
          historyStore: historyStore,
          initialPrefs: const CalculatorPrefs(historyEnabled: false),
        ),
      ),
    );

    expect(find.text('GANAKA · FX-991ES PLUS'), findsOneWidget);
    expect(find.text('History'), findsOneWidget);

    final switchFinder = find.byType(Switch);
    expect(switchFinder, findsOneWidget);
    expect(tester.widget<Switch>(switchFinder).value, isFalse);
    expect(historyStore.enabled, isFalse);

    await tester.tap(switchFinder);
    await tester.pump();

    expect(tester.widget<Switch>(switchFinder).value, isTrue);
    expect(historyStore.enabled, isTrue);
  });
}

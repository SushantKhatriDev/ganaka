import 'package:flutter_test/flutter_test.dart';
import 'package:ganaka/privacy/history_store.dart';
import 'package:ganaka/state/calculator_prefs.dart';

void main() {
  test('CalculatorPrefs defaults keep history disabled and privacy clean', () {
    const prefs = CalculatorPrefs();
    expect(prefs.historyEnabled, isFalse);
    expect(prefs.useComma, isFalse);
    expect(prefs.allowFractions, isFalse);
    expect(prefs.sciDigits, 3);
  });

  test('HistoryStore only records when enabled and clears when disabled', () {
    final store = HistoryStore(maxEntries: 2);

    store.record('2 + 2', '4');
    expect(store.entries, isEmpty);

    store.setEnabled(true);
    store.record('2 + 2', '4');
    store.record('3 * 3', '9');
    store.record('10 / 2', '5');
    expect(store.entries.length, 2);
    expect(store.entries.first.expression, '3 * 3');
    expect(store.entries.last.expression, '10 / 2');

    store.setEnabled(false);
    expect(store.entries, isEmpty);
  });
}

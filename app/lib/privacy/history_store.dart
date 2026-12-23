class HistoryEntry {
  const HistoryEntry({
    required this.expression,
    required this.result,
  });

  final String expression;
  final String result;
}

/// Opt-in, RAM-bounded calculation history.
/// Records nothing unless [enabled] is explicitly set to true.
class HistoryStore {
  HistoryStore({this.maxEntries = 100});

  final int maxEntries;
  bool enabled = false;
  final List<HistoryEntry> _entries = <HistoryEntry>[];

  List<HistoryEntry> get entries => List.unmodifiable(_entries);

  void setEnabled(bool value, {bool clearWhenDisabled = true}) {
    enabled = value;
    if (!enabled && clearWhenDisabled) {
      _entries.clear();
    }
  }

  void record(String expression, String result) {
    if (!enabled || maxEntries <= 0) {
      return;
    }
    if (_entries.length >= maxEntries) {
      _entries.removeAt(0);
    }
    _entries.add(HistoryEntry(expression: expression, result: result));
  }

  void clear() {
    _entries.clear();
  }
}

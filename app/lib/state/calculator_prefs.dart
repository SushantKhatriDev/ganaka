import '../ffi/ganaka_bridge.dart';

class CalculatorPrefs {
  const CalculatorPrefs({
    this.displayMode = GanakaDisplayMode.norm1,
    this.sciDigits = 3,
    this.useComma = false,
    this.allowFractions = false,
    this.historyEnabled = false,
  });

  final GanakaDisplayMode displayMode;
  final int sciDigits;
  final bool useComma;
  final bool allowFractions;

  /// Calculation history is strictly opt-in and disabled by default.
  final bool historyEnabled;

  CalculatorPrefs copyWith({
    GanakaDisplayMode? displayMode,
    int? sciDigits,
    bool? useComma,
    bool? allowFractions,
    bool? historyEnabled,
  }) {
    return CalculatorPrefs(
      displayMode: displayMode ?? this.displayMode,
      sciDigits: sciDigits ?? this.sciDigits,
      useComma: useComma ?? this.useComma,
      allowFractions: allowFractions ?? this.allowFractions,
      historyEnabled: historyEnabled ?? this.historyEnabled,
    );
  }
}

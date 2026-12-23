import 'package:material_ui/material_ui.dart';
import '../ffi/ganaka_bridge.dart';
import '../privacy/history_store.dart';
import '../state/calculator_prefs.dart';

class CalculatorScreen extends StatefulWidget {
  const CalculatorScreen({
    super.key,
    required this.bridge,
    required this.historyStore,
    this.initialPrefs = const CalculatorPrefs(),
    this.isDarkTheme = false,
    this.onToggleTheme,
  });

  final GanakaBridge bridge;
  final HistoryStore historyStore;
  final CalculatorPrefs initialPrefs;
  final bool isDarkTheme;
  final VoidCallback? onToggleTheme;

  @override
  State<CalculatorScreen> createState() => _CalculatorScreenState();
}

class _CalculatorScreenState extends State<CalculatorScreen> {
  late CalculatorPrefs _prefs = widget.initialPrefs;
  String _expression = '';
  String _output = '0';
  String _lastAnswer = '0';
  String _angleMode = 'D';
  String _calcMode = 'NORM1';
  bool _shifted = false;
  bool _alpha = false;
  bool _isError = false;

  @override
  void initState() {
    super.initState();
    widget.historyStore.setEnabled(_prefs.historyEnabled);
  }

  void _appendToken(String token) {
    setState(() {
      _expression += token;
      _shifted = false;
      _alpha = false;
      _isError = false;
    });
  }

  void _insertAns() {
    _appendToken(_lastAnswer);
  }

  void _clearAll() {
    setState(() {
      _expression = '';
      _output = '0';
      _shifted = false;
      _alpha = false;
      _isError = false;
    });
  }

  void _backspace() {
    if (_expression.isEmpty) {
      return;
    }
    setState(() {
      _expression = _expression.substring(0, _expression.length - 1);
      _isError = false;
    });
  }

  void _cycleAngle() {
    setState(() {
      _angleMode = switch (_angleMode) {
        'D' => 'R',
        'R' => 'G',
        _ => 'D',
      };
    });
  }

  void _cycleDisplayMode() {
    setState(() {
      final nextMode = switch (_prefs.displayMode) {
        GanakaDisplayMode.norm1 => GanakaDisplayMode.norm2,
        GanakaDisplayMode.norm2 => GanakaDisplayMode.sci,
        GanakaDisplayMode.sci => GanakaDisplayMode.norm1,
      };
      _prefs = _prefs.copyWith(displayMode: nextMode);
      _calcMode = switch (nextMode) {
        GanakaDisplayMode.norm1 => 'NORM1',
        GanakaDisplayMode.norm2 => 'NORM2',
        GanakaDisplayMode.sci => 'SCI',
      };
    });
  }

  void _toggleFractions() {
    setState(() {
      _prefs = _prefs.copyWith(allowFractions: !_prefs.allowFractions);
    });
  }

  String _maybeFormatFraction(String raw) {
    if (!_prefs.allowFractions || raw.contains('/')) {
      return raw;
    }
    final parsed = double.tryParse(raw.trim());
    if (parsed == null || !parsed.isFinite) {
      return raw;
    }
    final sign = parsed < 0 ? '-' : '';
    final absVal = parsed.abs();
    final whole = absVal.truncate();
    final frac = absVal - whole;
    const denoms = <int>[2, 3, 4, 5, 6, 8, 10, 12];
    for (final d in denoms) {
      final num = (frac * d).round();
      if (num > 0 && num < d && (frac - num / d).abs() < 1e-9) {
        final totalNum = whole * d + num;
        return '$sign$totalNum/$d';
      }
    }
    return raw;
  }

  void _evaluate() {
    final trimmed = _expression.trim();
    if (trimmed.isEmpty) {
      return;
    }
    try {
      final formatted = widget.bridge.evaluate(
        trimmed,
        mode: _prefs.displayMode,
        sciDigits: _prefs.sciDigits,
        useComma: _prefs.useComma,
        allowFractions: _prefs.allowFractions,
      );
      final displayed = _maybeFormatFraction(formatted);
      setState(() {
        _output = displayed;
        _lastAnswer = formatted;
        _isError = false;
      });
      widget.historyStore.record(trimmed, displayed);
    } on Object catch (err) {
      setState(() {
        _output = err.toString();
        _isError = true;
      });
    }
  }

  void _toggleHistory(bool enabled) {
    setState(() {
      _prefs = _prefs.copyWith(historyEnabled: enabled);
      widget.historyStore.setEnabled(enabled);
    });
  }

  Widget _buildKeyButton(
    String label,
    VoidCallback onTap, {
    Color? background,
    Color? foreground,
    double fontSize = 14,
  }) {
    final scheme = Theme.of(context).colorScheme;
    return FilledButton.tonal(
      onPressed: onTap,
      style: FilledButton.styleFrom(
        backgroundColor: background ?? scheme.surfaceContainerHigh,
        foregroundColor: foreground ?? scheme.onSurface,
        elevation: 0,
        padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 6),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
      ),
      child: FittedBox(
        fit: BoxFit.scaleDown,
        child: Text(
          label,
          maxLines: 1,
          style: TextStyle(
            fontSize: fontSize,
            fontWeight: FontWeight.w700,
            fontFeatures: const [FontFeature.tabularFigures()],
          ),
        ),
      ),
    );
  }

  Widget _buildDisplayPanel() {
    final isDark = Theme.of(context).brightness == Brightness.dark;
    final lcdBg = isDark ? const Color(0xFF222B22) : const Color(0xFFC5D0B7);
    final lcdBorder = isDark ? const Color(0xFF3C483C) : const Color(0xFF2D343B);
    final statusColor = isDark ? const Color(0xFFC4D1BE) : const Color(0xFF1E251B);
    final exprColor = isDark ? const Color(0xFFC4D1BE) : const Color(0xFF242C21);
    final outColor = isDark ? const Color(0xFFE8F0E4) : const Color(0xFF181F15);
    final modColor = isDark ? const Color(0xFFFF8A80) : const Color(0xFF8C2323);
    final errColor = isDark ? const Color(0xFFFF6E6E) : const Color(0xFFA82B2B);
    final modifierLabel = _shifted ? 'SHIFT' : (_alpha ? 'ALPHA' : '');

    return Container(
      width: double.infinity,
      padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
      decoration: BoxDecoration(
        color: lcdBg,
        borderRadius: BorderRadius.circular(10),
        border: Border.all(color: lcdBorder, width: 2),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Row(
            children: [
              Text(
                _angleMode,
                style: TextStyle(
                  color: statusColor,
                  fontFamily: 'monospace',
                  fontSize: 12,
                  fontWeight: FontWeight.w700,
                ),
              ),
              const SizedBox(width: 10),
              Text(
                _calcMode,
                style: TextStyle(
                  color: statusColor,
                  fontFamily: 'monospace',
                  fontSize: 12,
                  fontWeight: FontWeight.w700,
                ),
              ),
              if (_prefs.allowFractions) ...[
                const SizedBox(width: 10),
                Text(
                  'FRAC',
                  style: TextStyle(
                    color: statusColor,
                    fontFamily: 'monospace',
                    fontSize: 12,
                    fontWeight: FontWeight.w800,
                  ),
                ),
              ],
              const Spacer(),
              Text(
                modifierLabel,
                style: TextStyle(
                  color: modColor,
                  fontFamily: 'monospace',
                  fontSize: 12,
                  fontWeight: FontWeight.w800,
                ),
              ),
            ],
          ),
          const SizedBox(height: 6),
          Text(
            _expression.isEmpty ? ' ' : _expression,
            textAlign: TextAlign.left,
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(
              color: exprColor,
              fontFamily: 'monospace',
              fontSize: 16,
              fontWeight: FontWeight.w500,
              fontFeatures: const [FontFeature.tabularFigures()],
            ),
          ),
          const SizedBox(height: 4),
          Text(
            _output,
            textAlign: TextAlign.right,
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(
              color: _isError ? errColor : outColor,
              fontFamily: 'monospace',
              fontSize: 24,
              fontWeight: FontWeight.w800,
              fontFeatures: const [FontFeature.tabularFigures()],
            ),
          ),
        ],
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;

    const sciKeys = <(String, String)>[
      ('x⁻¹', '1/('),
      ('n!', '!'),
      ('√', 'sqrt('),
      ('³√', 'cbrt('),
      ('xʸ', '^'),
      ('x²', '^2'),
      ('x³', '^3'),
      ('10ˣ', '10^('),
      ('eˣ', 'exp('),
      ('log', 'log10('),
      ('ln', 'log('),
      ('sin', 'sin('),
      ('cos', 'cos('),
      ('tan', 'tan('),
      ('Abs', 'abs('),
      ('sin⁻¹', 'asin('),
      ('cos⁻¹', 'acos('),
      ('tan⁻¹', 'atan('),
      ('π', 'pi'),
      ('e', 'e'),
    ];

    const mainKeys = <String>[
      '7', '8', '9', 'DEL', 'AC',
      '4', '5', '6', '*', '/',
      '1', '2', '3', '+', '-',
      '0', '.', 'E', 'Ans', '=',
      '(', ')', '%', 'π', 'e',
    ];

    return Scaffold(
      backgroundColor: scheme.surfaceContainerLowest,
      appBar: AppBar(
        centerTitle: false,
        title: const Text(
          'GANAKA',
          style: TextStyle(fontWeight: FontWeight.w800, letterSpacing: 1.1),
        ),
        actions: [
          if (widget.onToggleTheme != null)
            IconButton(
              tooltip: widget.isDarkTheme ? 'Switch to Light Mode' : 'Switch to Dark Mode',
              onPressed: widget.onToggleTheme,
              icon: Icon(
                widget.isDarkTheme ? Icons.light_mode_outlined : Icons.dark_mode_outlined,
              ),
            ),
          Padding(
            padding: const EdgeInsets.only(right: 12),
            child: Row(
              mainAxisSize: MainAxisSize.min,
              children: [
                Text(
                  'History',
                  style: TextStyle(
                    fontSize: 13,
                    fontWeight: FontWeight.w600,
                    color: scheme.onSurfaceVariant,
                  ),
                ),
                const SizedBox(width: 6),
                Switch(
                  value: _prefs.historyEnabled,
                  onChanged: _toggleHistory,
                ),
              ],
            ),
          ),
        ],
      ),
      body: SafeArea(
        child: Center(
          child: SingleChildScrollView(
            padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
            child: ConstrainedBox(
              constraints: const BoxConstraints(maxWidth: 460),
              child: Container(
                padding: const EdgeInsets.all(14),
                decoration: BoxDecoration(
                  color: scheme.surfaceContainerLow,
                  borderRadius: BorderRadius.circular(16),
                  border: Border.all(color: scheme.outlineVariant),
                ),
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: [
                    _buildDisplayPanel(),
                    const SizedBox(height: 10),
                    SizedBox(
                      height: 36,
                      child: Row(
                        children: [
                          Expanded(
                            child: _buildKeyButton(
                              'SHIFT',
                              () => setState(() {
                                _shifted = !_shifted;
                                _alpha = false;
                              }),
                              background: _shifted
                                  ? const Color(0xFFC8991E)
                                  : const Color(0xFFE0B43B),
                              foreground: const Color(0xFF1A1D20),
                              fontSize: 12,
                            ),
                          ),
                          const SizedBox(width: 6),
                          Expanded(
                            child: _buildKeyButton(
                              'ALPHA',
                              () => setState(() {
                                _alpha = !_alpha;
                                _shifted = false;
                              }),
                              background: _alpha
                                  ? const Color(0xFFB33E3E)
                                  : const Color(0xFFD65A5A),
                              foreground: Colors.white,
                              fontSize: 12,
                            ),
                          ),
                          const SizedBox(width: 6),
                          Expanded(
                            child: _buildKeyButton(
                              'MODE',
                              _cycleDisplayMode,
                              background: scheme.secondaryContainer,
                              foreground: scheme.onSecondaryContainer,
                              fontSize: 12,
                            ),
                          ),
                          const SizedBox(width: 6),
                          Expanded(
                            child: _buildKeyButton(
                              'ANGLE',
                              _cycleAngle,
                              background: scheme.secondaryContainer,
                              foreground: scheme.onSecondaryContainer,
                              fontSize: 12,
                            ),
                          ),
                          const SizedBox(width: 6),
                          Expanded(
                            child: _buildKeyButton(
                              'FRAC',
                              _toggleFractions,
                              background: _prefs.allowFractions
                                  ? scheme.primaryContainer
                                  : scheme.surfaceContainerHigh,
                              foreground: _prefs.allowFractions
                                  ? scheme.onPrimaryContainer
                                  : scheme.onSurface,
                              fontSize: 12,
                            ),
                          ),
                        ],
                      ),
                    ),
                    const SizedBox(height: 8),
                    GridView.builder(
                      shrinkWrap: true,
                      physics: const NeverScrollableScrollPhysics(),
                      itemCount: sciKeys.length,
                      gridDelegate:
                          const SliverGridDelegateWithFixedCrossAxisCount(
                        crossAxisCount: 5,
                        crossAxisSpacing: 6,
                        mainAxisSpacing: 6,
                        childAspectRatio: 1.48,
                      ),
                      itemBuilder: (context, index) {
                        final (label, token) = sciKeys[index];
                        return _buildKeyButton(
                          label,
                          () => _appendToken(token),
                          background: scheme.surfaceContainer,
                          foreground: scheme.onSurface,
                          fontSize: 13,
                        );
                      },
                    ),
                    const SizedBox(height: 8),
                    GridView.builder(
                      shrinkWrap: true,
                      physics: const NeverScrollableScrollPhysics(),
                      itemCount: mainKeys.length,
                      gridDelegate:
                          const SliverGridDelegateWithFixedCrossAxisCount(
                        crossAxisCount: 5,
                        crossAxisSpacing: 6,
                        mainAxisSpacing: 6,
                        childAspectRatio: 1.48,
                      ),
                      itemBuilder: (context, index) {
                        final label = mainKeys[index];
                        final isDanger = label == 'DEL' || label == 'AC';
                        final isEquals = label == '=';
                        final isOperator = const {
                          '+',
                          '-',
                          '*',
                          '/',
                          '%',
                          '(',
                          ')',
                          'E',
                          'Ans',
                          'π',
                          'e',
                        }.contains(label);

                        return _buildKeyButton(
                          label,
                          () {
                            switch (label) {
                              case 'AC':
                                _clearAll();
                              case 'DEL':
                                _backspace();
                              case '=':
                                _evaluate();
                              case 'Ans':
                                _insertAns();
                              case 'π':
                                _appendToken('pi');
                              default:
                                _appendToken(label);
                            }
                          },
                          background: isDanger
                              ? const Color(0xFFB83232)
                              : isEquals
                                  ? scheme.primary
                                  : isOperator
                                      ? scheme.secondaryContainer
                                      : scheme.surfaceContainerHighest,
                          foreground: isDanger
                              ? Colors.white
                              : isEquals
                                  ? scheme.onPrimary
                                  : isOperator
                                      ? scheme.onSecondaryContainer
                                      : scheme.onSurface,
                          fontSize: isEquals ? 17 : 15,
                        );
                      },
                    ),
                    const SizedBox(height: 8),
                    Text(
                      'PRIVATE MODE · OPT-IN HISTORY',
                      textAlign: TextAlign.center,
                      style: TextStyle(
                        fontSize: 10,
                        letterSpacing: 0.6,
                        fontWeight: FontWeight.w600,
                        color: scheme.onSurfaceVariant,
                      ),
                    ),
                  ],
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}

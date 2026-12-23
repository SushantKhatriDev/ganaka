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
  });

  final GanakaBridge bridge;
  final HistoryStore historyStore;
  final CalculatorPrefs initialPrefs;

  @override
  State<CalculatorScreen> createState() => _CalculatorScreenState();
}

class _CalculatorScreenState extends State<CalculatorScreen> {
  late CalculatorPrefs _prefs = widget.initialPrefs;
  String _expression = '';
  String _output = '0';
  String _angleMode = 'D';
  String _calcMode = 'COMP';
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
      setState(() {
        _output = formatted;
        _isError = false;
      });
      widget.historyStore.record(trimmed, formatted);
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
  }) {
    final scheme = Theme.of(context).colorScheme;
    return FilledButton.tonal(
      onPressed: onTap,
      style: FilledButton.styleFrom(
        backgroundColor: background ?? scheme.surfaceContainerHigh,
        foregroundColor: foreground ?? scheme.onSurface,
        padding: const EdgeInsets.symmetric(horizontal: 4, vertical: 8),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
      ),
      child: FittedBox(
        fit: BoxFit.scaleDown,
        child: Text(
          label,
          style: const TextStyle(fontSize: 15, fontWeight: FontWeight.w700),
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final modifierLabel = _shifted ? 'S' : (_alpha ? 'A' : '');

    final sciKeys = <(String, String)>[
      ('x⁻¹', '1/('),
      ('n!', '!'),
      ('√', 'sqrt('),
      ('³√', 'cbrt('),
      ('x²', '^2'),
      ('x³', '^3'),
      ('xʸ', '^'),
      ('10ˣ', '10^('),
      ('eˣ', 'exp('),
      ('log', 'log10('),
      ('ln', 'log('),
      ('sin', 'sin('),
      ('cos', 'cos('),
      ('tan', 'tan('),
      ('sin⁻¹', 'asin('),
      ('cos⁻¹', 'acos('),
      ('tan⁻¹', 'atan('),
      ('Abs', 'abs('),
      ('π', 'pi'),
      ('e', 'e'),
    ];

    final mainKeys = <String>[
      'DEL', 'AC', '(', ')', '%',
      '7', '8', '9', '/', '*',
      '4', '5', '6', '-', '+',
      '1', '2', '3', '.', '=',
      '0', '00', 'π', 'Ans', 'E',
    ];

    return Scaffold(
      appBar: AppBar(
        title: const Text('GANAKA · FX-991ES PLUS'),
        actions: [
          Row(
            children: [
              const Text('History'),
              Switch(
                value: _prefs.historyEnabled,
                onChanged: _toggleHistory,
              ),
            ],
          ),
        ],
      ),
      body: Padding(
        padding: const EdgeInsets.all(12),
        SingleChildScrollView(
          child: child: SingleChildScrollView(
          child: Column(
            children: [
              Container(
                width: double.infinity,
                padding: const EdgeInsets.all(12),
                decoration: BoxDecoration(
                  color: const Color(0xFFC5D0B7),
                  borderRadius: BorderRadius.circular(8),
                  border: Border.all(color: const Color(0xFF343A40), width: 2),
                ),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: [
                    Row(
                      mainAxisAlignment: MainAxisAlignment.spaceBetween,
                      children: [
                        Text(
                          _angleMode,
                          style: const TextStyle(
                            color: Color(0xFF20271D),
                            fontFamily: 'monospace',
                            fontWeight: FontWeight.bold,
                          ),
                        ),
                        Text(
                          _calcMode,
                          style: const TextStyle(
                            color: Color(0xFF20271D),
                            fontFamily: 'monospace',
                            fontWeight: FontWeight.bold,
                          ),
                        ),
                        Text(
                          modifierLabel,
                          style: const TextStyle(
                            color: Color(0xFF20271D),
                            fontFamily: 'monospace',
                            fontWeight: FontWeight.bold,
                          ),
                        ),
                      ],
                    ),
                    const SizedBox(height: 6),
                    Text(
                      _expression.isEmpty ? '0' : _expression,
                      maxLines: 2,
                      overflow: TextOverflow.ellipsis,
                      style: const TextStyle(
                        color: Color(0xFF20271D),
                        fontFamily: 'monospace',
                        fontSize: 18,
                      ),
                    ),
                    const SizedBox(height: 6),
                    Text(
                      _output,
                      textAlign: TextAlign.right,
                      maxLines: 2,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        color: _isError
                            ? const Color(0xFFA82B2B)
                            : const Color(0xFF20271D),
                        fontFamily: 'monospace',
                        fontSize: 22,
                        fontWeight: FontWeight.bold,
                      ),
                    ),
                  ],
                ),
              ),
              const SizedBox(height: 8),
              Row(
                children: [
                  Expanded(
                    child: _buildKeyButton(
                      'SHIFT',
                      () => setState(() {
                        _shifted = !_shifted;
                        _alpha = false;
                      }),
                      background: const Color(0xFFE0B43B),
                      foreground: const Color(0xFF1A1D20),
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
                      background: const Color(0xFFD65A5A),
                      foreground: Colors.white,
                    ),
                  ),
                  const SizedBox(width: 6),
                  Expanded(child: _buildKeyButton('MODE', _cycleDisplayMode)),
                  const SizedBox(width: 6),
                  Expanded(child: _buildKeyButton('SETUP', _cycleAngle)),
                ],
              ),
              const SizedBox(height: 8),
              GridView.builder(
                shrinkWrap: true,
                physics: const NeverScrollableScrollPhysics(),
                itemCount: sciKeys.length,
                gridDelegate: const SliverGridDelegateWithFixedCrossAxisCount(
                  crossAxisCount: 5,
                  crossAxisSpacing: 6,
                  mainAxisSpacing: 6,
                  childAspectRatio: 1.55,
                ),
                itemBuilder: (context, index) {
                  final (label, token) = sciKeys[index];
                  return _buildKeyButton(label, () => _appendToken(token));
                },
              ),
              const SizedBox(height: 8),
              Expanded(
                child: GridView.builder(
                  itemCount: mainKeys.length,
                  gridDelegate: const SliverGridDelegateWithFixedCrossAxisCount(
                    crossAxisCount: 5,
                    crossAxisSpacing: 6,
                    mainAxisSpacing: 6,
                  ),
                  itemBuilder: (context, index) {
                    final label = mainKeys[index];
                    final isDanger = label == 'DEL' || label == 'AC';
                    final isAccent = label == '=' ||
                        const {'+', '-', '*', '/', '%', '(', ')', 'Ans', 'E', 'π'}
                            .contains(label);
  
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
                          default:
                            _appendToken(label);
                        }
                      },
                      background: isDanger
                          ? const Color(0xFFB83232)
                          : (isAccent
                              ? scheme.secondaryContainer
                              : scheme.surfaceContainerHighest),
                      foreground: isDanger
                          ? Colors.white
                          : (isAccent
                              ? scheme.onSecondaryContainer
                              : scheme.onSurface),
                    );
                  },
                ),
              ),
              const SizedBox(height: 4),
              const Text(
                'PRIVATE MODE · NO COOKIES · NO TRACKING · OPT-IN HISTORY',
                style: TextStyle(fontSize: 10, fontWeight: FontWeight.w600),
              ),
            ],
          ),
        ),
        ),
      ),
    );
  }
}

import 'package:flutter/material.dart';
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
  bool _isError = false;

  @override
  void initState() {
    super.initState();
    widget.historyStore.setEnabled(_prefs.historyEnabled);
  }

  void _appendToken(String token) {
    setState(() {
      _expression += token;
      _isError = false;
    });
  }

  void _clearAll() {
    setState(() {
      _expression = '';
      _output = '0';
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

  @override
  Widget build(BuildContext context) {
    const keys = <String>[
      'C', '⌫', '(', ')',
      '7', '8', '9', '/',
      '4', '5', '6', '*',
      '1', '2', '3', '-',
      '0', '.', '=', '+',
    ];

    return Scaffold(
      appBar: AppBar(
        title: const Text('Ganaka'),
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
      body: Column(
        children: [
          Container(
            width: double.infinity,
            padding: const EdgeInsets.all(16),
            alignment: Alignment.centerRight,
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.end,
              children: [
                Text(
                  _expression.isEmpty ? '0' : _expression,
                  maxLines: 2,
                  overflow: TextOverflow.ellipsis,
                  style: Theme.of(context).textTheme.titleLarge,
                ),
                const SizedBox(height: 8),
                Text(
                  _output,
                  maxLines: 2,
                  overflow: TextOverflow.ellipsis,
                  style: Theme.of(context).textTheme.headlineMedium?.copyWith(
                        color: _isError
                            ? Theme.of(context).colorScheme.error
                            : null,
                      ),
                ),
              ],
            ),
          ),
          const Divider(height: 1),
          Expanded(
            child: GridView.builder(
              padding: const EdgeInsets.all(8),
              itemCount: keys.length,
              gridDelegate: const SliverGridDelegateWithFixedCrossAxisCount(
                crossAxisCount: 4,
                crossAxisSpacing: 8,
                mainAxisSpacing: 8,
              ),
              itemBuilder: (context, index) {
                final label = keys[index];
                return ElevatedButton(
                  onPressed: () {
                    switch (label) {
                      case 'C':
                        _clearAll();
                      case '⌫':
                        _backspace();
                      case '=':
                        _evaluate();
                      default:
                        _appendToken(label);
                    }
                  },
                  child: Text(label, style: const TextStyle(fontSize: 20)),
                );
              },
            ),
          ),
        ],
      ),
    );
  }
}

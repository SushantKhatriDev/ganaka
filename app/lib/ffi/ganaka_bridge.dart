import 'dart:ffi';
import 'dart:io';
import 'package:ffi/ffi.dart';

typedef _GanakaEvalCNative = Int32 Function(
  Pointer<Utf8> exprPtr,
  Uint32 modeTag,
  Uint32 sciDigits,
  Int32 useComma,
  Int32 allowFractions,
  Pointer<Pointer<Utf8>> outResult,
  Pointer<Pointer<Utf8>> outError,
);

typedef _GanakaEvalCDart = int Function(
  Pointer<Utf8> exprPtr,
  int modeTag,
  int sciDigits,
  int useComma,
  int allowFractions,
  Pointer<Pointer<Utf8>> outResult,
  Pointer<Pointer<Utf8>> outError,
);

typedef _GanakaFreeStringNative = Void Function(Pointer<Utf8> ptr);
typedef _GanakaFreeStringDart = void Function(Pointer<Utf8> ptr);

enum GanakaDisplayMode { norm1, norm2, sci }

class GanakaBridge {
  GanakaBridge({DynamicLibrary? library}) : _lib = library ?? _openLibrary() {
    _evalC = _lib.lookupFunction<_GanakaEvalCNative, _GanakaEvalCDart>('ganaka_eval_c');
    _freeString = _lib
        .lookupFunction<_GanakaFreeStringNative, _GanakaFreeStringDart>('ganaka_free_string');
  }

  final DynamicLibrary _lib;
  late final _GanakaEvalCDart _evalC;
  late final _GanakaFreeStringDart _freeString;

  static DynamicLibrary _openLibrary() {
    if (Platform.isAndroid || Platform.isLinux) {
      return DynamicLibrary.open('libganaka_bridge.so');
    }
    if (Platform.isWindows) {
      return DynamicLibrary.open('ganaka_bridge.dll');
    }
    if (Platform.isMacOS || Platform.isIOS) {
      return DynamicLibrary.process();
    }
    throw UnsupportedError('Unsupported platform: ${Platform.operatingSystem}');
  }

  String evaluate(
    String expression, {
    GanakaDisplayMode mode = GanakaDisplayMode.norm1,
    int sciDigits = 3,
    bool useComma = false,
    bool allowFractions = false,
  }) {
    final exprPtr = expression.toNativeUtf8();
    final outResult = calloc<Pointer<Utf8>>();
    final outError = calloc<Pointer<Utf8>>();

    final modeTag = switch (mode) {
      GanakaDisplayMode.norm1 => 0,
      GanakaDisplayMode.norm2 => 1,
      GanakaDisplayMode.sci => 2,
    };

    try {
      final status = _evalC(
        exprPtr,
        modeTag,
        sciDigits,
        useComma ? 1 : 0,
        allowFractions ? 1 : 0,
        outResult,
        outError,
      );

      final resPtr = outResult.value;
      final errPtr = outError.value;

      if (status == 0 && resPtr != nullptr) {
        return resPtr.toDartString();
      }

      final message = errPtr != nullptr
          ? errPtr.toDartString()
          : 'Evaluation failed with status code $status';
      throw StateError(message);
    } finally {
      if (outResult.value != nullptr) {
        _freeString(outResult.value);
      }
      if (outError.value != nullptr) {
        _freeString(outError.value);
      }
      calloc.free(exprPtr);
      calloc.free(outResult);
      calloc.free(outError);
    }
  }
}

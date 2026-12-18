import 'dart:io';

import 'package:codedeck_ffig/codedeck_ffig.dart';

abstract interface class PracticeDataSource {
  Future<BridgeSearchPage> search({
    required String query,
    required int? level,
    required BridgeStatusFilter? status,
  });

  Future<String> corpusSourceCommit();
}

/// Linux implementation backed by the bundled Rust corpus.
class NativePracticeDataSource implements PracticeDataSource {
  Future<ApiHandle>? _apiFuture;

  Future<ApiHandle> _api() => _apiFuture ??= _open();

  Future<ApiHandle> _open() async {
    if (!Platform.isLinux) {
      throw UnsupportedError(
        'Offline search is not connected on this platform yet.',
      );
    }

    final stateDirectory = await Directory.systemTemp.createTemp(
      'codedeck-practice-',
    );
    return ApiHandle.open(
      contentRoot: '',
      statePath: '${stateDirectory.path}/state.json',
    );
  }

  @override
  Future<BridgeSearchPage> search({
    required String query,
    required int? level,
    required BridgeStatusFilter? status,
  }) async {
    final api = await _api();
    return api.search(
      request: BridgeSearchRequest(
        query: query,
        page: 0,
        // The corpus has fewer than 1,000 entries. Pulling summaries locally
        // lets the UI apply language and tag facets before its own pagination.
        pageSize: 1000,
        level: level,
        status: status,
        tags: const [],
      ),
    );
  }

  @override
  Future<String> corpusSourceCommit() async =>
      (await _api()).corpusSourceCommit();
}

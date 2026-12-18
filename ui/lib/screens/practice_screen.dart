import 'dart:async';

import 'package:codedeck_ffig/codedeck_ffig.dart';
import 'package:material_ui/material_ui.dart';

import '../data/practice_data_source.dart';
import '../design/tokens.dart';

part '../widgets/practice_controls.dart';
part '../widgets/practice_results.dart';

class PracticeScreen extends StatefulWidget {
  const PracticeScreen({
    required this.dataSource,
    required this.searchFocusNode,
    super.key,
  });

  final PracticeDataSource dataSource;
  final FocusNode searchFocusNode;

  @override
  State<PracticeScreen> createState() => _PracticeScreenState();
}

class _PracticeScreenState extends State<PracticeScreen> {
  static const _pageSize = 5;
  static const _languages = ['C', 'C++', 'Java', 'Python', 'SQL'];

  final _queryController = TextEditingController();
  final _selectedTags = <String>{};
  Timer? _debounce;
  List<BridgeProblem> _problems = const [];
  String _query = '';
  String? _language;
  String? _corpusCommit;
  int? _corpusTotal;
  int? _level;
  int _page = 0;
  int _requestSequence = 0;
  bool _loading = true;
  String? _error;
  BridgeStatusFilter? _status;
  _SortOrder _sortOrder = _SortOrder.bestMatch;

  @override
  void initState() {
    super.initState();
    _load();
  }

  @override
  void dispose() {
    _debounce?.cancel();
    _queryController.dispose();
    super.dispose();
  }

  Future<void> _load() async {
    final sequence = ++_requestSequence;
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      final results = await widget.dataSource.search(
        query: _query,
        level: _level,
        status: _status,
      );
      final commit = await widget.dataSource.corpusSourceCommit();
      if (!mounted || sequence != _requestSequence) return;
      setState(() {
        _problems = results.items;
        _corpusTotal = results.total;
        _corpusCommit = commit;
        _loading = false;
      });
    } on Object catch (error) {
      if (!mounted || sequence != _requestSequence) return;
      setState(() {
        _error = _messageFor(error);
        _loading = false;
      });
    }
  }

  void _scheduleSearch(String query) {
    _query = query;
    _page = 0;
    _debounce?.cancel();
    _debounce = Timer(const Duration(milliseconds: 250), _load);
    setState(() {});
  }

  void _selectLevel(int? value) {
    setState(() {
      _level = value;
      _page = 0;
    });
    _load();
  }

  void _selectStatus(BridgeStatusFilter? value) {
    setState(() {
      _status = value;
      _page = 0;
    });
    _load();
  }

  List<BridgeProblem> get _filteredProblems {
    final filtered = _problems.where((problem) {
      if (_language != null && !_hasLanguage(problem, _language!)) {
        return false;
      }
      return _selectedTags.every(problem.tags.contains);
    }).toList();

    switch (_sortOrder) {
      case _SortOrder.bestMatch:
        break;
      case _SortOrder.title:
        filtered.sort(
          (a, b) => a.title.toLowerCase().compareTo(b.title.toLowerCase()),
        );
        break;
      case _SortOrder.identifier:
        filtered.sort((a, b) => a.id.compareTo(b.id));
        break;
    }
    return filtered;
  }

  List<String> get _availableTags =>
      _problems.expand((problem) => problem.tags).toSet().toList()..sort();

  String get _visibleRange {
    final total = _filteredProblems.length;
    if (total == 0) return '0–0 of 0';
    final start = _page * _pageSize + 1;
    final end = (start + _pageSize - 1).clamp(0, total);
    return '$start–$end of $total';
  }

  int get _pageCount => (_filteredProblems.length / _pageSize).ceil();

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final textTheme = Theme.of(context).textTheme;
    final results = _filteredProblems;
    final start = _page * _pageSize;
    final pageItems = results.skip(start).take(_pageSize).toList();

    return LayoutBuilder(
      builder: (context, constraints) {
        final compact = constraints.maxWidth < 760;
        final padding = compact ? CodeDeckSpace.lg : CodeDeckSpace.xxl;
        return SingleChildScrollView(
          padding: EdgeInsets.fromLTRB(
            padding,
            compact ? CodeDeckSpace.xl : CodeDeckSpace.xxxl,
            padding,
            CodeDeckSpace.xxl,
          ),
          child: Align(
            alignment: Alignment.topLeft,
            child: ConstrainedBox(
              constraints: const BoxConstraints(maxWidth: 1240),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  _PageHeading(total: _corpusTotal),
                  const SizedBox(height: CodeDeckSpace.xl),
                  _SearchField(
                    controller: _queryController,
                    focusNode: widget.searchFocusNode,
                    onChanged: _scheduleSearch,
                  ),
                  const SizedBox(height: CodeDeckSpace.sm),
                  _FilterRow(
                    level: _level,
                    status: _status,
                    language: _language,
                    selectedTags: _selectedTags,
                    availableTags: _availableTags,
                    sortOrder: _sortOrder,
                    onLevelSelected: _selectLevel,
                    onStatusSelected: _selectStatus,
                    onLanguageSelected: (value) => setState(() {
                      _language = value;
                      _page = 0;
                    }),
                    onTagToggled: (tag) => setState(() {
                      if (!_selectedTags.add(tag)) _selectedTags.remove(tag);
                      _page = 0;
                    }),
                    onSortSelected: (value) => setState(() {
                      _sortOrder = value;
                      _page = 0;
                    }),
                  ),
                  const SizedBox(height: CodeDeckSpace.sm),
                  const _OfflineNotice(),
                  const SizedBox(height: CodeDeckSpace.md),
                  Row(
                    children: [
                      Text(
                        '${_loading && _problems.isEmpty ? '…' : _filteredProblems.length} PROBLEMS',
                        style: textTheme.labelMedium?.copyWith(
                          color: palette.text,
                          fontWeight: FontWeight.w700,
                        ),
                      ),
                      const Spacer(),
                      Text(
                        _visibleRange.toUpperCase(),
                        style: textTheme.labelSmall,
                      ),
                    ],
                  ),
                  const SizedBox(height: CodeDeckSpace.sm),
                  if (_error case final error?)
                    _ErrorPanel(message: error, onRetry: _load)
                  else if (_loading && _problems.isEmpty)
                    const _LoadingPanel()
                  else if (pageItems.isEmpty)
                    _EmptyPanel(onClear: _clearFilters)
                  else
                    _ProblemList(problems: pageItems),
                  const SizedBox(height: CodeDeckSpace.lg),
                  _Pagination(
                    currentPage: _page,
                    pageCount: _pageCount,
                    total: results.length,
                    onPageSelected: (value) => setState(() => _page = value),
                  ),
                  if (_corpusCommit != null) ...[
                    const SizedBox(height: CodeDeckSpace.lg),
                    Text(
                      'LOCAL CORPUS  ${_corpusCommit!.substring(0, 7)}',
                      style: textTheme.labelSmall,
                    ),
                  ],
                ],
              ),
            ),
          ),
        );
      },
    );
  }

  void _clearFilters() {
    _queryController.clear();
    _query = '';
    _level = null;
    _status = null;
    _language = null;
    _selectedTags.clear();
    _page = 0;
    _load();
  }

  String _messageFor(Object error) {
    if (error is UnsupportedError) return error.message.toString();
    return 'The local problem corpus could not be opened. Retry the search.';
  }
}

import 'package:codedeck/app.dart';
import 'package:codedeck/data/practice_data_source.dart';
import 'package:codedeck_ffig/codedeck_ffig.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  testWidgets('opens Practice and renders local search results', (
    tester,
  ) async {
    final source = _FakePracticeDataSource();
    await tester.pumpWidget(CodeDeckApp(practiceDataSource: source));
    await tester.pumpAndSettle();

    expect(find.text('Practice'), findsOneWidget);
    expect(find.text('Search titles or statements…'), findsOneWidget);
    expect(find.text('Reverse the given number'), findsOneWidget);
    expect(find.text('ID 10167'), findsOneWidget);
    expect(find.text('unknown'), findsOneWidget);
    expect(find.text('1 PROBLEMS'), findsOneWidget);
  });

  testWidgets('search input sends a local query after debounce', (
    tester,
  ) async {
    final source = _FakePracticeDataSource();
    await tester.pumpWidget(CodeDeckApp(practiceDataSource: source));
    await tester.pumpAndSettle();

    await tester.enterText(find.byType(TextField), 'reverse number');
    await tester.pump(const Duration(milliseconds: 300));
    await tester.pumpAndSettle();

    expect(source.queries.last, 'reverse number');
  });

  testWidgets('Today navigation keeps the earlier home screen available', (
    tester,
  ) async {
    await tester.pumpWidget(
      CodeDeckApp(practiceDataSource: _FakePracticeDataSource()),
    );
    await tester.pumpAndSettle();

    await tester.tap(find.text('01 Today'));
    await tester.pumpAndSettle();

    expect(find.text('DAILY CHALLENGE'), findsOneWidget);
    expect(find.text('STREAK INSTRUMENT'), findsOneWidget);
  });

  testWidgets('desktop workspace follows the planned screen navigation', (
    tester,
  ) async {
    tester.view.physicalSize = const Size(1280, 800);
    tester.view.devicePixelRatio = 1.0;
    addTearDown(tester.view.resetPhysicalSize);
    addTearDown(tester.view.resetDevicePixelRatio);

    await tester.pumpWidget(
      CodeDeckApp(practiceDataSource: _FakePracticeDataSource()),
    );
    await tester.pumpAndSettle();

    expect(find.text('CODEDECK'), findsNWidgets(2));
    expect(find.text('PRACTICE WORKSPACE'), findsOneWidget);
    expect(find.text('LOCAL CORPUS  adaf6b6'), findsOneWidget);
    expect(find.text('Reverse the given number'), findsOneWidget);
    expect(find.text('Today'), findsOneWidget);
    expect(find.text('Practice'), findsNWidgets(2));
    expect(find.text('Progress'), findsOneWidget);
    expect(find.text('Solutions'), findsNothing);
    expect(find.text('Job centre'), findsNothing);
    expect(find.text('RUN STATUS NOT CONNECTED'), findsOneWidget);
    expect(find.text('JOB CENTRE NOT CONNECTED'), findsNothing);
  });
}

class _FakePracticeDataSource implements PracticeDataSource {
  final queries = <String>[];

  @override
  Future<String> corpusSourceCommit() async => 'adaf6b6bc099a475';

  @override
  Future<BridgeSearchPage> search({
    required String query,
    required int? level,
    required BridgeStatusFilter? status,
  }) async {
    queries.add(query);
    return const BridgeSearchPage(
      items: [
        BridgeProblem(
          id: '10167',
          programId: 10167,
          title: 'Reverse the given number',
          level: 2,
          categoryIndex: 0,
          chapterTitle: null,
          siteStatus: BridgeSiteStatus.unknown,
          solutionTrust: BridgeSolutionTrust.siteViewed,
          solutionCount: 3,
          tags: ['c', 'python3 (3.12)', 'c2', 'free'],
        ),
      ],
      page: 0,
      pageSize: 1000,
      total: 1,
    );
  }
}

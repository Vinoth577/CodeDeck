import 'package:material_ui/material_ui.dart';

import '../design/tokens.dart';
import '../widgets/hairline_panel.dart';

/// Home/Today baseline: daily challenge focal, streak, quick stats.
class HomeScreen extends StatelessWidget {
  const HomeScreen({super.key});

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (context, constraints) {
        final wide = constraints.maxWidth >= 720;
        final gutter = wide ? CodeDeckSpace.xxl : CodeDeckSpace.lg;
        return SingleChildScrollView(
          padding: EdgeInsets.all(gutter),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              const _PageHeader(),
              const SizedBox(height: CodeDeckSpace.xl),
              if (wide)
                const Row(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Expanded(flex: 3, child: _DailyChallengePanel()),
                    SizedBox(width: CodeDeckSpace.xl),
                    Expanded(flex: 2, child: _StreakPanel()),
                  ],
                )
              else
                const Column(
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: [
                    _DailyChallengePanel(),
                    SizedBox(height: CodeDeckSpace.lg),
                    _StreakPanel(),
                  ],
                ),
              const SizedBox(height: CodeDeckSpace.xl),
              const _QuickStatsStrip(),
              const SizedBox(height: CodeDeckSpace.xl),
              const _StartHerePanel(),
            ],
          ),
        );
      },
    );
  }
}

class _PageHeader extends StatelessWidget {
  const _PageHeader();

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final textTheme = Theme.of(context).textTheme;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text('TODAY', style: textTheme.labelSmall),
        const SizedBox(height: CodeDeckSpace.xs),
        Text('Your next rep.', style: textTheme.headlineLarge),
        const SizedBox(height: CodeDeckSpace.xs),
        Text(
          'Pick one problem, write it, see exact feedback.',
          style: textTheme.bodyLarge?.copyWith(color: palette.text2),
        ),
      ],
    );
  }
}

class _DailyChallengePanel extends StatelessWidget {
  const _DailyChallengePanel();

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final textTheme = Theme.of(context).textTheme;
    return HairlinePanel(
      eyebrow: 'Daily challenge',
      action: _Badge(label: 'OFFLINE', color: palette.info),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text('No challenge loaded yet.', style: textTheme.titleLarge),
          const SizedBox(height: CodeDeckSpace.sm),
          Text(
            'Connect your SkillRack account to load today\'s challenge. '
            'Browsing stays offline.',
            style: textTheme.bodyLarge?.copyWith(color: palette.text2),
          ),
          const SizedBox(height: CodeDeckSpace.xl),
          const FilledButton(onPressed: null, child: Text('Connect account')),
        ],
      ),
    );
  }
}

class _StreakPanel extends StatelessWidget {
  const _StreakPanel();

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final textTheme = Theme.of(context).textTheme;
    return HairlinePanel(
      eyebrow: 'Streak instrument',
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            crossAxisAlignment: CrossAxisAlignment.baseline,
            textBaseline: TextBaseline.alphabetic,
            children: [
              Text('0', style: textTheme.displayLarge),
              const SizedBox(width: CodeDeckSpace.sm),
              Text('days', style: textTheme.bodyMedium),
            ],
          ),
          const SizedBox(height: CodeDeckSpace.lg),
          Row(
            children: [
              for (var i = 0; i < 7; i++)
                Padding(
                  padding: const EdgeInsets.only(right: CodeDeckSpace.sm),
                  child: Container(
                    width: 10,
                    height: 10,
                    decoration: BoxDecoration(
                      color: palette.surfaceRaised,
                      border: Border.all(color: palette.border),
                    ),
                  ),
                ),
            ],
          ),
          const SizedBox(height: CodeDeckSpace.sm),
          Text('LAST 7 DAYS', style: textTheme.labelSmall),
        ],
      ),
    );
  }
}

class _QuickStatsStrip extends StatelessWidget {
  const _QuickStatsStrip();

  @override
  Widget build(BuildContext context) {
    return const Row(
      children: [
        Expanded(
          child: _StatCell(label: 'SOLVED', value: '0'),
        ),
        SizedBox(width: CodeDeckSpace.lg),
        Expanded(
          child: _StatCell(label: 'ATTEMPTED', value: '0'),
        ),
        SizedBox(width: CodeDeckSpace.lg),
        Expanded(
          child: _StatCell(label: 'ACCURACY', value: '—'),
        ),
      ],
    );
  }
}

class _StatCell extends StatelessWidget {
  const _StatCell({required this.label, required this.value});

  final String label;
  final String value;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final textTheme = Theme.of(context).textTheme;
    return Container(
      padding: const EdgeInsets.all(CodeDeckSpace.lg),
      decoration: BoxDecoration(
        color: palette.surface,
        border: Border.all(color: palette.border),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(label, style: textTheme.labelSmall),
          const SizedBox(height: CodeDeckSpace.sm),
          Text(value, style: textTheme.headlineLarge),
        ],
      ),
    );
  }
}

class _StartHerePanel extends StatelessWidget {
  const _StartHerePanel();

  static const _steps = [
    'Connect your SkillRack account',
    'Sync the problem corpus',
    'Set a session goal',
  ];

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final textTheme = Theme.of(context).textTheme;
    return HairlinePanel(
      eyebrow: 'Start here',
      child: Column(
        children: [
          for (var i = 0; i < _steps.length; i++) ...[
            Padding(
              padding: const EdgeInsets.symmetric(vertical: CodeDeckSpace.sm),
              child: Row(
                children: [
                  Container(
                    width: 16,
                    height: 16,
                    decoration: BoxDecoration(
                      color: palette.surfaceRaised,
                      border: Border.all(color: palette.borderStrong),
                    ),
                  ),
                  const SizedBox(width: CodeDeckSpace.md),
                  Expanded(
                    child: Text(
                      _steps[i],
                      style: textTheme.bodyLarge?.copyWith(
                        color: palette.text2,
                      ),
                    ),
                  ),
                ],
              ),
            ),
            if (i < _steps.length - 1)
              Divider(color: palette.border, height: 1),
          ],
        ],
      ),
    );
  }
}

class _Badge extends StatelessWidget {
  const _Badge({required this.label, required this.color});

  final String label;
  final Color color;

  @override
  Widget build(BuildContext context) {
    final style = Theme.of(context).textTheme.labelSmall!
        .copyWith(color: color);
    return Container(
      padding: const EdgeInsets.symmetric(
        horizontal: CodeDeckSpace.sm,
        vertical: CodeDeckSpace.xs,
      ),
      decoration: BoxDecoration(
        color: color.withValues(alpha: 0.10),
        border: Border.all(color: color.withValues(alpha: 0.35)),
        borderRadius: BorderRadius.circular(CodeDeckRadius.control),
      ),
      child: Text(label, style: style),
    );
  }
}

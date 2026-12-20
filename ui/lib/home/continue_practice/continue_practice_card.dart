import 'package:material_ui/material_ui.dart';

import '../../design/panel.dart';
import '../../design/primitives.dart';
import '../difficulty.dart';
import '../../design/tokens.dart';

@immutable
class ContinuePracticeAttempt {
  const ContinuePracticeAttempt({
    required this.problemNumber,
    required this.title,
    required this.difficulty,
    required this.relativeTime,
  });

  final String problemNumber;
  final String title;
  final String? difficulty;
  final String? relativeTime;
}

/// Recent problems provided by the caller, capped at three visible entries.
class ContinuePracticeCard extends StatelessWidget {
  const ContinuePracticeCard({
    super.key,
    required this.attempts,
    required this.onBrowse,
    this.onResume,
  });

  final List<ContinuePracticeAttempt> attempts;
  final VoidCallback onBrowse;
  final ValueChanged<ContinuePracticeAttempt>? onResume;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final visible = attempts.take(3).toList(growable: false);
    final compact = MediaQuery.sizeOf(context).width < 480;
    return CodeDeckPanel(
      padding: EdgeInsets.all(compact ? CodeDeckSpace.md : CodeDeckSpace.lg),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          const CodeDeckSectionHeader('CONTINUE PRACTICE'),
          const SizedBox(height: CodeDeckSpace.md),
          Container(height: 1, color: palette.border),
          if (visible.isEmpty)
            _EmptyState(onBrowse: onBrowse, compact: compact)
          else
            for (var index = 0; index < visible.length; index++) ...[
              if (index > 0) Container(height: 1, color: palette.border),
              _AttemptRow(
                attempt: visible[index],
                compact: compact,
                onResume: onResume,
              ),
            ],
        ],
      ),
    );
  }
}

class _AttemptRow extends StatelessWidget {
  const _AttemptRow({
    required this.attempt,
    required this.compact,
    required this.onResume,
  });

  final ContinuePracticeAttempt attempt;
  final bool compact;
  final ValueChanged<ContinuePracticeAttempt>? onResume;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final enabled = onResume != null;
    return Semantics(
      button: enabled,
      child: Material(
        type: MaterialType.transparency,
        child: InkWell(
          onTap: enabled ? () => onResume!(attempt) : null,
          child: Padding(
            padding: EdgeInsets.symmetric(vertical: compact ? 10 : 14),
            child: Row(
              children: [
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text.rich(
                        TextSpan(
                          children: [
                            TextSpan(
                              text: attempt.problemNumber,
                              style: TextStyle(color: palette.text3),
                            ),
                            TextSpan(
                              text: ' · ${attempt.title}',
                              style: TextStyle(
                                color: palette.text,
                                fontWeight: FontWeight.w700,
                              ),
                            ),
                          ],
                        ),
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: TextStyle(
                          fontFamily: CodeDeckFonts.mono,
                          fontSize: CodeDeckFontSize.body,
                        ),
                      ),
                      const SizedBox(height: CodeDeckSpace.sm),
                      Row(
                        children: [
                          DifficultyBadge(label: attempt.difficulty),
                          const SizedBox(width: CodeDeckSpace.sm),
                          Flexible(
                            child: Text(
                              attempt.relativeTime ?? 'Unknown',
                              maxLines: 1,
                              overflow: TextOverflow.ellipsis,
                              style: TextStyle(
                                color: palette.text3,
                                fontFamily: CodeDeckFonts.mono,
                                fontSize: CodeDeckFontSize.caption,
                              ),
                            ),
                          ),
                        ],
                      ),
                    ],
                  ),
                ),
                const SizedBox(width: CodeDeckSpace.sm),
                Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    if (!compact) ...[
                      Text(
                        'Resume',
                        style: TextStyle(
                          color: enabled ? palette.text2 : palette.text3,
                          fontFamily: CodeDeckFonts.mono,
                          fontSize: CodeDeckFontSize.caption,
                        ),
                      ),
                      const SizedBox(width: 4),
                    ],
                    Icon(
                      Icons.arrow_forward,
                      size: 14,
                      color: enabled ? palette.text2 : palette.text3,
                    ),
                  ],
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

class _EmptyState extends StatelessWidget {
  const _EmptyState({required this.onBrowse, required this.compact});

  final VoidCallback onBrowse;
  final bool compact;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Padding(
      padding: EdgeInsets.symmetric(vertical: compact ? 18 : 24),
      child: Column(
        children: [
          Text(
            'No recent attempts',
            style: TextStyle(color: palette.text, fontWeight: FontWeight.w600),
          ),
          const SizedBox(height: CodeDeckSpace.xs),
          Text(
            'Your latest problem will appear here after your first run.',
            textAlign: TextAlign.center,
            style: TextStyle(
              color: palette.text2,
              fontSize: CodeDeckFontSize.body,
            ),
          ),
          const SizedBox(height: CodeDeckSpace.md),
          OutlinedButton.icon(
            onPressed: onBrowse,
            icon: const Icon(Icons.arrow_forward, size: 16),
            label: const Text('Browse problems'),
          ),
        ],
      ),
    );
  }
}

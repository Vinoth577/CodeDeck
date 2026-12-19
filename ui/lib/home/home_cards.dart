import 'package:material_ui/material_ui.dart';

import '../design/tokens.dart';

class HomeStatsCard extends StatelessWidget {
  const HomeStatsCard({super.key});

  @override
  Widget build(BuildContext context) {
    return HomePanel(
      title: 'YOUR STATS',
      child: LayoutBuilder(
        builder: (context, constraints) {
          final compact = constraints.maxWidth < 480;
          return Row(
            children: [
              for (final (label, value, icon) in const [
                ('SOLVED', '—', Icons.check_circle_outline),
                ('ATTEMPTED', '—', Icons.bolt_outlined),
                ('ACCURACY', '—', Icons.track_changes_outlined),
              ])
                Expanded(
                  child: Padding(
                    padding: EdgeInsets.only(
                      right: label == 'ACCURACY' ? 0 : 8,
                    ),
                    child: _MetricTile(
                      label: label,
                      value: value,
                      icon: icon,
                      compact: compact,
                    ),
                  ),
                ),
            ],
          );
        },
      ),
    );
  }
}

class _MetricTile extends StatelessWidget {
  const _MetricTile({
    required this.label,
    required this.value,
    required this.icon,
    required this.compact,
  });

  final String label;
  final String value;
  final IconData icon;
  final bool compact;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Container(
      constraints: const BoxConstraints(minHeight: 128),
      padding: EdgeInsets.all(compact ? 12 : 16),
      decoration: BoxDecoration(
        color: palette.surfaceInset,
        border: Border.all(color: palette.border),
        borderRadius: BorderRadius.circular(CodeDeckRadius.control),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        mainAxisAlignment: MainAxisAlignment.spaceBetween,
        children: [
          Icon(icon, color: palette.text3, size: 18),
          Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(
                value,
                style: TextStyle(
                  color: palette.text,
                  fontFamily: CodeDeckFonts.mono,
                  fontSize: 28,
                  fontWeight: FontWeight.w600,
                ),
              ),
              const SizedBox(height: 3),
              Text(
                label,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  color: palette.text2,
                  fontFamily: CodeDeckFonts.mono,
                  fontSize: CodeDeckFontSize.eyebrow,
                  letterSpacing: 0.4,
                ),
              ),
            ],
          ),
        ],
      ),
    );
  }
}

class ContinuePracticeCard extends StatelessWidget {
  const ContinuePracticeCard({required this.onBrowse, super.key});

  final VoidCallback onBrowse;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return HomePanel(
      title: 'CONTINUE PRACTICE',
      child: SizedBox(
        height: 166,
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            Icon(Icons.terminal, color: palette.text3, size: 28),
            const SizedBox(height: 10),
            Text(
              'No recent attempts',
              style: TextStyle(
                color: palette.text,
                fontWeight: FontWeight.w600,
              ),
            ),
            const SizedBox(height: 4),
            Text(
              'Your latest problem will appear here after your first run.',
              textAlign: TextAlign.center,
              style: TextStyle(color: palette.text2, fontSize: 13),
            ),
            const SizedBox(height: 14),
            OutlinedButton.icon(
              onPressed: onBrowse,
              icon: const Icon(Icons.arrow_forward, size: 16),
              label: const Text('Browse problems'),
            ),
          ],
        ),
      ),
    );
  }
}

class HomePanel extends StatelessWidget {
  const HomePanel({required this.title, required this.child, super.key});

  final String title;
  final Widget child;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Container(
      decoration: BoxDecoration(
        color: palette.surface,
        border: Border.all(color: palette.border),
        borderRadius: BorderRadius.circular(CodeDeckRadius.panel),
      ),
      padding: const EdgeInsets.all(20),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            title,
            style: TextStyle(
              color: palette.text3,
              fontFamily: CodeDeckFonts.mono,
              fontSize: CodeDeckFontSize.eyebrow,
              fontWeight: FontWeight.w600,
              letterSpacing: 0.9,
            ),
          ),
          const SizedBox(height: 16),
          child,
        ],
      ),
    );
  }
}

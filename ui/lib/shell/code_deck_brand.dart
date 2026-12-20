import 'package:flutter_svg/flutter_svg.dart';
import 'package:material_ui/material_ui.dart';

import '../design/tokens.dart';
import 'shell_constants.dart';

/// The CodeDeck mark from `rough_drafts_ui/codedeck_logo.svg`.
class CodeDeckLogoMark extends StatelessWidget {
  const CodeDeckLogoMark({this.size = ShellMetrics.logoMarkSize, super.key});

  final double size;

  @override
  Widget build(BuildContext context) => SvgPicture.asset(
    'assets/logo.svg',
    width: size,
    height: size,
    fit: BoxFit.contain,
    semanticsLabel: 'CodeDeck',
  );
}

/// The CodeDeck wordmark from the approved wordmark SVG.
class CodeDeckWordmark extends StatelessWidget {
  const CodeDeckWordmark({super.key});

  @override
  Widget build(BuildContext context) => SvgPicture.asset(
    'assets/wordmark.svg',
    height: ShellMetrics.wordmarkHeight,
    fit: BoxFit.contain,
    colorFilter: ColorFilter.mode(context.palette.text, BlendMode.srcIn),
    semanticsLabel: 'CodeDeck',
  );
}

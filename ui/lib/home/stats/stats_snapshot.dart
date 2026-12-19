/// Supported values for the Stats card. Null means the value is unknown.
class StatsSnapshot {
  const StatsSnapshot({
    this.solved,
    this.attempted,
    this.accuracy,
    this.easySolved,
    this.mediumSolved,
    this.hardSolved,
    this.attemptedThisWeek,
    this.accuracyChange,
  });

  final int? solved;
  final int? attempted;
  final double? accuracy;
  final int? easySolved;
  final int? mediumSolved;
  final int? hardSolved;
  final int? attemptedThisWeek;
  final double? accuracyChange;
}

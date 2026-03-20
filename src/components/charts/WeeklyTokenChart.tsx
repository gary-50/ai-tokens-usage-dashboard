import type { DashboardDerivedData } from "../../hooks/useDashboardDerivedData";
import AggregatedTokenChart from "./AggregatedTokenChart";

interface Props {
  derivedData: DashboardDerivedData;
  isDark: boolean;
}

export default function WeeklyTokenChart({ derivedData, isDark }: Props) {
  return (
    <AggregatedTokenChart
      title="Weekly Token Totals"
      description="Aggregated tokens per ISO week (Sunday start)"
      labels={derivedData.weeklyLabels}
      claudeTokens={derivedData.weeklyClaudeTokens}
      codexTokens={derivedData.weeklyCodexTokens}
      claudeCosts={derivedData.weeklyClaudeCosts}
      codexCosts={derivedData.weeklyCodexTokenCosts}
      periodLabel="weeks"
      formatLabel={(label) => label.slice(5)}
      isDark={isDark}
    />
  );
}

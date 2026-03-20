import type { DashboardDerivedData } from "../../hooks/useDashboardDerivedData";
import AggregatedTokenChart from "./AggregatedTokenChart";

interface Props {
  derivedData: DashboardDerivedData;
  isDark: boolean;
}

export default function MonthlyTokenChart({ derivedData, isDark }: Props) {
  return (
    <AggregatedTokenChart
      title="Monthly Token Comparison"
      description="Claude vs Codex monthly totals"
      labels={derivedData.monthlyLabels}
      claudeTokens={derivedData.monthlyClaudeTokens}
      codexTokens={derivedData.monthlyCodexTokens}
      claudeCosts={derivedData.monthlyClaudeCosts}
      codexCosts={derivedData.monthlyCodexTokenCosts}
      periodLabel="months"
      isDark={isDark}
    />
  );
}

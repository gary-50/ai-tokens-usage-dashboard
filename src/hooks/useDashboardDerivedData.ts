import { useMemo } from "react";
import type { DashboardData, ModelUsage } from "../types/dashboard";
import {
  aggregateDailyValuesByMonth,
  aggregateDailyValuesByWeek,
  costDailyEntriesByKeys,
  DynamicDailyEntry,
  getSortedMetricKeys,
  sumDailyEntriesByKeys,
} from "../lib/chartUtils";

const HOURS = Array.from({ length: 24 }, (_, hour) => hour);

export interface ModelCostItem {
  name: string;
  cost: number;
  platform: "claude" | "codex";
}

export interface ClaudeUsageRow {
  name: string;
  input: number;
  output: number;
  cacheRead: number;
  cacheCreate: number;
  total: number;
  cost: number;
}

export interface ModelDistributionItem {
  name: string;
  tokens: number;
  cost: number;
}

export interface DashboardDerivedData {
  claudeEntries: DynamicDailyEntry[];
  codexEntries: DynamicDailyEntry[];
  claudeModelKeys: string[];
  codexModelKeys: string[];
  claudeLabelMap: Record<string, string>;
  codexLabelMap: Record<string, string>;
  claudeRateMap: Record<string, number>;
  codexRateMap: Record<string, number>;
  claudeDailyTokenMap: Record<string, number>;
  codexDailyTokenMap: Record<string, number>;
  claudeDailyCostMap: Record<string, number>;
  codexDailyTokenCostMap: Record<string, number>;
  codexDailyCostMap: Record<string, number>;
  sortedTokenDates: string[];
  sortedCostDates: string[];
  monthlyLabels: string[];
  monthlyClaudeTokens: Record<string, number>;
  monthlyCodexTokens: Record<string, number>;
  monthlyClaudeCosts: Record<string, number>;
  monthlyCodexTokenCosts: Record<string, number>;
  weeklyLabels: string[];
  weeklyClaudeTokens: Record<string, number>;
  weeklyCodexTokens: Record<string, number>;
  weeklyClaudeCosts: Record<string, number>;
  weeklyCodexTokenCosts: Record<string, number>;
  monthlyCostLabels: string[];
  monthlyCostTotals: Record<string, { claude: number; codex: number }>;
  claudeUsageRows: ClaudeUsageRow[];
  codexDistributionRows: ModelDistributionItem[];
  modelCostItems: ModelCostItem[];
  hours: number[];
  claudeHourSeries: number[];
  codexHourSeries: number[];
}

export function useDashboardDerivedData(data: DashboardData): DashboardDerivedData {
  return useMemo(() => {
    const claudeEntries = data.claudeModelTokensDaily as DynamicDailyEntry[];
    const codexEntries = data.codexDailyByModel as DynamicDailyEntry[];

    const claudeDailyTokenMap = sumDailyEntriesByKeys(
      claudeEntries,
      data.allClaudeModelKeys,
    );
    const codexDailyTokenMap = sumDailyEntriesByKeys(
      codexEntries,
      data.allCodexModelKeys,
    );
    const claudeDailyCostMap = costDailyEntriesByKeys(
      claudeEntries,
      data.allClaudeModelKeys,
      data.claudeKeyBlendedRate,
    );
    const codexDailyTokenCostMap = costDailyEntriesByKeys(
      codexEntries,
      data.allCodexModelKeys,
      data.codexKeyBlendedRate,
    );
    const codexDailyCostMap = Object.fromEntries(
      data.codexDailyCost.map((entry) => [entry.date, entry.cost]),
    );

    const sortedTokenDates = getSortedMetricKeys(
      claudeDailyTokenMap,
      codexDailyTokenMap,
    );
    const sortedCostDates = getSortedMetricKeys(
      claudeDailyCostMap,
      codexDailyCostMap,
    );

    const monthlyClaudeTokens = aggregateDailyValuesByMonth(claudeDailyTokenMap);
    const monthlyCodexTokens = aggregateDailyValuesByMonth(codexDailyTokenMap);
    const monthlyClaudeCosts = aggregateDailyValuesByMonth(claudeDailyCostMap);
    const monthlyCodexTokenCosts = aggregateDailyValuesByMonth(codexDailyTokenCostMap);
    const monthlyLabels = getSortedMetricKeys(
      monthlyClaudeTokens,
      monthlyCodexTokens,
    );

    const weeklyClaudeTokens = aggregateDailyValuesByWeek(claudeDailyTokenMap);
    const weeklyCodexTokens = aggregateDailyValuesByWeek(codexDailyTokenMap);
    const weeklyClaudeCosts = aggregateDailyValuesByWeek(claudeDailyCostMap);
    const weeklyCodexTokenCosts = aggregateDailyValuesByWeek(codexDailyTokenCostMap);
    const weeklyLabels = getSortedMetricKeys(
      weeklyClaudeTokens,
      weeklyCodexTokens,
    );

    const monthlyCodexCosts = aggregateDailyValuesByMonth(codexDailyCostMap);
    const monthlyCostLabels = getSortedMetricKeys(
      monthlyClaudeCosts,
      monthlyCodexCosts,
    );
    const monthlyCostTotals = Object.fromEntries(
      monthlyCostLabels.map((label) => [
        label,
        {
          claude: monthlyClaudeCosts[label] || 0,
          codex: monthlyCodexCosts[label] || 0,
        },
      ]),
    );

    const claudeUsageRows = Object.entries(data.claudeModelUsage)
      .filter((pair): pair is [string, ModelUsage] => pair[1] != null)
      .map(([name, usage]) => {
        const total =
          usage.input + usage.output + usage.cacheRead + usage.cacheCreate;
        return {
          name,
          input: usage.input,
          output: usage.output,
          cacheRead: usage.cacheRead,
          cacheCreate: usage.cacheCreate,
          total,
          cost: data.claudeModelCost[name] || 0,
        };
      })
      .sort((left, right) => right.total - left.total);

    const codexDistributionRows = data.codexByModel.map((entry) => ({
      name: entry.model,
      tokens: entry.tokens,
      cost: data.codexModelCost[entry.model] || entry.cost || 0,
    }));

    const modelCostItems: ModelCostItem[] = [
      ...Object.entries(data.claudeModelCost)
        .filter(([, cost]) => cost > 0)
        .map(([name, cost]) => ({ name, cost, platform: "claude" as const })),
      ...Object.entries(data.codexModelCost)
        .filter(([, cost]) => cost > 0)
        .map(([name, cost]) => ({ name, cost, platform: "codex" as const })),
    ].sort((left, right) => right.cost - left.cost);

    const claudeHourSeries = HOURS.map((hour) => {
      const key = String(hour);
      return data.claudeHourCounts[key] || 0;
    });
    const codexHourSeries = HOURS.map((hour) => {
      const key = String(hour);
      return data.codexHourCounts[key] || 0;
    });

    return {
      claudeEntries,
      codexEntries,
      claudeModelKeys: data.allClaudeModelKeys,
      codexModelKeys: data.allCodexModelKeys,
      claudeLabelMap: data.claudeKeyLabels,
      codexLabelMap: data.codexKeyLabels,
      claudeRateMap: data.claudeKeyBlendedRate,
      codexRateMap: data.codexKeyBlendedRate,
      claudeDailyTokenMap,
      codexDailyTokenMap,
      claudeDailyCostMap,
      codexDailyTokenCostMap,
      codexDailyCostMap,
      sortedTokenDates,
      sortedCostDates,
      monthlyLabels,
      monthlyClaudeTokens,
      monthlyCodexTokens,
      monthlyClaudeCosts,
      monthlyCodexTokenCosts,
      weeklyLabels,
      weeklyClaudeTokens,
      weeklyCodexTokens,
      weeklyClaudeCosts,
      weeklyCodexTokenCosts,
      monthlyCostLabels,
      monthlyCostTotals,
      claudeUsageRows,
      codexDistributionRows,
      modelCostItems,
      hours: HOURS,
      claudeHourSeries,
      codexHourSeries,
    };
  }, [data]);
}

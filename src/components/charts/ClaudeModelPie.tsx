import type { DashboardDerivedData } from "../../hooks/useDashboardDerivedData";
import { claudeBorder } from "../../lib/colors";
import ModelDistributionPie from "./ModelDistributionPie";

interface Props {
  derivedData: DashboardDerivedData;
  isDark: boolean;
}

export default function ClaudeModelPie({ derivedData, isDark }: Props) {
  return (
    <ModelDistributionPie
      title="Claude Model Distribution"
      badge="Claude"
      badgeType="claude"
      description="Token distribution across Claude models"
      rows={derivedData.claudeUsageRows.map((row) => ({
        name: row.name,
        tokens: row.total,
        cost: row.cost,
      }))}
      colors={claudeBorder}
      isDark={isDark}
    />
  );
}

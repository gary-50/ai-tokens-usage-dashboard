import type { DashboardDerivedData } from "../../hooks/useDashboardDerivedData";
import { claudeBg, claudeBorder } from "../../lib/colors";
import StackedDailyModelChart from "./StackedDailyModelChart";

interface Props {
  derivedData: DashboardDerivedData;
  isDark: boolean;
}

export default function ClaudeDailyChart({ derivedData, isDark }: Props) {
  return (
    <StackedDailyModelChart
      title="Claude Daily by Model"
      badge="Claude"
      badgeType="claude"
      description="Token breakdown by model per day"
      entries={derivedData.claudeEntries}
      modelKeys={derivedData.claudeModelKeys}
      labelMap={derivedData.claudeLabelMap}
      rateMap={derivedData.claudeRateMap}
      backgroundColors={claudeBg}
      borderColors={claudeBorder}
      isDark={isDark}
    />
  );
}

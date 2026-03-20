import type { DashboardDerivedData } from "../../hooks/useDashboardDerivedData";
import { codexBg, codexBorder } from "../../lib/colors";
import StackedDailyModelChart from "./StackedDailyModelChart";

interface Props {
  derivedData: DashboardDerivedData;
  isDark: boolean;
}

export default function CodexDailyChart({ derivedData, isDark }: Props) {
  return (
    <StackedDailyModelChart
      title="Codex Daily by Model"
      badge="Codex"
      badgeType="codex"
      description="Token breakdown by model per day"
      entries={derivedData.codexEntries}
      modelKeys={derivedData.codexModelKeys}
      labelMap={derivedData.codexLabelMap}
      rateMap={derivedData.codexRateMap}
      backgroundColors={codexBg}
      borderColors={codexBorder}
      isDark={isDark}
    />
  );
}

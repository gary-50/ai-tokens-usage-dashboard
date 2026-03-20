import type { DashboardDerivedData } from "../../hooks/useDashboardDerivedData";
import { codexBorder } from "../../lib/colors";
import ModelDistributionPie from "./ModelDistributionPie";

interface Props {
  derivedData: DashboardDerivedData;
  isDark: boolean;
}

export default function CodexModelPie({ derivedData, isDark }: Props) {
  return (
    <ModelDistributionPie
      title="Codex Model Distribution"
      badge="Codex"
      badgeType="codex"
      description="Token distribution across Codex models"
      rows={derivedData.codexDistributionRows}
      colors={codexBorder}
      isDark={isDark}
    />
  );
}

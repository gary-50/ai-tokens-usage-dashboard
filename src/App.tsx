import { useEffect, useState } from "react";
import AuroraBackground from "./components/AuroraBackground";
import StickyNav from "./components/StickyNav";
import Dashboard from "./components/Dashboard";
import WarningsBanner from "./components/WarningsBanner";
import { useDashboardData } from "./hooks/useDashboardData";
import { useTheme } from "./hooks/useTheme";
import PricingModal from "./components/PricingModal";
import { initChartDefaults, updateChartTheme } from "./lib/chartDefaults";
import { hideHtmlTooltip } from "./lib/chartUtils";
import "./styles/global.css";
import "./styles/nav.css";
import "./styles/hero.css";
import "./styles/charts.css";
import "./styles/pricing-modal.css";

initChartDefaults();

export default function App() {
  const { data, loading, error, lastUpdated, refreshing, refresh } = useDashboardData();
  const { isDark, toggleTheme } = useTheme();
  const [pricingOpen, setPricingOpen] = useState(false);

  useEffect(() => {
    updateChartTheme(isDark);
  }, [isDark]);

  useEffect(() => {
    window.addEventListener("scroll", hideHtmlTooltip, { passive: true });
    window.addEventListener("resize", hideHtmlTooltip);

    return () => {
      window.removeEventListener("scroll", hideHtmlTooltip);
      window.removeEventListener("resize", hideHtmlTooltip);
    };
  }, []);

  if (loading) {
    return (
      <>
        <AuroraBackground />
        <div className="loading-screen">
          <div className="loading-spinner" />
          <p>Loading dashboard data...</p>
        </div>
      </>
    );
  }

  if (error) {
    return (
      <>
        <AuroraBackground />
        <div className="error-screen">
          <div className="status-card">
            <h2>Error loading data</h2>
            <p>{error}</p>
            <button
              className="status-action-btn"
              onClick={() => void refresh()}
              disabled={refreshing}
            >
              {refreshing ? "重试中..." : "重新加载"}
            </button>
          </div>
        </div>
      </>
    );
  }

  if (!data) return null;

  return (
    <>
      <AuroraBackground />
      <StickyNav
        isDark={isDark}
        onToggleTheme={toggleTheme}
        onRefresh={() => void refresh()}
        refreshing={refreshing}
        onOpenPricing={() => setPricingOpen(true)}
      />
      <div className="page-wrap">
        {data.warnings.length > 0 && <WarningsBanner warnings={data.warnings} />}
        <Dashboard data={data} isDark={isDark} />
        <p className="footer">
          Last updated: {lastUpdated?.toLocaleTimeString() ?? "N/A"} &nbsp;|&nbsp;
          Data from ~/.claude/ &amp; ~/.codex/
          {refreshing ? " &nbsp;|&nbsp; 正在刷新..." : ""}
        </p>
      </div>
      <PricingModal open={pricingOpen} onClose={() => setPricingOpen(false)} onSave={() => void refresh()} />
    </>
  );
}

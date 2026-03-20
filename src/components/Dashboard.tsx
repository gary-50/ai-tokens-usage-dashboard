import type { DashboardData } from "../types/dashboard";
import { useDashboardDerivedData } from "../hooks/useDashboardDerivedData";
import { TrendingUp, PieChart, BarChart3, Activity, Zap } from "lucide-react";
import HeroSection from "./HeroSection";
import SectionHeader from "./SectionHeader";
import {
  CombinedDailyChart,
  ClaudeDailyChart,
  CodexDailyChart,
  ClaudeTokenBreakdown,
  MonthlyTokenChart,
  DailyCostChart,
  ModelCostBar,
  MonthlyCostChart,
  ClaudeModelPie,
  CodexModelPie,
  HourlyChart,
  WeeklyTokenChart,
  HeatCalendar,
  SessionEfficiencyChart,
  CumulativeCostChart,
  WorkRhythmRadar,
  IORatioChart,
} from "./charts";

interface Props {
  data: DashboardData;
  isDark: boolean;
}

export default function Dashboard({ data, isDark }: Props) {
  const derivedData = useDashboardDerivedData(data);

  return (
    <>
      <HeroSection data={data} />
      <div className="charts-container">
        {/* Section 1: Daily Token Trends */}
        <SectionHeader id="sec-daily" title="每日 Token 趋势" accent="accent-trend" icon={<TrendingUp size={22} />} />
        <div className="bento-grid bento-1">
          <CombinedDailyChart derivedData={derivedData} isDark={isDark} />
        </div>
        <div className="bento-grid bento-2">
          <ClaudeDailyChart derivedData={derivedData} isDark={isDark} />
          <CodexDailyChart derivedData={derivedData} isDark={isDark} />
        </div>

        {/* Section 2: Token Analysis */}
        <SectionHeader id="sec-tokens" title="Token 构成分析" accent="accent-token" icon={<PieChart size={22} />} />
        <div className="bento-grid bento-3 token-analysis-grid">
          <ClaudeTokenBreakdown derivedData={derivedData} isDark={isDark} />
          <MonthlyTokenChart derivedData={derivedData} isDark={isDark} />
          <IORatioChart data={data} derivedData={derivedData} isDark={isDark} />
        </div>
        <div className="bento-grid bento-1">
          <SessionEfficiencyChart data={data} derivedData={derivedData} isDark={isDark} />
        </div>

        {/* Section 3: Cost Analysis */}
        <SectionHeader id="sec-cost" title="费用分析" accent="accent-cost" icon={<BarChart3 size={22} />} />
        <div className="bento-grid bento-2">
          <DailyCostChart derivedData={derivedData} isDark={isDark} />
          <ModelCostBar derivedData={derivedData} isDark={isDark} />
        </div>
        <div className="bento-grid bento-2-1">
          <MonthlyCostChart derivedData={derivedData} isDark={isDark} />
          <CumulativeCostChart data={data} derivedData={derivedData} isDark={isDark} />
        </div>

        {/* Section 4: Model Distribution & Activity */}
        <SectionHeader id="sec-models" title="模型分布 & 活动模式" accent="accent-model" icon={<Activity size={22} />} />
        <div className="bento-grid bento-3">
          <ClaudeModelPie derivedData={derivedData} isDark={isDark} />
          <HourlyChart derivedData={derivedData} isDark={isDark} />
          <CodexModelPie derivedData={derivedData} isDark={isDark} />
        </div>
        <div className="bento-grid bento-1">
          <WeeklyTokenChart derivedData={derivedData} isDark={isDark} />
        </div>

        {/* Section 5: Insights & Patterns */}
        <SectionHeader id="sec-insights" title="洞察 & 模式" accent="accent-pattern" icon={<Zap size={22} />} />
        <div className="bento-grid bento-2">
          <HeatCalendar derivedData={derivedData} isDark={isDark} />
          <WorkRhythmRadar derivedData={derivedData} isDark={isDark} />
        </div>
      </div>
    </>
  );
}

import type { DashboardData } from "../types/dashboard";
import AnimatedCounter from "./AnimatedCounter";
import SplitBar from "./SplitBar";
import PlatformCard from "./PlatformCard";
import StatPill from "./StatPill";
import { fmtNum, fmtCost, fmtCostExact } from "../lib/format";
import "../styles/hero.css";

interface Props {
  data: DashboardData;
}

export default function HeroSection({ data }: Props) {
  const totalTokens = data.claudeTotalTokens + data.codexTotalTokens;
  const totalCachedTokens = data.claudeCacheTokens + data.codexCachedTokens;
  const totalCachePercent = totalTokens > 0
    ? Math.round((totalCachedTokens / totalTokens) * 100)
    : 0;
  const claudePct = totalTokens > 0
    ? Math.round((data.claudeTotalTokens / totalTokens) * 100)
    : 0;
  const codexPct = totalTokens > 0 ? 100 - claudePct : 0;

  // Build notes array
  const notes: string[] = [];
  if (!data.hasClaudeData) {
    notes.push("\u672a\u627e\u5230 Claude \u6570\u636e");
  }
  if (!data.hasCodexData) {
    notes.push("\u672a\u627e\u5230 Codex \u6570\u636e");
  }
  if (data.codexCostEstimated) {
    notes.push("Codex \u8d39\u7528\u542b\u4f30\u7b97");
  }
  if (data.codexUnpricedSessions > 0) {
    notes.push(
      `${data.codexUnpricedSessions} \u4e2a Codex \u4f1a\u8bdd\u672a\u5b9a\u4ef7 (${fmtNum(data.codexUnpricedTokens)} tokens)`
    );
  }
  if (data.codexEstimatedSessions > 0) {
    notes.push(
      `${data.codexEstimatedSessions} \u4e2a Codex \u4f1a\u8bdd\u7528\u91cf\u4e3a\u4f30\u7b97 (${fmtNum(data.codexEstimatedTokens)} tokens)`
    );
  }

  const totalCostLabel = data.totalCostEstimated
    ? "\u603b\u8d39\u7528\uff08\u542b\u4f30\u7b97\uff09"
    : "\u603b\u8d39\u7528";

  return (
    <div className="hero" id="top">
      <div className="hero-glass">
        <h1 className="hero-title">{"Token \u7528\u91cf\u4eea\u8868\u76d8"}</h1>
        <p className="hero-subtitle">
          Claude Code &amp; Codex &nbsp;&bull;&nbsp; {data.minDate} ~ {data.maxDate}
        </p>
        {notes.length > 0 && (
          <p className="note-bar">{notes.join(" | ")}</p>
        )}

        <div className="hero-total-wrap">
          <div className="hero-total-number">
            <AnimatedCounter target={totalTokens} />
          </div>
          <div className="hero-total-label">Total Tokens</div>
          <div className="hero-total-cost">
            &asymp; ${fmtCostExact(data.totalCost)}
          </div>
        </div>

        <SplitBar
          claudePct={claudePct}
          codexPct={codexPct}
          claudeTokens={data.claudeTotalTokens}
          codexTokens={data.codexTotalTokens}
        />

        <div className="hero-cards">
          <PlatformCard
            platform="claude"
            totalTokens={data.claudeTotalTokens}
            inputTokens={data.claudeInputTokens}
            outputTokens={data.claudeOutputTokens}
            cacheTokens={data.claudeCacheTokens}
            cachePercent={data.cachePercent}
            totalCost={data.claudeTotalCost}
          />
          <PlatformCard
            platform="codex"
            totalTokens={data.codexTotalTokens}
            inputTokens={data.codexInputTokens}
            outputTokens={data.codexOutputTokens}
            cachedTokens={data.codexCachedTokens}
            reasoningTokens={data.codexReasoningTokens}
            totalCost={data.codexTotalCost}
            costEstimated={data.codexCostEstimated}
            breakdownAvailable={data.codexBreakdownAvailable}
            breakdownEstimated={data.codexBreakdownEstimated}
          />
        </div>
      </div>

      <div className="gradient-divider" />

      <div className="stats-row">
        <StatPill
          value={fmtCost(data.totalCost)}
          label={totalCostLabel}
          sub={`Claude ${fmtCost(data.claudeTotalCost)} + Codex ${fmtCost(data.codexTotalCost)}`}
          stagger={1}
        />
        <StatPill
          value={fmtNum(totalCachedTokens)}
          label={"\u7f13\u5b58 Token"}
          sub={`Claude ${fmtNum(data.claudeCacheTokens)} + Codex ${fmtNum(data.codexCachedTokens)} \u00b7 \u5360\u603b Token ${totalCachePercent}%`}
          stagger={2}
        />
        <StatPill
          value={fmtNum(data.avgDailyTokens)}
          label={"\u65e5\u5747 Token"}
          sub={`${data.activeDays} \u6d3b\u8dc3\u65e5`}
          stagger={3}
        />
        <StatPill
          value={fmtNum(data.combinedPeakTokens)}
          label={"\u5355\u65e5\u5cf0\u503c"}
          sub={data.combinedPeakDate}
          stagger={4}
        />
        <StatPill
          value={String(data.activeDays)}
          label={"\u6d3b\u8dc3\u5929\u6570"}
          sub={`${data.minDate} \u8d77`}
          stagger={5}
        />
      </div>
    </div>
  );
}

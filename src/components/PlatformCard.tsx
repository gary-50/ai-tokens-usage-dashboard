import { useRef } from "react";
import { usePointerGlow } from "../hooks/usePointerGlow";
import AnimatedCounter from "./AnimatedCounter";
import { fmtNum, fmtCostExact } from "../lib/format";
import { Terminal, Code2 } from "lucide-react";
import "../styles/hero.css";

interface Props {
  platform: "claude" | "codex";
  totalTokens: number;
  inputTokens: number;
  outputTokens: number;
  cacheTokens?: number;
  cachePercent?: number;
  cachedTokens?: number;
  reasoningTokens?: number;
  totalCost: number;
  costEstimated?: boolean;
  breakdownAvailable?: boolean;
  breakdownEstimated?: boolean;
}

export default function PlatformCard({
  platform,
  totalTokens,
  inputTokens,
  outputTokens,
  cacheTokens,
  cachePercent,
  cachedTokens,
  reasoningTokens,
  totalCost,
  costEstimated,
  breakdownAvailable,
  breakdownEstimated,
}: Props) {
  const cardRef = useRef<HTMLDivElement>(null);
  const wrapperRef = useRef<HTMLDivElement>(null);
  const pointerGlow = usePointerGlow(cardRef, {
    spotlightRef: cardRef,
    transformRef: wrapperRef,
    perspective: 800,
  });

  const isClaude = platform === "claude";
  const side = isClaude ? "claude-side" : "codex-side";

  const codexInputEstimateNote = !isClaude && breakdownEstimated
    ? " (\u90e8\u5206\u4f30\u7b97)"
    : (!isClaude && !breakdownAvailable && totalTokens > 0 ? " (\u4f30\u7b97)" : "");
  const codexSubsetNote = !isClaude && breakdownEstimated ? " (\u4ec5\u5df2\u8bc6\u522b)" : "";
  const codexCostNote = !isClaude && costEstimated
    ? `(${breakdownAvailable ? "\u90e8\u5206\u4f30\u7b97" : "\u4f30\u7b97"})`
    : "";

  return (
    <div
      ref={wrapperRef}
      className="glow-card tilt-card"
    >
      <div
        ref={cardRef}
        className={`hero-card ${side}`}
        onPointerEnter={pointerGlow.onPointerEnter}
        onPointerMove={pointerGlow.onPointerMove}
        onPointerLeave={pointerGlow.onPointerLeave}
      >
        <div className="hc-title">
          {isClaude ? <Terminal size={14} className="inline-icon" /> : <Code2 size={14} className="inline-icon" />}
          {isClaude ? "Claude Code" : "Codex"}
        </div>
        <div className="hc-value">
          <AnimatedCounter target={totalTokens} />
        </div>
        <div className="hc-detail">
          {isClaude ? (
            <>
              <span>Input</span> {fmtNum(inputTokens)}<br />
              <span>Output</span> {fmtNum(outputTokens)}<br />
              <span>Cache</span> {fmtNum(cacheTokens ?? 0)} ({cachePercent ?? 0}%)
            </>
          ) : (
            <>
              <span>Input</span> {fmtNum(inputTokens)}{codexInputEstimateNote}<br />
              <span>Output</span> {fmtNum(outputTokens)}{codexInputEstimateNote}
              {breakdownAvailable && (
                <>
                  <br /><span>Cached Input</span> {fmtNum(cachedTokens ?? 0)}{codexSubsetNote}
                  <br /><span>Reasoning Output</span> {fmtNum(reasoningTokens ?? 0)}{codexSubsetNote}
                </>
              )}
            </>
          )}
        </div>
        <div className="hc-cost">
          &asymp; ${fmtCostExact(totalCost)}{" "}
          {codexCostNote && <span className="hc-cost-note">{codexCostNote}</span>}
        </div>
      </div>
    </div>
  );
}

import { useEffect, useState } from "react";
import { fmtNum } from "../lib/format";
import "../styles/hero.css";

interface Props {
  claudePct: number;
  codexPct: number;
  claudeTokens: number;
  codexTokens: number;
}

export default function SplitBar({ claudePct, codexPct, claudeTokens, codexTokens }: Props) {
  const [mounted, setMounted] = useState(false);

  useEffect(() => {
    // Trigger animation after mount
    const timer = requestAnimationFrame(() => setMounted(true));
    return () => cancelAnimationFrame(timer);
  }, []);

  return (
    <div className="split-bar-container">
      <div className="split-bar-labels">
        <span className="claude-label">
          Claude Code &nbsp; {fmtNum(claudeTokens)}
        </span>
        <span className="codex-label">
          {fmtNum(codexTokens)} &nbsp; Codex
        </span>
      </div>
      <div className="split-bar">
        <div
          className="split-segment claude-seg"
          style={{ width: mounted ? `${claudePct}%` : "0%" }}
        >
          <span className="seg-inner">{claudePct}%</span>
        </div>
        <div
          className="split-segment codex-seg"
          style={{ width: mounted ? `${codexPct}%` : "0%" }}
        >
          <span className="seg-inner">{codexPct}%</span>
        </div>
      </div>
    </div>
  );
}

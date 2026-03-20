import { useRef } from "react";
import { usePointerGlow } from "../hooks/usePointerGlow";
import "../styles/hero.css";

interface Props {
  value: string | number;
  label: string;
  sub: string;
  stagger?: number;
}

export default function StatPill({ value, label, sub, stagger = 1 }: Props) {
  const pillRef = useRef<HTMLDivElement>(null);
  const pointerGlow = usePointerGlow(pillRef);

  return (
    <div
      ref={pillRef}
      className={`stat-pill stagger-${stagger}`}
      onPointerEnter={pointerGlow.onPointerEnter}
      onPointerMove={pointerGlow.onPointerMove}
      onPointerLeave={pointerGlow.onPointerLeave}
    >
      <div className="sp-value">{value}</div>
      <div className="sp-label">{label}</div>
      <div className="sp-sub">{sub}</div>
    </div>
  );
}

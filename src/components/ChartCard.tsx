import type { CSSProperties, RefObject } from "react";
import { useCallback, useEffect, useId, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { Chart } from "chart.js";
import { usePointerGlow } from "../hooks/usePointerGlow";
import { hideHtmlTooltip } from "../lib/chartUtils";
import TimeFilter from "./TimeFilter";

const CHART_SPOTLIGHT_EVENT = "usage-dashboard:chart-spotlight";
const SPOTLIGHT_TRANSITION_MS = 680;

type SpotlightPhase = "closed" | "opening" | "open" | "closing";

interface ChartCardProps {
  title: string;
  badge?: string;
  badgeType?: "claude" | "codex" | "both" | "cost";
  description?: string;
  children: React.ReactNode | ((visible: boolean) => React.ReactNode);
  summary?: React.ReactNode | ((visible: boolean) => React.ReactNode);
  reserveControlSpace?: boolean;
  timeFilter?: {
    ranges: { label: string; value: string }[];
    active: string;
    onChange: (range: string) => void;
  };
}

function resizeChartsInBox(box: HTMLDivElement) {
  for (const canvas of Array.from(box.getElementsByTagName("canvas"))) {
    const chart = Chart.getChart(canvas);
    if (!chart) continue;
    chart.resize();
  }
}

function watchChartBox(box: HTMLDivElement | null) {
  const canvasWrap = box?.querySelector<HTMLDivElement>(".canvas-wrap");
  if (!box || !canvasWrap) {
    return () => undefined;
  }

  let frame = 0;
  let lastSize = {
    width: Math.round(canvasWrap.getBoundingClientRect().width),
    height: Math.round(canvasWrap.getBoundingClientRect().height),
  };

  const scheduleResize = () => {
    if (frame) cancelAnimationFrame(frame);
    frame = requestAnimationFrame(() => {
      resizeChartsInBox(box);
    });
  };

  scheduleResize();

  const observer = new ResizeObserver(([entry]) => {
    const nextSize = {
      width: Math.round(entry.contentRect.width),
      height: Math.round(entry.contentRect.height),
    };
    if (
      nextSize.width <= 0 ||
      (nextSize.width === lastSize.width && nextSize.height === lastSize.height)
    ) {
      return;
    }
    lastSize = nextSize;
    scheduleResize();
  });

  observer.observe(canvasWrap);

  return () => {
    if (frame) cancelAnimationFrame(frame);
    observer.disconnect();
  };
}

function prefersReducedMotion() {
  return typeof window !== "undefined" &&
    window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

function getSpotlightInset() {
  if (typeof window === "undefined") return 20;
  if (window.innerWidth <= 768) return 12;
  return Math.min(Math.max(window.innerWidth * 0.02, 14), 28);
}

function getSpotlightMotionStyle(sourceEl: HTMLDivElement | null): CSSProperties {
  if (typeof window === "undefined" || !sourceEl) {
    return {};
  }

  const sourceRect = sourceEl.getBoundingClientRect();
  const inset = getSpotlightInset();
  const sourceRadius = window.getComputedStyle(sourceEl).borderRadius || "20px";
  const targetWidth = Math.max(window.innerWidth - inset * 2, 1);
  const targetHeight = Math.max(window.innerHeight - inset * 2, 1);
  const targetRadius = window.innerWidth <= 768 ? "16px" : "20px";
  const scaleX = Math.min(Math.max(sourceRect.width / targetWidth, 0.01), 1);
  const scaleY = Math.min(Math.max(sourceRect.height / targetHeight, 0.01), 1);

  return {
    "--spotlight-shell-top": `${inset}px`,
    "--spotlight-shell-left": `${inset}px`,
    "--spotlight-shell-width": `${targetWidth}px`,
    "--spotlight-shell-height": `${targetHeight}px`,
    "--spotlight-origin-radius": sourceRadius,
    "--spotlight-target-radius": targetRadius,
    "--spotlight-enter-translate-x": `${sourceRect.left - inset}px`,
    "--spotlight-enter-translate-y": `${sourceRect.top - inset}px`,
    "--spotlight-enter-scale-x": `${scaleX}`,
    "--spotlight-enter-scale-y": `${scaleY}`,
  } as CSSProperties;
}

export default function ChartCard({
  title,
  badge,
  badgeType,
  description,
  children,
  summary,
  reserveControlSpace = false,
  timeFilter,
}: ChartCardProps) {
  const spotlightId = useId();
  const cardRef = useRef<HTMLDivElement>(null);
  const inlineBoxRef = useRef<HTMLDivElement>(null);
  const spotlightBoxRef = useRef<HTMLDivElement>(null);
  const [expanded, setExpanded] = useState(false);
  const [spotlightPhase, setSpotlightPhase] = useState<SpotlightPhase>("closed");
  const [spotlightMotionStyle, setSpotlightMotionStyle] = useState<CSSProperties>({});
  const [visible, setVisible] = useState(false);
  const {
    onPointerEnter,
    onPointerMove,
    onPointerLeave,
    reset: resetPointerGlow,
  } = usePointerGlow(cardRef, {
    spotlightRef: inlineBoxRef,
    transformRef: cardRef,
  });

  const spotlightMounted = spotlightPhase !== "closed";
  const spotlightActive = spotlightPhase === "open";
  const syncSpotlightMotion = useCallback(() => {
    setSpotlightMotionStyle(getSpotlightMotionStyle(inlineBoxRef.current));
  }, []);

  const closeSpotlight = useCallback((immediate = false) => {
    resetPointerGlow();
    hideHtmlTooltip();
    if (!immediate && !prefersReducedMotion()) {
      syncSpotlightMotion();
    }
    setSpotlightPhase((current) => {
      if (current === "closed") return current;
      if (immediate || prefersReducedMotion()) return "closed";
      if (current === "closing") return current;
      return "closing";
    });
  }, [resetPointerGlow, syncSpotlightMotion]);

  const openSpotlight = useCallback(() => {
    if (spotlightPhase === "opening" || spotlightPhase === "open") {
      return;
    }

    resetPointerGlow();
    window.dispatchEvent(
      new CustomEvent(CHART_SPOTLIGHT_EVENT, {
        detail: { id: spotlightId },
      }),
    );
    hideHtmlTooltip();
    syncSpotlightMotion();
    setSpotlightPhase(prefersReducedMotion() ? "open" : "opening");
  }, [resetPointerGlow, spotlightId, spotlightPhase, syncSpotlightMotion]);

  useEffect(() => {
    const el = inlineBoxRef.current;
    if (!el) return;

    const observer = new IntersectionObserver(
      ([entry]) => {
        if (entry.isIntersecting) {
          setVisible(true);
          observer.disconnect();
        }
      },
      { threshold: 0.08, rootMargin: "0px 0px -50px 0px" },
    );

    observer.observe(el);
    return () => observer.disconnect();
  }, []);

  useEffect(() => {
    if (!visible) return;
    return watchChartBox(inlineBoxRef.current);
  }, [visible]);

  useEffect(() => {
    if (!spotlightMounted) return;
    return watchChartBox(spotlightBoxRef.current);
  }, [spotlightMounted]);

  useEffect(() => {
    if (!spotlightMounted) return;

    let frame = 0;
    const syncMotionSoon = () => {
      if (frame) cancelAnimationFrame(frame);
      frame = requestAnimationFrame(() => {
        syncSpotlightMotion();
      });
    };

    syncMotionSoon();

    const inlineBox = inlineBoxRef.current;
    const observer = inlineBox
      ? new ResizeObserver(() => {
        syncMotionSoon();
      })
      : null;

    if (inlineBox && observer) {
      observer.observe(inlineBox);
    }

    window.addEventListener("resize", syncMotionSoon);

    return () => {
      window.removeEventListener("resize", syncMotionSoon);
      observer?.disconnect();
      if (frame) cancelAnimationFrame(frame);
    };
  }, [spotlightMounted, syncSpotlightMotion]);

  useEffect(() => {
    if (!spotlightMounted) {
      document.body.classList.remove("chart-focus-locked");
      return;
    }

    resetPointerGlow();
    hideHtmlTooltip();
    document.body.classList.add("chart-focus-locked");

    const handleKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        closeSpotlight();
      }
    };

    window.addEventListener("keydown", handleKeyDown);

    return () => {
      window.removeEventListener("keydown", handleKeyDown);
      document.body.classList.remove("chart-focus-locked");
      hideHtmlTooltip();
    };
  }, [closeSpotlight, resetPointerGlow, spotlightMounted]);

  useEffect(() => {
    if (spotlightPhase !== "opening" || prefersReducedMotion()) return;

    let frameOne = 0;
    let frameTwo = 0;

    frameOne = requestAnimationFrame(() => {
      frameTwo = requestAnimationFrame(() => {
        setSpotlightPhase("open");
      });
    });

    return () => {
      if (frameOne) cancelAnimationFrame(frameOne);
      if (frameTwo) cancelAnimationFrame(frameTwo);
    };
  }, [spotlightPhase]);

  useEffect(() => {
    if (spotlightPhase !== "closing" || prefersReducedMotion()) return;

    const timeout = window.setTimeout(() => {
      setSpotlightPhase("closed");
    }, SPOTLIGHT_TRANSITION_MS);

    return () => {
      window.clearTimeout(timeout);
    };
  }, [spotlightPhase]);

  useEffect(() => {
    const handleSpotlightEvent = (event: Event) => {
      const customEvent = event as CustomEvent<{ id?: string }>;
      if (customEvent.detail?.id === spotlightId) return;
      closeSpotlight(true);
    };

    window.addEventListener(CHART_SPOTLIGHT_EVENT, handleSpotlightEvent as EventListener);

    return () => {
      window.removeEventListener(CHART_SPOTLIGHT_EVENT, handleSpotlightEvent as EventListener);
    };
  }, [closeSpotlight, spotlightId]);

  const hasSummary = summary !== undefined && summary !== null && summary !== "";

  const resolveSummary = (shouldRender: boolean) =>
    typeof summary === "function"
      ? (shouldRender ? summary(true) : null)
      : summary;

  const resolveChildren = (shouldRender: boolean) =>
    typeof children === "function"
      ? children(shouldRender)
      : (shouldRender ? children : null);

  const renderChartBox = (
    boxRef: RefObject<HTMLDivElement | null>,
    isSpotlightLayer: boolean,
    shouldRenderChart: boolean,
  ) => (
    <div
      ref={boxRef}
      className={[
        "chart-box",
        visible || isSpotlightLayer ? "visible" : "",
        hasSummary ? "has-drawer" : "",
        expanded ? "is-expanded" : "",
        isSpotlightLayer ? "is-spotlight" : "",
        isSpotlightLayer ? `spotlight-${spotlightPhase}` : "",
      ]
        .filter(Boolean)
        .join(" ")}
      role={isSpotlightLayer ? "dialog" : undefined}
      aria-modal={isSpotlightLayer || undefined}
      aria-label={isSpotlightLayer ? `${title} chart focus mode` : undefined}
    >
      <div className="chart-header">
        <div className="chart-title-wrap">
          <h2>
            {title}
            {badge && (
              <span className={`badge ${badgeType ?? ""}`}>{badge}</span>
            )}
          </h2>
          {description && <p className="chart-desc">{description}</p>}
        </div>
        <div className="chart-actions">
          <button
            type="button"
            className={["focus-btn", isSpotlightLayer ? "is-active" : ""].filter(Boolean).join(" ")}
            onClick={() => (isSpotlightLayer ? closeSpotlight() : openSpotlight())}
            aria-pressed={isSpotlightLayer}
            title={isSpotlightLayer ? "Exit focus mode" : "Open focus mode"}
          >
            <svg
              width="14"
              height="14"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              strokeWidth="2"
              strokeLinecap="round"
              strokeLinejoin="round"
              aria-hidden="true"
            >
              {isSpotlightLayer ? (
                <>
                  <polyline points="9 15 9 9 15 9" />
                  <polyline points="15 9 15 15 9 15" />
                </>
              ) : (
                <>
                  <polyline points="9 3 3 3 3 9" />
                  <polyline points="15 3 21 3 21 9" />
                  <polyline points="21 15 21 21 15 21" />
                  <polyline points="9 21 3 21 3 15" />
                </>
              )}
            </svg>
            <span>{isSpotlightLayer ? "Exit" : "Focus"}</span>
          </button>

          {hasSummary && (
            <button
              type="button"
              className="expand-btn"
              onClick={() => setExpanded(!expanded)}
              aria-expanded={expanded}
              title={expanded ? "Collapse details" : "Expand details"}
            >
              <svg
                width="14"
                height="14"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                strokeWidth="2"
                strokeLinecap="round"
                strokeLinejoin="round"
              >
                <polyline points="6 9 12 15 18 9" />
              </svg>
            </button>
          )}
        </div>
      </div>

      {(timeFilter || reserveControlSpace) && (
        <div
          className={[
            "chart-toolbar",
            timeFilter ? "" : "chart-toolbar--placeholder",
          ]
            .filter(Boolean)
            .join(" ")}
          aria-hidden={timeFilter ? undefined : true}
        >
          {timeFilter && (
            <TimeFilter
              ranges={timeFilter.ranges}
              active={timeFilter.active}
              onChange={timeFilter.onChange}
            />
          )}
        </div>
      )}

      <div
        className="canvas-wrap"
        onDoubleClick={isSpotlightLayer ? undefined : openSpotlight}
      >
        {resolveChildren(shouldRenderChart) ?? <div className="chart-placeholder" />}
        <div className={["chart-hint", isSpotlightLayer ? "is-spotlight" : ""].filter(Boolean).join(" ")}>
          {isSpotlightLayer ? "Press Esc or click outside to close" : "Hover to inspect • Double-click to focus"}
        </div>
      </div>

      {hasSummary && (
        <div className="card-drawer">
          <div className="drawer-inner">
            <div className="drawer-stat">
              <span className="ds-label">Summary</span>
              <span className="ds-value">
                <span className="ds-emphasis ds-emphasis--info">
                  {resolveSummary(shouldRenderChart)}
                </span>
              </span>
            </div>
          </div>
        </div>
      )}
    </div>
  );

  return (
    <>
      <div
        ref={cardRef}
        className={["chart-card", "tilt-card", spotlightMounted ? "is-spotlight" : ""]
          .filter(Boolean)
          .join(" ")}
        onPointerEnter={spotlightMounted ? undefined : onPointerEnter}
        onPointerMove={spotlightMounted ? undefined : onPointerMove}
        onPointerLeave={spotlightMounted ? undefined : onPointerLeave}
      >
        {renderChartBox(inlineBoxRef, false, visible)}
      </div>

      {spotlightMounted && typeof document !== "undefined" && createPortal(
        <div
          className={[
            "chart-spotlight-layer",
            "is-mounted",
            spotlightActive ? "is-active" : "",
            spotlightPhase === "closing" ? "is-closing" : "",
          ]
            .filter(Boolean)
            .join(" ")}
        >
          <button
            type="button"
            className="chart-lightbox-backdrop"
            onClick={() => closeSpotlight()}
            aria-label={`Close focus mode for ${title}`}
          />
          <div
            className={[
              "chart-spotlight-shell",
              `spotlight-${spotlightPhase}`,
            ].join(" ")}
            style={spotlightMotionStyle}
          >
            {renderChartBox(spotlightBoxRef, true, true)}
          </div>
        </div>,
        document.body,
      )}
    </>
  );
}

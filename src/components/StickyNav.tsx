import { useEffect, useRef, useState } from "react";
import { Settings } from "lucide-react";
import "../styles/nav.css";

const sections = ["top", "sec-daily", "sec-tokens", "sec-cost", "sec-models", "sec-insights"];
const labels = ["Top", "每日趋势", "Token 分析", "费用分析", "模型 & 活动", "洞察"];

interface Props {
  isDark: boolean;
  onToggleTheme: () => void;
  onRefresh: () => void;
  refreshing: boolean;
  onOpenPricing: () => void;
}

function scrollToSection(id: string) {
  const el = document.getElementById(id);
  if (el) {
    el.scrollIntoView({ behavior: "smooth", block: "start" });
  }
}

export default function StickyNav({ isDark, onToggleTheme, onRefresh, refreshing, onOpenPricing }: Props) {
  const [active, setActive] = useState("top");
  const [scrolled, setScrolled] = useState(false);
  const scrollFrameRef = useRef(0);
  const clickLockRef = useRef(0);

  useEffect(() => {
    const updateScrolled = () => {
      scrollFrameRef.current = 0;
      setScrolled(window.scrollY > 10);
    };

    const handleScroll = () => {
      if (scrollFrameRef.current) return;
      scrollFrameRef.current = requestAnimationFrame(updateScrolled);
    };

    updateScrolled();
    window.addEventListener("scroll", handleScroll, { passive: true });

    return () => {
      if (scrollFrameRef.current) {
        cancelAnimationFrame(scrollFrameRef.current);
      }
      window.removeEventListener("scroll", handleScroll);
    };
  }, []);

  useEffect(() => {
    const elements = sections
      .map((id) => document.getElementById(id))
      .filter((element): element is HTMLElement => !!element);

    if (elements.length === 0) return;

    const observer = new IntersectionObserver(
      (entries) => {
        // Skip observer updates while click-scroll is in progress
        if (clickLockRef.current > Date.now()) return;

        const intersecting = entries
          .filter((entry) => entry.isIntersecting)
          .sort((left, right) => left.boundingClientRect.top - right.boundingClientRect.top);

        if (intersecting.length > 0) {
          setActive(intersecting[0].target.id);
        }
      },
      {
        rootMargin: "-96px 0px -55% 0px",
        threshold: [0, 0.15, 0.35, 0.6],
      },
    );

    elements.forEach((element) => observer.observe(element));
    return () => observer.disconnect();
  }, []);

  return (
    <nav className={`sticky-nav${scrolled ? " scrolled" : ""}`}>
      <div className="nav-inner">
        {sections.map((id, i) => (
          <button
            key={id}
            className={`nav-btn${active === id ? " active" : ""}`}
            onClick={() => {
              setActive(id);
              clickLockRef.current = Date.now() + 1000;
              scrollToSection(id);
            }}
          >
            {labels[i]}
          </button>
        ))}
        <div className="nav-actions">
          <button
            className={`refresh-btn${refreshing ? " is-loading" : ""}`}
            onClick={onRefresh}
            disabled={refreshing}
            title={refreshing ? "正在刷新数据" : "手动刷新数据"}
            aria-label={refreshing ? "正在刷新数据" : "手动刷新数据"}
          >
            <svg
              className="icon-refresh"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              strokeWidth="2"
              strokeLinecap="round"
              strokeLinejoin="round"
            >
              <polyline points="23 4 23 10 17 10" />
              <polyline points="1 20 1 14 7 14" />
              <path d="M3.51 9a9 9 0 0 1 14.13-3.36L23 10" />
              <path d="M20.49 15a9 9 0 0 1-14.13 3.36L1 14" />
            </svg>
            <span>{refreshing ? "刷新中..." : "刷新"}</span>
          </button>
          <button
            className="settings-btn"
            onClick={onOpenPricing}
            title="模型定价设置"
            aria-label="模型定价设置"
          >
            <Settings size={18} />
          </button>
          <button
            className="theme-toggle"
            onClick={onToggleTheme}
            title={isDark ? "切换亮色模式" : "切换暗色模式"}
            aria-label={isDark ? "切换亮色模式" : "切换暗色模式"}
          >
            <svg
              className="icon-moon"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              strokeWidth="2"
              strokeLinecap="round"
              strokeLinejoin="round"
            >
              <path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z" />
            </svg>
            <svg
              className="icon-sun"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              strokeWidth="2"
              strokeLinecap="round"
              strokeLinejoin="round"
            >
              <circle cx="12" cy="12" r="5" />
              <line x1="12" y1="1" x2="12" y2="3" />
              <line x1="12" y1="21" x2="12" y2="23" />
              <line x1="4.22" y1="4.22" x2="5.64" y2="5.64" />
              <line x1="18.36" y1="18.36" x2="19.78" y2="19.78" />
              <line x1="1" y1="12" x2="3" y2="12" />
              <line x1="21" y1="12" x2="23" y2="12" />
              <line x1="4.22" y1="19.78" x2="5.64" y2="18.36" />
              <line x1="18.36" y1="5.64" x2="19.78" y2="4.22" />
            </svg>
          </button>
        </div>
      </div>
    </nav>
  );
}

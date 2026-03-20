import { useEffect, useRef, useState } from "react";
import "../styles/charts.css";

interface Props {
  id: string;
  title: string;
  accent: string;
  icon?: React.ReactNode;
}

export default function SectionHeader({ id, title, accent, icon }: Props) {
  const ref = useRef<HTMLDivElement>(null);
  const [visible, setVisible] = useState(false);

  useEffect(() => {
    const el = ref.current;
    if (!el) return;

    const observer = new IntersectionObserver(
      ([entry]) => {
        if (entry.isIntersecting) {
          setVisible(true);
          observer.disconnect();
        }
      },
      { threshold: 0.1 }
    );

    observer.observe(el);
    return () => observer.disconnect();
  }, []);

  return (
    <div
      ref={ref}
      className={`section-header${visible ? " visible" : ""}`}
      id={id}
    >
      <div className={`section-accent ${accent}`} />
      {icon && <span className="section-icon">{icon}</span>}
      <span className="section-title-text">{title}</span>
      <div className="section-line" />
    </div>
  );
}

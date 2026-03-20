import { useState } from "react";

interface Props {
  warnings: string[];
}

export default function WarningsBanner({ warnings }: Props) {
  const [dismissed, setDismissed] = useState(false);

  if (dismissed || warnings.length === 0) return null;

  return (
    <div className="warnings-banner">
      <div className="warnings-content">
        <svg
          className="warnings-icon"
          width="16"
          height="16"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          strokeWidth="2"
          strokeLinecap="round"
          strokeLinejoin="round"
        >
          <path d="M10.29 3.86L1.82 18a2 2 0 001.71 3h16.94a2 2 0 001.71-3L13.71 3.86a2 2 0 00-3.42 0z" />
          <line x1="12" y1="9" x2="12" y2="13" />
          <line x1="12" y1="17" x2="12.01" y2="17" />
        </svg>
        <ul>
          {warnings.map((w, i) => (
            <li key={i}>{w}</li>
          ))}
        </ul>
      </div>
      <button
        className="warnings-dismiss"
        onClick={() => setDismissed(true)}
        aria-label="Dismiss warnings"
      >
        &times;
      </button>
    </div>
  );
}

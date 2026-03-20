interface TimeFilterProps {
  ranges: { label: string; value: string }[];
  active: string;
  onChange: (value: string) => void;
}

export default function TimeFilter({ ranges, active, onChange }: TimeFilterProps) {
  return (
    <div className="time-filter">
      {ranges.map((r) => (
        <button
          type="button"
          key={r.value}
          className={`time-btn${active === r.value ? " active" : ""}`}
          onClick={() => onChange(r.value)}
        >
          {r.label}
        </button>
      ))}
    </div>
  );
}

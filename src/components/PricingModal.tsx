import { useEffect, useState, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Settings, RotateCcw, Save, X } from "lucide-react";

interface ClaudePricingEntry {
  key: string;
  label: string;
  input: number;
  output: number;
  cache_read: number;
  cache_create: number;
  is_custom: boolean;
}

interface CodexPricingEntry {
  key: string;
  label: string;
  input: number;
  cached_input: number;
  output: number;
  is_custom: boolean;
}

interface AllPricingResponse {
  claude: ClaudePricingEntry[];
  codex: CodexPricingEntry[];
}

interface Props {
  open: boolean;
  onClose: () => void;
  onSave: () => void;
}

export default function PricingModal({ open, onClose, onSave }: Props) {
  const [tab, setTab] = useState<"claude" | "codex">("claude");
  const [claudeEntries, setClaudeEntries] = useState<ClaudePricingEntry[]>([]);
  const [codexEntries, setCodexEntries] = useState<CodexPricingEntry[]>([]);
  const [origClaude, setOrigClaude] = useState<ClaudePricingEntry[]>([]);
  const [origCodex, setOrigCodex] = useState<CodexPricingEntry[]>([]);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);

  const loadPricing = useCallback(async () => {
    setLoading(true);
    try {
      const resp = await invoke<AllPricingResponse>("get_all_pricing");
      setClaudeEntries(resp.claude);
      setCodexEntries(resp.codex);
      setOrigClaude(JSON.parse(JSON.stringify(resp.claude)));
      setOrigCodex(JSON.parse(JSON.stringify(resp.codex)));
    } catch (err) {
      console.error("Failed to load pricing:", err);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    if (open) {
      void loadPricing();
    }
  }, [open, loadPricing]);

  if (!open) return null;

  const hasChanges = () => {
    return (
      JSON.stringify(claudeEntries) !== JSON.stringify(origClaude) ||
      JSON.stringify(codexEntries) !== JSON.stringify(origCodex)
    );
  };

  const handleSave = async () => {
    setSaving(true);
    try {
      const claude: Record<string, { input: number; output: number; cache_read: number; cache_create: number }> = {};
      const codex: Record<string, { input: number; cached_input: number; output: number }> = {};

      for (const e of claudeEntries) {
        const orig = origClaude.find((o) => o.key === e.key);
        const changed = !orig ||
          e.input !== orig.input ||
          e.output !== orig.output ||
          e.cache_read !== orig.cache_read ||
          e.cache_create !== orig.cache_create;
        // Include if user changed values in this session, or if it was already custom
        // and user didn't revert it to exactly match what was loaded
        if (changed || e.is_custom) {
          // Check if all values are zero for a non-default model — skip if so
          // (user hasn't actually configured it)
          const allZero = e.input === 0 && e.output === 0 && e.cache_read === 0 && e.cache_create === 0;
          if (allZero && !e.is_custom && !changed) continue;
          claude[e.key] = {
            input: e.input,
            output: e.output,
            cache_read: e.cache_read,
            cache_create: e.cache_create,
          };
        }
      }

      for (const e of codexEntries) {
        const orig = origCodex.find((o) => o.key === e.key);
        const changed = !orig ||
          e.input !== orig.input ||
          e.cached_input !== orig.cached_input ||
          e.output !== orig.output;
        if (changed || e.is_custom) {
          const allZero = e.input === 0 && e.cached_input === 0 && e.output === 0;
          if (allZero && !e.is_custom && !changed) continue;
          codex[e.key] = {
            input: e.input,
            cached_input: e.cached_input,
            output: e.output,
          };
        }
      }

      await invoke("set_custom_pricing", { claude, codex });
      onSave();
      onClose();
    } catch (err) {
      console.error("Failed to save pricing:", err);
    } finally {
      setSaving(false);
    }
  };

  const handleReset = async () => {
    try {
      await invoke("reset_pricing");
      await loadPricing();
      onSave();
    } catch (err) {
      console.error("Failed to reset pricing:", err);
    }
  };

  const updateClaudeField = (index: number, field: keyof ClaudePricingEntry, value: string) => {
    const num = parseFloat(value);
    if (isNaN(num) && value !== "" && value !== "-") return;
    setClaudeEntries((prev) => {
      const next = [...prev];
      next[index] = { ...next[index], [field]: value === "" ? 0 : num };
      return next;
    });
  };

  const updateCodexField = (index: number, field: keyof CodexPricingEntry, value: string) => {
    const num = parseFloat(value);
    if (isNaN(num) && value !== "" && value !== "-") return;
    setCodexEntries((prev) => {
      const next = [...prev];
      next[index] = { ...next[index], [field]: value === "" ? 0 : num };
      return next;
    });
  };

  const isClaudeFieldModified = (index: number, field: keyof ClaudePricingEntry) => {
    const entry = claudeEntries[index];
    if (!entry) return false;
    const orig = origClaude.find((o) => o.key === entry.key);
    if (!orig) return true;
    return entry[field] !== orig[field];
  };

  const isCodexFieldModified = (index: number, field: keyof CodexPricingEntry) => {
    const entry = codexEntries[index];
    if (!entry) return false;
    const orig = origCodex.find((o) => o.key === entry.key);
    if (!orig) return true;
    return entry[field] !== orig[field];
  };

  return (
    <div className="pricing-overlay" onClick={onClose}>
      <div className="pricing-modal" onClick={(e) => e.stopPropagation()}>
        <div className="pricing-header">
          <div className="pricing-title">
            <Settings size={20} />
            <h2>模型定价设置</h2>
          </div>
          <button className="pricing-close" onClick={onClose}>
            <X size={18} />
          </button>
        </div>

        <p className="pricing-subtitle">价格单位: USD / 1M tokens</p>

        <div className="pricing-tabs">
          <button
            className={`pricing-tab${tab === "claude" ? " active" : ""}`}
            onClick={() => setTab("claude")}
          >
            Claude
          </button>
          <button
            className={`pricing-tab${tab === "codex" ? " active" : ""}`}
            onClick={() => setTab("codex")}
          >
            Codex / OpenAI
          </button>
        </div>

        {loading ? (
          <div className="pricing-loading">加载中...</div>
        ) : (
          <div className="pricing-table-wrap">
            {tab === "claude" ? (
              <table className="pricing-table">
                <thead>
                  <tr>
                    <th>模型</th>
                    <th>Input</th>
                    <th>Output</th>
                    <th>Cache Read</th>
                    <th>Cache Create</th>
                  </tr>
                </thead>
                <tbody>
                  {claudeEntries.map((entry, i) => (
                    <tr key={entry.key} className={entry.is_custom ? "custom-row" : ""}>
                      <td className="model-name">{entry.label}</td>
                      <td>
                        <input
                          type="number"
                          step="0.01"
                          value={entry.input}
                          onChange={(e) => updateClaudeField(i, "input", e.target.value)}
                          className={isClaudeFieldModified(i, "input") ? "modified" : ""}
                        />
                      </td>
                      <td>
                        <input
                          type="number"
                          step="0.01"
                          value={entry.output}
                          onChange={(e) => updateClaudeField(i, "output", e.target.value)}
                          className={isClaudeFieldModified(i, "output") ? "modified" : ""}
                        />
                      </td>
                      <td>
                        <input
                          type="number"
                          step="0.001"
                          value={entry.cache_read}
                          onChange={(e) => updateClaudeField(i, "cache_read", e.target.value)}
                          className={isClaudeFieldModified(i, "cache_read") ? "modified" : ""}
                        />
                      </td>
                      <td>
                        <input
                          type="number"
                          step="0.01"
                          value={entry.cache_create}
                          onChange={(e) => updateClaudeField(i, "cache_create", e.target.value)}
                          className={isClaudeFieldModified(i, "cache_create") ? "modified" : ""}
                        />
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            ) : (
              <table className="pricing-table">
                <thead>
                  <tr>
                    <th>模型</th>
                    <th>Input</th>
                    <th>Cached Input</th>
                    <th>Output</th>
                  </tr>
                </thead>
                <tbody>
                  {codexEntries.map((entry, i) => (
                    <tr key={entry.key} className={entry.is_custom ? "custom-row" : ""}>
                      <td className="model-name">{entry.label}</td>
                      <td>
                        <input
                          type="number"
                          step="0.01"
                          value={entry.input}
                          onChange={(e) => updateCodexField(i, "input", e.target.value)}
                          className={isCodexFieldModified(i, "input") ? "modified" : ""}
                        />
                      </td>
                      <td>
                        <input
                          type="number"
                          step="0.001"
                          value={entry.cached_input}
                          onChange={(e) => updateCodexField(i, "cached_input", e.target.value)}
                          className={isCodexFieldModified(i, "cached_input") ? "modified" : ""}
                        />
                      </td>
                      <td>
                        <input
                          type="number"
                          step="0.01"
                          value={entry.output}
                          onChange={(e) => updateCodexField(i, "output", e.target.value)}
                          className={isCodexFieldModified(i, "output") ? "modified" : ""}
                        />
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            )}
          </div>
        )}

        <div className="pricing-actions">
          <button className="pricing-btn pricing-btn-reset" onClick={() => void handleReset()}>
            <RotateCcw size={14} />
            恢复默认
          </button>
          <div className="pricing-actions-right">
            <button className="pricing-btn pricing-btn-cancel" onClick={onClose}>
              取消
            </button>
            <button
              className="pricing-btn pricing-btn-save"
              onClick={() => void handleSave()}
              disabled={saving || !hasChanges()}
            >
              <Save size={14} />
              {saving ? "保存中..." : "保存"}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}

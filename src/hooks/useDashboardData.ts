import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { DashboardData } from "../types/dashboard";

const FALLBACK_REFRESH_MS = 30_000;
const REFRESH_THROTTLE_MS = 1_500;

interface DashboardState {
  data: DashboardData | null;
  loading: boolean;
  error: string | null;
  lastUpdated: Date | null;
  refreshing: boolean;
  refresh: () => Promise<void>;
}

interface DashboardStateValue {
  data: DashboardData | null;
  loading: boolean;
  error: string | null;
  lastUpdated: Date | null;
  refreshing: boolean;
}

export function useDashboardData(): DashboardState {
  const [state, setState] = useState<DashboardStateValue>({
    data: null,
    loading: true,
    error: null,
    lastUpdated: null,
    refreshing: false,
  });
  const disposedRef = useRef(false);
  const refreshInFlightRef = useRef(false);
  const lastAppliedAtRef = useRef(0);

  const applyData = useCallback((data: DashboardData, appliedAt = Date.now()) => {
    if (disposedRef.current) {
      return;
    }

    lastAppliedAtRef.current = Math.max(lastAppliedAtRef.current, appliedAt);
    setState({
      data,
      loading: false,
      error: null,
      lastUpdated: new Date(),
      refreshing: false,
    });
  }, []);

  const refreshData = useCallback(
    async (background = false, minIntervalMs = 0) => {
      if (disposedRef.current || refreshInFlightRef.current) {
        return;
      }

      const startedAt = Date.now();
      if (minIntervalMs > 0 && startedAt - lastAppliedAtRef.current < minIntervalMs) {
        return;
      }

      refreshInFlightRef.current = true;
      setState((prev) => ({
        ...prev,
        loading: prev.data ? false : true,
        error: prev.data ? prev.error : null,
        refreshing: true,
      }));

      try {
        const data = await invoke<DashboardData>("get_dashboard_data");
        if (disposedRef.current || startedAt < lastAppliedAtRef.current) {
          return;
        }

        applyData(data, startedAt);
      } catch (err) {
        if (disposedRef.current) {
          return;
        }

        setState((prev) => {
          if (prev.data) {
            console.error(
              background ? "Background dashboard refresh failed:" : "Dashboard refresh failed:",
              err,
            );
            return { ...prev, loading: false, refreshing: false };
          }

          return {
            data: null,
            loading: false,
            error: String(err),
            lastUpdated: null,
            refreshing: false,
          };
        });
      } finally {
        refreshInFlightRef.current = false;
      }
    },
    [applyData],
  );

  const refresh = useCallback(() => refreshData(false), [refreshData]);

  useEffect(() => {
    disposedRef.current = false;

    const unlisten = listen<DashboardData>("dashboard-updated", (event) => {
      applyData(event.payload);
    });

    const triggerBackgroundRefresh = () => {
      void refreshData(true, REFRESH_THROTTLE_MS);
    };

    const intervalId = window.setInterval(() => {
      if (document.visibilityState === "visible") {
        void refreshData(true);
      }
    }, FALLBACK_REFRESH_MS);

    const handleVisibilityChange = () => {
      if (document.visibilityState === "visible") {
        triggerBackgroundRefresh();
      }
    };

    window.addEventListener("focus", triggerBackgroundRefresh);
    document.addEventListener("visibilitychange", handleVisibilityChange);
    void refreshData();

    return () => {
      disposedRef.current = true;
      window.clearInterval(intervalId);
      window.removeEventListener("focus", triggerBackgroundRefresh);
      document.removeEventListener("visibilitychange", handleVisibilityChange);
      unlisten.then((fn) => fn());
    };
  }, [applyData, refreshData]);

  return { ...state, refresh };
}

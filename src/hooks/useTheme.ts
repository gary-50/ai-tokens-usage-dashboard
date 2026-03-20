import { useCallback, useLayoutEffect, useState } from "react";

function applyTheme(isDark: boolean) {
  if (isDark) {
    document.documentElement.removeAttribute("data-theme");
    localStorage.setItem("dashboard-theme", "dark");
  } else {
    document.documentElement.setAttribute("data-theme", "light");
    localStorage.setItem("dashboard-theme", "light");
  }
}

export function useTheme() {
  const [isDark, setIsDark] = useState(() => {
    const saved = localStorage.getItem("dashboard-theme");
    return saved !== "light";
  });

  useLayoutEffect(() => {
    applyTheme(isDark);
  }, [isDark]);

  const toggleTheme = useCallback(() => {
    setIsDark((current) => !current);
  }, []);

  return { isDark, toggleTheme, setIsDark };
}

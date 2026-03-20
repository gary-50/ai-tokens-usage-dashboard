import type { PointerEvent, RefObject } from "react";
import { useCallback, useEffect, useMemo, useRef } from "react";

interface PointerGlowOptions {
  spotlightRef?: RefObject<HTMLElement | null>;
  transformRef?: RefObject<HTMLElement | null>;
  perspective?: number;
  maxTilt?: number;
}

function supportsPointerEffects(): boolean {
  if (typeof window === "undefined") return false;
  return (
    window.matchMedia("(hover: hover)").matches &&
    !window.matchMedia("(pointer: coarse)").matches &&
    !window.matchMedia("(prefers-reduced-motion: reduce)").matches
  );
}

export function usePointerGlow<T extends HTMLElement>(
  targetRef: RefObject<T | null>,
  {
    spotlightRef = targetRef as unknown as RefObject<HTMLElement | null>,
    transformRef,
    perspective = 900,
    maxTilt = 6,
  }: PointerGlowOptions = {},
) {
  const rectRef = useRef<DOMRect | null>(null);
  const frameRef = useRef(0);
  const pointRef = useRef<{ clientX: number; clientY: number } | null>(null);
  const isEnabled = useMemo(supportsPointerEffects, []);

  const cancelPendingFrame = useCallback(() => {
    if (frameRef.current) {
      cancelAnimationFrame(frameRef.current);
      frameRef.current = 0;
    }
  }, []);

  const reset = useCallback(() => {
    cancelPendingFrame();
    const spotlightEl = spotlightRef.current;
    spotlightEl?.style.setProperty("--mx", "50%");
    spotlightEl?.style.setProperty("--my", "50%");
    if (transformRef?.current) {
      transformRef.current.style.transform = "";
    }
  }, [cancelPendingFrame, spotlightRef, transformRef]);

  const applyPointerEffect = useCallback(() => {
    frameRef.current = 0;
    const rect = rectRef.current;
    const point = pointRef.current;
    const targetEl = targetRef.current;
    if (!rect || !point || !targetEl) return;

    const normalizedX = (point.clientX - rect.left) / rect.width;
    const normalizedY = (point.clientY - rect.top) / rect.height;
    const clampedX = Math.min(Math.max(normalizedX, 0), 1);
    const clampedY = Math.min(Math.max(normalizedY, 0), 1);

    spotlightRef.current?.style.setProperty("--mx", `${clampedX * 100}%`);
    spotlightRef.current?.style.setProperty("--my", `${clampedY * 100}%`);

    if (transformRef?.current) {
      transformRef.current.style.transform =
        `perspective(${perspective}px) rotateX(${(0.5 - clampedY) * maxTilt}deg) rotateY(${(clampedX - 0.5) * maxTilt}deg)`;
    }
  }, [maxTilt, perspective, spotlightRef, targetRef, transformRef]);

  const schedulePointerEffect = useCallback(
    (clientX: number, clientY: number) => {
      if (!isEnabled) return;
      pointRef.current = { clientX, clientY };
      if (!frameRef.current) {
        frameRef.current = requestAnimationFrame(applyPointerEffect);
      }
    },
    [applyPointerEffect, isEnabled],
  );

  const onPointerEnter = useCallback(() => {
    if (!isEnabled || !targetRef.current) return;
    rectRef.current = targetRef.current.getBoundingClientRect();
  }, [isEnabled, targetRef]);

  const onPointerMove = useCallback(
    (event: PointerEvent<T>) => {
      if (!isEnabled) return;
      if (!rectRef.current && targetRef.current) {
        rectRef.current = targetRef.current.getBoundingClientRect();
      }
      schedulePointerEffect(event.clientX, event.clientY);
    },
    [isEnabled, schedulePointerEffect, targetRef],
  );

  const onPointerLeave = useCallback(() => {
    rectRef.current = null;
    pointRef.current = null;
    reset();
  }, [reset]);

  useEffect(() => reset, [reset]);

  return {
    isEnabled,
    onPointerEnter,
    onPointerMove,
    onPointerLeave,
    reset,
  };
}

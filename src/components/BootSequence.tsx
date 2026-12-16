import { useEffect, useRef, useState } from "react";
import { windowStartDragging } from "@/services/tauriBridge";

type BootStage = "logo1" | "gap" | "logo2" | "loading" | "exiting";

interface BootSequenceProps {
  /** Real initialization progress (0..100) driven by workspace/settings/CMS/auth tasks */
  realProgress: number;
  /** True once all actual startup tasks (workspace, settings, JWT auth check) have finished */
  bootTasksDone: boolean;
  /** Called after Stage 4 fade-out completes so parent can unmount BootSequence */
  onFinished: () => void;
}

function getLoadingStatusText(pct: number): string {
  if (pct <= 25) return "Đang khởi tạo hệ thống DFive Launcher...";
  if (pct <= 55) return "Đang kiểm tra phiên bản & tài nguyên...";
  if (pct <= 85) return "Đang kết nối máy chủ Dual Fate Roleplay...";
  return "Hoàn tất! Đang vào launcher...";
}

export function BootSequence({
  realProgress,
  bootTasksDone,
  onFinished,
}: BootSequenceProps) {
  const [stage, setStage] = useState<BootStage>("logo1");
  const [displayPct, setDisplayPct] = useState(0);

  const realProgressRef = useRef(realProgress);
  const bootTasksDoneRef = useRef(bootTasksDone);
  const onFinishedRef = useRef(onFinished);

  realProgressRef.current = realProgress;
  bootTasksDoneRef.current = bootTasksDone;
  onFinishedRef.current = onFinished;

  // Preload all 3 splash/loading assets immediately on mount so transitions never flash
  useEffect(() => {
    const urls = [
      "/splash/splash-dual-fate-dfive.png",
      "/splash/splash-ats-studio.png",
      "/splash/loading-bg.jpg",
    ];
    urls.forEach((src) => {
      const img = new Image();
      img.src = src;
    });
  }, []);

  // Stage 1 (2.6s) -> Gap (0.2s) -> Stage 2 (2.5s) -> Stage 3 (loading)
  useEffect(() => {
    const tGap = window.setTimeout(() => setStage("gap"), 2600);
    const tLogo2 = window.setTimeout(() => setStage("logo2"), 2800);
    const tLoading = window.setTimeout(() => setStage("loading"), 5300);

    return () => {
      window.clearTimeout(tGap);
      window.clearTimeout(tLogo2);
      window.clearTimeout(tLoading);
    };
  }, []);

  // Stage 3 -> Stage 4 smooth 60fps progress ramp bound to real startup tasks
  useEffect(() => {
    if (stage !== "loading") return;

    let rafId = 0;
    let exitHoldTimer = 0;
    let unmountTimer = 0;
    let completed = false;

    const minLoadingDurationMs = 2200;
    const startedAt = performance.now();
    let current = 0;

    const tick = (now: number) => {
      const elapsed = now - startedAt;
      const timeBasedTarget = Math.min(96, (elapsed / minLoadingDurationMs) * 100);
      const realCap = bootTasksDoneRef.current
        ? 100
        : Math.max(25, Math.min(92, realProgressRef.current));

      const target =
        bootTasksDoneRef.current && elapsed >= minLoadingDurationMs
          ? 100
          : Math.min(timeBasedTarget, realCap);

      // Smooth exponential interpolation for silky 60fps bar movement
      current += (target - current) * 0.14;
      if (target === 100 && 100 - current < 0.35) {
        current = 100;
      }

      const rounded = Math.min(100, Math.max(0, Math.round(current)));
      setDisplayPct(rounded);

      if (current >= 100 && !completed) {
        completed = true;
        // Stage 4: hold 0.3s at 100%, then fade-out + zoom (0.45s), then unmount
        exitHoldTimer = window.setTimeout(() => {
          setStage("exiting");
          unmountTimer = window.setTimeout(() => {
            onFinishedRef.current();
          }, 460);
        }, 300);
        return;
      }

      rafId = window.requestAnimationFrame(tick);
    };

    rafId = window.requestAnimationFrame(tick);

    return () => {
      window.cancelAnimationFrame(rafId);
      window.clearTimeout(exitHoldTimer);
      window.clearTimeout(unmountTimer);
    };
  }, [stage]);

  const showLoadingLayer = stage === "loading" || stage === "exiting";

  return (
    <div
      className={`boot-seq-root ${stage === "exiting" ? "is-exiting" : ""}`}
      role="status"
      aria-live="polite"
    >
      {/* Frameless window drag bar */}
      <div
        className="boot-seq-drag-bar"
        onMouseDown={() => void windowStartDragging()}
      />

      {/* Stage 1: Dual Fate ROLEPLAY x DFive on pure black */}
      {stage === "logo1" && (
        <div className="boot-seq-logo-stage">
          <img
            src="/splash/splash-dual-fate-dfive.png"
            alt="Dual Fate Roleplay x DFive"
            className="boot-seq-logo1"
            draggable={false}
          />
        </div>
      )}

      {/* Stage 2: ATS STUDIO silver logo on pure black */}
      {stage === "logo2" && (
        <div className="boot-seq-logo-stage">
          <img
            src="/splash/splash-ats-studio.png"
            alt="ATS Studio"
            className="boot-seq-logo2"
            draggable={false}
          />
        </div>
      )}

      {/* Stage 3 & 4: Full-bleed Sunset Roleplay Loading Screen */}
      {showLoadingLayer && (
        <div className="boot-seq-loading-layer">
          <img
            src="/splash/loading-bg.jpg"
            alt=""
            className="boot-seq-loading-bg"
            draggable={false}
          />
          <div className="boot-seq-bottom-scrim" aria-hidden="true" />

          <div className="boot-seq-hud">
            <div className="boot-seq-status-row">
              <span className="boot-seq-status-text">
                {getLoadingStatusText(displayPct)}
              </span>
              <span className="boot-seq-pct">{displayPct}%</span>
            </div>

            <div className="boot-seq-track">
              <div
                className="boot-seq-fill"
                style={{ width: `${displayPct}%` }}
              />
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

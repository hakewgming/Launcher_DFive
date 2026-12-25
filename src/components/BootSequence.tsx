import { useCallback, useEffect, useRef, useState } from "react";
import { windowStartDragging } from "@/services/tauriBridge";

type BootStage = "video1" | "video2" | "loading" | "exiting";

interface BootSequenceProps {
  /** Real initialization progress (0..100) driven by workspace/settings/CMS/auth tasks */
  realProgress: number;
  /** True once all actual startup tasks (workspace, settings, JWT auth check) have finished */
  bootTasksDone: boolean;
  /** Skip intro videos immediately when enabled in Settings */
  skipIntro?: boolean;
  /** Called after Stage 4 fade-out completes so parent can unmount BootSequence */
  onFinished: () => void;
}

function getLoadingStatusText(pct: number): string {
  if (pct <= 25) return "Đang khởi tạo hệ thống DFive Launcher...";
  if (pct <= 55) return "Đang kiểm tra phiên bản & tài nguyên...";
  if (pct <= 85) return "Đang kết nối máy chủ Dual Fate Roleplay...";
  return "Hoàn tất! Đang vào launcher...";
}

/** Plays a video cleanly from frame 0; falls back to muted playback if WebView blocks unmuted autoplay */
async function safePlayVideo(video: HTMLVideoElement): Promise<void> {
  try {
    video.currentTime = 0;
  } catch {
    // ignore seek error before metadata
  }
  try {
    video.volume = 0.22;
    video.muted = false;
    await video.play();
  } catch {
    try {
      video.muted = true;
      await video.play();
    } catch {
      // handled by safety fallback timer
    }
  }
}

export function BootSequence({
  realProgress,
  bootTasksDone,
  skipIntro = false,
  onFinished,
}: BootSequenceProps) {
  const [stage, setStage] = useState<BootStage>(skipIntro ? "loading" : "video1");
  const [video1Ready, setVideo1Ready] = useState(false);
  const [displayPct, setDisplayPct] = useState(0);

  const video1Ref = useRef<HTMLVideoElement | null>(null);
  const video2Ref = useRef<HTMLVideoElement | null>(null);
  const video1StartedRef = useRef(false);
  const video2StartedRef = useRef(false);

  const realProgressRef = useRef(realProgress);
  const bootTasksDoneRef = useRef(bootTasksDone);
  const onFinishedRef = useRef(onFinished);

  realProgressRef.current = realProgress;
  bootTasksDoneRef.current = bootTasksDone;
  onFinishedRef.current = onFinished;

  // Preload loading background image immediately so Stage 3 crossfade is instant
  useEffect(() => {
    const img = new Image();
    img.src = "/splash/loading-bg.jpg";
  }, []);

  const skipAllIntro = useCallback(() => {
    try {
      video1Ref.current?.pause();
      video2Ref.current?.pause();
    } catch {
      // ignore pause errors
    }
    setStage((prev) => (prev === "video1" || prev === "video2" ? "loading" : prev));
  }, []);

  // Automatically jump past intro if settings load with skipIntro enabled
  useEffect(() => {
    if (skipIntro) {
      skipAllIntro();
    }
  }, [skipIntro, skipAllIntro]);

  // Allow Esc / Space to skip intro videos cleanly
  useEffect(() => {
    if (stage !== "video1" && stage !== "video2") return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape" || e.key === " " || e.key === "Enter") {
        e.preventDefault();
        skipAllIntro();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [stage, skipAllIntro]);

  const advanceToVideo2 = useCallback(() => {
    setStage((prev) => (prev === "video1" ? "video2" : prev));
  }, []);

  const advanceToLoading = useCallback(() => {
    setStage((prev) => (prev === "video2" ? "loading" : prev));
  }, []);

  // Stage 1: Start Video 1 smoothly as soon as buffered (no frame drops / no delay)
  useEffect(() => {
    if (stage !== "video1") return;
    const v1 = video1Ref.current;
    if (!v1) return;

    const startV1 = () => {
      if (video1StartedRef.current) return;
      video1StartedRef.current = true;
      setVideo1Ready(true);
      void safePlayVideo(v1);
    };

    if (v1.readyState >= 3) {
      startV1();
    } else {
      v1.addEventListener("canplaythrough", startV1, { once: true });
      v1.addEventListener("canplay", startV1, { once: true });
    }

    // Max 450ms buffer wait so startup is instant, plus 6.5s safety fallback (full video is 4.14s)
    const bufferFallback = window.setTimeout(startV1, 450);
    const endFallback = window.setTimeout(advanceToVideo2, 6500);

    return () => {
      v1.removeEventListener("canplaythrough", startV1);
      v1.removeEventListener("canplay", startV1);
      window.clearTimeout(bufferFallback);
      window.clearTimeout(endFallback);
    };
  }, [stage, advanceToVideo2]);

  // Stage 2: Start pre-buffered Video 2 immediately with 0ms decode delay
  useEffect(() => {
    if (stage !== "video2") return;
    const v2 = video2Ref.current;
    if (!v2) return;

    const startV2 = () => {
      if (video2StartedRef.current) return;
      video2StartedRef.current = true;
      void safePlayVideo(v2);
    };

    if (v2.readyState >= 2) {
      startV2();
    } else {
      v2.addEventListener("canplay", startV2, { once: true });
    }

    // Safety fallback 6.0s (full video is 3.88s — never cuts early!)
    const endFallback = window.setTimeout(advanceToLoading, 6000);

    return () => {
      v2.removeEventListener("canplay", startV2);
      window.clearTimeout(endFallback);
    };
  }, [stage, advanceToLoading]);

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

      current += (target - current) * 0.14;
      if (target === 100 && 100 - current < 0.35) {
        current = 100;
      }

      const rounded = Math.min(100, Math.max(0, Math.round(current)));
      setDisplayPct(rounded);

      if (current >= 100 && !completed) {
        completed = true;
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

  const showVideoStage = stage === "video1" || stage === "video2";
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

      {/* Stage 1 & 2: Preloaded full-length intro videos on pure black (0 controls, 0 lag) */}
      {showVideoStage && (
        <div className="boot-seq-video-stage" aria-hidden="true">
          <video
            ref={video1Ref}
            src="/splash/splash-1.mp4"
            className={`boot-seq-video ${stage === "video1" && video1Ready ? "is-active" : ""}`}
            playsInline
            preload="auto"
            controls={false}
            disablePictureInPicture
            disableRemotePlayback
            tabIndex={-1}
            onEnded={advanceToVideo2}
            onError={advanceToVideo2}
          />
          <video
            ref={video2Ref}
            src="/splash/splash-2.mp4"
            className={`boot-seq-video ${stage === "video2" ? "is-active" : ""}`}
            playsInline
            preload="auto"
            controls={false}
            disablePictureInPicture
            disableRemotePlayback
            tabIndex={-1}
            onEnded={advanceToLoading}
            onError={advanceToLoading}
          />
          <button
            type="button"
            className="boot-seq-skip-btn"
            onClick={skipAllIntro}
            title="Bỏ qua video giới thiệu (Esc)"
          >
            Bỏ qua Intro (Esc)
          </button>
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

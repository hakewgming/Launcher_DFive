/**
 * Bulletproof Audio Engine for Tauri v2 (Windows WebView2).
 *
 * Why this exists:
 * - Standard `new Audio("/audio/...")` fails silently on Windows WebView2 over Tauri's
 *   custom protocol (`http://tauri.localhost`) due to HTTP Range-request issues.
 * - Fetching via `fetch()` into in-memory `Blob` URL (for looping BGM) and
 *   `AudioContext.decodeAudioData()` (for zero-latency Play SFX) completely bypasses
 *   custom-protocol streaming bugs and works 100% reliably on every Windows machine.
 */

class LauncherAudioEngine {
  private audioCtx: AudioContext | null = null;
  private sfxBuffer: AudioBuffer | null = null;
  private sfxBlobUrl: string | null = null;
  private sfxLoading: Promise<void> | null = null;

  private bgmEl: HTMLAudioElement | null = null;
  private bgmBlobUrl: string | null = null;

  private ensureContext(): AudioContext | null {
    if (typeof window === "undefined") return null;
    if (!this.audioCtx) {
      const Ctx =
        window.AudioContext ||
        (window as unknown as { webkitAudioContext?: typeof AudioContext })
          .webkitAudioContext;
      if (Ctx) {
        this.audioCtx = new Ctx();
      }
    }
    if (this.audioCtx && this.audioCtx.state === "suspended") {
      void this.audioCtx.resume().catch(() => {});
    }
    return this.audioCtx;
  }

  public preloadAll(): void {
    void this.ensureSfxLoaded();
  }

  private async ensureSfxLoaded(): Promise<void> {
    if (this.sfxBuffer || this.sfxBlobUrl) return;
    if (this.sfxLoading) return this.sfxLoading;

    this.sfxLoading = (async () => {
      try {
        const res = await fetch("/audio/play-sfx.wav");
        if (!res.ok) return;
        const arrBuf = await res.arrayBuffer();

        // Keep Blob URL fallback ready
        const blob = new Blob([arrBuf], { type: "audio/wav" });
        this.sfxBlobUrl = URL.createObjectURL(blob);

        // Decode into Web Audio API buffer for 0ms latency playback
        const ctx = this.ensureContext();
        if (ctx) {
          try {
            this.sfxBuffer = await ctx.decodeAudioData(arrBuf.slice(0));
          } catch {
            // Blob fallback will handle playback
          }
        }
      } catch {
        // Ignore fetch errors in non-standard environments
      }
    })();

    return this.sfxLoading;
  }

  public setBgmAllowed(_allowed: boolean): void {
    // Launcher background music is permanently disabled
    if (this.bgmEl) {
      this.bgmEl.pause();
      this.bgmEl.currentTime = 0;
    }
  }

  public applyBgmState(_volumePct: number, _muted: boolean): void {
    // Launcher background music is permanently disabled
    if (this.bgmEl) {
      this.bgmEl.pause();
    }
  }

  /** Called on any user click/keydown to unlock Web Audio for click SFX */
  public unlockOnUserGesture(): void {
    const ctx = this.ensureContext();
    if (ctx && ctx.state === "suspended") {
      void ctx.resume().catch(() => {});
    }
  }

  public playClickSfx(): void {
    void (async () => {
      await this.ensureSfxLoaded();

      // Primary path: Web Audio API (0ms latency, immune to Range/stream issues)
      const ctx = this.ensureContext();
      if (ctx && this.sfxBuffer) {
        try {
          if (ctx.state === "suspended") {
            await ctx.resume();
          }
          const src = ctx.createBufferSource();
          src.buffer = this.sfxBuffer;
          const gain = ctx.createGain();
          gain.gain.value = 0.85;
          src.connect(gain);
          gain.connect(ctx.destination);
          src.start(0);
          return;
        } catch {
          // Fall through to Blob Audio fallback
        }
      }

      // Fallback path: in-memory Blob URL
      const srcUrl = this.sfxBlobUrl || "/audio/play-sfx.wav";
      try {
        const audio = new Audio(srcUrl);
        audio.volume = 0.85;
        await audio.play();
      } catch {
        // Ignore audio errors
      }
    })();
  }

  public dispose(): void {
    if (this.bgmEl) {
      this.bgmEl.pause();
      this.bgmEl.src = "";
      this.bgmEl = null;
    }
    if (this.bgmBlobUrl) {
      URL.revokeObjectURL(this.bgmBlobUrl);
      this.bgmBlobUrl = null;
    }
    if (this.sfxBlobUrl) {
      URL.revokeObjectURL(this.sfxBlobUrl);
      this.sfxBlobUrl = null;
    }
    if (this.audioCtx) {
      void this.audioCtx.close().catch(() => {});
      this.audioCtx = null;
    }
  }
}

export const launcherAudio = new LauncherAudioEngine();

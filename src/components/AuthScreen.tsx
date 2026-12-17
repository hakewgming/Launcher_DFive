import { useState, type FormEvent } from "react";
import {
  Activity,
  Download,
  Eye,
  EyeOff,
  Loader2,
  Lock,
  LogIn,
  Mail,
  Minus,
  ShieldCheck,
  User,
  UserPlus,
  X,
} from "lucide-react";
import {
  authLogin,
  authRegister,
  checkAuthServerHealth,
  type AuthHealthResult,
  type AuthUserInfo,
} from "@/services/launcherAuthClient";
import {
  windowClose,
  windowMinimize,
  windowStartDragging,
} from "@/services/tauriBridge";
import type { Language, UpdateProgress } from "@/types/launcher";

interface AuthScreenProps {
  language: Language;
  adminBaseUrl: string;
  brandName: string;
  iconLogoUrl: string;
  wordmarkLogoUrl: string;
  backgroundUrl: string;
  pendingUpdate?: {
    latestSha: string;
    downloadUrl: string;
    apiAssetUrl: string;
  } | null;
  updateProgress?: UpdateProgress;
  onApplyUpdate?: () => void | Promise<void>;
  onAuthenticated: (token: string, user: AuthUserInfo) => void;
}

export function AuthScreen({
  language,
  adminBaseUrl,
  brandName,
  iconLogoUrl,
  wordmarkLogoUrl,
  backgroundUrl,
  pendingUpdate,
  updateProgress,
  onApplyUpdate,
  onAuthenticated,
}: AuthScreenProps) {
  const [mode, setMode] = useState<"login" | "register">("login");
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [confirmPassword, setConfirmPassword] = useState("");
  const [email, setEmail] = useState("");
  const [showPassword, setShowPassword] = useState(false);
  const [showConfirmPassword, setShowConfirmPassword] = useState(false);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [diagLoading, setDiagLoading] = useState(false);
  const [diagResult, setDiagResult] = useState<AuthHealthResult | null>(null);

  const isVi = language === "vi";
  const isRegister = mode === "register";

  const handleRunDiagnostics = async () => {
    setDiagLoading(true);
    try {
      const res = await checkAuthServerHealth(adminBaseUrl);
      setDiagResult(res);
    } finally {
      setDiagLoading(false);
    }
  };

  const handleSwitchMode = (nextMode: "login" | "register") => {
    setMode(nextMode);
    setError(null);
  };

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    setError(null);

    if (!username.trim() || !password) {
      setError(
        isVi
          ? "Vui lòng nhập đầy đủ tên tài khoản và mật khẩu."
          : "Please enter both username and password."
      );
      return;
    }

    if (isRegister) {
      if (password.length < 6) {
        setError(
          isVi
            ? "Mật khẩu phải có ít nhất 6 ký tự."
            : "Password must be at least 6 characters."
        );
        return;
      }
      if (password !== confirmPassword) {
        setError(
          isVi
            ? "Mật khẩu xác nhận không khớp."
            : "Confirm password does not match."
        );
        return;
      }
    }

    setLoading(true);
    try {
      const res =
        mode === "login"
          ? await authLogin(adminBaseUrl, username, password)
          : await authRegister(adminBaseUrl, username, password, email);

      if (!res.ok || !res.token || !res.user) {
        setError(
          res.message ||
            (isVi
              ? "Xác thực thất bại. Vui lòng thử lại."
              : "Authentication failed. Please try again.")
        );
        return;
      }
      onAuthenticated(res.token, res.user);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setLoading(false);
    }
  };

  const subtitleText = isRegister
    ? isVi
      ? "Tạo tài khoản DFive mới để bắt đầu hành trình nhập vai."
      : "Create a new DFive account to start your roleplay journey."
    : isVi
      ? "Đăng nhập tài khoản DFive để kết nối vào máy chủ."
      : "Sign in with your DFive account to connect to the server.";

  return (
    <main className="launcher-shell auth-aaa-shell">
      {/* Crisp cinematic looping video background */}
      <div className="hero-backdrop" aria-hidden="true">
        <video
          className="hero-backdrop-video auth-aaa-bg-img"
          src="/video/launcher-bg.mp4"
          poster={backgroundUrl}
          autoPlay
          loop
          muted
          playsInline
          preload="auto"
          controls={false}
          disablePictureInPicture
          disableRemotePlayback
          tabIndex={-1}
        />
      </div>
      {/* Left-to-right cinematic gradient overlay revealing the right side artwork */}
      <div className="auth-aaa-scrim" aria-hidden="true" />

      {/* Top frameless window drag region */}
      <div
        className="window-drag-region"
        onMouseDown={() => void windowStartDragging()}
      />

      {/* Top-right window controls */}
      <div
        className="top-bar"
        style={{ justifyContent: "flex-end", pointerEvents: "auto" }}
      >
        <div className="top-pill-group glass-pill">
          <button
            type="button"
            className="icon-circle-btn"
            onClick={() => void windowMinimize()}
            aria-label="Minimize"
          >
            <Minus size={16} />
          </button>
          <button
            type="button"
            className="icon-circle-btn danger"
            onClick={() => void windowClose()}
            aria-label="Close"
          >
            <X size={16} />
          </button>
        </div>
      </div>

      {/* Left Floating AAA Glass Panel */}
      <section className="auth-aaa-panel" aria-label="DFive Authentication">
        <header className="auth-aaa-header">
          {wordmarkLogoUrl ? (
            <img
              src={wordmarkLogoUrl}
              alt={brandName}
              className="auth-aaa-wordmark"
            />
          ) : (
            <img
              src={iconLogoUrl}
              alt={brandName}
              className="auth-aaa-icon"
            />
          )}
          <p className="auth-aaa-subtitle">{subtitleText}</p>
        </header>

        {(pendingUpdate || (updateProgress && updateProgress.stage !== "idle")) && (
          <div
            role="status"
            style={{
              display: "flex",
              flexDirection: "column",
              gap: "8px",
              padding: "10px 12px",
              borderRadius: "12px",
              background:
                "linear-gradient(135deg, rgba(249,115,22,0.18), rgba(234,88,12,0.10))",
              border: "1px solid rgba(251,146,60,0.45)",
              backdropFilter: "blur(8px)",
            }}
          >
            <div
              style={{
                display: "flex",
                alignItems: "center",
                justifyContent: "space-between",
                gap: "10px",
              }}
            >
              <div style={{ fontSize: "12px", lineHeight: 1.4, color: "#ffedd5" }}>
                <strong style={{ color: "#ffffff", display: "block" }}>
                  {isVi
                    ? `Đã có bản cập nhật mới${pendingUpdate ? ` (#${pendingUpdate.latestSha})` : ""}!`
                    : `New Launcher Update Available${pendingUpdate ? ` (#${pendingUpdate.latestSha})` : ""}!`}
                </strong>
                <span>
                  {updateProgress && updateProgress.stage !== "idle"
                    ? updateProgress.message ||
                      (isVi ? "Đang tải bản cập nhật..." : "Downloading update...")
                    : isVi
                      ? "Cập nhật nhanh để sửa lỗi kết nối & đồng bộ mới nhất."
                      : "Update now for the latest fixes and server sync."}
                </span>
              </div>
              {pendingUpdate && onApplyUpdate && (
                <button
                  type="button"
                  disabled={Boolean(updateProgress && updateProgress.stage !== "idle")}
                  onClick={() => void onApplyUpdate()}
                  style={{
                    flexShrink: 0,
                    display: "inline-flex",
                    alignItems: "center",
                    gap: "6px",
                    padding: "7px 12px",
                    borderRadius: "9px",
                    border: "none",
                    background: "#ffffff",
                    color: "#090d16",
                    fontSize: "12px",
                    fontWeight: 700,
                    cursor:
                      updateProgress && updateProgress.stage !== "idle"
                        ? "wait"
                        : "pointer",
                    boxShadow: "0 4px 14px rgba(255,255,255,0.22)",
                  }}
                >
                  {updateProgress && updateProgress.stage !== "idle" ? (
                    <Loader2 size={14} className="spin" />
                  ) : (
                    <Download size={14} />
                  )}
                  <span>
                    {updateProgress && updateProgress.stage !== "idle"
                      ? `${Math.round(updateProgress.progress)}%`
                      : isVi
                        ? "Cập nhật ngay"
                        : "Update Now"}
                  </span>
                </button>
              )}
            </div>
            {updateProgress && updateProgress.stage !== "idle" && (
              <div
                style={{
                  width: "100%",
                  height: "4px",
                  borderRadius: "999px",
                  background: "rgba(255,255,255,0.14)",
                  overflow: "hidden",
                }}
              >
                <div
                  style={{
                    width: `${Math.min(100, Math.max(4, updateProgress.progress))}%`,
                    height: "100%",
                    background: "linear-gradient(90deg, #fb923c, #ffffff)",
                    transition: "width 0.25s ease",
                  }}
                />
              </div>
            )}
          </div>
        )}

        {/* Modern Pill Segmented Switcher */}
        <div className="auth-aaa-tabs" role="tablist">
          <div
            className={`auth-aaa-tab-indicator ${isRegister ? "right" : "left"}`}
            aria-hidden="true"
          />
          <button
            type="button"
            role="tab"
            aria-selected={!isRegister}
            className={`auth-aaa-tab-btn ${!isRegister ? "active" : ""}`}
            onClick={() => handleSwitchMode("login")}
          >
            {isVi ? "Đăng nhập" : "Sign In"}
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={isRegister}
            className={`auth-aaa-tab-btn ${isRegister ? "active" : ""}`}
            onClick={() => handleSwitchMode("register")}
          >
            {isVi ? "Tạo tài khoản" : "Sign Up"}
          </button>
        </div>

        {/* Auth Form */}
        <form className="auth-aaa-form" onSubmit={(e) => void handleSubmit(e)}>
          {/* Username */}
          <div className="auth-aaa-field">
            <label className="auth-aaa-label" htmlFor="auth-username">
              {isVi ? "Tên tài khoản" : "Username"}
            </label>
            <div className="auth-aaa-input-wrap">
              <User size={16} className="auth-aaa-input-icon" />
              <input
                id="auth-username"
                type="text"
                className="auth-aaa-input"
                value={username}
                onChange={(e) => setUsername(e.target.value)}
                placeholder={isVi ? "vd: player_dfive" : "e.g. player_dfive"}
                autoComplete="username"
                autoFocus
              />
            </div>
          </div>

          {/* Email (Register only — smooth animated collapse) */}
          <div
            className={`auth-aaa-collapsible ${isRegister ? "open" : ""}`}
            aria-hidden={!isRegister}
          >
            <div className="auth-aaa-collapsible-inner">
              <div className="auth-aaa-field">
                <label className="auth-aaa-label" htmlFor="auth-email">
                  {isVi ? "Email (không bắt buộc)" : "Email (optional)"}
                </label>
                <div className="auth-aaa-input-wrap">
                  <Mail size={16} className="auth-aaa-input-icon" />
                  <input
                    id="auth-email"
                    type="email"
                    tabIndex={isRegister ? 0 : -1}
                    className="auth-aaa-input"
                    value={email}
                    onChange={(e) => setEmail(e.target.value)}
                    placeholder="name@example.com"
                    autoComplete="email"
                  />
                </div>
              </div>
            </div>
          </div>

          {/* Password */}
          <div className="auth-aaa-field">
            <label className="auth-aaa-label" htmlFor="auth-password">
              {isVi ? "Mật khẩu" : "Password"}
            </label>
            <div className="auth-aaa-input-wrap">
              <Lock size={16} className="auth-aaa-input-icon" />
              <input
                id="auth-password"
                type={showPassword ? "text" : "password"}
                className="auth-aaa-input has-toggle"
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                placeholder="••••••••"
                autoComplete={isRegister ? "new-password" : "current-password"}
              />
              <button
                type="button"
                className="auth-aaa-eye-btn"
                onClick={() => setShowPassword((prev) => !prev)}
                aria-label={showPassword ? "Hide password" : "Show password"}
                tabIndex={-1}
              >
                {showPassword ? <EyeOff size={16} /> : <Eye size={16} />}
              </button>
            </div>
          </div>

          {/* Confirm Password (Register only — smooth animated collapse) */}
          <div
            className={`auth-aaa-collapsible ${isRegister ? "open" : ""}`}
            aria-hidden={!isRegister}
          >
            <div className="auth-aaa-collapsible-inner">
              <div className="auth-aaa-field">
                <label className="auth-aaa-label" htmlFor="auth-confirm-pw">
                  {isVi ? "Nhập lại mật khẩu" : "Confirm Password"}
                </label>
                <div className="auth-aaa-input-wrap">
                  <Lock size={16} className="auth-aaa-input-icon" />
                  <input
                    id="auth-confirm-pw"
                    type={showConfirmPassword ? "text" : "password"}
                    tabIndex={isRegister ? 0 : -1}
                    className="auth-aaa-input has-toggle"
                    value={confirmPassword}
                    onChange={(e) => setConfirmPassword(e.target.value)}
                    placeholder="••••••••"
                    autoComplete="new-password"
                  />
                  <button
                    type="button"
                    className="auth-aaa-eye-btn"
                    onClick={() => setShowConfirmPassword((prev) => !prev)}
                    aria-label={
                      showConfirmPassword ? "Hide password" : "Show password"
                    }
                    tabIndex={-1}
                  >
                    {showConfirmPassword ? (
                      <EyeOff size={16} />
                    ) : (
                      <Eye size={16} />
                    )}
                  </button>
                </div>
              </div>
            </div>
          </div>

          {error && <div className="auth-aaa-error">{error}</div>}

          <button
            type="submit"
            disabled={loading}
            className="auth-aaa-cta"
          >
            {loading ? (
              <Loader2 size={18} className="spin" />
            ) : isRegister ? (
              <UserPlus size={18} />
            ) : (
              <LogIn size={18} />
            )}
            <span>
              {loading
                ? isVi
                  ? "Đang xác thực..."
                  : "Authenticating..."
                : isRegister
                  ? isVi
                    ? "Tạo tài khoản mới"
                    : "Create Account"
                  : isVi
                    ? "Đăng nhập vào DFive"
                    : "Sign In to DFive"}
            </span>
          </button>
        </form>

        <footer className="auth-aaa-footer" style={{ flexDirection: "column", gap: "8px" }}>
          <div style={{ display: "flex", alignItems: "center", gap: "6px" }}>
            <ShieldCheck size={14} color="#22c55e" className="auth-aaa-shield" />
            <span>
              {isVi
                ? "Bảo mật qua DFive • Ghi nhớ đăng nhập 30 ngày"
                : "Secured via DFive • Auto-remember for 30 days"}
            </span>
          </div>
          <button
            type="button"
            onClick={() => void handleRunDiagnostics()}
            disabled={diagLoading}
            style={{
              display: "inline-flex",
              alignItems: "center",
              gap: "6px",
              background: "rgba(255,255,255,0.06)",
              border: "1px solid rgba(255,255,255,0.12)",
              borderRadius: "8px",
              color: "#cbd5e1",
              fontSize: "11px",
              padding: "4px 10px",
              cursor: diagLoading ? "wait" : "pointer",
            }}
          >
            {diagLoading ? <Loader2 size={12} className="spin" /> : <Activity size={12} />}
            <span>
              {diagLoading
                ? isVi
                  ? "Đang kiểm tra kết nối..."
                  : "Checking connection..."
                : isVi
                  ? "Kiểm tra kết nối máy chủ"
                  : "Test Server Connection"}
            </span>
          </button>
          {diagResult && (
            <div
              style={{
                width: "100%",
                fontSize: "11px",
                lineHeight: 1.45,
                padding: "8px 10px",
                borderRadius: "8px",
                textAlign: "left",
                background:
                  diagResult.ok && !diagResult.isLoopback
                    ? "rgba(34,197,94,0.12)"
                    : "rgba(245,158,11,0.14)",
                border:
                  diagResult.ok && !diagResult.isLoopback
                    ? "1px solid rgba(34,197,94,0.35)"
                    : "1px solid rgba(245,158,11,0.4)",
                color:
                  diagResult.ok && !diagResult.isLoopback ? "#86efac" : "#fde68a",
              }}
            >
              <div>
                <strong>API:</strong> {diagResult.url} ({diagResult.latencyMs}ms)
              </div>
              <div>{diagResult.message}</div>
            </div>
          )}
        </footer>
      </section>
    </main>
  );
}

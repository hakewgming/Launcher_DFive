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

const LAST_USERNAME_KEY = "dfive_last_username";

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
  wordmarkLogoUrl,
  backgroundUrl,
  pendingUpdate,
  updateProgress,
  onApplyUpdate,
  onAuthenticated,
}: AuthScreenProps) {
  const [mode, setMode] = useState<"login" | "register">("login");
  const [username, setUsername] = useState(() => {
    try {
      return localStorage.getItem(LAST_USERNAME_KEY) || "";
    } catch {
      return "";
    }
  });
  const [rememberUsername, setRememberUsername] = useState(true);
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

    const trimmedUser = username.trim();
    if (!trimmedUser || !password) {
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
          ? await authLogin(adminBaseUrl, trimmedUser, password)
          : await authRegister(adminBaseUrl, trimmedUser, password, email);

      if (!res.ok || !res.token || !res.user) {
        setError(
          res.message ||
            (isVi
              ? "Xác thực thất bại. Vui lòng thử lại."
              : "Authentication failed. Please try again.")
        );
        return;
      }

      try {
        if (rememberUsername) {
          localStorage.setItem(LAST_USERNAME_KEY, trimmedUser);
        } else {
          localStorage.removeItem(LAST_USERNAME_KEY);
        }
      } catch {
        // ignore storage errors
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
      ? "Tạo tài khoản DFive để tham gia Dual Fate Roleplay."
      : "Create a DFive account to join Dual Fate Roleplay."
    : isVi
      ? "Đăng nhập tài khoản DFive để vào thành phố."
      : "Sign in with your DFive account to enter the city.";

  return (
    <main className="launcher-shell riot-auth-shell">
      {/* Top frameless window drag region */}
      <div
        className="window-drag-region"
        onMouseDown={() => void windowStartDragging()}
      />

      {/* Slim Riot-style top-right window controls */}
      <div className="riot-top-right">
        <div className="riot-win-controls">
          <button
            type="button"
            className="riot-win-btn"
            onClick={() => void windowMinimize()}
            aria-label="Minimize"
            title={isVi ? "Thu nhỏ" : "Minimize"}
          >
            <Minus size={14} strokeWidth={2.2} />
          </button>
          <button
            type="button"
            className="riot-win-btn close"
            onClick={() => void windowClose()}
            aria-label="Close"
            title={isVi ? "Đóng" : "Close"}
          >
            <X size={14} strokeWidth={2.2} />
          </button>
        </div>
      </div>

      {/* Left Column: Riot-style Sign-In Form (auto-syncs with Dark/Light Mode) */}
      <section className="riot-auth-sidebar" aria-label="DFive Authentication">
        <header className="riot-auth-brand">
          <div className="riot-auth-logo-badge">
            <img
              src="/brand/dfive-brush-logo.png"
              alt={brandName || "DFive"}
              className="riot-auth-brush-logo"
              draggable={false}
            />
          </div>
          {wordmarkLogoUrl ? (
            <img
              src={wordmarkLogoUrl}
              alt={brandName}
              className="riot-auth-wordmark"
              draggable={false}
            />
          ) : (
            <h1 className="riot-auth-heading">DUAL FATE</h1>
          )}
          <p className="riot-auth-subtitle">{subtitleText}</p>
        </header>

        {(pendingUpdate ||
          (updateProgress && updateProgress.stage !== "idle")) && (
          <div role="status" className="riot-auth-update-box">
            <div className="riot-auth-update-row">
              <div className="riot-auth-update-copy">
                <strong>
                  {isVi
                    ? `Có bản cập nhật mới${pendingUpdate ? ` (#${pendingUpdate.latestSha})` : ""}`
                    : `New Update Available${pendingUpdate ? ` (#${pendingUpdate.latestSha})` : ""}`}
                </strong>
                <span>
                  {updateProgress && updateProgress.stage !== "idle"
                    ? updateProgress.message ||
                      (isVi ? "Đang tải..." : "Downloading...")
                    : isVi
                      ? "Cập nhật nhanh để đồng bộ bản mới nhất."
                      : "Update now for the latest fixes."}
                </span>
              </div>
              {pendingUpdate && onApplyUpdate && (
                <button
                  type="button"
                  className="riot-auth-update-btn"
                  disabled={Boolean(
                    updateProgress && updateProgress.stage !== "idle"
                  )}
                  onClick={() => void onApplyUpdate()}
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
                        ? "Cập nhật"
                        : "Update"}
                  </span>
                </button>
              )}
            </div>
            {updateProgress && updateProgress.stage !== "idle" && (
              <div className="riot-dl-track" style={{ marginBottom: 0 }}>
                <div
                  className="riot-dl-fill"
                  style={{
                    width: `${Math.min(100, Math.max(4, updateProgress.progress))}%`,
                  }}
                />
              </div>
            )}
          </div>
        )}

        {/* Segmented Tabs */}
        <div className="riot-auth-tabs" role="tablist">
          <button
            type="button"
            role="tab"
            aria-selected={!isRegister}
            className={`riot-auth-tab ${!isRegister ? "active" : ""}`}
            onClick={() => handleSwitchMode("login")}
          >
            {isVi ? "Đăng nhập" : "Sign In"}
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={isRegister}
            className={`riot-auth-tab ${isRegister ? "active" : ""}`}
            onClick={() => handleSwitchMode("register")}
          >
            {isVi ? "Tạo tài khoản" : "Sign Up"}
          </button>
        </div>

        {/* Form */}
        <form className="riot-auth-form" onSubmit={(e) => void handleSubmit(e)}>
          <div className="riot-auth-field">
            <label htmlFor="auth-username">
              {isVi ? "Tên tài khoản" : "Username"}
            </label>
            <div className="riot-auth-input-box">
              <User size={16} className="riot-auth-icon" />
              <input
                id="auth-username"
                type="text"
                value={username}
                onChange={(e) => setUsername(e.target.value)}
                placeholder={isVi ? "Nhập tên tài khoản..." : "Enter username..."}
                autoComplete="username"
                autoFocus
              />
            </div>
          </div>

          {isRegister && (
            <div className="riot-auth-field">
              <label htmlFor="auth-email">
                {isVi ? "Email (không bắt buộc)" : "Email (optional)"}
              </label>
              <div className="riot-auth-input-box">
                <Mail size={16} className="riot-auth-icon" />
                <input
                  id="auth-email"
                  type="email"
                  value={email}
                  onChange={(e) => setEmail(e.target.value)}
                  placeholder="name@example.com"
                  autoComplete="email"
                />
              </div>
            </div>
          )}

          <div className="riot-auth-field">
            <label htmlFor="auth-password">
              {isVi ? "Mật khẩu" : "Password"}
            </label>
            <div className="riot-auth-input-box">
              <Lock size={16} className="riot-auth-icon" />
              <input
                id="auth-password"
                type={showPassword ? "text" : "password"}
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                placeholder="••••••••"
                autoComplete={isRegister ? "new-password" : "current-password"}
              />
              <button
                type="button"
                className="riot-auth-eye"
                onClick={() => setShowPassword((prev) => !prev)}
                aria-label={showPassword ? "Hide password" : "Show password"}
                tabIndex={-1}
              >
                {showPassword ? <EyeOff size={16} /> : <Eye size={16} />}
              </button>
            </div>
          </div>

          {isRegister && (
            <div className="riot-auth-field">
              <label htmlFor="auth-confirm-pw">
                {isVi ? "Nhập lại mật khẩu" : "Confirm Password"}
              </label>
              <div className="riot-auth-input-box">
                <Lock size={16} className="riot-auth-icon" />
                <input
                  id="auth-confirm-pw"
                  type={showConfirmPassword ? "text" : "password"}
                  value={confirmPassword}
                  onChange={(e) => setConfirmPassword(e.target.value)}
                  placeholder="••••••••"
                  autoComplete="new-password"
                />
                <button
                  type="button"
                  className="riot-auth-eye"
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
          )}

          {!isRegister && (
            <label className="riot-auth-remember">
              <input
                type="checkbox"
                checked={rememberUsername}
                onChange={(e) => setRememberUsername(e.target.checked)}
              />
              <span>
                {isVi
                  ? "Ghi nhớ tên tài khoản & phiên đăng nhập"
                  : "Remember username & stay signed in"}
              </span>
            </label>
          )}

          {error && <div className="riot-auth-error">{error}</div>}

          <button type="submit" disabled={loading} className="riot-auth-submit">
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
                    ? "Đăng nhập"
                    : "Sign In"}
            </span>
          </button>
        </form>

        <footer className="riot-auth-footer">
          <div className="riot-auth-trust">
            <ShieldCheck size={14} color="#22c55e" />
            <span>
              {isVi
                ? "DFive Guard • Ghi nhớ phiên 30 ngày"
                : "DFive Guard • 30-day secure session"}
            </span>
          </div>

          <button
            type="button"
            className="riot-auth-diag-btn"
            onClick={() => void handleRunDiagnostics()}
            disabled={diagLoading}
          >
            {diagLoading ? (
              <Loader2 size={13} className="spin" />
            ) : (
              <Activity size={13} />
            )}
            <span>
              {diagLoading
                ? isVi
                  ? "Đang kiểm tra..."
                  : "Testing..."
                : isVi
                  ? "Kiểm tra kết nối máy chủ"
                  : "Test Server Connection"}
            </span>
          </button>

          {diagResult && (
            <div
              className={`riot-auth-diag-result ${
                diagResult.ok && !diagResult.isLoopback ? "ok" : "warn"
              }`}
            >
              <div>
                <strong>API:</strong> {diagResult.url} ({diagResult.latencyMs}ms)
              </div>
              <div>{diagResult.message}</div>
            </div>
          )}
        </footer>
      </section>

      {/* Right Column: Full-bleed Night Los Santos Lamborghini Showcase */}
      <section className="riot-auth-visual" aria-hidden="true">
        <video
          className="riot-auth-video"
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
        <div className="riot-auth-visual-scrim" />
      </section>
    </main>
  );
}

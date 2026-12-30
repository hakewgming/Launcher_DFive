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
  iconLogoUrl,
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
      ? "Tạo tài khoản DFive mới để tham gia Dual Fate Roleplay."
      : "Create a new DFive account to join Dual Fate Roleplay."
    : isVi
      ? "Đăng nhập tài khoản DFive để kết nối vào thành phố."
      : "Sign in with your DFive account to enter the city.";

  const isUpdating = Boolean(
    updateProgress &&
      (updateProgress.stage === "downloading" ||
        updateProgress.stage === "checking" ||
        updateProgress.stage === "verifying")
  );

  return (
    <main className="launcher-shell aaa-auth-shell">
      {/* Full-bleed Dual Fate Roleplay skyline backdrop (identical to main launcher) */}
      <div className="aaa-canvas-bg" aria-hidden="true">
        <img
          src={backgroundUrl || "/artworks/dfive-aaa-bg.jpg"}
          alt=""
          className="aaa-canvas-img"
          draggable={false}
        />
        <div className="aaa-auth-scrim" />
      </div>

      {/* Top frameless window drag region */}
      <div
        className="window-drag-region"
        onMouseDown={() => void windowStartDragging()}
      />

      {/* Slim top-right window controls */}
      <div className="aaa-top-window-bar">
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

      {/* Left Glass Auth Panel (Obsidian #0A0B0E + Neon Orange #FF7A18 + Cyber Cyan #2CE6D6) */}
      <section className="aaa-auth-panel" aria-label="DFive Authentication">
        <header className="aaa-auth-header">
          <div className="aaa-auth-brand-row">
            <img
              src={iconLogoUrl || "/brand/df-sidebar-logo.png"}
              alt={brandName || "DFive"}
              className="aaa-auth-df-logo"
              draggable={false}
            />
            <div className="aaa-auth-brand-copy">
              <span className="aaa-auth-eyebrow">DFIVE IDENTITY // RP</span>
              <h1 className="aaa-auth-title">DUAL FATE</h1>
            </div>
          </div>
          <p className="aaa-auth-subtitle">{subtitleText}</p>
        </header>

        {/* Pending Update Banner (Cyber Cyan accent) */}
        {(pendingUpdate ||
          (updateProgress && updateProgress.stage !== "idle")) && (
          <div role="status" className="aaa-auth-update-box">
            <div className="aaa-auth-update-copy">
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
                className="aaa-auth-update-btn"
                onClick={() => void onApplyUpdate()}
                disabled={isUpdating}
              >
                {isUpdating ? (
                  <Loader2 size={14} className="spin" />
                ) : (
                  <Download size={14} />
                )}
                <span>{isVi ? "Cập nhật" : "Update"}</span>
              </button>
            )}
          </div>
        )}

        {/* Mode Switcher */}
        <div className="aaa-auth-tabs" role="tablist">
          <button
            type="button"
            role="tab"
            aria-selected={!isRegister}
            className={`aaa-auth-tab ${!isRegister ? "active" : ""}`}
            onClick={() => handleSwitchMode("login")}
          >
            <LogIn size={14} />
            <span>{isVi ? "Đăng nhập" : "Sign In"}</span>
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={isRegister}
            className={`aaa-auth-tab ${isRegister ? "active" : ""}`}
            onClick={() => handleSwitchMode("register")}
          >
            <UserPlus size={14} />
            <span>{isVi ? "Đăng ký" : "Register"}</span>
          </button>
        </div>

        {/* Auth Form */}
        <form className="aaa-auth-form" onSubmit={handleSubmit}>
          <label className="aaa-field">
            <span className="aaa-field-label">
              {isVi ? "TÊN TÀI KHOẢN" : "USERNAME"}
            </span>
            <div className="aaa-input-wrap">
              <User size={16} className="aaa-input-icon" />
              <input
                type="text"
                value={username}
                onChange={(e) => setUsername(e.target.value)}
                placeholder={isVi ? "Nhập tên tài khoản..." : "Enter username..."}
                autoComplete="username"
                disabled={loading}
              />
            </div>
          </label>

          {isRegister && (
            <label className="aaa-field">
              <span className="aaa-field-label">
                {isVi ? "EMAIL (TÙY CHỌN)" : "EMAIL (OPTIONAL)"}
              </span>
              <div className="aaa-input-wrap">
                <Mail size={16} className="aaa-input-icon" />
                <input
                  type="email"
                  value={email}
                  onChange={(e) => setEmail(e.target.value)}
                  placeholder="name@example.com"
                  autoComplete="email"
                  disabled={loading}
                />
              </div>
            </label>
          )}

          <label className="aaa-field">
            <span className="aaa-field-label">
              {isVi ? "MẬT KHẨU" : "PASSWORD"}
            </span>
            <div className="aaa-input-wrap">
              <Lock size={16} className="aaa-input-icon" />
              <input
                type={showPassword ? "text" : "password"}
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                placeholder="••••••••"
                autoComplete={isRegister ? "new-password" : "current-password"}
                disabled={loading}
              />
              <button
                type="button"
                className="aaa-eye-btn"
                onClick={() => setShowPassword((prev) => !prev)}
                aria-label="Toggle password visibility"
                tabIndex={-1}
              >
                {showPassword ? <EyeOff size={15} /> : <Eye size={15} />}
              </button>
            </div>
          </label>

          {isRegister && (
            <label className="aaa-field">
              <span className="aaa-field-label">
                {isVi ? "XÁC NHẬN MẬT KHẨU" : "CONFIRM PASSWORD"}
              </span>
              <div className="aaa-input-wrap">
                <Lock size={16} className="aaa-input-icon" />
                <input
                  type={showConfirmPassword ? "text" : "password"}
                  value={confirmPassword}
                  onChange={(e) => setConfirmPassword(e.target.value)}
                  placeholder="••••••••"
                  autoComplete="new-password"
                  disabled={loading}
                />
                <button
                  type="button"
                  className="aaa-eye-btn"
                  onClick={() => setShowConfirmPassword((prev) => !prev)}
                  aria-label="Toggle confirm password visibility"
                  tabIndex={-1}
                >
                  {showConfirmPassword ? <EyeOff size={15} /> : <Eye size={15} />}
                </button>
              </div>
            </label>
          )}

          {!isRegister && (
            <label className="aaa-remember-row">
              <input
                type="checkbox"
                checked={rememberUsername}
                onChange={(e) => setRememberUsername(e.target.checked)}
              />
              <span>
                {isVi ? "Ghi nhớ tên đăng nhập" : "Remember username"}
              </span>
            </label>
          )}

          {error && (
            <div className="aaa-auth-error" role="alert">
              {error}
            </div>
          )}

          {/* Exact 45° chamfered AAA Submit Button matching ▶ VÀO SERVER */}
          <div className="aaa-play-glow-wrap aaa-auth-submit-wrap">
            <button
              type="submit"
              className="aaa-play-btn aaa-auth-submit-btn"
              disabled={loading}
            >
              {loading ? (
                <>
                  <Loader2 size={17} className="spin" />
                  <span>{isVi ? "ĐANG XÁC THỰC..." : "SIGNING IN..."}</span>
                </>
              ) : isRegister ? (
                <>
                  <UserPlus size={17} />
                  <span>{isVi ? "TẠO TÀI KHOẢN" : "CREATE ACCOUNT"}</span>
                </>
              ) : (
                <>
                  <LogIn size={17} />
                  <span>{isVi ? "ĐĂNG NHẬP" : "SIGN IN"}</span>
                </>
              )}
            </button>
          </div>
        </form>

        {/* Bottom Status & Auth Server Health Diagnostics */}
        <footer className="aaa-auth-footer">
          <div className="aaa-auth-footer-row">
            <span className="aaa-auth-guard-badge">
              <ShieldCheck size={14} color="#2CE6D6" />
              <span>DFive Guard Active</span>
            </span>
            <button
              type="button"
              className="aaa-auth-diag-btn"
              onClick={() => void handleRunDiagnostics()}
              disabled={diagLoading}
            >
              {diagLoading ? (
                <Loader2 size={13} className="spin" />
              ) : (
                <Activity size={13} />
              )}
              <span>{isVi ? "Kiểm tra kết nối" : "Check Auth"}</span>
            </button>
          </div>

          {diagResult && (
            <div
              className={`aaa-auth-diag-res ${diagResult.ok ? "ok" : "err"}`}
            >
              {diagResult.ok
                ? isVi
                  ? `✓ Auth API trực tuyến (${diagResult.latencyMs} ms)`
                  : `✓ Auth API online (${diagResult.latencyMs} ms)`
                : diagResult.message || "Auth API offline"}
            </div>
          )}

          <div className="aaa-auth-version-line">
            <span>DUAL FATE ROLEPLAY</span>
            <span className="aaa-version-tag">v1.2.0</span>
          </div>
        </footer>
      </section>
    </main>
  );
}

import { useState, type FormEvent } from "react";
import {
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
  type AuthUserInfo,
} from "@/services/launcherAuthClient";
import {
  windowClose,
  windowMinimize,
  windowStartDragging,
} from "@/services/tauriBridge";
import type { Language } from "@/types/launcher";

interface AuthScreenProps {
  language: Language;
  adminBaseUrl: string;
  brandName: string;
  iconLogoUrl: string;
  wordmarkLogoUrl: string;
  backgroundUrl: string;
  onAuthenticated: (token: string, user: AuthUserInfo) => void;
}

export function AuthScreen({
  language,
  adminBaseUrl,
  brandName,
  iconLogoUrl,
  wordmarkLogoUrl,
  backgroundUrl,
  onAuthenticated,
}: AuthScreenProps) {
  const [mode, setMode] = useState<"login" | "register">("login");
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [confirmPassword, setConfirmPassword] = useState("");
  const [email, setEmail] = useState("");
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const isVi = language === "vi";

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

    if (mode === "register") {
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

  return (
    <main
      className="launcher-shell"
      style={{
        display: "grid",
        placeItems: "center",
        padding: 24,
      }}
    >
      <div className="hero-backdrop" aria-hidden="true">
        <img
          src={backgroundUrl}
          alt=""
          className="hero-backdrop-img active"
          style={{ filter: "brightness(0.45) blur(3px)", transform: "scale(1.04)" }}
        />
      </div>
      <div className="hero-vignette" aria-hidden="true" />

      <div
        className="window-drag-region"
        onMouseDown={() => void windowStartDragging()}
      />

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

      <section
        style={{
          position: "relative",
          zIndex: 10,
          width: "100%",
          maxWidth: 430,
          borderRadius: 24,
          padding: "30px 28px 26px",
          background: "rgba(10, 14, 24, 0.84)",
          border: "1px solid rgba(255, 255, 255, 0.12)",
          backdropFilter: "blur(24px)",
          boxShadow: "0 28px 80px rgba(0, 0, 0, 0.65)",
        }}
      >
        <div
          style={{
            display: "flex",
            flexDirection: "column",
            alignItems: "center",
            gap: 10,
            marginBottom: 22,
            textAlign: "center",
          }}
        >
          {wordmarkLogoUrl ? (
            <img
              src={wordmarkLogoUrl}
              alt={brandName}
              style={{ height: 42, objectFit: "contain" }}
            />
          ) : (
            <img
              src={iconLogoUrl}
              alt={brandName}
              style={{ width: 54, height: 54, borderRadius: 14 }}
            />
          )}
          <div style={{ fontSize: 13, color: "rgba(226, 232, 240, 0.78)" }}>
            {isVi
              ? "Đăng nhập tài khoản DFive để đồng bộ và kết nối vào máy chủ"
              : "Sign in with your DFive account to connect to the server"}
          </div>
        </div>

        <div
          className="segmented-control"
          style={{ width: "100%", marginBottom: 18 }}
        >
          <button
            type="button"
            style={{ flex: 1 }}
            className={`segmented-btn ${mode === "login" ? "active" : ""}`}
            onClick={() => {
              setMode("login");
              setError(null);
            }}
          >
            {isVi ? "Đăng nhập" : "Login"}
          </button>
          <button
            type="button"
            style={{ flex: 1 }}
            className={`segmented-btn ${mode === "register" ? "active" : ""}`}
            onClick={() => {
              setMode("register");
              setError(null);
            }}
          >
            {isVi ? "Tạo tài khoản" : "Register"}
          </button>
        </div>

        <form
          onSubmit={(e) => void handleSubmit(e)}
          style={{ display: "flex", flexDirection: "column", gap: 13 }}
        >
          <div className="field-group" style={{ gap: 6 }}>
            <div className="field-label-row">
              <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                <User size={13} color="#ffb347" />
                {isVi ? "Tên tài khoản" : "Username"}
              </span>
            </div>
            <input
              type="text"
              className="glass-input"
              value={username}
              onChange={(e) => setUsername(e.target.value)}
              placeholder={isVi ? "vd: player_dfive" : "e.g. player_dfive"}
              autoComplete="username"
              autoFocus
            />
          </div>

          {mode === "register" && (
            <div className="field-group" style={{ gap: 6 }}>
              <div className="field-label-row">
                <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                  <Mail size={13} color="#ffb347" />
                  {isVi ? "Email (không bắt buộc)" : "Email (optional)"}
                </span>
              </div>
              <input
                type="email"
                className="glass-input"
                value={email}
                onChange={(e) => setEmail(e.target.value)}
                placeholder="name@example.com"
                autoComplete="email"
              />
            </div>
          )}

          <div className="field-group" style={{ gap: 6 }}>
            <div className="field-label-row">
              <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                <Lock size={13} color="#ffb347" />
                {isVi ? "Mật khẩu" : "Password"}
              </span>
            </div>
            <input
              type="password"
              className="glass-input"
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              placeholder="••••••••"
              autoComplete={
                mode === "login" ? "current-password" : "new-password"
              }
            />
          </div>

          {mode === "register" && (
            <div className="field-group" style={{ gap: 6 }}>
              <div className="field-label-row">
                <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                  <Lock size={13} color="#ffb347" />
                  {isVi ? "Nhập lại mật khẩu" : "Confirm Password"}
                </span>
              </div>
              <input
                type="password"
                className="glass-input"
                value={confirmPassword}
                onChange={(e) => setConfirmPassword(e.target.value)}
                placeholder="••••••••"
                autoComplete="new-password"
              />
            </div>
          )}

          {error && (
            <div
              style={{
                padding: "10px 12px",
                borderRadius: 12,
                background: "rgba(239, 68, 68, 0.14)",
                border: "1px solid rgba(239, 68, 68, 0.35)",
                color: "#fca5a5",
                fontSize: 12.5,
                lineHeight: 1.45,
              }}
            >
              {error}
            </div>
          )}

          <button
            type="submit"
            disabled={loading}
            className="glass-btn primary"
            style={{
              height: 44,
              justifyContent: "center",
              fontWeight: 700,
              fontSize: 14,
              marginTop: 4,
              opacity: loading ? 0.7 : 1,
            }}
          >
            {mode === "login" ? <LogIn size={16} /> : <UserPlus size={16} />}
            <span>
              {loading
                ? isVi
                  ? "Đang xác thực..."
                  : "Authenticating..."
                : mode === "login"
                  ? isVi
                    ? "Đăng nhập vào DFive"
                    : "Sign In to DFive"
                  : isVi
                    ? "Tạo tài khoản mới"
                    : "Create Account"}
            </span>
          </button>
        </form>

        <div
          style={{
            marginTop: 16,
            paddingTop: 14,
            borderTop: "1px solid rgba(255, 255, 255, 0.08)",
            display: "flex",
            alignItems: "center",
            justifyContent: "center",
            gap: 6,
            fontSize: 11.5,
            color: "rgba(148, 163, 184, 0.85)",
          }}
        >
          <ShieldCheck size={14} color="#22c55e" />
          <span>
            {isVi
              ? "Xác thực bảo mật qua DFive FXServer Manager • Ghi nhớ đăng nhập 30 ngày"
              : "Secured via DFive FXServer Manager • Auto-remember for 30 days"}
          </span>
        </div>
      </section>
    </main>
  );
}

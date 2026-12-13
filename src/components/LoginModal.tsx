import { useState, type FormEvent } from "react";
import { Loader2, Lock, User, UserPlus, X } from "lucide-react";
import { getTranslations } from "@/i18n/translations";
import {
  loginWithCredentials,
  registerWithCredentials,
  saveSession,
} from "@/services/authApi";
import type { Language, UserProfile } from "@/types/launcher";

interface LoginModalProps {
  language: Language;
  authApiUrl: string;
  onSuccess: (user: UserProfile) => void;
  onClose: () => void;
}

export function LoginModal({
  language,
  authApiUrl,
  onSuccess,
  onClose,
}: LoginModalProps) {
  const t = getTranslations(language);
  const [mode, setMode] = useState<"login" | "register">("login");
  const [username, setUsername] = useState("");
  const [displayName, setDisplayName] = useState("");
  const [password, setPassword] = useState("");
  const [remember, setRemember] = useState(true);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    if (!username.trim() || !password.trim()) {
      setError(t.auth.errorEmpty);
      return;
    }

    setLoading(true);
    setError(null);
    try {
      const user =
        mode === "login"
          ? await loginWithCredentials(username, password, authApiUrl)
          : await registerWithCredentials(
              username,
              password,
              displayName,
              authApiUrl
            );
      saveSession(user, remember);
      onSuccess(user);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <form
        className="login-modal"
        onClick={(e) => e.stopPropagation()}
        onSubmit={(e) => void handleSubmit(e)}
      >
        <div
          style={{
            display: "flex",
            justifyContent: "space-between",
            alignItems: "flex-start",
          }}
        >
          <div className="login-brand-row">
            <img
              src="/brand/dfive-icon.png"
              alt="DFive"
              className="login-brand-icon"
            />
            <div>
              <h2 style={{ fontSize: 19, fontWeight: 700 }}>
                {mode === "login" ? t.auth.titleLogin : t.auth.titleRegister}
              </h2>
              <p
                style={{
                  fontSize: 12,
                  color: "var(--text-muted)",
                  marginTop: 4,
                  lineHeight: 1.45,
                }}
              >
                {t.auth.subtitle}
              </p>
            </div>
          </div>
          <button
            type="button"
            className="icon-circle-btn"
            onClick={onClose}
            aria-label="Close"
          >
            <X size={16} />
          </button>
        </div>

        <div className="segmented-control" style={{ width: "100%" }}>
          <button
            type="button"
            className={`segmented-btn ${mode === "login" ? "active" : ""}`}
            style={{ flex: 1 }}
            onClick={() => {
              setMode("login");
              setError(null);
            }}
          >
            {t.auth.loginTab}
          </button>
          <button
            type="button"
            className={`segmented-btn ${mode === "register" ? "active" : ""}`}
            style={{ flex: 1 }}
            onClick={() => {
              setMode("register");
              setError(null);
            }}
          >
            {t.auth.registerTab}
          </button>
        </div>

        <div className="field-group">
          <label className="field-label-row" htmlFor="dfive-username">
            <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
              <User size={13} /> {t.auth.usernameLabel}
            </span>
          </label>
          <input
            id="dfive-username"
            type="text"
            className="glass-input"
            value={username}
            onChange={(e) => setUsername(e.target.value)}
            placeholder={t.auth.usernamePlaceholder}
            autoFocus
          />
        </div>

        {mode === "register" && (
          <div className="field-group">
            <label className="field-label-row" htmlFor="dfive-displayname">
              <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                <UserPlus size={13} /> {t.auth.displayNameLabel}
              </span>
            </label>
            <input
              id="dfive-displayname"
              type="text"
              className="glass-input"
              value={displayName}
              onChange={(e) => setDisplayName(e.target.value)}
              placeholder={t.auth.displayNamePlaceholder}
            />
          </div>
        )}

        <div className="field-group">
          <label className="field-label-row" htmlFor="dfive-password">
            <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
              <Lock size={13} /> {t.auth.passwordLabel}
            </span>
          </label>
          <input
            id="dfive-password"
            type="password"
            className="glass-input"
            value={password}
            onChange={(e) => setPassword(e.target.value)}
            placeholder={t.auth.passwordPlaceholder}
          />
        </div>

        <label
          style={{
            display: "inline-flex",
            alignItems: "center",
            gap: 8,
            fontSize: 12.5,
            color: "var(--text-secondary)",
            cursor: "pointer",
          }}
        >
          <input
            type="checkbox"
            checked={remember}
            onChange={(e) => setRemember(e.target.checked)}
          />
          <span>{t.auth.rememberMe}</span>
        </label>

        {error && (
          <div style={{ fontSize: 12.5, color: "#fca5a5" }}>{error}</div>
        )}

        <button
          type="submit"
          className="glass-btn primary"
          style={{ justifyContent: "center", height: 46, borderRadius: 999 }}
          disabled={loading}
        >
          {loading ? <Loader2 size={16} className="spin" /> : null}
          <span>
            {mode === "login" ? t.auth.submitLogin : t.auth.submitRegister}
          </span>
        </button>
      </form>
    </div>
  );
}

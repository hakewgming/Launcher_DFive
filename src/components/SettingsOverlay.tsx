import { useEffect, useState } from "react";
import {
  CheckCircle2,
  FolderOpen,
  KeyRound,
  LogOut,
  Monitor,
  Save,
  Search,
  Trash2,
  UserCheck,
  Volume2,
  VolumeX,
  X,
  XCircle,
} from "lucide-react";
import { getTranslations } from "@/i18n/translations";
import type { AuthUserInfo } from "@/services/launcherAuthClient";
import {
  detectGtaPath,
  pickFolderDialog,
  validateGtaPath,
} from "@/services/tauriBridge";
import type {
  Language,
  LauncherSettings,
  WindowDisplayMode,
} from "@/types/launcher";

interface SettingsOverlayProps {
  language: Language;
  settings: LauncherSettings;
  authUser?: AuthUserInfo | null;
  onChangePassword?: (
    oldPassword: string,
    newPassword: string
  ) => Promise<{ ok: boolean; message: string }>;
  onLogout?: () => void;
  onSave: (next: LauncherSettings) => void;
  onLivePreviewAudio?: (volume: number, muted: boolean) => void;
  onLivePreviewWindowMode?: (mode: WindowDisplayMode) => void;
  onClearCache: () => void;
  onClose: () => void;
  onToast: (message: string) => void;
}

/**
 * Public Player Quick Settings — contains ONLY safe player options.
 * Server IP, Auth API URL, FXServer paths, License Keys, and Git/CDN Updater URLs
 * are isolated inside the separate private DFive FXServer Manager app.
 */
export function SettingsOverlay({
  language,
  settings,
  authUser,
  onChangePassword,
  onLogout,
  onSave,
  onLivePreviewAudio,
  onLivePreviewWindowMode,
  onClearCache,
  onClose,
  onToast,
}: SettingsOverlayProps) {
  const t = getTranslations(language);
  const [draft, setDraft] = useState<LauncherSettings>(settings);
  const [gtaValid, setGtaValid] = useState<boolean>(false);
  const [oldPw, setOldPw] = useState("");
  const [newPw, setNewPw] = useState("");
  const [confirmPw, setConfirmPw] = useState("");
  const [changingPw, setChangingPw] = useState(false);

  const handlePasswordSubmit = async () => {
    if (!onChangePassword) return;
    if (!oldPw || !newPw) {
      onToast(
        language === "vi"
          ? "Vui lòng nhập mật khẩu cũ và mật khẩu mới."
          : "Please enter current and new password."
      );
      return;
    }
    if (newPw.length < 6) {
      onToast(
        language === "vi"
          ? "Mật khẩu mới phải có ít nhất 6 ký tự."
          : "New password must be at least 6 characters."
      );
      return;
    }
    if (newPw !== confirmPw) {
      onToast(
        language === "vi"
          ? "Mật khẩu mới nhập lại không khớp."
          : "Confirm password does not match."
      );
      return;
    }
    setChangingPw(true);
    try {
      const res = await onChangePassword(oldPw, newPw);
      onToast(res.message);
      if (res.ok) {
        setOldPw("");
        setNewPw("");
        setConfirmPw("");
      }
    } catch (err) {
      onToast(err instanceof Error ? err.message : String(err));
    } finally {
      setChangingPw(false);
    }
  };

  useEffect(() => {
    let active = true;
    void validateGtaPath(draft.gtaPath).then((ok) => {
      if (active) setGtaValid(ok);
    });
    return () => {
      active = false;
    };
  }, [draft.gtaPath]);

  const handleAutoDetect = async () => {
    const res = await detectGtaPath();
    if (res.found && res.path) {
      setDraft((prev) => ({ ...prev, gtaPath: res.path ?? "" }));
      onToast(t.settings.detectedToast(res.source ?? "System"));
    } else {
      onToast(t.settings.notFoundToast);
    }
  };

  const handleBrowse = async (field: "gtaPath" | "clientPath") => {
    const title =
      field === "gtaPath"
        ? t.settings.gtaPathLabel
        : t.settings.clientPathLabel;
    const selected = await pickFolderDialog(title);
    if (selected) {
      setDraft((prev) => ({ ...prev, [field]: selected }));
    }
  };

  return (
    <div className="glass-panel-backdrop" onClick={onClose}>
      <div className="glass-panel" onClick={(e) => e.stopPropagation()}>
        <div className="panel-header">
          <div>
            <h2 className="panel-title">{t.settings.title}</h2>
            <p className="panel-subtitle">
              {language === "vi"
                ? "Tùy chỉnh thư mục GTA V, thư mục Client, tham số khởi chạy và dọn bộ nhớ đệm."
                : "Configure your GTA V folder, client path, launch options, and cache."}
            </p>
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

        <div className="panel-body">
          <div className="field-group">
            <div className="field-label-row">
              <span>{t.settings.gtaPathLabel}</span>
              <span
                style={{
                  display: "inline-flex",
                  alignItems: "center",
                  gap: 5,
                  color: gtaValid ? "#86efac" : "#fca5a5",
                  fontSize: 12,
                }}
              >
                {gtaValid ? (
                  <>
                    <CheckCircle2 size={14} /> {t.settings.validPath}
                  </>
                ) : (
                  <>
                    <XCircle size={14} /> {t.settings.invalidPath}
                  </>
                )}
              </span>
            </div>
            <div className="field-row">
              <input
                type="text"
                className="glass-input"
                value={draft.gtaPath}
                placeholder={t.settings.gtaPathPlaceholder}
                onChange={(e) =>
                  setDraft((prev) => ({ ...prev, gtaPath: e.target.value }))
                }
              />
              <button
                type="button"
                className="glass-btn"
                onClick={() => void handleAutoDetect()}
              >
                <Search size={14} />
                <span>{t.settings.autoDetect}</span>
              </button>
              <button
                type="button"
                className="glass-btn"
                onClick={() => void handleBrowse("gtaPath")}
              >
                <FolderOpen size={14} />
                <span>{t.settings.browse}</span>
              </button>
            </div>
          </div>

          <div className="settings-grid">
            <div className="field-group">
              <div className="field-label-row">
                <span>{t.settings.clientPathLabel}</span>
              </div>
              <div className="field-row">
                <input
                  type="text"
                  className="glass-input"
                  value={draft.clientPath}
                  onChange={(e) =>
                    setDraft((prev) => ({
                      ...prev,
                      clientPath: e.target.value,
                    }))
                  }
                />
                <button
                  type="button"
                  className="glass-btn"
                  onClick={() => void handleBrowse("clientPath")}
                >
                  <FolderOpen size={14} />
                </button>
              </div>
            </div>

            <div className="field-group">
              <div className="field-label-row">
                <span>{t.settings.launchArgsLabel}</span>
              </div>
              <input
                type="text"
                className="glass-input"
                value={draft.launchArgs}
                placeholder={t.settings.launchArgsPlaceholder}
                onChange={(e) =>
                  setDraft((prev) => ({ ...prev, launchArgs: e.target.value }))
                }
              />
            </div>
          </div>

          <div className="settings-grid">
            <div className="toggle-card">
              <span>{t.settings.autoUpdateToggle}</span>
              <button
                type="button"
                className={`switch-btn ${draft.autoUpdateOnPlay ? "on" : ""}`}
                onClick={() =>
                  setDraft((prev) => ({
                    ...prev,
                    autoUpdateOnPlay: !prev.autoUpdateOnPlay,
                  }))
                }
                aria-label="Toggle Auto-Update"
              >
                <span className="switch-thumb" />
              </button>
            </div>

            <div className="toggle-card">
              <span>{t.settings.discordRpcToggle}</span>
              <button
                type="button"
                className={`switch-btn ${draft.discordRpcEnabled ? "on" : ""}`}
                onClick={() =>
                  setDraft((prev) => ({
                    ...prev,
                    discordRpcEnabled: !prev.discordRpcEnabled,
                  }))
                }
                aria-label="Toggle Discord RPC"
              >
                <span className="switch-thumb" />
              </button>
            </div>
          </div>

          <div className="settings-grid">
            <div className="toggle-card" style={{ flexDirection: "column", alignItems: "stretch", gap: 10 }}>
              <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 8 }}>
                <span style={{ display: "inline-flex", alignItems: "center", gap: 7, fontWeight: 600 }}>
                  <Monitor size={15} color="#ffb347" />
                  {language === "vi" ? "Chế độ màn hình Launcher" : "Launcher Display Mode"}
                </span>
              </div>
              <div className="segmented-control" style={{ width: "100%" }}>
                <button
                  type="button"
                  style={{ flex: 1 }}
                  className={`segmented-btn ${(draft.windowMode ?? "fullscreen") === "fullscreen" ? "active" : ""}`}
                  onClick={() => {
                    setDraft((prev) => ({ ...prev, windowMode: "fullscreen" }));
                    onLivePreviewWindowMode?.("fullscreen");
                  }}
                >
                  Full Screen Windows
                </button>
                <button
                  type="button"
                  style={{ flex: 1 }}
                  className={`segmented-btn ${(draft.windowMode ?? "fullscreen") === "windowed" ? "active" : ""}`}
                  onClick={() => {
                    setDraft((prev) => ({ ...prev, windowMode: "windowed" }));
                    onLivePreviewWindowMode?.("windowed");
                  }}
                >
                  Windows
                </button>
              </div>
            </div>

            <div className="toggle-card" style={{ flexDirection: "column", alignItems: "stretch", gap: 10 }}>
              <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 8 }}>
                <span style={{ display: "inline-flex", alignItems: "center", gap: 7, fontWeight: 600 }}>
                  {draft.bgmMuted ? (
                    <VolumeX size={15} color="#fca5a5" />
                  ) : (
                    <Volume2 size={15} color="#ffb347" />
                  )}
                  {language === "vi" ? "Nhạc nền Launcher" : "Launcher Music"}
                </span>
                <div style={{ display: "inline-flex", alignItems: "center", gap: 8 }}>
                  <span style={{ fontSize: 12, fontWeight: 700, color: "#ffb347", minWidth: 36, textAlign: "right" }}>
                    {draft.bgmMuted ? "0%" : `${draft.bgmVolume ?? 35}%`}
                  </span>
                  <button
                    type="button"
                    className="glass-btn"
                    style={{ height: 28, padding: "0 10px", fontSize: 11.5 }}
                    onClick={() => {
                      const nextMuted = !draft.bgmMuted;
                      setDraft((prev) => ({ ...prev, bgmMuted: nextMuted }));
                      onLivePreviewAudio?.(draft.bgmVolume ?? 35, nextMuted);
                    }}
                  >
                    {draft.bgmMuted
                      ? language === "vi"
                        ? "Bật âm"
                        : "Unmute"
                      : language === "vi"
                        ? "Tắt âm"
                        : "Mute"}
                  </button>
                </div>
              </div>
              <input
                type="range"
                min={0}
                max={100}
                step={1}
                value={draft.bgmMuted ? 0 : (draft.bgmVolume ?? 35)}
                onChange={(e) => {
                  const vol = Number(e.target.value);
                  const muted = vol === 0;
                  setDraft((prev) => ({
                    ...prev,
                    bgmVolume: vol,
                    bgmMuted: muted,
                  }));
                  onLivePreviewAudio?.(vol, muted);
                }}
                style={{ width: "100%", accentColor: "#ff7a18", cursor: "pointer" }}
              />
            </div>
          </div>

          {authUser && (
            <div
              className="toggle-card"
              style={{
                flexDirection: "column",
                alignItems: "stretch",
                gap: 12,
                border: "1px solid rgba(255, 122, 24, 0.28)",
                background: "rgba(255, 122, 24, 0.06)",
              }}
            >
              <div
                style={{
                  display: "flex",
                  alignItems: "center",
                  justifyContent: "space-between",
                  gap: 10,
                  flexWrap: "wrap",
                }}
              >
                <div>
                  <div
                    style={{
                      display: "inline-flex",
                      alignItems: "center",
                      gap: 7,
                      fontWeight: 700,
                      color: "#fff",
                    }}
                  >
                    <UserCheck size={15} color="#ffb347" />
                    {language === "vi"
                      ? `Tài khoản DFive: ${authUser.username}`
                      : `DFive Account: ${authUser.username}`}
                  </div>
                  <div
                    style={{
                      fontSize: 12,
                      color: "var(--text-muted)",
                      marginTop: 2,
                    }}
                  >
                    {authUser.email
                      ? authUser.email
                      : language === "vi"
                        ? "Đổi mật khẩu trực tiếp hoặc đăng xuất khỏi thiết bị này."
                        : "Change your password or sign out on this device."}
                  </div>
                </div>
                {onLogout && (
                  <button
                    type="button"
                    className="glass-btn"
                    style={{
                      borderColor: "rgba(239, 68, 68, 0.35)",
                      color: "#fca5a5",
                    }}
                    onClick={onLogout}
                  >
                    <LogOut size={14} />
                    <span>{language === "vi" ? "Đăng xuất" : "Sign Out"}</span>
                  </button>
                )}
              </div>

              {onChangePassword && (
                <div
                  style={{
                    display: "grid",
                    gridTemplateColumns: "1fr 1fr 1fr auto",
                    gap: 8,
                    alignItems: "center",
                  }}
                >
                  <input
                    type="password"
                    className="glass-input"
                    value={oldPw}
                    onChange={(e) => setOldPw(e.target.value)}
                    placeholder={
                      language === "vi" ? "Mật khẩu cũ" : "Current password"
                    }
                  />
                  <input
                    type="password"
                    className="glass-input"
                    value={newPw}
                    onChange={(e) => setNewPw(e.target.value)}
                    placeholder={
                      language === "vi" ? "Mật khẩu mới" : "New password"
                    }
                  />
                  <input
                    type="password"
                    className="glass-input"
                    value={confirmPw}
                    onChange={(e) => setConfirmPw(e.target.value)}
                    placeholder={
                      language === "vi" ? "Nhập lại MK mới" : "Confirm new"
                    }
                  />
                  <button
                    type="button"
                    className="glass-btn primary"
                    disabled={changingPw}
                    onClick={() => void handlePasswordSubmit()}
                  >
                    <KeyRound size={14} />
                    <span>
                      {changingPw
                        ? "..."
                        : language === "vi"
                          ? "Đổi MK"
                          : "Update"}
                    </span>
                  </button>
                </div>
              )}
            </div>
          )}

          <div className="toggle-card">
            <div>
              <div style={{ fontWeight: 600 }}>{t.settings.clearCacheTitle}</div>
              <div style={{ fontSize: 12, color: "var(--text-muted)", marginTop: 2 }}>
                {t.settings.clearCacheDesc}
              </div>
            </div>
            <button type="button" className="glass-btn" onClick={onClearCache}>
              <Trash2 size={14} />
              <span>{t.settings.clearCacheBtn}</span>
            </button>
          </div>
        </div>

        <div className="panel-footer">
          <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
            <span style={{ fontSize: 12.5, color: "var(--text-muted)" }}>
              {t.settings.languageLabel}:
            </span>
            <div className="segmented-control">
              <button
                type="button"
                className={`segmented-btn ${draft.language === "vi" ? "active" : ""}`}
                onClick={() => setDraft((prev) => ({ ...prev, language: "vi" }))}
              >
                Tiếng Việt
              </button>
              <button
                type="button"
                className={`segmented-btn ${draft.language === "en" ? "active" : ""}`}
                onClick={() => setDraft((prev) => ({ ...prev, language: "en" }))}
              >
                English
              </button>
            </div>
          </div>

          <button
            type="button"
            className="glass-btn primary"
            onClick={() => onSave(draft)}
          >
            <Save size={15} />
            <span>{t.settings.saveBtn}</span>
          </button>
        </div>
      </div>
    </div>
  );
}

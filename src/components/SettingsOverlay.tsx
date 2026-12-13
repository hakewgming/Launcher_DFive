import { useEffect, useState } from "react";
import {
  CheckCircle2,
  FolderOpen,
  Save,
  Search,
  Trash2,
  X,
  XCircle,
} from "lucide-react";
import { LAUNCHER_CONFIG } from "@/config/launcher.config";
import { getTranslations } from "@/i18n/translations";
import {
  detectGtaPath,
  pickFolderDialog,
  validateGtaPath,
} from "@/services/tauriBridge";
import type { Language, LauncherSettings } from "@/types/launcher";

interface SettingsOverlayProps {
  language: Language;
  settings: LauncherSettings;
  onSave: (next: LauncherSettings) => void;
  onClearCache: () => void;
  onClose: () => void;
  onToast: (message: string) => void;
}

export function SettingsOverlay({
  language,
  settings,
  onSave,
  onClearCache,
  onClose,
  onToast,
}: SettingsOverlayProps) {
  const t = getTranslations(language);
  const [draft, setDraft] = useState<LauncherSettings>(settings);
  const [gtaValid, setGtaValid] = useState<boolean>(false);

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

  const handleBrowse = async (field: "gtaPath" | "clientPath" | "fxServerPath") => {
    const title =
      field === "gtaPath"
        ? t.settings.gtaPathLabel
        : field === "clientPath"
          ? t.settings.clientPathLabel
          : t.settings.fxServerPathLabel;
    const selected = await pickFolderDialog(title);
    if (selected) {
      setDraft((prev) => ({ ...prev, [field]: selected }));
    }
  };

  const handleModeChange = (mode: "github" | "cdn") => {
    const defaultUrl =
      mode === "github"
        ? LAUNCHER_CONFIG.updater.githubReleasesUrl
        : LAUNCHER_CONFIG.updater.cdnManifestUrl;
    setDraft((prev) => ({
      ...prev,
      updaterMode: mode,
      updaterUrl: defaultUrl,
    }));
  };

  return (
    <div className="glass-panel-backdrop" onClick={onClose}>
      <div className="glass-panel" onClick={(e) => e.stopPropagation()}>
        <div className="panel-header">
          <div>
            <h2 className="panel-title">{t.settings.title}</h2>
            <p className="panel-subtitle">{t.settings.subtitle}</p>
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
          <div className="settings-grid">
            <div className="field-group">
              <div className="field-label-row">
                <span>{t.settings.serverHostLabel}</span>
              </div>
              <input
                type="text"
                className="glass-input"
                value={draft.serverHost}
                placeholder="127.0.0.1"
                onChange={(e) =>
                  setDraft((prev) => ({ ...prev, serverHost: e.target.value }))
                }
              />
            </div>

            <div className="field-group">
              <div className="field-label-row">
                <span>{t.settings.serverPortLabel}</span>
              </div>
              <input
                type="number"
                className="glass-input"
                value={draft.serverPort}
                onChange={(e) =>
                  setDraft((prev) => ({
                    ...prev,
                    serverPort: Number(e.target.value) || 30120,
                  }))
                }
              />
            </div>
          </div>

          <div className="field-group">
            <div className="field-label-row">
              <span>{t.settings.authApiLabel}</span>
            </div>
            <input
              type="text"
              className="glass-input"
              value={draft.authApiUrl}
              placeholder={t.settings.authApiPlaceholder}
              onChange={(e) =>
                setDraft((prev) => ({ ...prev, authApiUrl: e.target.value }))
              }
            />
          </div>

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
                <span>{t.settings.fxServerPathLabel}</span>
              </div>
              <div className="field-row">
                <input
                  type="text"
                  className="glass-input"
                  value={draft.fxServerPath}
                  onChange={(e) =>
                    setDraft((prev) => ({
                      ...prev,
                      fxServerPath: e.target.value,
                    }))
                  }
                />
                <button
                  type="button"
                  className="glass-btn"
                  onClick={() => void handleBrowse("fxServerPath")}
                >
                  <FolderOpen size={14} />
                </button>
              </div>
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

          <div className="field-group">
            <div className="field-label-row">
              <span>{t.settings.updaterSection}</span>
              <div className="segmented-control">
                <button
                  type="button"
                  className={`segmented-btn ${draft.updaterMode === "github" ? "active" : ""}`}
                  onClick={() => handleModeChange("github")}
                >
                  {t.settings.updaterGithub}
                </button>
                <button
                  type="button"
                  className={`segmented-btn ${draft.updaterMode === "cdn" ? "active" : ""}`}
                  onClick={() => handleModeChange("cdn")}
                >
                  {t.settings.updaterCdn}
                </button>
              </div>
            </div>
            <input
              type="text"
              className="glass-input"
              value={draft.updaterUrl}
              onChange={(e) =>
                setDraft((prev) => ({ ...prev, updaterUrl: e.target.value }))
              }
            />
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

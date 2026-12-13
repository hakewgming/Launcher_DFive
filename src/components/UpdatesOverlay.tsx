import { RefreshCw, Sparkles, X } from "lucide-react";
import type { HeroFeedItem, Language } from "@/types/launcher";
import { getTranslations } from "@/i18n/translations";

interface UpdatesOverlayProps {
  language: Language;
  items: HeroFeedItem[];
  onClose: () => void;
  onSelectPreview: (id: string) => void;
  onTriggerUpdateCheck: () => void;
}

export function UpdatesOverlay({
  language,
  items,
  onClose,
  onSelectPreview,
  onTriggerUpdateCheck,
}: UpdatesOverlayProps) {
  const t = getTranslations(language);

  return (
    <div className="glass-panel-backdrop" onClick={onClose}>
      <div className="glass-panel" onClick={(e) => e.stopPropagation()}>
        <div className="panel-header">
          <div>
            <h2 className="panel-title">{t.updates.title}</h2>
            <p className="panel-subtitle">{t.updates.subtitle}</p>
          </div>
          <div style={{ display: "flex", gap: 10, alignItems: "center" }}>
            <button
              type="button"
              className="glass-btn primary"
              onClick={onTriggerUpdateCheck}
            >
              <RefreshCw size={15} />
              <span>{t.updates.checkUpdates}</span>
            </button>
            <button
              type="button"
              className="icon-circle-btn"
              onClick={onClose}
              aria-label="Close"
            >
              <X size={16} />
            </button>
          </div>
        </div>

        <div className="panel-body">
          <div className="updates-list">
            {items.map((item) => {
              const highlights =
                language === "vi" ? item.highlightsVi : item.highlightsEn;
              return (
                <article key={item.id} className="update-article-card">
                  <img
                    src={item.artwork}
                    alt={language === "vi" ? item.titleVi : item.titleEn}
                    className="update-article-img"
                  />
                  <div className="update-article-body">
                    <div
                      style={{
                        display: "flex",
                        justifyContent: "space-between",
                        alignItems: "center",
                      }}
                    >
                      <span className={`feed-badge ${item.category}`}>
                        {language === "vi" ? item.badgeVi : item.badgeEn}
                      </span>
                      <span style={{ fontSize: 11.5, color: "var(--text-muted)" }}>
                        {item.date}
                      </span>
                    </div>
                    <h3 style={{ fontSize: 16, fontWeight: 700 }}>
                      {language === "vi" ? item.titleVi : item.titleEn}
                    </h3>
                    <p
                      style={{
                        fontSize: 12.5,
                        color: "var(--text-secondary)",
                        lineHeight: 1.5,
                      }}
                    >
                      {language === "vi"
                        ? item.descriptionVi
                        : item.descriptionEn}
                    </p>
                    <ul className="update-highlights">
                      {highlights.map((line, i) => (
                        <li key={i}>{line}</li>
                      ))}
                    </ul>
                    <div style={{ marginTop: "auto", paddingTop: 8 }}>
                      <button
                        type="button"
                        className="glass-btn"
                        onClick={() => onSelectPreview(item.id)}
                      >
                        <Sparkles size={14} />
                        <span>{t.updates.previewOnHome}</span>
                      </button>
                    </div>
                  </div>
                </article>
              );
            })}
          </div>
        </div>
      </div>
    </div>
  );
}

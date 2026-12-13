import { ChevronRight } from "lucide-react";
import type { HeroFeedItem, Language, ServerStatus } from "@/types/launcher";
import { getTranslations } from "@/i18n/translations";

interface FeedStackProps {
  language: Language;
  items: HeroFeedItem[];
  activeId: string;
  serverStatus: ServerStatus;
  onSelect: (id: string) => void;
  onViewMore: () => void;
}

export function FeedStack({
  language,
  items,
  activeId,
  serverStatus,
  onSelect,
  onViewMore,
}: FeedStackProps) {
  const t = getTranslations(language);

  return (
    <aside className="feed-stack" aria-label={t.hero.featuredFeed}>
      <span className="feed-stack-label">{t.hero.featuredFeed}</span>

      {items.map((item) => {
        const isActive = item.id === activeId;
        const badge =
          item.category === "server"
            ? `${serverStatus.online ? "ONLINE" : "OFFLINE"} • ${serverStatus.ping}ms`
            : language === "vi"
              ? item.badgeVi
              : item.badgeEn;

        return (
          <button
            key={item.id}
            type="button"
            className={`feed-card ${isActive ? "active" : ""}`}
            onClick={() => onSelect(item.id)}
          >
            <img
              src={item.artwork}
              alt={language === "vi" ? item.titleVi : item.titleEn}
              className="feed-thumb"
            />
            <div className="feed-card-body">
              <div className="feed-card-top">
                <span className={`feed-badge ${item.category}`}>{badge}</span>
              </div>
              <div className="feed-card-title">
                {language === "vi" ? item.titleVi : item.titleEn}
              </div>
              <div className="feed-card-sub">
                {language === "vi" ? item.subtitleVi : item.subtitleEn}
              </div>
            </div>
          </button>
        );
      })}

      <button
        type="button"
        className="feed-more-btn glass-pill"
        onClick={onViewMore}
      >
        <span>{t.hero.viewMore}</span>
        <ChevronRight size={15} />
      </button>
    </aside>
  );
}

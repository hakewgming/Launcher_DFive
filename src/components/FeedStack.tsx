import type { HeroFeedItem, Language } from "@/types/launcher";

interface FeedStackProps {
  language: Language;
  items: HeroFeedItem[];
  activeId: string;
  onSelect: (id: string) => void;
  onViewMore: () => void;
}

export function FeedStack({
  language,
  items,
  activeId,
  onSelect,
  onViewMore,
}: FeedStackProps) {
  // Featured editorial item (prefers the v2.4 update item like Riot Client headline)
  const featured =
    items.find((i) => i.category === "update") ?? items[0] ?? null;

  const editorialTitle = featured
    ? language === "vi"
      ? `DUAL FATE. // Bản cập nhật ${featured.version || "v2.4"}: ${featured.titleVi.replace(/\s*v\d+\.\d+(\.\d+)?/i, "")}`
      : `DUAL FATE. // Patch ${featured.version || "v2.4"}: ${featured.titleEn.replace(/\s*v\d+\.\d+(\.\d+)?/i, "")}`
    : "DUAL FATE. // Bản cập nhật v2.4: Underground Tuning";

  const editorialDesc = featured
    ? language === "vi"
      ? featured.descriptionVi
      : featured.descriptionEn
    : "Bổ sung 18 mẫu xe JDM độ thân rộng, hệ thống tinh chỉnh ECU thời gian thực và cải thiện hiệu năng dựng hình ban đêm giúp tăng thêm 15% FPS.";

  const peekCards = items.slice(0, 3);

  return (
    <section className="riot-news-zone" id="riot-news-section">
      {/* Editorial headline + 2-line description + flat LEARN MORE button above the 3 peeking cards */}
      <div className="riot-editorial-header">
        <h2 className="riot-editorial-title">{editorialTitle}</h2>
        <p className="riot-editorial-desc">{editorialDesc}</p>
        <button
          type="button"
          className="riot-learn-more-btn"
          onClick={onViewMore}
        >
          {language === "vi" ? "XEM THÊM" : "LEARN MORE"}
        </button>
      </div>

      {/* 3-column horizontal peeking card row (30-40% visible at bottom of initial fold) */}
      <div className="riot-peek-grid">
        {peekCards.map((item) => {
          const isActive = item.id === activeId;
          const badge = language === "vi" ? item.badgeVi : item.badgeEn;
          const title = language === "vi" ? item.titleVi : item.titleEn;
          const subtitle =
            language === "vi" ? item.subtitleVi : item.subtitleEn;

          return (
            <button
              key={item.id}
              type="button"
              className={`riot-news-card ${isActive ? "active" : ""}`}
              onClick={() => onSelect(item.id)}
            >
              <div className="riot-news-card-media">
                <img src={item.artwork} alt={title} draggable={false} />
                <div className="riot-news-card-scrim" />
                <span className={`riot-news-tag ${item.category}`}>
                  {badge}
                </span>
                {item.date && (
                  <span className="riot-news-date">{item.date}</span>
                )}
              </div>
              <div className="riot-news-card-body">
                <div className="riot-news-card-title">{title}</div>
                <div className="riot-news-card-sub">{subtitle}</div>
              </div>
            </button>
          );
        })}
      </div>

      {/* Scroll-revealed full News & Patch Notes section on #0F1115 */}
      <div className="riot-patch-details-section">
        <div className="riot-patch-section-head">
          <h3>
            {language === "vi"
              ? "TIN TỨC & CHI TIẾT CẬP NHẬT"
              : "NEWS & PATCH NOTES"}
          </h3>
          <button
            type="button"
            className="riot-patch-all-btn"
            onClick={onViewMore}
          >
            {language === "vi" ? "Tất cả bài viết" : "All updates"}
          </button>
        </div>

        <div className="riot-patch-list">
          {items.map((item) => {
            const title = language === "vi" ? item.titleVi : item.titleEn;
            const desc =
              language === "vi" ? item.descriptionVi : item.descriptionEn;
            const highlights =
              language === "vi" ? item.highlightsVi : item.highlightsEn;
            const badge = language === "vi" ? item.badgeVi : item.badgeEn;

            return (
              <article key={item.id} className="riot-patch-article">
                <div className="riot-patch-thumb">
                  <img src={item.artwork} alt={title} draggable={false} />
                </div>
                <div className="riot-patch-copy">
                  <div className="riot-patch-meta">
                    <span className={`riot-news-tag inline ${item.category}`}>
                      {badge}
                    </span>
                    {item.version && (
                      <span className="riot-patch-ver">{item.version}</span>
                    )}
                    <span className="riot-patch-date">{item.date}</span>
                  </div>
                  <h4>{title}</h4>
                  <p>{desc}</p>
                  {highlights.length > 0 && (
                    <ul>
                      {highlights.map((hl, idx) => (
                        <li key={idx}>{hl}</li>
                      ))}
                    </ul>
                  )}
                </div>
              </article>
            );
          })}
        </div>
      </div>
    </section>
  );
}

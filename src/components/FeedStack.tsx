import { useState } from "react";
import { ArrowUpRight, Calendar, Sparkles, X } from "lucide-react";
import type { HeroFeedItem, Language } from "@/types/launcher";

interface FeedStackProps {
  language: Language;
  items: HeroFeedItem[];
  onSelect: (id: string) => void;
  onViewMore: () => void;
}

export function FeedStack({
  language,
  items,
  onSelect,
  onViewMore,
}: FeedStackProps) {
  const isVi = language === "vi";
  const [readerItem, setReaderItem] = useState<HeroFeedItem | null>(null);

  const eventItem =
    items.find((i) => i.category === "event") || items[2] || items[0];
  const newsItem =
    items.find((i) => i.category === "update") || items[1] || items[0];

  const openCard = (item: HeroFeedItem | undefined) => {
    if (!item) return;
    onSelect(item.id);
    setReaderItem(item);
  };

  return (
    <>
      <section
        className="aaa-floating-cards"
        aria-label={isVi ? "Sự kiện & Tin mới" : "Events & News"}
      >
        {/* Card 1: SỰ KIỆN SẮP TỚI (Cyber Cyan accent) */}
        {eventItem && (
          <article
            className="aaa-float-card card-event"
            onClick={() => openCard(eventItem)}
            role="button"
            tabIndex={0}
            onKeyDown={(e) => {
              if (e.key === "Enter" || e.key === " ") {
                e.preventDefault();
                openCard(eventItem);
              }
            }}
          >
            <div className="aaa-card-head">
              <span className="aaa-card-kicker cyan">
                <Calendar size={12} strokeWidth={2.4} />
                <span>{isVi ? "SỰ KIỆN SẮP TỚI" : "UPCOMING EVENT"}</span>
              </span>
              <span className="aaa-card-date">{eventItem.date}</span>
            </div>
            <h3 className="aaa-card-title">
              {isVi ? eventItem.titleVi : eventItem.titleEn}
            </h3>
            <p className="aaa-card-desc">
              {isVi ? eventItem.subtitleVi : eventItem.subtitleEn}
            </p>
            <div className="aaa-card-foot">
              <span>{isVi ? "Xem chi tiết" : "Read details"}</span>
              <ArrowUpRight size={14} />
            </div>
          </article>
        )}

        {/* Card 2: TIN MỚI (Neon Orange accent) */}
        {newsItem && (
          <article
            className="aaa-float-card card-news"
            onClick={() => openCard(newsItem)}
            role="button"
            tabIndex={0}
            onKeyDown={(e) => {
              if (e.key === "Enter" || e.key === " ") {
                e.preventDefault();
                openCard(newsItem);
              }
            }}
          >
            <div className="aaa-card-head">
              <span className="aaa-card-kicker orange">
                <Sparkles size={12} strokeWidth={2.4} />
                <span>{isVi ? "TIN MỚI" : "LATEST NEWS"}</span>
              </span>
              <span className="aaa-card-date">{newsItem.date}</span>
            </div>
            <h3 className="aaa-card-title">
              {isVi ? newsItem.titleVi : newsItem.titleEn}
            </h3>
            <p className="aaa-card-desc">
              {isVi ? newsItem.subtitleVi : newsItem.subtitleEn}
            </p>
            <div className="aaa-card-foot">
              <span>{isVi ? "Đọc bản tin" : "Read patch notes"}</span>
              <ArrowUpRight size={14} />
            </div>
          </article>
        )}
      </section>

      {/* Full Article Reader Modal */}
      {readerItem && (
        <div
          className="glass-panel-backdrop"
          onClick={() => setReaderItem(null)}
          role="dialog"
          aria-modal="true"
        >
          <article
            className="glass-panel dfive-article-modal"
            onClick={(e) => e.stopPropagation()}
          >
            <div className="dfive-article-hero">
              <img
                src={readerItem.artwork}
                alt={isVi ? readerItem.titleVi : readerItem.titleEn}
                className="dfive-article-img"
              />
              <div className="dfive-article-hero-scrim" />
              <button
                type="button"
                className="icon-circle-btn dfive-article-close"
                onClick={() => setReaderItem(null)}
                aria-label="Close"
              >
                <X size={16} />
              </button>
              <div className="dfive-article-hero-meta">
                <span className="riot-card-badge">
                  {isVi ? readerItem.badgeVi : readerItem.badgeEn}
                </span>
                <span className="riot-card-date">{readerItem.date}</span>
              </div>
              <h2 className="dfive-article-title">
                {isVi ? readerItem.titleVi : readerItem.titleEn}
              </h2>
            </div>

            <div className="dfive-article-body">
              <p className="dfive-article-lead">
                {isVi ? readerItem.descriptionVi : readerItem.descriptionEn}
              </p>

              {(isVi ? readerItem.highlightsVi : readerItem.highlightsEn)
                .length > 0 && (
                <div className="dfive-article-highlights">
                  <h4>{isVi ? "Điểm nổi bật" : "Highlights"}</h4>
                  <ul>
                    {(isVi
                      ? readerItem.highlightsVi
                      : readerItem.highlightsEn
                    ).map((line, i) => (
                      <li key={i}>{line}</li>
                    ))}
                  </ul>
                </div>
              )}

              <div className="dfive-article-footer">
                <button
                  type="button"
                  className="glass-btn"
                  onClick={() => {
                    setReaderItem(null);
                    onViewMore();
                  }}
                >
                  {isVi ? "Xem tất cả bản tin" : "View all news"}
                </button>
                <button
                  type="button"
                  className="glass-btn primary"
                  onClick={() => setReaderItem(null)}
                >
                  {isVi ? "Đóng" : "Close"}
                </button>
              </div>
            </div>
          </article>
        </div>
      )}
    </>
  );
}

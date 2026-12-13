import { Home, Newspaper, Server, Settings } from "lucide-react";
import type { Language, NavTab } from "@/types/launcher";
import { getTranslations } from "@/i18n/translations";

interface LeftRailProps {
  activeTab: NavTab;
  language: Language;
  onSelectTab: (tab: NavTab) => void;
}

export function LeftRail({ activeTab, language, onSelectTab }: LeftRailProps) {
  const t = getTranslations(language);

  const items: Array<{ id: NavTab; label: string; icon: typeof Home }> = [
    { id: "home", label: t.nav.home, icon: Home },
    { id: "server", label: t.nav.server, icon: Server },
    { id: "updates", label: t.nav.updates, icon: Newspaper },
    { id: "settings", label: t.nav.settings, icon: Settings },
  ];

  return (
    <aside className="left-rail glass-pill" aria-label="Primary Navigation">
      <div className="rail-brand" title="DFive Launcher">
        <img
          src="/brand/dfive-icon.png"
          alt="DFive Logo"
          className="rail-brand-img"
        />
      </div>
      <div className="rail-divider" />
      {items.map((item) => {
        const Icon = item.icon;
        const isActive = activeTab === item.id;
        return (
          <button
            key={item.id}
            type="button"
            className={`rail-btn ${isActive ? "active" : ""}`}
            onClick={() => onSelectTab(item.id)}
            aria-label={item.label}
          >
            <Icon size={20} strokeWidth={2} />
            <span className="rail-tooltip">{item.label}</span>
          </button>
        );
      })}
    </aside>
  );
}

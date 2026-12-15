import { Home, Newspaper, Settings, Shield } from "lucide-react";
import type { Language, NavTab } from "@/types/launcher";
import { getTranslations } from "@/i18n/translations";

interface LeftRailProps {
  activeTab: NavTab;
  language: Language;
  iconLogoUrl?: string;
  brandName?: string;
  onSelectTab: (tab: NavTab) => void;
}

export function LeftRail({
  activeTab,
  language,
  iconLogoUrl,
  brandName,
  onSelectTab,
}: LeftRailProps) {
  const t = getTranslations(language);

  const items: Array<{ id: NavTab; label: string; icon: typeof Home }> = [
    { id: "home", label: t.nav.home, icon: Home },
    { id: "updates", label: t.nav.updates, icon: Newspaper },
    { id: "anticheat", label: t.nav.anticheat, icon: Shield },
    { id: "settings", label: t.nav.settings, icon: Settings },
  ];

  return (
    <aside className="left-rail glass-pill" aria-label="Primary Navigation">
      <div className="rail-brand" title={brandName || "DFive Launcher"}>
        <img
          src={iconLogoUrl || "/brand/dfive-icon.png"}
          alt={brandName || "DFive Logo"}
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

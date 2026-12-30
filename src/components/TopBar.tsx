import { Minus, X } from "lucide-react";
import type { Language } from "@/types/launcher";
import { windowClose, windowMinimize } from "@/services/tauriBridge";

interface TopBarProps {
  language: Language;
}

export function TopBar({ language }: TopBarProps) {
  return (
    <header className="aaa-top-window-bar">
      <div className="riot-win-controls">
        <button
          type="button"
          className="riot-win-btn"
          onClick={() => void windowMinimize()}
          aria-label="Minimize"
          title={language === "vi" ? "Thu nhỏ" : "Minimize"}
        >
          <Minus size={14} strokeWidth={2.2} />
        </button>
        <button
          type="button"
          className="riot-win-btn close"
          onClick={() => void windowClose()}
          aria-label="Close"
          title={language === "vi" ? "Đóng" : "Close"}
        >
          <X size={14} strokeWidth={2.2} />
        </button>
      </div>
    </header>
  );
}

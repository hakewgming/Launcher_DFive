import React, { useEffect, useMemo, useRef, useState } from "react";
import { Copy, Play, RefreshCw, Send, ShieldAlert, ShieldCheck, Trash2, X } from "lucide-react";
import type {
  AntiCheatCategory,
  AntiCheatLevel,
  AntiCheatLogEntry,
  Language,
} from "@/types/launcher";
import {
  clearAntiCheatLogs,
  exportAntiCheatLogs,
  getAntiCheatLogs,
  listenAntiCheatLogs,
  runAntiCheatScan,
  sendAntiCheatReport,
  startAntiCheatWatchdog,
  stopAntiCheatWatchdog,
} from "@/services/tauriBridge";

interface AntiCheatConsoleProps {
  language: Language;
  gtaPath: string;
  clientPath: string;
  username?: string;
  relayUrl?: string;
  onClose: () => void;
  onToast?: (msg: string) => void;
}

const LEVEL_COLORS: Record<AntiCheatLevel, string> = {
  INFO: "#38bdf8",
  WARN: "#facc15",
  ALERT: "#fb923c",
  CRITICAL: "#f87171",
};

export const AntiCheatConsole: React.FC<AntiCheatConsoleProps> = ({
  language,
  gtaPath,
  clientPath,
  username,
  relayUrl,
  onClose,
  onToast,
}) => {
  const [logs, setLogs] = useState<AntiCheatLogEntry[]>([]);
  const [levelFilter, setLevelFilter] = useState<AntiCheatLevel | "ALL">("ALL");
  const [categoryFilter, setCategoryFilter] = useState<AntiCheatCategory | "ALL">("ALL");
  const [search, setSearch] = useState("");
  const [autoScroll, setAutoScroll] = useState(true);
  const [scanning, setScanning] = useState(false);
  const [watchdogOn, setWatchdogOn] = useState(false);
  const [statusText, setStatusText] = useState<
    "Protected" | "Scanning" | "Violation Detected"
  >("Protected");
  const listRef = useRef<HTMLDivElement | null>(null);

  const isVi = language === "vi";

  useEffect(() => {
    let unlisten: (() => void) | undefined;

    void getAntiCheatLogs().then((initial) => {
      setLogs(initial);
      if (initial.some((l) => l.level === "CRITICAL")) {
        setStatusText("Violation Detected");
      }
    });

    void listenAntiCheatLogs((entry) => {
      setLogs((prev) => [...prev.slice(-499), entry]);
      if (entry.level === "CRITICAL") {
        setStatusText("Violation Detected");
      }
    }).then((fn) => {
      unlisten = fn;
    });

    return () => {
      if (unlisten) unlisten();
    };
  }, []);

  useEffect(() => {
    if (autoScroll && listRef.current) {
      listRef.current.scrollTop = listRef.current.scrollHeight;
    }
  }, [logs, autoScroll]);

  const filteredLogs = useMemo(() => {
    const q = search.trim().toLowerCase();
    return logs.filter((entry) => {
      if (levelFilter !== "ALL" && entry.level !== levelFilter) return false;
      if (categoryFilter !== "ALL" && entry.category !== categoryFilter) return false;
      if (
        q &&
        !entry.message.toLowerCase().includes(q) &&
        !(entry.details ?? "").toLowerCase().includes(q)
      ) {
        return false;
      }
      return true;
    });
  }, [logs, levelFilter, categoryFilter, search]);

  const handleManualScan = async () => {
    setScanning(true);
    setStatusText("Scanning");
    try {
      const result = await runAntiCheatScan(gtaPath, clientPath);
      setStatusText(result.blocked ? "Violation Detected" : "Protected");
      onToast?.(result.summary);
    } catch (err) {
      onToast?.(err instanceof Error ? err.message : String(err));
    } finally {
      setScanning(false);
    }
  };

  const handleToggleWatchdog = async () => {
    if (watchdogOn) {
      await stopAntiCheatWatchdog();
      setWatchdogOn(false);
      onToast?.(isVi ? "Đã tắt giám sát thời gian thực." : "Runtime watchdog stopped.");
    } else {
      await startAntiCheatWatchdog();
      setWatchdogOn(true);
      onToast?.(isVi ? "Đã bật giám sát Anti-Cheat thời gian thực." : "Runtime watchdog started.");
    }
  };

  const handleClear = async () => {
    await clearAntiCheatLogs();
    setLogs([]);
    setStatusText("Protected");
  };

  const handleExport = async () => {
    const json = await exportAntiCheatLogs();
    await navigator.clipboard.writeText(json);
    onToast?.(isVi ? "Đã sao chép log Anti-Cheat (JSON)." : "Copied Anti-Cheat JSON logs.");
  };

  const handleSendReport = async () => {
    const latestCritical =
      [...logs].reverse().find((l) => l.level === "CRITICAL" || l.level === "ALERT") ??
      logs[logs.length - 1];
    if (!latestCritical) return;
    try {
      const sent = await sendAntiCheatReport({
        relayUrl,
        username,
        level: latestCritical.level,
        category: latestCritical.category,
        message: latestCritical.message,
        details: latestCritical.details ?? undefined,
      });
      onToast?.(
        sent
          ? isVi
            ? "Đã gửi báo cáo Anti-Cheat lên máy chủ."
            : "Anti-Cheat report sent to backend relay."
          : isVi
          ? "Báo cáo đang trong thời gian chờ (cooldown)."
          : "Report skipped (cooldown active)."
      );
    } catch (err) {
      onToast?.(err instanceof Error ? err.message : String(err));
    }
  };

  return (
    <div className="glass-panel-backdrop" onClick={onClose}>
      <div className="glass-panel" onClick={(e) => e.stopPropagation()}>
        <div className="panel-header">
          <div>
            <h2 className="panel-title" style={{ display: "flex", alignItems: "center", gap: 8 }}>
              {statusText === "Violation Detected" ? (
                <ShieldAlert size={20} color="#f87171" />
              ) : (
                <ShieldCheck size={20} color="#34d399" />
              )}
              <span>DFive Anti-Cheat & Console</span>
            </h2>
            <p className="panel-subtitle">
              {isVi
                ? "Kiểm tra toàn vẹn GTA V / Client, chặn Lua Executor, Mod Menu và giám sát thời gian thực."
                : "Integrity verification, Lua Executor & Mod Menu detection, and real-time runtime watchdog."}
            </p>
          </div>
          <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
            <span
              style={{
                padding: "4px 10px",
                borderRadius: 999,
                fontSize: 12,
                fontWeight: 600,
                background:
                  statusText === "Violation Detected"
                    ? "rgba(248,113,113,0.18)"
                    : statusText === "Scanning"
                    ? "rgba(250,204,21,0.18)"
                    : "rgba(52,211,153,0.18)",
                color:
                  statusText === "Violation Detected"
                    ? "#f87171"
                    : statusText === "Scanning"
                    ? "#facc15"
                    : "#34d399",
              }}
            >
              {statusText}
            </span>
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

        <div className="panel-body" style={{ display: "flex", flexDirection: "column", gap: 12 }}>
          <div style={{ display: "flex", gap: 8, flexWrap: "wrap", alignItems: "center" }}>
            <button
              type="button"
              className="glass-btn primary"
              onClick={() => void handleManualScan()}
              disabled={scanning}
            >
              <RefreshCw size={14} />
              <span>{scanning ? (isVi ? "Đang quét..." : "Scanning...") : isVi ? "Quét hệ thống" : "Run Manual Scan"}</span>
            </button>

            <button
              type="button"
              className="glass-btn"
              onClick={() => void handleToggleWatchdog()}
            >
              <Play size={14} />
              <span>
                {watchdogOn
                  ? isVi
                    ? "Tắt Watchdog"
                    : "Stop Watchdog"
                  : isVi
                  ? "Bật Watchdog"
                  : "Start Watchdog"}
              </span>
            </button>

            <button
              type="button"
              className="glass-btn"
              onClick={() => void handleSendReport()}
              disabled={logs.length === 0}
            >
              <Send size={14} />
              <span>{isVi ? "Gửi báo cáo" : "Send Report"}</span>
            </button>

            <button
              type="button"
              className="glass-btn"
              onClick={() => void handleExport()}
              disabled={logs.length === 0}
            >
              <Copy size={14} />
              <span>{isVi ? "Sao chép JSON" : "Copy JSON"}</span>
            </button>

            <button
              type="button"
              className="glass-btn"
              onClick={() => void handleClear()}
            >
              <Trash2 size={14} />
              <span>{isVi ? "Xóa log" : "Clear"}</span>
            </button>
          </div>

          <div style={{ display: "flex", gap: 8, flexWrap: "wrap", alignItems: "center" }}>
            <select
              value={levelFilter}
              onChange={(e) => setLevelFilter(e.target.value as AntiCheatLevel | "ALL")}
              className="glass-input"
              style={{ width: "auto" }}
            >
              <option value="ALL">{isVi ? "Tất cả mức độ" : "All Levels"}</option>
              <option value="INFO">INFO</option>
              <option value="WARN">WARN</option>
              <option value="ALERT">ALERT</option>
              <option value="CRITICAL">CRITICAL</option>
            </select>

            <select
              value={categoryFilter}
              onChange={(e) => setCategoryFilter(e.target.value as AntiCheatCategory | "ALL")}
              className="glass-input"
              style={{ width: "auto" }}
            >
              <option value="ALL">{isVi ? "Tất cả danh mục" : "All Categories"}</option>
              <option value="INTEGRITY">INTEGRITY</option>
              <option value="PROCESS">PROCESS</option>
              <option value="MEMORY">MEMORY</option>
              <option value="NETWORK">NETWORK</option>
              <option value="EXPLOIT">EXPLOIT</option>
              <option value="SYSTEM">SYSTEM</option>
            </select>

            <input
              type="text"
              className="glass-input"
              placeholder={isVi ? "Tìm kiếm log..." : "Search logs..."}
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              style={{ flex: 1, minWidth: 160 }}
            />

            <label style={{ display: "flex", alignItems: "center", gap: 6, fontSize: 12.5 }}>
              <input
                type="checkbox"
                checked={autoScroll}
                onChange={(e) => setAutoScroll(e.target.checked)}
              />
              Auto-scroll
            </label>
          </div>

          <div
            ref={listRef}
            style={{
              height: 320,
              overflowY: "auto",
              background: "rgba(6, 9, 15, 0.85)",
              borderRadius: 10,
              padding: 12,
              border: "1px solid rgba(255,255,255,0.08)",
              fontFamily: "ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace",
              fontSize: 12,
            }}
          >
            {filteredLogs.length === 0 ? (
              <div style={{ color: "#64748b" }}>
                {isVi ? "Chưa có log Anti-Cheat nào được ghi nhận." : "No anti-cheat logs recorded."}
              </div>
            ) : (
              filteredLogs.map((entry) => (
                <div key={entry.id} style={{ marginBottom: 5, lineHeight: 1.45 }}>
                  <span style={{ color: "#64748b" }}>
                    [{new Date(entry.timestamp).toLocaleTimeString()}]
                  </span>{" "}
                  <span style={{ color: LEVEL_COLORS[entry.level], fontWeight: 700 }}>
                    [{entry.level}]
                  </span>{" "}
                  <span style={{ color: "#94a3b8" }}>[{entry.category}]</span>{" "}
                  <span style={{ color: "#e2e8f0" }}>{entry.message}</span>
                  {entry.details && (
                    <span style={{ color: "#94a3b8" }}> — {entry.details}</span>
                  )}
                </div>
              ))
            )}
          </div>
        </div>
      </div>
    </div>
  );
};

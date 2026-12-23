import React, { useState } from "react";
import { ExternalLink, RefreshCw, Square, X } from "lucide-react";
import { TRANSLATIONS } from "../i18n";
import { AppLocale, DevPortEntry } from "../types/media";

interface DevPortsPanelProps {
  locale: AppLocale;
  ports: DevPortEntry[];
  onOpenPort: (port: number) => void;
  onKillPort: (pid: number) => Promise<void> | void;
  onRefresh: () => void;
  onClose: () => void;
}

export const DevPortsPanel: React.FC<DevPortsPanelProps> = ({
  locale,
  ports,
  onOpenPort,
  onKillPort,
  onRefresh,
  onClose,
}) => {
  const t = TRANSLATIONS[locale].ports;
  const [killingPid, setKillingPid] = useState<number | null>(null);

  const handleKill = async (e: React.MouseEvent, pid: number) => {
    e.stopPropagation();
    setKillingPid(pid);
    await onKillPort(pid);
    window.setTimeout(() => setKillingPid(null), 500);
  };

  return (
    <div
      className="view-clipboard"
      onClick={(e) => e.stopPropagation()}
      onPointerDown={(e) => e.stopPropagation()}
    >
      <div className="cb-topbar">
        <div className="cb-heading">
          <span className="cb-title">{t.title}</span>
          {ports.length > 0 && (
            <span className="cb-pill-count">{ports.length}</span>
          )}
        </div>

        <div className="cb-actions">
          <button
            type="button"
            className="cb-icon-btn"
            onClick={onRefresh}
            title={t.refreshTitle}
          >
            <RefreshCw size={12} />
          </button>
          <button
            type="button"
            className="cb-icon-btn"
            onClick={onClose}
            title={t.closeTitle}
          >
            <X size={13} />
          </button>
        </div>
      </div>

      <div className="cb-list">
        {ports.length === 0 ? (
          <div className="cb-empty">{t.empty}</div>
        ) : (
          ports.map((entry) => {
            const isKilling = killingPid === entry.pid;
            return (
              <div
                key={`${entry.port}-${entry.pid}`}
                className="cb-row"
                onClick={() => onOpenPort(entry.port)}
                role="button"
                tabIndex={0}
                onKeyDown={(e) => {
                  if (e.key === "Enter" || e.key === " ") {
                    e.preventDefault();
                    onOpenPort(entry.port);
                  }
                }}
                title={t.openBrowserTitle(entry.port)}
              >
                <span className="port-live-dot" aria-hidden="true" />
                <span className="port-number">:{entry.port}</span>
                <span className="cb-text port-label">
                  {entry.label}
                  <span className="port-proc"> · {entry.processName}</span>
                </span>

                <div className="cb-row-right">
                  {isKilling ? (
                    <span className="port-killed-tag">{t.killed}</span>
                  ) : (
                    <>
                      <span className="cb-time">PID {entry.pid}</span>
                      <span className="cb-copy-hint" aria-hidden="true">
                        <ExternalLink size={11} />
                      </span>
                      <button
                        type="button"
                        className="cb-row-del"
                        onClick={(e) => handleKill(e, entry.pid)}
                        title={t.killTitle(entry.processName)}
                      >
                        <Square size={10} fill="currentColor" />
                      </button>
                    </>
                  )}
                </div>
              </div>
            );
          })
        )}
      </div>
    </div>
  );
};

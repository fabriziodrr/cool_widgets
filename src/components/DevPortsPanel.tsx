import React, { useEffect, useRef, useState } from "react";
import { Check, Copy, ExternalLink, RefreshCw, Square, X } from "lucide-react";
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
  const [confirmPid, setConfirmPid] = useState<number | null>(null);
  const [copiedPort, setCopiedPort] = useState<number | null>(null);
  const confirmTimerRef = useRef<number | null>(null);
  const copyTimerRef = useRef<number | null>(null);

  useEffect(() => {
    return () => {
      if (confirmTimerRef.current) window.clearTimeout(confirmTimerRef.current);
      if (copyTimerRef.current) window.clearTimeout(copyTimerRef.current);
    };
  }, []);

  const handleCopyUrl = (e: React.MouseEvent, port: number) => {
    e.stopPropagation();
    const url = `http://localhost:${port}`;
    navigator.clipboard?.writeText(url).catch(() => {});
    setCopiedPort(port);
    if (copyTimerRef.current) window.clearTimeout(copyTimerRef.current);
    copyTimerRef.current = window.setTimeout(() => setCopiedPort(null), 900);
  };

  const handleKillClick = async (e: React.MouseEvent, pid: number) => {
    e.stopPropagation();
    if (confirmPid !== pid) {
      setConfirmPid(pid);
      if (confirmTimerRef.current) window.clearTimeout(confirmTimerRef.current);
      confirmTimerRef.current = window.setTimeout(() => setConfirmPid(null), 2600);
      return;
    }
    if (confirmTimerRef.current) {
      window.clearTimeout(confirmTimerRef.current);
      confirmTimerRef.current = null;
    }
    setConfirmPid(null);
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
            const isConfirming = confirmPid === entry.pid;
            const isCopied = copiedPort === entry.port;
            return (
              <div
                key={`${entry.port}-${entry.pid}`}
                className={`cb-row ${isCopied ? "is-copied" : ""}`}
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
                  ) : isCopied ? (
                    <span className="cb-copied-tag">
                      <Check size={10} style={{ verticalAlign: "-1px", marginRight: 2 }} />
                      {t.copiedUrl}
                    </span>
                  ) : isConfirming ? (
                    <button
                      type="button"
                      className="port-confirm-kill-btn"
                      onClick={(e) => handleKillClick(e, entry.pid)}
                      title={t.confirmKillTitle(entry.processName)}
                    >
                      {t.confirmKill}
                    </button>
                  ) : (
                    <>
                      <span className="cb-time">PID {entry.pid}</span>
                      <button
                        type="button"
                        className="cb-row-action"
                        onClick={(e) => handleCopyUrl(e, entry.port)}
                        title={t.copyUrlTitle(entry.port)}
                      >
                        <Copy size={11} />
                      </button>
                      <span className="cb-copy-hint" aria-hidden="true">
                        <ExternalLink size={11} />
                      </span>
                      <button
                        type="button"
                        className="cb-row-del"
                        onClick={(e) => handleKillClick(e, entry.pid)}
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

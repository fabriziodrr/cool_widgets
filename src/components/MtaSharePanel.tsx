import React, { useEffect } from "react";
import {
  Archive,
  Check,
  Radio,
  RefreshCw,
  Send,
  Smartphone,
  Wifi,
  X,
} from "lucide-react";
import { TRANSLATIONS } from "../i18n";
import {
  AppLocale,
  MtaCapabilities,
  MtaDevice,
  MtaTransferState,
  ShelfItem,
} from "../types/media";

interface MtaSharePanelProps {
  locale: AppLocale;
  devices: MtaDevice[];
  transfer: MtaTransferState;
  capabilities: MtaCapabilities;
  shelfItems: ShelfItem[];
  targetShelfId: number | null;
  droppedFiles: { paths: string[]; names: string[] } | null;
  onClearDropped: () => void;
  onStartScan: () => void;
  onRestartScan: () => void;
  onStopScan: () => void;
  onSendToDevice: (bleAddress: number) => void;
  onCancelTransfer: () => void;
  onDismissTransfer: () => void;
  onOpenShelf: () => void;
  onClose: () => void;
}

function formatRssiBars(rssi: number): string {
  if (rssi >= -55) return "●●●";
  if (rssi >= -72) return "●●○";
  return "●○○";
}

export const MtaSharePanel: React.FC<MtaSharePanelProps> = ({
  locale,
  devices,
  transfer,
  capabilities,
  shelfItems,
  targetShelfId,
  droppedFiles,
  onClearDropped,
  onStartScan,
  onRestartScan,
  onStopScan,
  onSendToDevice,
  onCancelTransfer,
  onDismissTransfer,
  onOpenShelf,
  onClose,
}) => {
  const t = TRANSLATIONS[locale].mta;

  useEffect(() => {
    onStartScan();
    return () => {
      onStopScan();
    };
  }, [onStartScan, onStopScan]);

  const hasDropped = Boolean(droppedFiles && droppedFiles.paths.length > 0);
  const targetItem =
    !hasDropped && targetShelfId !== null
      ? shelfItems.find((i) => i.id === targetShelfId) ?? null
      : null;
  const payloadCount = hasDropped
    ? droppedFiles!.paths.length
    : targetItem
      ? 1
      : shelfItems.length;
  const payloadLabel = hasDropped
    ? droppedFiles!.paths.length === 1
      ? droppedFiles!.names[0] || droppedFiles!.paths[0]
      : t.droppedReady(droppedFiles!.paths.length)
    : targetItem
      ? targetItem.name
      : shelfItems.length === 1
        ? shelfItems[0].name
        : shelfItems.length > 1
          ? t.filesReady(shelfItems.length)
          : "";

  const isBusy = [
    "preparing",
    "starting_ap",
    "connecting_ble",
    "waiting_accept",
    "transferring",
  ].includes(transfer.status);

  const showTransferBanner = transfer.status !== "idle";

  return (
    <div
      className="view-clipboard"
      onClick={(e) => e.stopPropagation()}
      onPointerDown={(e) => e.stopPropagation()}
    >
      <div className="cb-topbar">
        <div className="cb-heading">
          <span className="cb-title">{t.title}</span>
          {capabilities.supported && (
            <span className="mta-live-dot" title={t.scanningHint} />
          )}
          {devices.length > 0 && (
            <span className="cb-pill-count">{devices.length}</span>
          )}
        </div>

        <div className="cb-actions">
          {capabilities.supported && (
            <button
              type="button"
              className="cb-icon-btn"
              onClick={onRestartScan}
              title={t.rescanTitle}
            >
              <RefreshCw size={12} />
            </button>
          )}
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

      {/* Selected file(s) bar */}
      <div className="mta-payload-bar">
        {payloadCount > 0 ? (
          <>
            <Send size={11} className="mta-payload-ico" />
            <span className="mta-payload-text" title={payloadLabel}>
              {payloadLabel}
            </span>
            {hasDropped && (
              <button
                type="button"
                className="mta-payload-clear"
                onClick={onClearDropped}
                title={t.clearDroppedTitle}
              >
                <X size={11} />
              </button>
            )}
          </>
        ) : (
          <button
            type="button"
            className="mta-empty-shelf-btn"
            onClick={onOpenShelf}
          >
            <Archive size={11} />
            <span>{t.noFilesHint}</span>
          </button>
        )}
      </div>

      {/* Active transfer status & progress */}
      {showTransferBanner && (
        <div className={`mta-status-card is-${transfer.status}`}>
          <div className="mta-status-top">
            <span className="mta-status-msg">
              {transfer.status === "done" && <Check size={12} />}
              <span>{transfer.message || transfer.status}</span>
            </span>
            {isBusy ? (
              <button
                type="button"
                className="mta-cancel-link"
                onClick={onCancelTransfer}
              >
                {t.cancel}
              </button>
            ) : (
              <button
                type="button"
                className="mta-payload-clear"
                onClick={onDismissTransfer}
                title={t.dismissStatusTitle}
              >
                <X size={11} />
              </button>
            )}
          </div>
          {(transfer.status === "transferring" ||
            transfer.status === "waiting_accept" ||
            transfer.status === "starting_ap" ||
            transfer.status === "connecting_ble") && (
            <div className="mta-progress-track">
              <div
                className={`mta-progress-fill ${
                  transfer.status !== "transferring" ? "is-indeterminate" : ""
                }`}
                style={{
                  width:
                    transfer.status === "transferring"
                      ? `${Math.max(4, Math.round(transfer.progress * 100))}%`
                      : "38%",
                }}
              />
            </div>
          )}
        </div>
      )}

      {/* Discovered nearby MTA phones */}
      <div className="cb-list">
        {!capabilities.supported ? (
          <div className="cb-empty">{capabilities.note}</div>
        ) : devices.length === 0 ? (
          <div className="mta-empty-wrap">
            <Radio size={15} className="mta-scan-ico" />
            <div className="mta-empty-title">{t.scanningTitle}</div>
            <div className="mta-empty-sub">{t.enablePhoneHint}</div>
          </div>
        ) : (
          devices.map((dev) => {
            const disabled = payloadCount === 0 || isBusy;
            return (
              <div
                key={dev.id}
                className={`cb-row mta-dev-row ${disabled ? "is-disabled" : ""}`}
                onClick={() => {
                  if (!disabled) onSendToDevice(dev.bleAddress);
                }}
                role="button"
                tabIndex={disabled ? -1 : 0}
                onKeyDown={(e) => {
                  if (!disabled && (e.key === "Enter" || e.key === " ")) {
                    e.preventDefault();
                    onSendToDevice(dev.bleAddress);
                  }
                }}
                title={
                  payloadCount === 0
                    ? t.noFilesHint
                    : t.clickToSend(dev.name)
                }
              >
                <span className={`cb-kind-ico mta-brand-${dev.brandKey}`}>
                  <Smartphone size={12} />
                </span>

                <div className="mta-dev-meta">
                  <span className="cb-text">{dev.name}</span>
                  <span className="mta-dev-sub">
                    <span>{dev.brand}</span>
                    {dev.supports5ghz && (
                      <>
                        <span>·</span>
                        <Wifi size={9} />
                        <span>5GHz</span>
                      </>
                    )}
                  </span>
                </div>

                <div className="cb-row-right">
                  <span className="mta-rssi" title={`${dev.rssi} dBm`}>
                    {formatRssiBars(dev.rssi)}
                  </span>
                  {!disabled && (
                    <span className="mta-send-chip">{t.send}</span>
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

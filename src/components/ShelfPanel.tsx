import React, { useRef, useState } from "react";
import {
  Archive,
  Check,
  Copy,
  ExternalLink,
  File,
  FileCode,
  FileText,
  Film,
  Folder,
  FolderOpen,
  Image,
  Laptop,
  Music,
  Radio,
  Share2,
  Trash2,
  X,
} from "lucide-react";
import { TRANSLATIONS } from "../i18n";
import { AppLocale, ShelfItem } from "../types/media";

interface ShelfPanelProps {
  locale: AppLocale;
  items: ShelfItem[];
  onCopyFile: (id: number) => Promise<void> | void;
  onCopyAll: () => Promise<void> | void;
  onStartDrag: (id: number) => void;
  onOpenFile: (id: number) => void;
  onSendQuickShare: (id: number) => void;
  onSendAllQuickShare: () => void;
  onShareNearby: (id: number) => void;
  onShareAllNearby: () => void;
  onShareMta: (id: number) => void;
  onShareAllMta: () => void;
  onRevealFile: (id: number) => void;
  onRemove: (id: number) => void;
  onClear: () => void;
  onClose: () => void;
}

function formatSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(0)} KB`;
  if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  return `${(bytes / (1024 * 1024 * 1024)).toFixed(2)} GB`;
}

function renderFileIcon(item: ShelfItem) {
  if (item.isDir) return <Folder size={13} />;
  const ext = item.ext.toLowerCase();
  if (["png", "jpg", "jpeg", "webp", "gif", "svg", "bmp", "ico"].includes(ext)) {
    return <Image size={13} />;
  }
  if (["mp4", "mkv", "mov", "avi", "webm"].includes(ext)) {
    return <Film size={13} />;
  }
  if (["mp3", "wav", "flac", "ogg", "m4a"].includes(ext)) {
    return <Music size={13} />;
  }
  if (["zip", "rar", "7z", "tar", "gz"].includes(ext)) {
    return <Archive size={13} />;
  }
  if (
    ["rs", "ts", "tsx", "js", "jsx", "py", "go", "json", "toml", "css", "html", "sh", "ps1"].includes(
      ext
    )
  ) {
    return <FileCode size={13} />;
  }
  if (["txt", "md", "pdf", "doc", "docx", "csv"].includes(ext)) {
    return <FileText size={13} />;
  }
  return <File size={13} />;
}

export const ShelfPanel: React.FC<ShelfPanelProps> = ({
  locale,
  items,
  onCopyFile,
  onCopyAll,
  onStartDrag,
  onOpenFile,
  onSendQuickShare,
  onSendAllQuickShare,
  onShareNearby,
  onShareAllNearby,
  onShareMta,
  onShareAllMta,
  onRevealFile,
  onRemove,
  onClear,
  onClose,
}) => {
  const t = TRANSLATIONS[locale].shelf;
  const [copiedId, setCopiedId] = useState<number | "all" | null>(null);
  const dragStartRef = useRef<{
    id: number;
    x: number;
    y: number;
    started: boolean;
  } | null>(null);
  const suppressClickRef = useRef(false);

  const handleRowPointerDown = (e: React.PointerEvent<HTMLDivElement>, id: number) => {
    if (e.button !== 0) return;
    if ((e.target as HTMLElement).closest("button")) return;
    e.stopPropagation();
    dragStartRef.current = {
      id,
      x: e.clientX,
      y: e.clientY,
      started: false,
    };
  };

  const handleRowPointerMove = (e: React.PointerEvent<HTMLDivElement>) => {
    const d = dragStartRef.current;
    if (!d || d.started) return;
    const dx = e.clientX - d.x;
    const dy = e.clientY - d.y;
    if (Math.hypot(dx, dy) >= 6) {
      d.started = true;
      suppressClickRef.current = true;
      dragStartRef.current = null;
      onStartDrag(d.id);
      window.setTimeout(() => {
        suppressClickRef.current = false;
      }, 300);
    }
  };

  const handleRowPointerUp = () => {
    dragStartRef.current = null;
  };

  const handleCopyOne = async (id: number) => {
    setCopiedId(id);
    await onCopyFile(id);
    window.setTimeout(() => {
      setCopiedId(null);
      onClose();
    }, 520);
  };

  const handleCopyAll = async () => {
    setCopiedId("all");
    await onCopyAll();
    window.setTimeout(() => {
      setCopiedId(null);
      onClose();
    }, 520);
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
          {items.length > 0 && (
            <span className="cb-pill-count">{items.length}</span>
          )}
        </div>

        <div className="cb-actions">
          {items.length > 1 && (
            <>
              <button
                type="button"
                className="cb-icon-btn"
                onClick={onShareAllMta}
                title={t.shareAllMtaTitle}
              >
                <Radio size={12} />
              </button>
              <button
                type="button"
                className="cb-icon-btn"
                onClick={onShareAllNearby}
                title={t.shareAllNearbyTitle}
              >
                <Laptop size={12} />
              </button>
              <button
                type="button"
                className="cb-icon-btn"
                onClick={onSendAllQuickShare}
                title={t.shareAllQuickShareTitle}
              >
                <Share2 size={12} />
              </button>
              <button
                type="button"
                className="cb-icon-btn"
                onClick={handleCopyAll}
                title={t.copyAllTitle}
              >
                {copiedId === "all" ? (
                  <Check size={12} color="#6ee7b7" />
                ) : (
                  <Copy size={12} />
                )}
              </button>
            </>
          )}
          {items.length > 0 && (
            <button
              type="button"
              className="cb-icon-btn cb-danger-btn"
              onClick={onClear}
              title={t.clearTitle}
            >
              <Trash2 size={12} />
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

      <div className="cb-list">
        {items.length === 0 ? (
          <div className="cb-empty">{t.empty}</div>
        ) : (
          items.map((item) => {
            const isCopied = copiedId === item.id;
            return (
              <div
                key={item.id}
                className={`cb-row ${isCopied ? "is-copied" : ""}`}
                draggable={false}
                onPointerDown={(e) => handleRowPointerDown(e, item.id)}
                onPointerMove={handleRowPointerMove}
                onPointerUp={handleRowPointerUp}
                onPointerCancel={handleRowPointerUp}
                onClick={() => {
                  if (suppressClickRef.current) return;
                  handleCopyOne(item.id);
                }}
                role="button"
                tabIndex={0}
                onKeyDown={(e) => {
                  if (e.key === "Enter" || e.key === " ") {
                    e.preventDefault();
                    handleCopyOne(item.id);
                  }
                }}
                title={t.clickToCopy}
              >
                <span className="cb-kind-ico kind-command">
                  {isCopied ? (
                    <Check size={12} strokeWidth={2.6} />
                  ) : (
                    renderFileIcon(item)
                  )}
                </span>

                <span className="cb-text">{item.name}</span>

                <div className="cb-row-right">
                  {isCopied ? (
                    <span className="cb-copied-tag">{t.copied}</span>
                  ) : (
                    <>
                      <span className="cb-time">
                        {item.isDir ? t.folderLabel : formatSize(item.sizeBytes)}
                      </span>
                      <button
                        type="button"
                        className="cb-row-action"
                        onClick={(e) => {
                          e.stopPropagation();
                          onShareMta(item.id);
                        }}
                        title={t.sendMtaTitle}
                      >
                        <Radio size={11} />
                      </button>
                      <button
                        type="button"
                        className="cb-row-action"
                        onClick={(e) => {
                          e.stopPropagation();
                          onShareNearby(item.id);
                        }}
                        title={t.sendNearbyTitle}
                      >
                        <Laptop size={11} />
                      </button>
                      <button
                        type="button"
                        className="cb-row-action"
                        onClick={(e) => {
                          e.stopPropagation();
                          onSendQuickShare(item.id);
                        }}
                        title={t.sendAndroidTitle}
                      >
                        <Share2 size={11} />
                      </button>
                      <button
                        type="button"
                        className="cb-row-action"
                        onClick={(e) => {
                          e.stopPropagation();
                          onOpenFile(item.id);
                        }}
                        title={t.openFileTitle}
                      >
                        <ExternalLink size={11} />
                      </button>
                      <button
                        type="button"
                        className="cb-row-action"
                        onClick={(e) => {
                          e.stopPropagation();
                          onRevealFile(item.id);
                        }}
                        title={t.revealTitle}
                      >
                        <FolderOpen size={11} />
                      </button>
                      <button
                        type="button"
                        className="cb-row-del"
                        onClick={(e) => {
                          e.stopPropagation();
                          onRemove(item.id);
                        }}
                        title={t.removeTitle}
                      >
                        <X size={11} />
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

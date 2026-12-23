import React, { useMemo, useState } from "react";
import { Check, ClipboardList, Search, Trash2, X } from "lucide-react";
import { ClipboardEntry } from "../types/media";

interface ClipboardPanelProps {
  items: ClipboardEntry[];
  onCopy: (id: number) => void;
  onDelete: (id: number) => void;
  onClear: () => void;
  onClose: () => void;
}

function formatRelative(ms: number): string {
  const diffSec = Math.max(0, Math.floor((Date.now() - ms) / 1000));
  if (diffSec < 45) return "ora";
  const mins = Math.floor(diffSec / 60);
  if (mins < 60) return `${mins}m fa`;
  const hrs = Math.floor(mins / 60);
  if (hrs < 24) return `${hrs}h fa`;
  return new Date(ms).toLocaleTimeString("it-IT", {
    hour: "2-digit",
    minute: "2-digit",
  });
}

export const ClipboardPanel: React.FC<ClipboardPanelProps> = ({
  items,
  onCopy,
  onDelete,
  onClear,
  onClose,
}) => {
  const [query, setQuery] = useState("");
  const [copiedId, setCopiedId] = useState<number | null>(null);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return items;
    return items.filter(
      (item) =>
        item.text.toLowerCase().includes(q) ||
        item.preview.toLowerCase().includes(q)
    );
  }, [items, query]);

  const handleSelect = (id: number) => {
    setCopiedId(id);
    onCopy(id);
    window.setTimeout(() => {
      setCopiedId(null);
      onClose();
    }, 550);
  };

  return (
    <div
      className="view-clipboard"
      onClick={(e) => e.stopPropagation()}
      onPointerDown={(e) => e.stopPropagation()}
    >
      <div className="clipboard-header">
        <div className="clipboard-title-wrap">
          <ClipboardList size={14} />
          <span>Appunti</span>
          {items.length > 0 && (
            <span className="clipboard-count">{items.length}</span>
          )}
        </div>

        <div className="clipboard-header-actions">
          {items.length > 0 && (
            <button
              type="button"
              className="clipboard-clear-btn"
              onClick={onClear}
              title="Svuota cronologia appunti"
            >
              <Trash2 size={11} />
              <span>Svuota</span>
            </button>
          )}
          <button
            type="button"
            className="settings-close-btn"
            onClick={onClose}
            title="Chiudi (Esc)"
          >
            <X size={13} />
            <span>Fatto</span>
          </button>
        </div>
      </div>

      {items.length > 3 && (
        <div className="clipboard-search-wrap">
          <Search size={12} className="clipboard-search-icon" />
          <input
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Cerca negli appunti..."
            className="clipboard-search-input"
          />
        </div>
      )}

      <div className="clipboard-list">
        {filtered.length === 0 ? (
          <div className="clipboard-empty">
            {items.length === 0
              ? "Nessun testo copiato — premi Ctrl+C ovunque per salvarlo qui"
              : "Nessun risultato trovato"}
          </div>
        ) : (
          filtered.map((item) => {
            const isCopied = copiedId === item.id;
            return (
              <div
                key={item.id}
                className={`clipboard-item ${isCopied ? "is-copied" : ""}`}
                onClick={() => handleSelect(item.id)}
                role="button"
                tabIndex={0}
                onKeyDown={(e) => {
                  if (e.key === "Enter" || e.key === " ") {
                    e.preventDefault();
                    handleSelect(item.id);
                  }
                }}
              >
                <div className="clipboard-item-main">
                  <div className="clipboard-item-preview">{item.preview}</div>
                  <div className="clipboard-item-meta">
                    <span>{formatRelative(item.copiedAtMs)}</span>
                    <span>·</span>
                    <span>{item.charCount} car.</span>
                  </div>
                </div>

                {isCopied ? (
                  <span className="clipboard-copied-pill">
                    <Check size={12} />
                    <span>Copiato</span>
                  </span>
                ) : (
                  <button
                    type="button"
                    className="clipboard-del-btn"
                    onClick={(e) => {
                      e.stopPropagation();
                      onDelete(item.id);
                    }}
                    title="Rimuovi"
                  >
                    <X size={12} />
                  </button>
                )}
              </div>
            );
          })
        )}
      </div>
    </div>
  );
};

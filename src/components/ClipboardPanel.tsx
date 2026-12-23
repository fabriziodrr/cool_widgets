import React, { useMemo, useState } from "react";
import {
  AlignLeft,
  Check,
  Copy,
  Link2,
  Search,
  Terminal,
  Trash2,
  X,
} from "lucide-react";
import { TRANSLATIONS } from "../i18n";
import { AppLocale, ClipboardEntry } from "../types/media";

interface ClipboardPanelProps {
  locale: AppLocale;
  items: ClipboardEntry[];
  onCopy: (id: number, text: string) => Promise<void> | void;
  onDelete: (id: number) => void;
  onClear: () => void;
  onClose: () => void;
}

type SnippetKind = "url" | "command" | "text";

function detectKind(raw: string): SnippetKind {
  const s = raw.trim();
  if (/^https?:\/\/\S+/i.test(s) || /^www\.\S+/i.test(s)) {
    return "url";
  }
  if (
    /^(git|npm|npx|pnpm|yarn|cargo|rustc|docker|kubectl|winget|ssh|cd|ls|dir|curl|python|node|code|gh|pip|sudo|chmod|mkdir|rm|cp|mv)\b/i.test(
      s
    ) ||
    s.includes("&&") ||
    s.includes("--") ||
    /[{}();=>]/.test(s)
  ) {
    return "command";
  }
  return "text";
}

function formatShortTime(ms: number, locale: AppLocale, nowLabel: string): string {
  const diffSec = Math.max(0, Math.floor((Date.now() - ms) / 1000));
  if (diffSec < 45) return nowLabel;
  const mins = Math.floor(diffSec / 60);
  if (mins < 60) return `${mins}m`;
  const hrs = Math.floor(mins / 60);
  if (hrs < 24) return `${hrs}h`;
  return new Date(ms).toLocaleTimeString(locale === "en" ? "en-US" : "it-IT", {
    hour: "2-digit",
    minute: "2-digit",
  });
}

export const ClipboardPanel: React.FC<ClipboardPanelProps> = ({
  locale,
  items,
  onCopy,
  onDelete,
  onClear,
  onClose,
}) => {
  const t = TRANSLATIONS[locale].clipboard;
  const [query, setQuery] = useState("");
  const [searchOpen, setSearchOpen] = useState(false);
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

  const handleSelect = async (item: ClipboardEntry) => {
    setCopiedId(item.id);
    await onCopy(item.id, item.text);
    window.setTimeout(() => {
      setCopiedId(null);
      onClose();
    }, 480);
  };

  return (
    <div
      className="view-clipboard"
      onClick={(e) => e.stopPropagation()}
      onPointerDown={(e) => e.stopPropagation()}
    >
      {/* Ultra-minimal top bar */}
      <div className="cb-topbar">
        {searchOpen ? (
          <div className="cb-inline-search">
            <Search size={12} className="cb-search-ico" />
            <input
              type="text"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder={t.searchPlaceholder}
              className="cb-search-input"
              autoFocus
            />
            <button
              type="button"
              className="cb-icon-btn"
              onClick={() => {
                setQuery("");
                setSearchOpen(false);
              }}
              title={t.closeSearchTitle}
            >
              <X size={12} />
            </button>
          </div>
        ) : (
          <>
            <div className="cb-heading">
              <span className="cb-title">{t.title}</span>
              {items.length > 0 && (
                <span className="cb-pill-count">{items.length}</span>
              )}
            </div>

            <div className="cb-actions">
              {items.length > 0 && (
                <>
                  <button
                    type="button"
                    className="cb-icon-btn"
                    onClick={() => setSearchOpen(true)}
                    title={t.searchTitle}
                  >
                    <Search size={12} />
                  </button>
                  <button
                    type="button"
                    className="cb-icon-btn cb-danger-btn"
                    onClick={onClear}
                    title={t.clearTitle}
                  >
                    <Trash2 size={12} />
                  </button>
                </>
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
          </>
        )}
      </div>

      {/* Sleek Raycast-style list */}
      <div className="cb-list">
        {filtered.length === 0 ? (
          <div className="cb-empty">
            {items.length === 0 ? t.empty : t.noResults}
          </div>
        ) : (
          filtered.map((item) => {
            const kind = detectKind(item.text);
            const isCopied = copiedId === item.id;
            return (
              <div
                key={item.id}
                className={`cb-row ${isCopied ? "is-copied" : ""}`}
                onClick={() => handleSelect(item)}
                role="button"
                tabIndex={0}
                onKeyDown={(e) => {
                  if (e.key === "Enter" || e.key === " ") {
                    e.preventDefault();
                    handleSelect(item);
                  }
                }}
                title={t.clickToCopy}
              >
                <span className={`cb-kind-ico kind-${kind}`}>
                  {isCopied ? (
                    <Check size={12} strokeWidth={2.6} />
                  ) : kind === "command" ? (
                    <Terminal size={12} />
                  ) : kind === "url" ? (
                    <Link2 size={12} />
                  ) : (
                    <AlignLeft size={12} />
                  )}
                </span>

                <span
                  className={`cb-text ${kind === "command" || kind === "url" ? "is-mono" : ""}`}
                >
                  {item.preview}
                </span>

                <div className="cb-row-right">
                  {isCopied ? (
                    <span className="cb-copied-tag">{t.copied}</span>
                  ) : (
                    <>
                      <span className="cb-time">
                        {formatShortTime(item.copiedAtMs, locale, t.now)}
                      </span>
                      <span className="cb-copy-hint" aria-hidden="true">
                        <Copy size={11} />
                      </span>
                      <button
                        type="button"
                        className="cb-row-del"
                        onClick={(e) => {
                          e.stopPropagation();
                          onDelete(item.id);
                        }}
                        title={t.deleteTitle}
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

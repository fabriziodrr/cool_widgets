import React from "react";
import { Bell, Code2, FolderOpen, Globe, Mail, MessageSquare, Share2, Sparkles, Timer } from "lucide-react";

interface AppIconProps {
  appKey: string;
  appName: string;
  size?: number;
}

export const AppIcon: React.FC<AppIconProps> = ({ appKey, appName, size = 18 }) => {
  switch (appKey) {
    case "whatsapp":
      return (
        <svg width={size} height={size} viewBox="0 0 24 24" fill="currentColor" aria-label="WhatsApp">
          <path d="M12.03 2C6.51 2 2.02 6.48 2.02 12c0 1.97.57 3.88 1.65 5.51L2 22l4.64-1.61A9.96 9.96 0 0 0 12.03 22C17.55 22 22 17.52 22 12S17.55 2 12.03 2zm5.82 14.12c-.24.68-1.42 1.3-1.95 1.38-.5.08-1.13.11-1.83-.11-.42-.13-.96-.31-1.66-.61-2.92-1.26-4.82-4.2-4.97-4.39-.14-.2-1.18-1.57-1.18-3 0-1.43.75-2.13 1.01-2.42.27-.29.58-.36.78-.36h.56c.18 0 .42-.07.66.5.24.58.82 2 .9 2.15.07.14.12.31.02.51-.09.19-.14.31-.29.48-.14.17-.31.38-.44.51-.14.14-.3.3-.13.59.17.29.76 1.25 1.63 2.03 1.12 1 2.07 1.31 2.36 1.46.29.14.46.12.63-.07.17-.2.73-.85.92-1.14.2-.29.39-.24.66-.14.27.1 1.7.8 1.99.95.29.14.49.22.56.34.07.12.07.7-.17 1.38z" />
        </svg>
      );

    case "discord":
      return (
        <svg width={size} height={size} viewBox="0 0 24 24" fill="currentColor" aria-label="Discord">
          <path d="M20.32 4.37a19.8 19.8 0 0 0-4.89-1.52.07.07 0 0 0-.08.04c-.21.37-.45.86-.61 1.24a18.27 18.27 0 0 0-5.48 0 12.6 12.6 0 0 0-.62-1.24.08.08 0 0 0-.08-.04A19.74 19.74 0 0 0 3.68 4.37a.07.07 0 0 0-.03.03C.53 9.05-.32 13.58.1 18.06a.08.08 0 0 0 .03.05 19.9 19.9 0 0 0 6 3.03.08.08 0 0 0 .08-.03c.46-.63.87-1.3 1.22-2a.08.08 0 0 0-.04-.11 13.1 13.1 0 0 1-1.87-.89.08.08 0 0 1-.01-.13c.13-.09.25-.19.37-.29a.08.08 0 0 1 .08-.01c3.93 1.79 8.18 1.79 12.06 0a.08.08 0 0 1 .08.01c.12.1.24.2.37.29a.08.08 0 0 1-.01.13 12.3 12.3 0 0 1-1.87.89.08.08 0 0 0-.04.11c.36.7.77 1.37 1.22 2a.08.08 0 0 0 .08.03 19.84 19.84 0 0 0 6-3.03.08.08 0 0 0 .03-.05c.5-5.18-.84-9.68-3.55-13.66a.06.06 0 0 0-.03-.03zM8.02 15.33c-1.18 0-2.16-1.08-2.16-2.42 0-1.33.96-2.42 2.16-2.42 1.21 0 2.18 1.1 2.16 2.42 0 1.34-.96 2.42-2.16 2.42zm7.97 0c-1.18 0-2.16-1.08-2.16-2.42 0-1.33.96-2.42 2.16-2.42 1.21 0 2.18 1.1 2.16 2.42 0 1.34-.95 2.42-2.16 2.42z" />
        </svg>
      );

    case "telegram":
      return (
        <svg width={size} height={size} viewBox="0 0 24 24" fill="currentColor" aria-label="Telegram">
          <path d="M21.93 3.24a1.25 1.25 0 0 0-1.3-.18L2.88 10.1a1.25 1.25 0 0 0 .06 2.34l4.53 1.48 1.72 5.4c.16.5.75.7 1.17.39l2.63-1.97 4.42 3.26c.48.35 1.16.1 1.3-.48l3.56-16.1a1.25 1.25 0 0 0-.34-1.18zm-4.12 4.13-7.65 6.84-.53 2.75-1.1-3.5 9.28-6.09z" />
        </svg>
      );

    case "spotify":
      return (
        <svg width={size} height={size} viewBox="0 0 24 24" fill="currentColor" aria-label="Spotify">
          <path d="M12 0C5.4 0 0 5.4 0 12s5.4 12 12 12 12-5.4 12-12S18.66 0 12 0zm5.52 17.34c-.24.36-.66.48-1.02.24-2.82-1.74-6.36-2.1-10.56-1.14-.42.12-.78-.18-.9-.54-.12-.42.18-.78.54-.9 4.56-1.02 8.52-.6 11.64 1.32.42.18.48.66.3 1.02zm1.44-3.3c-.3.42-.84.6-1.26.3-3.24-1.98-8.16-2.58-11.94-1.38-.48.12-1.02-.12-1.14-.6-.12-.48.12-1.02.6-1.14 4.38-1.32 9.78-.66 13.5 1.62.36.18.54.78.24 1.2zm.12-3.36C15.24 8.4 8.82 8.16 5.16 9.3c-.6.18-1.2-.18-1.38-.72-.18-.6.18-1.2.72-1.38 4.26-1.26 11.28-1.02 15.72 1.62.54.3.72 1.02.42 1.56-.3.42-1.02.6-1.56.3z" />
        </svg>
      );

    case "chrome":
      return (
        <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-label="Chrome">
          <circle cx="12" cy="12" r="10" />
          <circle cx="12" cy="12" r="4" />
          <line x1="21.17" y1="8" x2="12" y2="8" />
          <line x1="3.95" y1="6.06" x2="8.54" y2="14" />
          <line x1="10.88" y1="21.94" x2="15.46" y2="14" />
        </svg>
      );

    case "windows":
      return (
        <svg width={size - 2} height={size - 2} viewBox="0 0 24 24" fill="currentColor" aria-label="Windows">
          <path d="M2 3.5 11 2.2v9H2v-7.7zm10-1.4L22 .6v10.6H12V2.1zM2 12.4h9v9L2 20.1v-7.7zm10 0h10v10.6l-10-1.5v-9.1z" />
        </svg>
      );

    case "instagram":
      return (
        <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-label="Instagram">
          <rect x="2" y="2" width="20" height="20" rx="5" />
          <circle cx="12" cy="12" r="4" />
          <circle cx="17.5" cy="6.5" r="1" fill="currentColor" stroke="none" />
        </svg>
      );

    case "slack":
      return (
        <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-label="Slack">
          <rect x="13" y="2" width="3" height="8" rx="1.5" />
          <path d="M19 8.5V10h1.5A1.5 1.5 0 1 0 19 8.5" />
          <rect x="8" y="14" width="3" height="8" rx="1.5" />
          <path d="M5 15.5V14H3.5A1.5 1.5 0 1 0 5 15.5" />
          <rect x="14" y="13" width="8" height="3" rx="1.5" />
          <path d="M15.5 19H14v1.5a1.5 1.5 0 1 0 1.5-1.5" />
          <rect x="2" y="8" width="8" height="3" rx="1.5" />
          <path d="M8.5 5H10V3.5A1.5 1.5 0 1 0 8.5 5" />
        </svg>
      );

    case "gmail":
    case "mail":
      return <Mail size={size} strokeWidth={2.1} />;

    case "teams":
      return <MessageSquare size={size} strokeWidth={2.1} />;

    case "edge":
    case "firefox":
      return <Globe size={size} strokeWidth={2.1} />;

    case "vscode":
      return <Code2 size={size} strokeWidth={2.1} />;

    case "antigravity":
      return <Sparkles size={size} strokeWidth={2.1} />;

    case "quickshare":
      return <Share2 size={size} strokeWidth={2.1} />;

    case "rustyfiles":
      return <FolderOpen size={size} strokeWidth={2.1} />;

    case "timer":
      return <Timer size={size} strokeWidth={2.1} />;

    default: {
      const initial = appName.trim().charAt(0).toUpperCase();
      if (initial && /[A-Z0-9]/.test(initial)) {
        return <span className="notif-initial">{initial}</span>;
      }
      return <Bell size={size - 1} strokeWidth={2.1} />;
    }
  }
};

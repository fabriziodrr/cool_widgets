import { AppLocale, PillPosition } from "./types/media";

export interface Translations {
  settings: {
    title: string;
    done: string;
    sectionAppearance: string;
    sectionBehavior: string;
    language: string;
    theme: string;
    themeGlass: string;
    themeSolid: string;
    clockColor: string;
    position: string;
    posLeft: string;
    posCenter: string;
    posRight: string;
    notifDuration: string;
    testNotif: string;
    testNotifTitle: string;
    suppressWinBanners: string;
    autoHideFullscreen: string;
    closeTitle: string;
  };
  clipboard: {
    title: string;
    searchPlaceholder: string;
    searchTitle: string;
    clearTitle: string;
    closeSearchTitle: string;
    closeTitle: string;
    empty: string;
    noResults: string;
    copied: string;
    clickToCopy: string;
    deleteTitle: string;
    now: string;
    openTitle: string;
  };
  media: {
    unknownArtist: string;
    prevTrack: string;
    nextTrack: string;
    play: string;
    pause: string;
  };
  quickshare: {
    dropSingle: string;
    dropMultiple: (n: number) => string;
    opening: string;
    sentFallback: string;
    notReady: string;
    androidSub: string;
    preparing: string;
    selectPhone: string;
    installHint: string;
    download: string;
    downloadTitle: string;
  };
  misc: {
    now: string;
    snapTo: string;
    openSettings: string;
    zoneLabel: (z: PillPosition) => string;
  };
}

export const TRANSLATIONS: Record<AppLocale, Translations> = {
  it: {
    settings: {
      title: "Impostazioni",
      done: "Fatto",
      sectionAppearance: "ASPETTO",
      sectionBehavior: "COMPORTAMENTO",
      language: "Lingua",
      theme: "Tema",
      themeGlass: "Glass",
      themeSolid: "Solido",
      clockColor: "Colore orologio",
      position: "Posizione",
      posLeft: "Sinistra",
      posCenter: "Centro",
      posRight: "Destra",
      notifDuration: "Durata notifiche",
      testNotif: "Prova",
      testNotifTitle: "Invia notifica di prova",
      suppressWinBanners: "Nascondi banner Windows",
      autoHideFullscreen: "Nascondi in Fullscreen",
      closeTitle: "Chiudi impostazioni (Esc)",
    },
    clipboard: {
      title: "Appunti",
      searchPlaceholder: "Filtra appunti...",
      searchTitle: "Cerca negli appunti",
      clearTitle: "Svuota cronologia",
      closeSearchTitle: "Chiudi ricerca",
      closeTitle: "Chiudi (Esc)",
      empty: "Copia qualsiasi testo o comando con Ctrl+C",
      noResults: "Nessun appunto trovato",
      copied: "Copiato",
      clickToCopy: "Clicca per copiare di nuovo",
      deleteTitle: "Elimina",
      now: "ora",
      openTitle: "Cronologia appunti",
    },
    media: {
      unknownArtist: "Artista sconosciuto",
      prevTrack: "Traccia precedente",
      nextTrack: "Traccia successiva",
      play: "Riproduci",
      pause: "Pausa",
    },
    quickshare: {
      dropSingle: "Rilascia per inviare ad Android",
      dropMultiple: (n) => `Rilascia ${n} file su Quick Share`,
      opening: "Apertura Quick Share...",
      sentFallback: "Quick Share aperto sull'invio",
      notReady: "Quick Share non pronto",
      androidSub: "Quick Share per Android",
      preparing: "Preparazione file...",
      selectPhone: "Seleziona il tuo telefono Android nella finestra",
      installHint: "Installa Google Quick Share",
      download: "Scarica",
      downloadTitle: "Scarica Google Quick Share per Windows",
    },
    misc: {
      now: "ora",
      snapTo: "Aggancia:",
      openSettings: "Impostazioni",
      zoneLabel: (z) =>
        z === "left" ? "Sinistra" : z === "right" ? "Destra" : "Centro",
    },
  },
  en: {
    settings: {
      title: "Settings",
      done: "Done",
      sectionAppearance: "APPEARANCE",
      sectionBehavior: "BEHAVIOR",
      language: "Language",
      theme: "Theme",
      themeGlass: "Glass",
      themeSolid: "Solid",
      clockColor: "Clock color",
      position: "Position",
      posLeft: "Left",
      posCenter: "Center",
      posRight: "Right",
      notifDuration: "Notifications",
      testNotif: "Test",
      testNotifTitle: "Send a test notification",
      suppressWinBanners: "Hide Windows popups",
      autoHideFullscreen: "Hide in Fullscreen",
      closeTitle: "Close settings (Esc)",
    },
    clipboard: {
      title: "Clipboard",
      searchPlaceholder: "Filter clipboard...",
      searchTitle: "Search clipboard",
      clearTitle: "Clear history",
      closeSearchTitle: "Close search",
      closeTitle: "Close (Esc)",
      empty: "Copy any text or command with Ctrl+C",
      noResults: "No matching snippets",
      copied: "Copied",
      clickToCopy: "Click to copy again",
      deleteTitle: "Delete",
      now: "now",
      openTitle: "Clipboard history",
    },
    media: {
      unknownArtist: "Unknown artist",
      prevTrack: "Previous track",
      nextTrack: "Next track",
      play: "Play",
      pause: "Pause",
    },
    quickshare: {
      dropSingle: "Drop to send to Android",
      dropMultiple: (n) => `Drop ${n} files to Quick Share`,
      opening: "Opening Quick Share...",
      sentFallback: "Quick Share opened on Send",
      notReady: "Quick Share not ready",
      androidSub: "Quick Share for Android",
      preparing: "Preparing files...",
      selectPhone: "Select your Android device in the window",
      installHint: "Install Google Quick Share",
      download: "Download",
      downloadTitle: "Download Google Quick Share for Windows",
    },
    misc: {
      now: "now",
      snapTo: "Snap to:",
      openSettings: "Settings",
      zoneLabel: (z) =>
        z === "left" ? "Left" : z === "right" ? "Right" : "Center",
    },
  },
};

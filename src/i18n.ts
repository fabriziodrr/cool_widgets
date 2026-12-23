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
    clockStyle: string;
    clockStylePixel: string;
    clockStyleMinimal: string;
    clockStyleMono: string;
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
    autostart: string;
    closeTitle: string;
  };
  timer: {
    title: string;
    openTitle: string;
    closeTitle: string;
    start: string;
    pause: string;
    reset: string;
    finishedTitle: string;
    finishedBody: string;
  };
  privacy: {
    micActive: (app: string) => string;
    camActive: (app: string) => string;
  };
  volume: {
    muted: string;
    toggleMute: string;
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
    zoneQuickShareTitle: string;
    zoneQuickShareSub: string;
    zoneShelfTitle: string;
    zoneShelfSub: string;
    parkedTitle: (n: number) => string;
    parkedSub: string;
  };
  shelf: {
    title: string;
    openTitle: string;
    closeTitle: string;
    empty: string;
    copyAllTitle: string;
    clearTitle: string;
    clickToCopy: string;
    copied: string;
    sendAndroidTitle: string;
    revealTitle: string;
    removeTitle: string;
    folderLabel: string;
  };
  ports: {
    title: string;
    openTitle: string;
    closeTitle: string;
    refreshTitle: string;
    empty: string;
    openBrowserTitle: (port: number) => string;
    killTitle: (name: string) => string;
    killed: string;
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
      clockStyle: "Stile orologio",
      clockStylePixel: "Pixel",
      clockStyleMinimal: "Clean",
      clockStyleMono: "Mono",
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
      autostart: "Avvio con Windows",
      closeTitle: "Chiudi impostazioni (Esc)",
    },
    timer: {
      title: "Timer / Pomodoro",
      openTitle: "Timer / Pomodoro",
      closeTitle: "Chiudi (Esc)",
      start: "Avvia",
      pause: "Pausa",
      reset: "Reset",
      finishedTitle: "Timer completato",
      finishedBody: "La tua sessione è terminata!",
    },
    privacy: {
      micActive: (app) => `Microfono in uso: ${app}`,
      camActive: (app) => `Webcam in uso: ${app}`,
    },
    volume: {
      muted: "Muto",
      toggleMute: "Attiva / disattiva audio",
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
      zoneQuickShareTitle: "Quick Share",
      zoneQuickShareSub: "Invia ad Android",
      zoneShelfTitle: "Scaffale",
      zoneShelfSub: "Parcheggia qui",
      parkedTitle: (n) =>
        n === 1 ? "File parcheggiato nello scaffale" : `${n} file parcheggiati nello scaffale`,
      parkedSub: "Clicca un file nello scaffale per copiarlo con Ctrl+V",
    },
    shelf: {
      title: "Scaffale",
      openTitle: "Scaffale file",
      closeTitle: "Chiudi (Esc)",
      empty: "Trascina file sul lato destro della pillola per parcheggiarli qui",
      copyAllTitle: "Copia tutti i file (Ctrl+V)",
      clearTitle: "Svuota scaffale",
      clickToCopy: "Clicca per copiare il file (pronto per Ctrl+V)",
      copied: "Copiato",
      sendAndroidTitle: "Invia ad Android con Quick Share",
      revealTitle: "Mostra in Esplora File",
      removeTitle: "Rimuovi dallo scaffale",
      folderLabel: "Cartella",
    },
    ports: {
      title: "Dev Ports",
      openTitle: "Dev Ports (server locali)",
      closeTitle: "Chiudi (Esc)",
      refreshTitle: "Aggiorna porte",
      empty: "Nessun server locale attivo",
      openBrowserTitle: (p) => `Apri http://localhost:${p}`,
      killTitle: (n) => `Termina processo (${n})`,
      killed: "Arrestato",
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
      clockStyle: "Clock style",
      clockStylePixel: "Pixel",
      clockStyleMinimal: "Clean",
      clockStyleMono: "Mono",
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
      autostart: "Start with Windows",
      closeTitle: "Close settings (Esc)",
    },
    timer: {
      title: "Timer / Pomodoro",
      openTitle: "Timer / Pomodoro",
      closeTitle: "Close (Esc)",
      start: "Start",
      pause: "Pause",
      reset: "Reset",
      finishedTitle: "Timer finished",
      finishedBody: "Your focus session is complete!",
    },
    privacy: {
      micActive: (app) => `Microphone active: ${app}`,
      camActive: (app) => `Camera active: ${app}`,
    },
    volume: {
      muted: "Muted",
      toggleMute: "Mute / unmute",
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
      zoneQuickShareTitle: "Quick Share",
      zoneQuickShareSub: "Send to Android",
      zoneShelfTitle: "File Shelf",
      zoneShelfSub: "Park files here",
      parkedTitle: (n) =>
        n === 1 ? "File parked on Shelf" : `${n} files parked on Shelf`,
      parkedSub: "Click any file on Shelf to copy it for Ctrl+V",
    },
    shelf: {
      title: "File Shelf",
      openTitle: "File Shelf",
      closeTitle: "Close (Esc)",
      empty: "Drag files onto the right side of the pill to park them here",
      copyAllTitle: "Copy all files (Ctrl+V)",
      clearTitle: "Clear shelf",
      clickToCopy: "Click to copy file (ready for Ctrl+V)",
      copied: "Copied",
      sendAndroidTitle: "Send to Android via Quick Share",
      revealTitle: "Reveal in Explorer",
      removeTitle: "Remove from shelf",
      folderLabel: "Folder",
    },
    ports: {
      title: "Dev Ports",
      openTitle: "Dev Ports (local servers)",
      closeTitle: "Close (Esc)",
      refreshTitle: "Refresh ports",
      empty: "No local dev servers running",
      openBrowserTitle: (p) => `Open http://localhost:${p}`,
      killTitle: (n) => `Stop process (${n})`,
      killed: "Stopped",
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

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
    clockStyleDots: string;
    clockStyleSegment: string;
    clockStyleMinimal: string;
    clockStyleMono: string;
    clockStyleSerif: string;
    clockStyleThin: string;
    uiFont: string;
    previewLabel: string;
    previewSampleTitle: string;
    previewSampleSub: string;
    fontSystem: string;
    fontInter: string;
    fontGrotesk: string;
    fontRounded: string;
    fontMono: string;
    fontSerif: string;
    fontCondensed: string;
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
    autostartFor: (platform: string) => string;
    closeTitle: string;
    tabGeneral: string;
    tabLiquidGlass: string;
    lgReset: string;
    lgSwitchToGlassHint: string;
    lgSectionPresets: string;
    lgSectionSurface: string;
    lgSectionRefraction: string;
    lgSectionLighting: string;
    lgSectionBorderShadow: string;
    lgPresetLiquid: string;
    lgPresetCrystal: string;
    lgPresetFrosted: string;
    lgPresetTinted: string;
    lgLiveDesktop: string;
    lgLiveDesktopHint: string;
    lgMaterial: string;
    lgMaterialClear: string;
    lgMaterialTinted: string;
    lgBendMode: string;
    lgBendEdge: string;
    lgBendRadial: string;
    lgBendBezel: string;
    lgTintColor: string;
    lgTint: string;
    lgBlur: string;
    lgSaturation: string;
    lgFrostMix: string;
    lgFrostEdge: string;
    lgRefraction: string;
    lgBendDepth: string;
    lgBendCurve: string;
    lgEdgeScale: string;
    lgDispersion: string;
    lgMagnify: string;
    lgZoom: string;
    lgClearBlur: string;
    lgClearBlurEdge: string;
    lgLight: string;
    lgRim: string;
    lgRimWidth: string;
    lgRimShine: string;
    lgBevel: string;
    lgFresnel: string;
    lgInner: string;
    lgReflection: string;
    lgCaustic: string;
    lgMirror: string;
    lgCursorLight: string;
    lgSwell: string;
    lgBorderColor: string;
    lgBorderAlpha: string;
    lgBorderWidth: string;
    lgOutlineColor: string;
    lgOutlineAlpha: string;
    lgOutlineWidth: string;
    lgShadow: string;
    lgShadowSoftness: string;
    lgShadowOffset: string;
    lgShadowFlush: string;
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
    zoneMtaTitle: string;
    zoneMtaSub: string;
    zoneNearbyTitle: string;
    zoneNearbySub: string;
    zoneShelfTitle: string;
    zoneShelfSub: string;
    nearbyOpening: string;
    nearbySelectPc: string;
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
    sendNearbyTitle: string;
    sendMtaTitle: string;
    shareAllQuickShareTitle: string;
    shareAllNearbyTitle: string;
    shareAllMtaTitle: string;
    openFileTitle: string;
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
    copyUrlTitle: (port: number) => string;
    copiedUrl: string;
    killTitle: (name: string) => string;
    confirmKill: string;
    confirmKillTitle: (name: string) => string;
    killed: string;
  };
  mta: {
    title: string;
    openTitle: string;
    closeTitle: string;
    rescanTitle: string;
    scanningHint: string;
    scanningTitle: string;
    enablePhoneHint: string;
    noFilesHint: string;
    filesReady: (n: number) => string;
    droppedReady: (n: number) => string;
    clearDroppedTitle: string;
    clickToSend: (name: string) => string;
    send: string;
    cancel: string;
    dismissStatusTitle: string;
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
      clockStyleDots: "Dots",
      clockStyleSegment: "7-Seg",
      clockStyleMinimal: "Clean",
      clockStyleMono: "Mono",
      clockStyleSerif: "Serif",
      clockStyleThin: "Thin",
      uiFont: "Font testi",
      previewLabel: "ANTEPRIMA LIVE",
      previewSampleTitle: "Cool Widgets",
      previewSampleSub: "Notifiche, Spotify e testi UI · 0123456789",
      fontSystem: "Sistema",
      fontInter: "Inter",
      fontGrotesk: "Grotesk",
      fontRounded: "Rounded",
      fontMono: "Mono",
      fontSerif: "Serif",
      fontCondensed: "Compact",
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
      autostartFor: (p) =>
        p === "macos"
          ? "Avvio con macOS"
          : p === "linux"
            ? "Avvio automatico"
            : "Avvio con Windows",
      closeTitle: "Chiudi impostazioni (Esc)",
      tabGeneral: "Generale",
      tabLiquidGlass: "Liquid Glass",
      lgReset: "Reset",
      lgSwitchToGlassHint: "Attiva il tema Glass per vedere l'effetto live",
      lgSectionPresets: "PRESET & SORGENTE",
      lgSectionSurface: "SUPERFICIE & TINTA",
      lgSectionRefraction: "RIFRAZIONE & LENTE",
      lgSectionLighting: "LUCE & RIFLESSI",
      lgSectionBorderShadow: "BORDO, CONTORNO & OMBRA",
      lgPresetLiquid: "Liquid",
      lgPresetCrystal: "Crystal",
      lgPresetFrosted: "Frosted",
      lgPresetTinted: "Tinted",
      lgLiveDesktop: "Rifrazione desktop live",
      lgLiveDesktopHint: "OFF = sfondo desktop (per screenshot)",
      lgMaterial: "Materiale",
      lgMaterialClear: "Clear",
      lgMaterialTinted: "Tinted",
      lgBendMode: "Tipo lente",
      lgBendEdge: "Edge",
      lgBendRadial: "Radial",
      lgBendBezel: "Bezel",
      lgTintColor: "Colore vetro",
      lgTint: "Opacità tinta",
      lgBlur: "Sfocatura (Blur)",
      lgSaturation: "Saturazione",
      lgFrostMix: "Mix satinatura",
      lgFrostEdge: "Satinatura bordo",
      lgRefraction: "Intensità rifrazione",
      lgBendDepth: "Estensione rifrazione",
      lgBendCurve: "Caduta ai lati",
      lgEdgeScale: "Scala bordo vetro",
      lgDispersion: "Dispersione RGB",
      lgMagnify: "Ingrandimento",
      lgZoom: "Zoom centrale",
      lgClearBlur: "Blur centro (clear)",
      lgClearBlurEdge: "Blur bordo (clear)",
      lgLight: "Intensità luce",
      lgRim: "Luminosità bordo",
      lgRimWidth: "Spessore bordo (Rim)",
      lgRimShine: "Brillantezza bezel",
      lgBevel: "Smusso (Bevel)",
      lgFresnel: "Bagliore Fresnel",
      lgInner: "Ombreggiatura interna",
      lgReflection: "Riflesso superiore",
      lgCaustic: "Caustica calda",
      lgMirror: "Specchio bordi",
      lgCursorLight: "Luce che segue il cursore",
      lgSwell: "Effetto gel al passaggio",
      lgBorderColor: "Colore bordo",
      lgBorderAlpha: "Opacità bordo",
      lgBorderWidth: "Spessore bordo",
      lgOutlineColor: "Colore contorno",
      lgOutlineAlpha: "Opacità contorno",
      lgOutlineWidth: "Spessore contorno",
      lgShadow: "Ombra",
      lgShadowSoftness: "Morbidezza ombra",
      lgShadowOffset: "Distanza ombra",
      lgShadowFlush: "Ombra aderente",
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
      zoneQuickShareTitle: "Android",
      zoneQuickShareSub: "Quick Share",
      zoneMtaTitle: "Mi / OPPO",
      zoneMtaSub: "ROM Cinesi",
      zoneNearbyTitle: "PC Vicini",
      zoneNearbySub: "Nearby Share",
      zoneShelfTitle: "Scaffale",
      zoneShelfSub: "Parcheggia",
      nearbyOpening: "Apertura Condivisione Windows...",
      nearbySelectPc: "Seleziona un PC vicino nella finestra Condividi",
      parkedTitle: (n) =>
        n === 1 ? "File parcheggiato nello scaffale" : `${n} file parcheggiati nello scaffale`,
      parkedSub: "Clicca per copiare (Ctrl+V) o trascina in RustyFiles / app",
    },
    shelf: {
      title: "Scaffale",
      openTitle: "Scaffale file",
      closeTitle: "Chiudi (Esc)",
      empty: "Trascina file sul lato destro della pillola per parcheggiarli qui",
      copyAllTitle: "Copia tutti i file (Ctrl+V)",
      clearTitle: "Svuota scaffale",
      clickToCopy: "Clicca per copiare (Ctrl+V) o trascina verso RustyFiles / altre app",
      copied: "Copiato",
      sendAndroidTitle: "Invia ad Android con Quick Share",
      sendNearbyTitle: "Condividi con PC Windows (Nearby Share)",
      sendMtaTitle: "Invia a Xiaomi / OPPO / vivo (MTA)",
      shareAllQuickShareTitle: "Invia tutti ad Android (Quick Share)",
      shareAllNearbyTitle: "Condividi tutti i file con PC vicini",
      shareAllMtaTitle: "Invia tutti a Xiaomi / OPPO / vivo (MTA)",
      openFileTitle: "Apri file",
      revealTitle: "Mostra nella cartella (RustyFiles / Esplora)",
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
      copyUrlTitle: (p) => `Copia http://localhost:${p}`,
      copiedUrl: "Copiato",
      killTitle: (n) => `Termina processo (${n})`,
      confirmKill: "Termina?",
      confirmKillTitle: (n) => `Clicca di nuovo per terminare ${n}`,
      killed: "Arrestato",
    },
    mta: {
      title: "Mi / OPPO / vivo",
      openTitle: "ROM Cinesi (Mi Share / OPPO / vivo)",
      closeTitle: "Chiudi (Esc)",
      rescanTitle: "Riavvia scansione Bluetooth",
      scanningHint: "Scansione BLE attiva",
      scanningTitle: "Ricerca telefoni vicini via BLE…",
      enablePhoneHint: "Attiva Mi Share, OPPO Share o vivo Share sul telefono",
      noFilesHint: "Trascina file sulla pillola o parcheggiali nello Scaffale",
      filesReady: (n) => `${n} file pronti dallo Scaffale`,
      droppedReady: (n) => `${n} file trascinati pronti`,
      clearDroppedTitle: "Usa file dello Scaffale",
      clickToSend: (name) => `Invia a ${name} via Wi-Fi Direct`,
      send: "Invia",
      cancel: "Annulla",
      dismissStatusTitle: "Chiudi stato trasferimento",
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
      clockStyleDots: "Dots",
      clockStyleSegment: "7-Seg",
      clockStyleMinimal: "Clean",
      clockStyleMono: "Mono",
      clockStyleSerif: "Serif",
      clockStyleThin: "Thin",
      uiFont: "Text font",
      previewLabel: "LIVE PREVIEW",
      previewSampleTitle: "Cool Widgets",
      previewSampleSub: "Notifications, Spotify & UI text · 0123456789",
      fontSystem: "System",
      fontInter: "Inter",
      fontGrotesk: "Grotesk",
      fontRounded: "Rounded",
      fontMono: "Mono",
      fontSerif: "Serif",
      fontCondensed: "Compact",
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
      autostartFor: (p) =>
        p === "macos"
          ? "Start with macOS"
          : p === "linux"
            ? "Start at login"
            : "Start with Windows",
      closeTitle: "Close settings (Esc)",
      tabGeneral: "General",
      tabLiquidGlass: "Liquid Glass",
      lgReset: "Reset",
      lgSwitchToGlassHint: "Switch theme to Glass to preview live",
      lgSectionPresets: "PRESETS & SOURCE",
      lgSectionSurface: "SURFACE & TINT",
      lgSectionRefraction: "REFRACTION & LENS",
      lgSectionLighting: "LIGHTING & REFLECTIONS",
      lgSectionBorderShadow: "BORDER, OUTLINE & SHADOW",
      lgPresetLiquid: "Liquid",
      lgPresetCrystal: "Crystal",
      lgPresetFrosted: "Frosted",
      lgPresetTinted: "Tinted",
      lgLiveDesktop: "Live desktop refraction",
      lgLiveDesktopHint: "OFF = wallpaper backdrop (screenshot-safe)",
      lgMaterial: "Material",
      lgMaterialClear: "Clear",
      lgMaterialTinted: "Tinted",
      lgBendMode: "Bend mode",
      lgBendEdge: "Edge",
      lgBendRadial: "Radial",
      lgBendBezel: "Bezel",
      lgTintColor: "Glass tint color",
      lgTint: "Tint opacity",
      lgBlur: "Frost blur",
      lgSaturation: "Saturation",
      lgFrostMix: "Frost mix",
      lgFrostEdge: "Edge frost",
      lgRefraction: "Refraction strength",
      lgBendDepth: "Refraction reach",
      lgBendCurve: "Edge falloff",
      lgEdgeScale: "Glass edge scale",
      lgDispersion: "RGB dispersion",
      lgMagnify: "Magnify",
      lgZoom: "Center zoom",
      lgClearBlur: "Clear center blur",
      lgClearBlurEdge: "Clear edge blur",
      lgLight: "Lighting strength",
      lgRim: "Rim brightness",
      lgRimWidth: "Rim thickness",
      lgRimShine: "Bezel shine",
      lgBevel: "Bevel width",
      lgFresnel: "Fresnel glow",
      lgInner: "Inner shading",
      lgReflection: "Top reflection",
      lgCaustic: "Warm caustic",
      lgMirror: "Rim mirror",
      lgCursorLight: "Cursor-tracking light",
      lgSwell: "Gel swell on hover",
      lgBorderColor: "Border color",
      lgBorderAlpha: "Border opacity",
      lgBorderWidth: "Border width",
      lgOutlineColor: "Outline color",
      lgOutlineAlpha: "Outline opacity",
      lgOutlineWidth: "Outline width",
      lgShadow: "Drop shadow",
      lgShadowSoftness: "Shadow softness",
      lgShadowOffset: "Shadow offset",
      lgShadowFlush: "Flush shadow",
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
      zoneQuickShareTitle: "Android",
      zoneQuickShareSub: "Quick Share",
      zoneMtaTitle: "Mi / OPPO",
      zoneMtaSub: "Chinese ROM",
      zoneNearbyTitle: "Nearby PC",
      zoneNearbySub: "Windows Share",
      zoneShelfTitle: "Shelf",
      zoneShelfSub: "Park files",
      nearbyOpening: "Opening Windows Share...",
      nearbySelectPc: "Choose a nearby PC in the Share window",
      parkedTitle: (n) =>
        n === 1 ? "File parked on Shelf" : `${n} files parked on Shelf`,
      parkedSub: "Click to copy (Ctrl+V) or drag into RustyFiles / apps",
    },
    shelf: {
      title: "File Shelf",
      openTitle: "File Shelf",
      closeTitle: "Close (Esc)",
      empty: "Drag files onto the right side of the pill to park them here",
      copyAllTitle: "Copy all files (Ctrl+V)",
      clearTitle: "Clear shelf",
      clickToCopy: "Click to copy (Ctrl+V) or drag directly into RustyFiles / apps",
      copied: "Copied",
      sendAndroidTitle: "Send to Android via Quick Share",
      sendNearbyTitle: "Share to nearby Windows PC (Nearby Share)",
      sendMtaTitle: "Send to Xiaomi / OPPO / vivo (MTA)",
      shareAllQuickShareTitle: "Send all to Android (Quick Share)",
      shareAllNearbyTitle: "Share all files to nearby PC",
      shareAllMtaTitle: "Send all to Xiaomi / OPPO / vivo (MTA)",
      openFileTitle: "Open file",
      revealTitle: "Show in folder (RustyFiles / Explorer)",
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
      copyUrlTitle: (p) => `Copy http://localhost:${p}`,
      copiedUrl: "Copied",
      killTitle: (n) => `Stop process (${n})`,
      confirmKill: "Stop?",
      confirmKillTitle: (n) => `Click again to stop ${n}`,
      killed: "Stopped",
    },
    mta: {
      title: "Mi / OPPO / vivo",
      openTitle: "Chinese ROM Share (Mi / OPPO / vivo)",
      closeTitle: "Close (Esc)",
      rescanTitle: "Rescan Bluetooth devices",
      scanningHint: "BLE scan active",
      scanningTitle: "Scanning nearby phones via BLE…",
      enablePhoneHint: "Enable Mi Share, OPPO Share or vivo Share on your phone",
      noFilesHint: "Drag files onto the pill or park them on File Shelf",
      filesReady: (n) => `${n} files ready from Shelf`,
      droppedReady: (n) => `${n} dropped files ready`,
      clearDroppedTitle: "Switch to Shelf files",
      clickToSend: (name) => `Send to ${name} via Wi-Fi Direct`,
      send: "Send",
      cancel: "Cancel",
      dismissStatusTitle: "Dismiss transfer status",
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

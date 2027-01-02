import { api } from "../api/client";
import {
  isRtlLocale,
  resolveEffectiveLocale,
  translate,
  type MessageKey,
} from "../i18n";
import type {
  AppProfile,
  AppSettings,
  AudioDeviceInfo,
  DictationSnapshot,
  DictionaryEntry,
  DownloadProgress,
  EngineStatus,
  LanguagePackInfo,
  PermissionStatus,
  TranscriptRecord,
  VoiceSnippet,
} from "../api/types";

export type NavTab =
  | "overview"
  | "history"
  | "files"
  | "dictionary"
  | "snippets"
  | "packs"
  | "profiles"
  | "settings";

export const DEFAULT_SETTINGS: AppSettings = {
  onboardingCompleted: false,
  onboardingStep: 0,
  selectedMicId: null,
  activationMode: "toggle",
  recognitionMode: "accurate",
  processingMode: "clean",
  insertionBehavior: "auto_insert",
  manualLanguage: null,
  lastConfidentLanguage: "en",
  favoriteLanguages: ["en"],
  shortcutDictate: "CmdOrCtrl+Shift+Space",
  shortcutCancel: "Escape",
  cpuThreads: 0,
  vadSensitivity: 0.5,
  vadSilenceTimeoutMs: 1600,
  vadSpeechPaddingMs: 240,
  useTinypar: true,
  secondPassOnStop: true,
  removeFillers: false,
  autoCapitalize: true,
  developerMode: false,
  commandPrefix: "command",
  preserveClipboard: true,
  startAtLogin: false,
  historyEnabled: false,
  historyRetentionDays: 30,
  privacyMode: false,
  strictOfflineMode: false,
  preloadModels: false,
  idleUnloadSeconds: 120,
  lowMemoryMode: false,
  batterySaverMode: false,
  audioCuesEnabled: true,
  reducedMotion: false,
  theme: "system",
  transcriptFontSize: 18,
  uiLocale: "en",
  uiScalePercent: 115,
  localApiEnabled: false,
  localApiPort: 48215,
  localApiToken: "",
};

export const APP_VERSION = "0.1.0";

/** Resolves `"system"` theme into concrete `"light"` or `"dark"`. */
export function resolveEffectiveTheme(theme: AppSettings["theme"]): "light" | "dark" | "high_contrast" {
  if (theme === "system") {
    return window.matchMedia?.("(prefers-color-scheme: dark)").matches ? "dark" : "light";
  }
  return theme;
}

/** Applies selected theme, root font scaling, UI language, RTL direction, and accessibility attributes. */
export function applyAppearance(settings: AppSettings): void {
  const root = document.documentElement;
  const theme = resolveEffectiveTheme(settings.theme);
  root.setAttribute("data-theme", theme);
  root.setAttribute("data-reduced-motion", settings.reducedMotion ? "true" : "false");
  const txSize = Math.min(32, Math.max(12, Number(settings.transcriptFontSize) || 18));
  root.style.setProperty("--tv-transcript-size", `${txSize}px`);
  if (!root.classList.contains("overlay-root")) {
    const scalePct = Math.min(150, Math.max(95, Number(settings.uiScalePercent) || 115));
    root.style.fontSize = `${((16 * scalePct) / 100).toFixed(2)}px`;
  }
  const effectiveLocale = resolveEffectiveLocale(settings.uiLocale);
  root.setAttribute("lang", effectiveLocale);
  root.setAttribute("dir", isRtlLocale(effectiveLocale) ? "rtl" : "ltr");
}

/** Reactive application state backed by Svelte 5 runes. */
class AppStore {
  activeTab = $state<NavTab>("overview");
  commandPaletteOpen = $state(false);
  toast = $state<{ kind: "info" | "error"; message: string } | null>(null);

  settings = $state<AppSettings>({ ...DEFAULT_SETTINGS });
  dictation = $state<DictationSnapshot>({
    state: "idle",
    detectedLanguage: "en",
    languageConfidence: null,
    partialText: "",
    committedText: "",
    processedText: "",
    rmsLevel: 0,
    durationMs: 0,
    targetAppName: null,
    errorMessage: null,
    realTimeFactor: null,
    latencyMs: null,
  });

  microphones = $state<AudioDeviceInfo[]>([]);
  permissions = $state<PermissionStatus | null>(null);
  engineStatus = $state<EngineStatus | null>(null);
  environmentLoading = $state(false);
  permissionError = $state<string | null>(null);
  microphoneError = $state<string | null>(null);
  packs = $state<LanguagePackInfo[]>([]);
  downloadProgress = $state<Record<string, DownloadProgress>>({});
  dictionary = $state<DictionaryEntry[]>([]);
  snippets = $state<VoiceSnippet[]>([]);
  profiles = $state<AppProfile[]>([]);
  history = $state<TranscriptRecord[]>([]);

  notify(message: string, kind: "info" | "error" = "info"): void {
    this.toast = { kind, message };
    setTimeout(() => {
      if (this.toast?.message === message) {
        this.toast = null;
      }
    }, 4200);
  }

  t(key: MessageKey, vars?: Record<string, string | number>): string {
    return translate(this.settings.uiLocale, key, vars);
  }

  async cycleTheme(): Promise<void> {
    const current = resolveEffectiveTheme(this.settings.theme);
    const next = current === "light" ? "dark" : "light";
    await this.saveSettings({ ...this.settings, theme: next });
  }

  async rotateApiToken(): Promise<void> {
    try {
      const updated = await api.rotateLocalApiToken();
      this.settings = updated;
      applyAppearance(updated);
    } catch (err) {
      this.notify(String(err), "error");
    }
  }

  private withTimeout<T>(promise: Promise<T>, label: string, ms = 6000): Promise<T> {
    return new Promise<T>((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error(`${label} timed out`)), ms);
      promise.then(
        (value) => {
          clearTimeout(timer);
          resolve(value);
        },
        (err) => {
          clearTimeout(timer);
          reject(err);
        },
      );
    });
  }

  async refreshEnvironment(): Promise<void> {
    this.environmentLoading = true;
    this.permissionError = null;
    this.microphoneError = null;

    const [micsRes, permsRes, engineRes] = await Promise.allSettled([
      this.withTimeout(api.listMicrophones(), "Microphone scan"),
      this.withTimeout(api.getPermissionStatus(), "Permission check"),
      this.withTimeout(api.getEngineStatus(), "Engine status check"),
    ]);

    if (micsRes.status === "fulfilled") {
      this.microphones = micsRes.value;
    } else {
      this.microphoneError = String(micsRes.reason);
    }

    if (permsRes.status === "fulfilled") {
      this.permissions = permsRes.value;
    } else {
      this.permissionError = String(permsRes.reason);
    }

    if (engineRes.status === "fulfilled") {
      this.engineStatus = engineRes.value;
    }

    this.environmentLoading = false;
  }

  async bootstrap(): Promise<void> {
    applyAppearance(this.settings);

    const [settingsRes, snapRes, packsRes, dictRes, snipsRes, profsRes] = await Promise.all([
      Promise.allSettled([
        api.getSettings(),
        api.getDictationSnapshot(),
        api.listLanguagePacks(),
        api.listDictionary(),
        api.listSnippets(),
        api.listProfiles(),
      ]),
      this.refreshEnvironment(),
    ]).then(([coreResults]) => coreResults);

    if (settingsRes.status === "fulfilled") {
      this.settings = settingsRes.value;
      applyAppearance(this.settings);
      if (this.settings.historyEnabled && !this.settings.privacyMode) {
        try {
          this.history = await api.listHistory();
        } catch (err) {
          this.notify(String(err), "error");
        }
      }
    } else {
      this.notify(String(settingsRes.reason), "error");
    }

    if (snapRes.status === "fulfilled") this.dictation = snapRes.value;
    if (packsRes.status === "fulfilled") this.packs = packsRes.value;
    if (dictRes.status === "fulfilled") this.dictionary = dictRes.value;
    if (snipsRes.status === "fulfilled") this.snippets = snipsRes.value;
    if (profsRes.status === "fulfilled") this.profiles = profsRes.value;

    await api.onDictationState((snap) => {
      this.dictation = snap;
      if (snap.state === "completed" && this.settings.historyEnabled && !this.settings.privacyMode) {
        void this.refreshHistory();
      }
    });
    await api.onDownloadProgress((prog) => {
      this.downloadProgress = { ...this.downloadProgress, [prog.fileName]: prog };
    });
    await api.onSettingsUpdated((s) => {
      this.settings = s;
      applyAppearance(s);
    });

    if (typeof window !== "undefined" && typeof window.matchMedia === "function") {
      const mq = window.matchMedia("(prefers-color-scheme: dark)");
      mq.addEventListener?.("change", () => {
        if (this.settings.theme === "system") {
          applyAppearance(this.settings);
        }
      });
    }
  }

  async saveSettings(next: AppSettings): Promise<boolean> {
    try {
      const saved = await api.updateSettings(next);
      this.settings = saved;
      applyAppearance(saved);
      return true;
    } catch (err) {
      this.notify(String(err), "error");
      return false;
    }
  }

  async refreshPacks(): Promise<void> {
    this.packs = await api.listLanguagePacks();
    this.engineStatus = await api.getEngineStatus();
  }

  async refreshHistory(query?: string): Promise<void> {
    this.history = await api.listHistory(query);
  }
}

export const store = new AppStore();

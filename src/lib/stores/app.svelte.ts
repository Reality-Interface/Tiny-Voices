import { api } from "../api/client";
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
  transcriptFontSize: 15,
};

/** Applies selected theme and accessibility attributes onto `document.documentElement`. */
export function applyAppearance(settings: AppSettings): void {
  const root = document.documentElement;
  let theme = settings.theme;
  if (theme === "system") {
    theme = window.matchMedia?.("(prefers-color-scheme: dark)").matches ? "dark" : "light";
  }
  root.setAttribute("data-theme", theme);
  root.setAttribute("data-reduced-motion", settings.reducedMotion ? "true" : "false");
  root.style.setProperty("--tv-transcript-size", `${settings.transcriptFontSize}px`);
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

  async bootstrap(): Promise<void> {
    try {
      const [settings, snap, mics, perms, engine, packs, dict, snips, profs] = await Promise.all([
        api.getSettings(),
        api.getDictationSnapshot(),
        api.listMicrophones(),
        api.getPermissionStatus(),
        api.getEngineStatus(),
        api.listLanguagePacks(),
        api.listDictionary(),
        api.listSnippets(),
        api.listProfiles(),
      ]);
      this.settings = settings;
      this.dictation = snap;
      this.microphones = mics;
      this.permissions = perms;
      this.engineStatus = engine;
      this.packs = packs;
      this.dictionary = dict;
      this.snippets = snips;
      this.profiles = profs;
      applyAppearance(settings);
      if (settings.historyEnabled && !settings.privacyMode) {
        this.history = await api.listHistory();
      }
    } catch (err) {
      this.notify(String(err), "error");
    }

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

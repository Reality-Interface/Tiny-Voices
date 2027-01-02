export type DictationState =
  | "idle"
  | "loading_model"
  | "listening"
  | "speech_detected"
  | "processing"
  | "ready_to_insert"
  | "completed"
  | "error";

export type ActivationMode = "push_to_talk" | "toggle" | "hands_free";
export type RecognitionMode = "fast" | "accurate";
export type ProcessingMode = "raw" | "clean" | "custom";
export type InsertionBehavior =
  | "auto_insert"
  | "live_insert"
  | "review_before_insert"
  | "copy_only";
export type ThemeMode = "system" | "light" | "dark" | "high_contrast";
export type ProfileCategory =
  | "custom"
  | "email"
  | "messaging"
  | "code_editor"
  | "browser"
  | "documents";

export interface TranscriptWord {
  text: string;
  start: number;
  end: number;
  join: boolean;
}

export interface DictationSnapshot {
  state: DictationState;
  detectedLanguage: string | null;
  languageConfidence: number | null;
  partialText: string;
  committedText: string;
  processedText: string;
  rmsLevel: number;
  durationMs: number;
  targetAppName: string | null;
  errorMessage: string | null;
  realTimeFactor: number | null;
  latencyMs: number | null;
}

export interface AudioDeviceInfo {
  id: string;
  name: string;
  isDefault: boolean;
  sampleRate: number;
  channels: number;
}

export interface AppSettings {
  onboardingCompleted: boolean;
  onboardingStep: number;
  selectedMicId: string | null;
  activationMode: ActivationMode;
  recognitionMode: RecognitionMode;
  processingMode: ProcessingMode;
  insertionBehavior: InsertionBehavior;
  manualLanguage: string | null;
  lastConfidentLanguage: string | null;
  favoriteLanguages: string[];
  shortcutDictate: string;
  shortcutCancel: string;
  cpuThreads: number;
  vadSensitivity: number;
  vadSilenceTimeoutMs: number;
  vadSpeechPaddingMs: number;
  useTinypar: boolean;
  secondPassOnStop: boolean;
  removeFillers: boolean;
  autoCapitalize: boolean;
  developerMode: boolean;
  commandPrefix: string;
  preserveClipboard: boolean;
  startAtLogin: boolean;
  historyEnabled: boolean;
  historyRetentionDays: number;
  privacyMode: boolean;
  strictOfflineMode: boolean;
  preloadModels: boolean;
  idleUnloadSeconds: number;
  lowMemoryMode: boolean;
  batterySaverMode: boolean;
  audioCuesEnabled: boolean;
  reducedMotion: boolean;
  theme: ThemeMode;
  transcriptFontSize: number;
  uiLocale: string;
  uiScalePercent: number;
  localApiEnabled: boolean;
  localApiPort: number;
  localApiToken: string;
}

export interface LanguagePackInfo {
  id: string;
  displayName: string;
  languages: string[];
  scriptVariants: string[];
  fileName: string;
  unpackedFileName: string;
  modelUrl: string;
  version: number;
  compatible: boolean;
  compressedBytes: number;
  unpackedBytes: number;
  expectedSha256: string | null;
  installed: boolean;
  updateAvailable: boolean;
  isHelper: boolean;
}

export interface DownloadProgress {
  fileName: string;
  phase: string;
  bytesDownloaded: number;
  totalBytes: number | null;
}

export interface ModelStorageStats {
  modelsDir: string;
  totalBytes: number;
  installedPacks: number;
  tinyasrVersion: number;
  hasVad: boolean;
  hasLid: boolean;
  hasPara: boolean;
}

export interface DictionaryEntry {
  id: number;
  phrase: string;
  replacement: string;
  languageCode: string | null;
  caseSensitive: boolean;
  enableContextBiasing: boolean;
  enablePostReplace: boolean;
  notes: string;
}

export interface VoiceSnippet {
  id: number;
  trigger: string;
  expansion: string;
  requiresCommandPrefix: boolean;
  enabled: boolean;
  description: string;
}

export interface AppProfile {
  id: number;
  name: string;
  category: ProfileCategory;
  appIdentifier: string;
  languageOverride: string | null;
  processingMode: ProcessingMode | null;
  insertionBehavior: InsertionBehavior | null;
  developerMode: boolean | null;
  excluded: boolean;
}

export interface TranscriptRecord {
  id: string;
  createdAt: string;
  source: string;
  language: string;
  rawText: string;
  processedText: string;
  words: TranscriptWord[];
  durationMs: number;
  latencyMs: number;
  realTimeFactor: number;
  targetApp: string | null;
  audioPath: string | null;
}

export interface FileTranscriptionOutput {
  record: TranscriptRecord;
  txt: string;
  srt: string;
  vtt: string;
  json: string;
}

export interface BatchProgress {
  fileId: string;
  progress: number;
  wordsSoFar: number;
}

export interface PermissionStatus {
  microphone: string;
  accessibility: string;
  platform: string;
  arch: string;
  osVersion: string;
}

export interface ForegroundContext {
  appIdentifier: string;
  appName: string;
  windowTitle: string;
  processId: number;
  isElevated: boolean;
  isProtectedField: boolean;
}

export interface EngineStatus {
  tinyasrVersion: number;
  modelLoaded: boolean;
  hasVad: boolean;
  hasLid: boolean;
  hasPara: boolean;
  installedPacks: number;
  recommendedThreads: number;
}

export interface PrivacyStorageInfo {
  databasePath: string;
  databaseBytes: number;
  modelsBytes: number;
  historyCount: number;
  dictionaryCount: number;
  snippetCount: number;
  profileCount: number;
}

export interface BenchmarkReport {
  language: string;
  mode: RecognitionMode;
  threads: number;
  modelLoadMs: number;
  inferenceMs: number;
  audioDurationMs: number;
  realTimeFactor: number;
  transcript: string;
  wer: number | null;
  cer: number | null;
}

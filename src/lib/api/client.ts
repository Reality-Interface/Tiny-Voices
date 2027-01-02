import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  AppProfile,
  AppSettings,
  AudioDeviceInfo,
  BatchProgress,
  BenchmarkReport,
  DictationSnapshot,
  DictionaryEntry,
  DownloadProgress,
  EngineStatus,
  FileTranscriptionOutput,
  ForegroundContext,
  LanguagePackInfo,
  ModelStorageStats,
  PermissionStatus,
  PrivacyStorageInfo,
  TranscriptRecord,
  TranscriptWord,
  VoiceSnippet,
} from "./types";

/** Typed wrapper over all Rust Tauri IPC commands and backend push events. */
export const api = {
  // Dictation
  getDictationSnapshot: () => invoke<DictationSnapshot>("get_dictation_snapshot"),
  startDictation: () => invoke<DictationSnapshot>("start_dictation"),
  stopDictation: () => invoke<DictationSnapshot>("stop_dictation"),
  cancelDictation: () => invoke<void>("cancel_dictation"),
  confirmReviewInsert: (textOverride?: string) =>
    invoke<void>("confirm_review_insert", { textOverride: textOverride ?? null }),
  copyLastTranscript: () => invoke<void>("copy_last_transcript"),
  switchLiveLanguage: (language: string) => invoke<void>("switch_live_language", { language }),
  dismissOverlay: () => invoke<void>("dismiss_dictation_overlay"),
  setOverlayExpanded: (expanded: boolean, height?: number) =>
    invoke<void>("set_overlay_expanded", { expanded, height: height ?? null }),
  setOverlaySearchFocus: (interactive: boolean) =>
    invoke<void>("set_overlay_search_focus", { interactive }),
  undoLastDictation: () => invoke<void>("undo_last_dictation"),

  // Models
  listLanguagePacks: () => invoke<LanguagePackInfo[]>("list_language_packs"),
  refreshModelCatalog: () => invoke<LanguagePackInfo[]>("refresh_model_catalog"),
  downloadLanguagePack: (packId: string) =>
    invoke<LanguagePackInfo>("download_language_pack", { packId }),
  cancelModelDownload: (packId: string) => invoke<void>("cancel_model_download", { packId }),
  importOfflineModelPack: (path: string) =>
    invoke<LanguagePackInfo>("import_offline_model_pack", { path }),
  removeLanguagePack: (packId: string) => invoke<void>("remove_language_pack", { packId }),
  verifyLanguagePack: (packId: string) => invoke<boolean>("verify_language_pack", { packId }),
  getModelStorageStats: () => invoke<ModelStorageStats>("get_model_storage_stats"),

  // Library & History
  listDictionary: () => invoke<DictionaryEntry[]>("list_dictionary"),
  upsertDictionaryEntry: (entry: DictionaryEntry) =>
    invoke<DictionaryEntry>("upsert_dictionary_entry", { entry }),
  deleteDictionaryEntry: (id: number) => invoke<void>("delete_dictionary_entry", { id }),
  exportDictionary: (format: "json" | "csv") =>
    invoke<string>("export_dictionary", { format }),
  importDictionary: (content: string, format: "json" | "csv") =>
    invoke<number>("import_dictionary", { content, format }),

  listSnippets: () => invoke<VoiceSnippet[]>("list_snippets"),
  upsertSnippet: (snippet: VoiceSnippet) => invoke<VoiceSnippet>("upsert_snippet", { snippet }),
  deleteSnippet: (id: number) => invoke<void>("delete_snippet", { id }),

  listProfiles: () => invoke<AppProfile[]>("list_profiles"),
  upsertProfile: (profile: AppProfile) => invoke<AppProfile>("upsert_profile", { profile }),
  deleteProfile: (id: number) => invoke<void>("delete_profile", { id }),

  listHistory: (query?: string, limit = 100) =>
    invoke<TranscriptRecord[]>("list_history", { query: query ?? null, limit }),
  updateHistoryText: (id: string, processedText: string) =>
    invoke<void>("update_history_text", { id, processedText }),
  deleteHistoryItem: (id: string) => invoke<void>("delete_history_item", { id }),

  // File Transcription
  transcribeAudioFile: (jobId: string, filePath: string, languageOverride?: string) =>
    invoke<FileTranscriptionOutput>("transcribe_audio_file", {
      jobId,
      filePath,
      languageOverride: languageOverride ?? null,
    }),
  cancelFileTranscription: (jobId: string) =>
    invoke<void>("cancel_file_transcription", { jobId }),
  exportTranscriptFormat: (processedText: string, words: TranscriptWord[], format: string) =>
    invoke<string>("export_transcript_format", { processedText, words, format }),
  saveExportedTranscript: (defaultName: string, extension: string, content: string) =>
    invoke<boolean>("save_exported_transcript", { defaultName, extension, content }),

  // System & Settings
  getSettings: () => invoke<AppSettings>("get_settings"),
  updateSettings: (settings: AppSettings) => invoke<AppSettings>("update_settings", { settings }),
  rotateLocalApiToken: () => invoke<AppSettings>("rotate_local_api_token"),
  listMicrophones: () => invoke<AudioDeviceInfo[]>("list_microphones"),
  getPermissionStatus: () => invoke<PermissionStatus>("get_permission_status"),
  getForegroundApp: () => invoke<ForegroundContext>("get_foreground_app"),
  getEngineStatus: () => invoke<EngineStatus>("get_engine_status"),
  getPrivacyStorageInfo: () => invoke<PrivacyStorageInfo>("get_privacy_storage_info"),
  deleteAllUserData: () => invoke<AppSettings>("delete_all_user_data"),
  runDiagnosticBenchmark: (language?: string) =>
    invoke<BenchmarkReport>("run_diagnostic_benchmark", { language: language ?? null }),
  openVerifiedLink: (linkId: "website" | "repository" | "sponsor") =>
    invoke<void>("open_verified_link", { linkId }),

  // Push events
  onDictationState: (cb: (snap: DictationSnapshot) => void): Promise<UnlistenFn> =>
    listen<DictationSnapshot>("tiny-voices://dictation-state", (e) => cb(e.payload)),
  onDownloadProgress: (cb: (prog: DownloadProgress) => void): Promise<UnlistenFn> =>
    listen<DownloadProgress>("tiny-voices://model-download-progress", (e) => cb(e.payload)),
  onFileProgress: (cb: (prog: BatchProgress) => void): Promise<UnlistenFn> =>
    listen<BatchProgress>("tiny-voices://file-progress", (e) => cb(e.payload)),
  onSettingsUpdated: (cb: (settings: AppSettings) => void): Promise<UnlistenFn> =>
    listen<AppSettings>("tiny-voices://settings-updated", (e) => cb(e.payload)),
};

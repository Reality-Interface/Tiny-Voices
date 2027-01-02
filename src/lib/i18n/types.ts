export type SupportedLocaleCode =
  | "en"
  | "de"
  | "es"
  | "fr"
  | "it"
  | "pt"
  | "nl"
  | "pl"
  | "sv"
  | "tr"
  | "ru"
  | "uk"
  | "ar"
  | "fa"
  | "hi"
  | "ta"
  | "vi"
  | "id"
  | "th"
  | "ja"
  | "ko"
  | "zh";

export type UiLocaleSetting = "system" | SupportedLocaleCode;

export interface UiLanguageOption {
  code: SupportedLocaleCode;
  nativeLabel: string;
  englishLabel: string;
  rtl?: boolean;
}

export const UI_LANGUAGES: UiLanguageOption[] = [
  { code: "en", nativeLabel: "English", englishLabel: "English" },
  { code: "de", nativeLabel: "Deutsch", englishLabel: "German" },
  { code: "es", nativeLabel: "Español", englishLabel: "Spanish" },
  { code: "fr", nativeLabel: "Français", englishLabel: "French" },
  { code: "it", nativeLabel: "Italiano", englishLabel: "Italian" },
  { code: "pt", nativeLabel: "Português", englishLabel: "Portuguese" },
  { code: "nl", nativeLabel: "Nederlands", englishLabel: "Dutch" },
  { code: "pl", nativeLabel: "Polski", englishLabel: "Polish" },
  { code: "sv", nativeLabel: "Svenska", englishLabel: "Swedish" },
  { code: "tr", nativeLabel: "Türkçe", englishLabel: "Turkish" },
  { code: "ru", nativeLabel: "Русский", englishLabel: "Russian" },
  { code: "uk", nativeLabel: "Українська", englishLabel: "Ukrainian" },
  { code: "ar", nativeLabel: "العربية", englishLabel: "Arabic", rtl: true },
  { code: "fa", nativeLabel: "فارسی", englishLabel: "Persian", rtl: true },
  { code: "hi", nativeLabel: "हिन्दी", englishLabel: "Hindi" },
  { code: "ta", nativeLabel: "தமிழ்", englishLabel: "Tamil" },
  { code: "vi", nativeLabel: "Tiếng Việt", englishLabel: "Vietnamese" },
  { code: "id", nativeLabel: "Bahasa Indonesia", englishLabel: "Indonesian" },
  { code: "th", nativeLabel: "ไทย", englishLabel: "Thai" },
  { code: "ja", nativeLabel: "日本語", englishLabel: "Japanese" },
  { code: "ko", nativeLabel: "한국어", englishLabel: "Korean" },
  { code: "zh", nativeLabel: "简体中文", englishLabel: "Chinese (Simplified)" },
];

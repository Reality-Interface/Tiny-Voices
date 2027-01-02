/** Human-readable display metadata for TinyASR / TinyLID spoken language and script codes. */
export interface SpeechLanguageMeta {
  code: string;
  shortCode: string;
  fullName: string;
}

const SPEECH_NAMES: Record<string, string> = {
  auto: "Auto-detect (TinyLID)",
  en: "English",
  de: "Deutsch (German)",
  es: "Español (Spanish)",
  fr: "Français (French)",
  it: "Italiano (Italian)",
  pt: "Português (Portuguese)",
  nl: "Nederlands (Dutch)",
  pl: "Polski (Polish)",
  ru: "Русский (Russian)",
  uk: "Українська (Ukrainian)",
  be: "Беларуская (Belarusian)",
  bg: "Български (Bulgarian)",
  cs: "Čeština (Czech)",
  da: "Dansk (Danish)",
  el: "Ελληνικά (Greek)",
  et: "Eesti (Estonian)",
  fi: "Suomi (Finnish)",
  hr: "Hrvatski (Croatian)",
  hu: "Magyar (Hungarian)",
  lt: "Lietuvių (Lithuanian)",
  lv: "Latviešu (Latvian)",
  no: "Norsk (Norwegian)",
  nb: "Norsk Bokmål (Norwegian)",
  ro: "Română (Romanian)",
  sk: "Slovenčina (Slovak)",
  sl: "Slovenščina (Slovenian)",
  sr: "Српски (Serbian)",
  sv: "Svenska (Swedish)",
  tr: "Türkçe (Turkish)",
  ar: "العربية (Arabic)",
  fa: "فارسی (Persian)",
  he: "עברית (Hebrew)",
  hi: "हिन्दी (Hindi)",
  ta: "தமிழ் (Tamil)",
  kn: "ಕನ್ನಡ (Kannada)",
  ml: "മലയാളം (Malayalam)",
  te: "తెలుగు (Telugu)",
  bn: "বাংলা (Bengali)",
  gu: "ગુજરાતી (Gujarati)",
  mr: "मराठी (Marathi)",
  pa: "ਪੰਜਾਬੀ (Punjabi)",
  ur: "اردو (Urdu)",
  vi: "Tiếng Việt (Vietnamese)",
  id: "Bahasa Indonesia (Indonesian)",
  ms: "Bahasa Melayu (Malay)",
  th: "ไทย (Thai)",
  km: "ខ្មែរ (Khmer)",
  my: "မြန်မာ (Burmese)",
  lo: "ລາວ (Lao)",
  ja: "日本語 (Japanese)",
  ko: "한국어 (Korean)",
  zh: "中文 (Chinese)",
  "zh-hans": "简体中文 (Chinese Simplified)",
  "zh-hant": "繁體中文 (Chinese Traditional)",
  yue: "粵語 (Cantonese)",
  uz: "Oʻzbek (Uzbek)",
  "uz-latn": "Oʻzbek · Latin (Uzbek)",
  "uz-cyrl": "Ўзбек · Cyrillic (Uzbek)",
  kk: "Қазақ (Kazakh)",
  ky: "Кыргызча (Kyrgyz)",
  tg: "Тоҷикӣ (Tajik)",
  az: "Azərbaycanca (Azerbaijani)",
  hy: "Հայերեն (Armenian)",
  ka: "ქართული (Georgian)",
  sw: "Kiswahili (Swahili)",
  am: "አማርኛ (Amharic)",
  af: "Afrikaans",
  ca: "Català (Catalan)",
  eu: "Euskara (Basque)",
  gl: "Galego (Galician)",
  cy: "Cymraeg (Welsh)",
  ga: "Gaeilge (Irish)",
  is: "Íslenska (Icelandic)",
  mt: "Malti (Maltese)",
  tl: "Tagalog (Filipino)",
};

/** Formats concise uppercase pill badge (`EN`, `DE`, `TA`, `ZH-HANS`). */
export function formatShortLangCode(code: string): string {
  const norm = code.trim();
  if (!norm || norm.toLowerCase() === "auto") return "AUTO";
  return norm.toUpperCase();
}

/** Resolves human-readable full name alongside short uppercase code for a spoken language tag. */
export function getSpeechLanguageMeta(code: string): SpeechLanguageMeta {
  const raw = code.trim();
  const key = raw.toLowerCase().replaceAll("_", "-");
  const base = key.split("-")[0];
  const fullName = SPEECH_NAMES[key] ?? SPEECH_NAMES[base] ?? raw.toUpperCase();
  return {
    code: raw,
    shortCode: formatShortLangCode(raw),
    fullName,
  };
}

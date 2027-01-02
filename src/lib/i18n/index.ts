import { en, type MessageKey } from "./en";
import { de } from "./de";
import { worldLocales } from "./world";
import { UI_LANGUAGES, type SupportedLocaleCode } from "./types";

export { type MessageKey } from "./en";
export { UI_LANGUAGES, type SupportedLocaleCode, type UiLocaleSetting } from "./types";

/** Detects the best supported UI locale from OS / WebView `navigator.language`, falling back to `en`. */
export function detectSystemLocale(): SupportedLocaleCode {
  if (typeof navigator === "undefined") return "en";
  const raw = (navigator.language || "en").toLowerCase().replace("_", "-");
  const base = raw.split("-")[0] as SupportedLocaleCode;
  if (UI_LANGUAGES.some((l) => l.code === base)) {
    return base;
  }
  return "en";
}

/** Resolves a stored setting (`"system"` or locale tag) into a concrete supported UI locale. */
export function resolveEffectiveLocale(uiLocale?: string | null): SupportedLocaleCode {
  if (!uiLocale || uiLocale === "en") return "en";
  if (uiLocale === "system") return detectSystemLocale();
  const norm = uiLocale.toLowerCase().split("-")[0] as SupportedLocaleCode;
  return UI_LANGUAGES.some((l) => l.code === norm) ? norm : "en";
}

/** Returns `true` when the active UI language uses right-to-left script direction. */
export function isRtlLocale(code: SupportedLocaleCode): boolean {
  return UI_LANGUAGES.find((l) => l.code === code)?.rtl === true;
}

/** Resolves a localized string with `{placeholder}` substitution, falling back cleanly to English. */
export function translate(
  uiLocale: string | null | undefined,
  key: MessageKey,
  vars?: Record<string, string | number>,
): string {
  const effective = resolveEffectiveLocale(uiLocale);
  let template: string = en[key];
  if (effective === "de") {
    template = de[key];
  } else if (effective !== "en") {
    template = worldLocales[effective]?.[key] ?? en[key];
  }
  if (!vars) return template;
  return Object.entries(vars).reduce(
    (acc, [k, v]) => acc.replaceAll(`{${k}}`, String(v)),
    template,
  );
}

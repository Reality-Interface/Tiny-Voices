import { clsx, type ClassValue } from "clsx";
import { twMerge } from "tailwind-merge";

/** Combines conditional class names with Tailwind class deduplication. */
export function cn(...inputs: ClassValue[]): string {
  return twMerge(clsx(inputs));
}

/** Formats byte counts into compact KiB / MiB / GiB labels. */
export function formatBytes(bytes: number): string {
  if (bytes <= 0) return "0 B";
  const units = ["B", "KiB", "MiB", "GiB"];
  const idx = Math.min(units.length - 1, Math.floor(Math.log(bytes) / Math.log(1024)));
  const val = bytes / 1024 ** idx;
  return `${val >= 10 || idx === 0 ? val.toFixed(0) : val.toFixed(1)} ${units[idx]}`;
}

/** Formats milliseconds into `MM:SS`. */
export function formatDuration(ms: number): string {
  const totalSec = Math.max(0, Math.floor(ms / 1000));
  const m = Math.floor(totalSec / 60);
  const s = totalSec % 60;
  return `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
}

/** Formats raw OS permission status strings cleanly without underscores. */
export function formatPermissionLabel(value?: string | null, fallback = "Checking…"): string {
  if (!value) return fallback;
  switch (value.toLowerCase()) {
    case "granted":
      return "Granted";
    case "denied":
      return "Denied";
    case "prompt":
      return "Ask when used";
    case "not_required":
      return "Not required";
    default:
      return value.replaceAll("_", " ");
  }
}

/** Converts a browser KeyboardEvent into a Tauri global-shortcut string (returns null for bare modifiers). */
export function formatShortcutFromEvent(e: KeyboardEvent): string | null {
  const ignore = new Set(["Control", "Shift", "Alt", "Meta", "OS", "AltGraph"]);
  if (ignore.has(e.key)) return null;

  const mods: string[] = [];
  if (e.ctrlKey || e.metaKey) mods.push("CmdOrCtrl");
  if (e.shiftKey) mods.push("Shift");
  if (e.altKey) mods.push("Alt");

  let key = e.key;
  if (key === " ") key = "Space";
  else if (key.length === 1) key = key.toUpperCase();
  else if (key.startsWith("Arrow")) key = key.replace("Arrow", "");

  return mods.length > 0 ? [...mods, key].join("+") : key;
}

export interface BrandTextPart {
  text: string;
  isBrand: boolean;
}

/** Splits localized headings so only the "Tiny Voices" app name renders in the logo wordmark font. */
export function splitBrandParts(text: string): BrandTextPart[] {
  const tokens = text.split(/(Tiny[ -]Voices)/g).filter((part) => part.length > 0);
  return tokens.map((part) => ({
    text: part,
    isBrand: /^Tiny[ -]Voices$/.test(part),
  }));
}

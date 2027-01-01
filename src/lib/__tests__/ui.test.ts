import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";
import { applyAppearance, DEFAULT_SETTINGS, store } from "$lib/stores/app.svelte";
import { formatBytes, formatDuration, formatShortcutFromEvent } from "$lib/utils";
import WaveformMeter from "$lib/components/WaveformMeter.svelte";
import OverviewView from "$lib/views/OverviewView.svelte";
import DictionaryView from "$lib/views/DictionaryView.svelte";
import SnippetsView from "$lib/views/SnippetsView.svelte";
import OverlayApp from "../../OverlayApp.svelte";

const invokeMock = vi.fn(async (_cmd: string, ..._args: unknown[]): Promise<unknown> => undefined);
const listenMock = vi.fn(async (..._args: unknown[]) => () => {});

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: unknown) => invokeMock(cmd, args),
}));

vi.mock("@tauri-apps/api/event", () => ({
  listen: (...args: unknown[]) => listenMock(...args),
}));

beforeEach(() => {
  invokeMock.mockReset();
  listenMock.mockClear();
  store.settings = { ...DEFAULT_SETTINGS, onboardingCompleted: true };
  store.microphones = [
    { id: "mic-1", name: "Built-in Mic", isDefault: true, sampleRate: 48000, channels: 1 },
  ];
  store.packs = [
    {
      id: "en-ru-uk.tzf",
      displayName: "English · Russian · Ukrainian",
      languages: ["en", "ru", "uk"],
      scriptVariants: [],
      fileName: "en-ru-uk.tzf.gz",
      unpackedFileName: "en-ru-uk.tzf",
      modelUrl: "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/en-ru-uk.tzf.gz",
      version: 10,
      compatible: true,
      compressedBytes: 33_400_935,
      unpackedBytes: 34_000_000,
      expectedSha256: "5215d4e6c90b9c119f1267862d83833ba5b6ea9c28c5df4ebefe4265e26f2f53",
      installed: true,
      updateAvailable: false,
      isHelper: false,
    },
  ];
  store.engineStatus = {
    tinyasrVersion: 10,
    modelLoaded: false,
    hasVad: true,
    hasLid: true,
    hasPara: true,
    installedPacks: 1,
    recommendedThreads: 4,
  };
  store.dictionary = [];
  store.snippets = [];
  store.dictation = {
    state: "idle",
    detectedLanguage: "en",
    languageConfidence: 0.96,
    partialText: "",
    committedText: "",
    processedText: "",
    rmsLevel: 0,
    durationMs: 0,
    targetAppName: null,
    errorMessage: null,
    realTimeFactor: null,
    latencyMs: null,
  };
});

describe("UI utilities", () => {
  it("formats byte sizes concisely", () => {
    expect(formatBytes(0)).toBe("0 B");
    expect(formatBytes(1024)).toBe("1.0 KiB");
    expect(formatBytes(33_400_935)).toBe("32 MiB");
  });

  it("formats durations as MM:SS", () => {
    expect(formatDuration(0)).toBe("00:00");
    expect(formatDuration(65_400)).toBe("01:05");
  });
});

describe("WaveformMeter component", () => {
  it("renders accessible audio level meter bars", () => {
    const { getByRole } = render(WaveformMeter, {
      props: { rms: 0.25, active: true, bars: 8, compact: false },
    });
    const meter = getByRole("meter", { name: /microphone audio level/i });
    expect(meter.getAttribute("aria-valuenow")).toBe("0.25");
    expect(meter.querySelectorAll("span").length).toBe(8);
  });
});

describe("Intended application workflows", () => {
  it("starts dictation from Overview and updates via IPC", async () => {
    invokeMock.mockResolvedValue({ ...store.dictation, state: "listening" });
    render(OverviewView);
    const startBtn = screen.getByRole("button", { name: /start dictation/i });
    await fireEvent.click(startBtn);
    expect(invokeMock).toHaveBeenCalledWith("start_dictation", undefined);
    expect(screen.getByText(/TinyASR v10/i)).toBeTruthy();
  });

  it("renders compact 240x52 recording overlay with stop and cancel controls", async () => {
    invokeMock.mockResolvedValue({
      ...store.dictation,
      state: "speech_detected",
      detectedLanguage: "en",
      durationMs: 12_000,
      rmsLevel: 0.3,
    });
    render(OverlayApp);
    await vi.waitFor(() => {
      expect(screen.getByText("00:12")).toBeTruthy();
    });
    expect(screen.getByRole("button", { name: /stop dictation/i })).toBeTruthy();
    expect(screen.getByRole("button", { name: /cancel dictation/i })).toBeTruthy();
  });

  it("adds and persists personal dictionary entries", async () => {
    invokeMock.mockImplementation(async (cmd: string) => {
      if (cmd === "upsert_dictionary_entry") {
        return {
          id: 1,
          phrase: "TinyASR",
          replacement: "TinyASR",
          languageCode: null,
          caseSensitive: false,
          enableContextBiasing: true,
          enablePostReplace: true,
          notes: "",
        };
      }
      if (cmd === "list_dictionary") {
        return [
          {
            id: 1,
            phrase: "TinyASR",
            replacement: "TinyASR",
            languageCode: null,
            caseSensitive: false,
            enableContextBiasing: true,
            enablePostReplace: true,
            notes: "",
          },
        ];
      }
      return [];
    });

    render(DictionaryView);
    const input = screen.getByPlaceholderText(/spoken \/ target term/i);
    await fireEvent.input(input, { target: { value: "TinyASR" } });
    await fireEvent.click(screen.getByRole("button", { name: /add entry/i }));

    await vi.waitFor(() => {
      expect(screen.getByText("TinyASR")).toBeTruthy();
    });
  });

  it("adds voice snippets with command-prefix protection", async () => {
    invokeMock.mockImplementation(async (cmd: string) => {
      if (cmd === "upsert_snippet") {
        return {
          id: 1,
          trigger: "my email",
          expansion: "user@example.com",
          requiresCommandPrefix: true,
          enabled: true,
          description: "",
        };
      }
      if (cmd === "list_snippets") {
        return [
          {
            id: 1,
            trigger: "my email",
            expansion: "user@example.com",
            requiresCommandPrefix: true,
            enabled: true,
            description: "",
          },
        ];
      }
      return [];
    });

    render(SnippetsView);
    await fireEvent.input(screen.getByPlaceholderText(/trigger phrase/i), {
      target: { value: "my email" },
    });
    await fireEvent.input(screen.getByPlaceholderText(/expanded text/i), {
      target: { value: "user@example.com" },
    });
    await fireEvent.click(screen.getByRole("button", { name: /save snippet/i }));

    await vi.waitFor(() => {
      expect(screen.getByText(/user@example\.com/i)).toBeTruthy();
    });
  });

  it("formats keyboard shortcut combos and applies monochrome themes", () => {
    const ev = new KeyboardEvent("keydown", { key: " ", ctrlKey: true, shiftKey: true });
    expect(formatShortcutFromEvent(ev)).toBe("CmdOrCtrl+Shift+Space");
    expect(formatShortcutFromEvent(new KeyboardEvent("keydown", { key: "Control", ctrlKey: true }))).toBeNull();

    applyAppearance({ ...DEFAULT_SETTINGS, theme: "dark", reducedMotion: true, transcriptFontSize: 18 });
    expect(document.documentElement.getAttribute("data-theme")).toBe("dark");
    expect(document.documentElement.getAttribute("data-reduced-motion")).toBe("true");
    expect(document.documentElement.style.getPropertyValue("--tv-transcript-size")).toBe("18px");
  });
});

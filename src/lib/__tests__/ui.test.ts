import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";
import { applyAppearance, DEFAULT_SETTINGS, store } from "$lib/stores/app.svelte";
import { detectSystemLocale, resolveEffectiveLocale, UI_LANGUAGES } from "$lib/i18n";
import {
  formatBytes,
  formatDuration,
  formatPermissionLabel,
  formatShortcutFromEvent,
} from "$lib/utils";
import WaveformMeter from "$lib/components/WaveformMeter.svelte";
import OnboardingFlow from "$lib/components/OnboardingFlow.svelte";
import Sidebar from "$lib/components/Sidebar.svelte";
import OverviewView from "$lib/views/OverviewView.svelte";
import SettingsView from "$lib/views/SettingsView.svelte";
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
  store.permissions = null;
  store.permissionError = null;
  store.microphoneError = null;
  store.environmentLoading = false;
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
    expect(formatPermissionLabel("not_required")).toBe("Not required");
    expect(formatPermissionLabel("prompt")).toBe("Ask when used");
  });

  it("keeps permissions working in onboarding even if microphone scan fails", async () => {
    store.settings = { ...DEFAULT_SETTINGS, onboardingCompleted: false, onboardingStep: 1 };
    store.microphones = [];
    invokeMock.mockImplementation(async (cmd: string) => {
      if (cmd === "get_settings") return { ...DEFAULT_SETTINGS, onboardingCompleted: false, onboardingStep: 1 };
      if (cmd === "list_microphones") throw new Error("WASAPI device busy");
      if (cmd === "get_permission_status") {
        return {
          microphone: "granted",
          accessibility: "not_required",
          platform: "windows",
          arch: "x86_64",
          osVersion: "Windows 11",
        };
      }
      if (cmd === "get_engine_status") return store.engineStatus;
      if (cmd === "get_dictation_snapshot") return store.dictation;
      if (cmd === "list_language_packs") return store.packs;
      return [];
    });

    await store.bootstrap();
    render(OnboardingFlow);

    await vi.waitFor(() => {
      expect(screen.getByText("Granted")).toBeTruthy();
      expect(screen.getByText("Not required")).toBeTruthy();
    });
    expect(screen.queryByText(/Checking…/i)).toBeNull();
    expect(screen.getByText(/Could not list audio devices/i)).toBeTruthy();
  });

  it("shows macOS permission guidance when microphone or accessibility is denied", async () => {
    store.settings = { ...DEFAULT_SETTINGS, onboardingCompleted: false, onboardingStep: 1 };
    store.permissions = {
      microphone: "denied",
      accessibility: "denied",
      platform: "macos",
      arch: "aarch64",
      osVersion: "macOS Version 15",
    };

    render(OnboardingFlow);
    expect(screen.getAllByText("Denied").length).toBe(2);
    expect(screen.getByText(/Privacy & Security → Microphone/i)).toBeTruthy();
    expect(screen.getByText(/Privacy & Security → Accessibility/i)).toBeTruthy();
  });

  it("toggles start at login through update_settings in Settings", async () => {
    invokeMock.mockImplementation(async (cmd: string, args?: unknown) => {
      if (cmd === "get_privacy_storage_info") {
        return {
          historyEnabled: false,
          privacyMode: false,
          transcriptCount: 0,
          retainedAudioFiles: 0,
          databaseBytes: 4096,
          modelsBytes: 0,
        };
      }
      if (cmd === "update_settings") {
        return (args as { settings: typeof DEFAULT_SETTINGS }).settings;
      }
      return undefined;
    });

    render(SettingsView);
    const label = screen.getByText(/start at login/i).closest("label");
    const toggle = label?.querySelector('[role="switch"]') as HTMLElement;
    expect(toggle).toBeTruthy();
    await fireEvent.click(toggle);

    await vi.waitFor(() => {
      expect(invokeMock).toHaveBeenCalledWith(
        "update_settings",
        expect.objectContaining({
          settings: expect.objectContaining({ startAtLogin: true }),
        }),
      );
    });
  });

  it("displays v0.1.0 across Sidebar, OnboardingFlow, and SettingsView", async () => {
    invokeMock.mockImplementation(async (cmd: string) => {
      if (cmd === "get_privacy_storage_info") {
        return {
          historyCount: 0,
          dictionaryCount: 0,
          databaseBytes: 1024,
          modelsBytes: 0,
        };
      }
      return undefined;
    });

    const sidebar = render(Sidebar);
    expect(screen.getAllByText("v0.1.0").length).toBeGreaterThanOrEqual(1);
    const brandTitle = screen.getByText("Tiny Voices");
    expect(brandTitle.className).toContain("font-brand");
    expect(brandTitle.className).not.toContain("truncate");
    expect(screen.getByText("Overview").className).not.toContain("font-brand");
    sidebar.unmount();

    store.settings = { ...DEFAULT_SETTINGS, onboardingCompleted: false, onboardingStep: 0 };
    const onboarding = render(OnboardingFlow);
    expect(screen.getByRole("heading", { level: 1, name: "Tiny Voices Setup" })).toBeTruthy();
    expect(screen.getByText("Tiny Voices").className).toContain("font-brand");
    expect(screen.getAllByText("v0.1.0").length).toBeGreaterThanOrEqual(1);
    onboarding.unmount();

    store.settings = { ...DEFAULT_SETTINGS, onboardingCompleted: true };
    const settingsView = render(SettingsView);
    expect(screen.getByLabelText("Tiny Voices v0.1.0")).toBeTruthy();
    const badgeBrand = screen.getAllByText("Tiny Voices")[0];
    expect(badgeBrand.className).toContain("font-brand");
    settingsView.unmount();
  });

  it("supports 22 UI locales, system auto-detection, RTL direction, and live German switch in Onboarding", async () => {
    expect(UI_LANGUAGES.length).toBe(22);

    const langSpy = vi.spyOn(navigator, "language", "get").mockReturnValue("de-AT");
    expect(detectSystemLocale()).toBe("de");
    expect(resolveEffectiveLocale("system")).toBe("de");

    langSpy.mockReturnValue("xx-YY");
    expect(detectSystemLocale()).toBe("en");
    expect(resolveEffectiveLocale("system")).toBe("en");
    langSpy.mockRestore();

    applyAppearance({ ...DEFAULT_SETTINGS, uiLocale: "ar" });
    expect(document.documentElement.getAttribute("lang")).toBe("ar");
    expect(document.documentElement.getAttribute("dir")).toBe("rtl");

    store.settings = { ...DEFAULT_SETTINGS, onboardingCompleted: false, onboardingStep: 0 };
    invokeMock.mockImplementation(async (cmd: string, args?: unknown) => {
      if (cmd === "update_settings") {
        return (args as { settings: typeof DEFAULT_SETTINGS }).settings;
      }
      return undefined;
    });

    render(OnboardingFlow);
    const select = screen.getByLabelText(/App Language/i) as HTMLSelectElement;
    await fireEvent.change(select, { target: { value: "de" } });

    await vi.waitFor(() => {
      expect(screen.getByRole("heading", { level: 1, name: "Tiny-Voices-Einrichtung" })).toBeTruthy();
      expect(document.documentElement.getAttribute("lang")).toBe("de");
      expect(document.documentElement.getAttribute("dir")).toBe("ltr");
    });
  });

  it("applies light theme and uses cohesive searchable language dropdown in OverlayApp and Overview", async () => {
    store.settings = { ...DEFAULT_SETTINGS, onboardingCompleted: true, theme: "dark" };
    invokeMock.mockImplementation(async (cmd: string, args?: unknown) => {
      if (cmd === "update_settings") {
        return (args as { settings: typeof DEFAULT_SETTINGS }).settings;
      }
      if (cmd === "get_settings") {
        return { ...DEFAULT_SETTINGS, theme: "light", uiLocale: "en", manualLanguage: null };
      }
      if (cmd === "get_dictation_snapshot") {
        return { ...store.dictation, state: "listening", detectedLanguage: "en" };
      }
      if (cmd === "list_language_packs") {
        return store.packs;
      }
      return undefined;
    });

    const sidebar = render(Sidebar);
    await fireEvent.click(screen.getByRole("button", { name: /Switch light or dark theme/i }));
    await vi.waitFor(() => {
      expect(document.documentElement.getAttribute("data-theme")).toBe("light");
    });
    sidebar.unmount();

    const overlay = render(OverlayApp);
    await vi.waitFor(() => {
      const langButton = screen.getByRole("button", { name: /Switch recognition language/i });
      expect(langButton).toBeTruthy();
      expect(overlay.container.innerHTML).toContain("bg-white/95");
    });

    const langButton = screen.getByRole("button", { name: /Switch recognition language/i });
    await fireEvent.click(langButton);

    await vi.waitFor(() => {
      expect(invokeMock).toHaveBeenCalledWith("set_overlay_expanded", {
        expanded: true,
        height: 236,
      });
      expect(screen.getByPlaceholderText(/Search language or code/i)).toBeTruthy();
      expect(screen.getByText(/Русский \(Russian\)/i)).toBeTruthy();
    });

    const searchBox = screen.getByPlaceholderText(/Search language or code/i);
    await fireEvent.input(searchBox, { target: { value: "rus" } });
    await fireEvent.click(screen.getByRole("option", { name: /RU/i }));

    await vi.waitFor(() => {
      expect(invokeMock).toHaveBeenCalledWith("switch_live_language", { language: "ru" });
      expect(invokeMock).toHaveBeenCalledWith("set_overlay_expanded", {
        expanded: false,
        height: 52,
      });
    });
    overlay.unmount();

    render(OverviewView);
    const overviewDropdown = screen.getByRole("button", { name: /Recognition Language/i });
    await fireEvent.click(overviewDropdown);
    await vi.waitFor(() => {
      expect(screen.getByText(/Українська \(Ukrainian\)/i)).toBeTruthy();
    });
    await fireEvent.click(screen.getByRole("option", { name: /UK/i }));
    await vi.waitFor(() => {
      expect(invokeMock).toHaveBeenCalledWith("switch_live_language", { language: "uk" });
    });
  });

  it("rotates the local loopback API key via rotate_local_api_token in SettingsView", async () => {
    store.settings = { ...DEFAULT_SETTINGS, localApiEnabled: true, localApiToken: "tv_initial" };
    invokeMock.mockImplementation(async (cmd: string) => {
      if (cmd === "get_privacy_storage_info") {
        return { historyCount: 0, dictionaryCount: 0, databaseBytes: 1024, modelsBytes: 0 };
      }
      if (cmd === "rotate_local_api_token") {
        return { ...store.settings, localApiToken: "tv_rotated_token_123" };
      }
      return undefined;
    });

    render(SettingsView);
    await fireEvent.click(screen.getByRole("button", { name: /Generate New Key/i }));

    await vi.waitFor(() => {
      expect(invokeMock).toHaveBeenCalledWith("rotate_local_api_token", undefined);
      expect(store.settings.localApiToken).toBe("tv_rotated_token_123");
    });
  });

  it("displays About info with Gowtham Sridhar, Reality Interface Organization, and website link in SettingsView", async () => {
    invokeMock.mockImplementation(async (cmd: string) => {
      if (cmd === "get_privacy_storage_info") {
        return { historyCount: 0, dictionaryCount: 0, databaseBytes: 1024, modelsBytes: 0 };
      }
      return undefined;
    });

    const view = render(SettingsView);
    expect(screen.getByText("Gowtham Sridhar")).toBeTruthy();
    expect(screen.getByText("Reality Interface Organization")).toBeTruthy();

    const websiteLink = screen.getByRole("link", { name: /https:\/\/www\.gowthamsridhar\.com\//i });
    expect(websiteLink).toBeTruthy();
    await fireEvent.click(websiteLink);

    await vi.waitFor(() => {
      expect(invokeMock).toHaveBeenCalledWith("open_verified_link", { linkId: "website" });
    });

    const sponsorLink = screen.getByRole("link", { name: /Sponsor on GitHub/i });
    expect(sponsorLink.getAttribute("href")).toBe("https://github.com/sponsors/Reality-Interface");
    await fireEvent.click(sponsorLink);

    await vi.waitFor(() => {
      expect(invokeMock).toHaveBeenCalledWith("open_verified_link", { linkId: "sponsor" });
    });
    view.unmount();

    store.settings = { ...DEFAULT_SETTINGS, uiLocale: "de" };
    render(SettingsView);
    expect(screen.getByRole("heading", { level: 2, name: "Über Tiny Voices" })).toBeTruthy();
  });

  it("scales root UI size comfortably (default 115%) and lets users customize text sizes in Onboarding and Settings", async () => {
    expect(DEFAULT_SETTINGS.uiScalePercent).toBe(115);
    expect(DEFAULT_SETTINGS.transcriptFontSize).toBe(18);

    applyAppearance({ ...DEFAULT_SETTINGS, uiScalePercent: 145 });
    expect(document.documentElement.style.fontSize).toBe("23.2px");

    store.settings = { ...DEFAULT_SETTINGS, onboardingCompleted: true };
    invokeMock.mockImplementation(async (cmd: string, args?: unknown) => {
      if (cmd === "get_privacy_storage_info") {
        return { historyCount: 0, dictionaryCount: 0, databaseBytes: 1024, modelsBytes: 0 };
      }
      if (cmd === "update_settings") {
        return (args as { settings: typeof DEFAULT_SETTINGS }).settings;
      }
      return undefined;
    });

    const settingsView = render(SettingsView);
    await fireEvent.click(screen.getByRole("button", { name: /Extra Large \(145%\)/i }));
    await vi.waitFor(() => {
      expect(invokeMock).toHaveBeenCalledWith(
        "update_settings",
        expect.objectContaining({
          settings: expect.objectContaining({ uiScalePercent: 145 }),
        }),
      );
      expect(document.documentElement.style.fontSize).toBe("23.2px");
    });
    settingsView.unmount();

    // Ensure floating 240x52 overlay root never scales outside its compact frame
    document.documentElement.classList.add("overlay-root");
    document.documentElement.style.fontSize = "16px";
    applyAppearance({ ...DEFAULT_SETTINGS, uiScalePercent: 145 });
    expect(document.documentElement.style.fontSize).toBe("16px");
    document.documentElement.classList.remove("overlay-root");
  });
});

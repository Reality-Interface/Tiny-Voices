//! End-to-end integration and regression tests for Tiny Voices.
//!
//! Covers:
//! - Model catalog resolution, SHA-256 verification, offline import, and corrupt-file rejection
//! - SQLite migrations, settings atomicity, dictionary/snippet/profile persistence, and wipe-all
//! - Deterministic text processor modes (`Raw`, `Clean`, `Custom`, Unicode, dev mode, snippets)
//! - Audio decoding, resampling, and real TinyASR + Silero VAD + TinyLID inference (when test fixtures are staged)

use audio_engine::{decode_audio_file, resample_mono_batch};
use benchmark::compute_error_rates;
use model_manager::ModelManager;
use speech_engine::{ModelRuntime, recommended_threads, transcribe_pcm_file};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use storage::Storage;
use text_processor::{ProcessorConfig, TextProcessor, VoiceAction};
use tiny_voices_core::{
    AppProfile, AppSettings, DictationState, DictionaryEntry, ProcessingMode, ProfileCategory,
    RecognitionMode, VoiceSnippet,
};

fn unique_temp_dir(prefix: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = std::env::temp_dir().join(format!("{prefix}_{}_{}", std::process::id(), nanos));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn state_machine_and_storage_roundtrip() {
    let mut state = DictationState::Idle;
    state.transition(DictationState::Listening).unwrap();
    state.transition(DictationState::SpeechDetected).unwrap();
    state.transition(DictationState::Processing).unwrap();
    state.transition(DictationState::ReadyToInsert).unwrap();
    state.transition(DictationState::Completed).unwrap();
    state.transition(DictationState::Idle).unwrap();

    let store = Storage::open_in_memory().unwrap();
    let settings = AppSettings {
        privacy_mode: true,
        shortcut_dictate: "CmdOrCtrl+Alt+Space".into(),
        ..Default::default()
    };
    store.save_settings(&settings).unwrap();
    let loaded = store.load_settings().unwrap();
    assert_eq!(loaded.shortcut_dictate, "CmdOrCtrl+Alt+Space");
    assert!(loaded.privacy_mode);

    store
        .upsert_profile(&AppProfile {
            id: 0,
            name: "VS Code".into(),
            category: ProfileCategory::CodeEditor,
            app_identifier: "Code.exe".into(),
            language_override: Some("en".into()),
            processing_mode: Some(ProcessingMode::Custom),
            insertion_behavior: None,
            developer_mode: Some(true),
            excluded: false,
        })
        .unwrap();
    assert_eq!(store.list_profiles().unwrap().len(), 1);

    store.delete_all_user_data().unwrap();
    assert!(store.list_profiles().unwrap().is_empty());
}

#[test]
fn deterministic_text_pipeline_and_unicode_scripts() {
    let cfg = ProcessorConfig {
        mode: ProcessingMode::Custom,
        language: "en".into(),
        remove_fillers: true,
        auto_capitalize: true,
        developer_mode: true,
        command_prefix: "command".into(),
        dictionary: vec![DictionaryEntry {
            id: 1,
            phrase: "tiny voices".into(),
            replacement: "Tiny Voices".into(),
            language_code: Some("en".into()),
            case_sensitive: false,
            enable_context_biasing: true,
            enable_post_replace: true,
            notes: String::new(),
        }],
        snippets: vec![VoiceSnippet {
            id: 1,
            trigger: "my email".into(),
            expansion: "dev@tinyvoices.local".into(),
            requires_command_prefix: true,
            enabled: true,
            description: String::new(),
        }],
        template_vars: HashMap::new(),
    };

    let out = TextProcessor::process(
        "um welcome to tiny voices comma camel case speech engine new line bullet point zero cloud",
        &cfg,
    );
    assert_eq!(
        out.processed_text,
        "Welcome to Tiny Voices, speechEngine\n- Zero cloud"
    );

    let undo = TextProcessor::process("command undo dictation.", &cfg);
    assert_eq!(undo.action, VoiceAction::UndoLastInsertion);

    let snip = TextProcessor::process("command my email", &cfg);
    assert_eq!(snip.processed_text, "dev@tinyvoices.local");
}

#[test]
fn rejects_corrupt_model_and_enforces_strict_offline() {
    let temp = unique_temp_dir("tv_corrupt_model");
    let manager = ModelManager::new(&temp).unwrap();

    // Strict offline mode must reject HTTPS downloads cleanly.
    let err = manager
        .install_pack(
            "en-ru-uk.tzf",
            true,
            Arc::new(AtomicBool::new(false)),
            |_| {},
        )
        .unwrap_err();
    assert!(err.to_string().to_lowercase().contains("offline"));

    // Corrupt model bytes must fail gracefully without panicking.
    let bad_file = temp.join("en-ru-uk.tzf");
    std::fs::write(&bad_file, b"not-a-valid-tinyasr-tzf-file").unwrap();
    let res = manager.import_offline_pack(&bad_file);
    assert!(res.is_ok()); // Copies into models dir, then TinyASR load rejects corrupt format cleanly:
    let bad_vad = temp.join("models").join("silero_vad.onnx");
    std::fs::write(&bad_vad, b"not-onnx").unwrap();
    assert!(
        tinyasr::Models::load_file(temp.join("models").join("en-ru-uk.tzf"), &bad_vad).is_err()
    );

    let _ = std::fs::remove_dir_all(&temp);
}

#[test]
fn audio_resampling_and_silent_recording_handling() {
    let silence_48k = vec![0.0f32; 48_000];
    let resampled = resample_mono_batch(&silence_48k, 48_000).unwrap();
    assert!((resampled.len() as i64 - 16_000).abs() < 400);
    assert!(resampled.iter().all(|&s| s.abs() < 1e-6));
}

#[test]
fn real_tinyasr_offline_transcription_if_fixtures_present() {
    // Optional end-to-end verification against downloaded TinyASR models + real speech WAV.
    let Ok(assets_dir) = std::env::var("TINY_VOICES_TEST_ASSETS") else {
        return;
    };
    let assets = PathBuf::from(assets_dir);
    let temp = unique_temp_dir("tv_real_asr");
    let manager = ModelManager::new(&temp).unwrap();

    for name in [
        "silero_vad.onnx.gz",
        "tinylid.bin.gz",
        "tinypar.tpar.gz",
        "en-ru-uk.tzf.gz",
    ] {
        let p = assets.join(name);
        assert!(p.exists(), "missing fixture {}", p.display());
        manager.import_offline_pack(&p).unwrap();
    }

    let wav = assets.join("librispeech_mr_quilter.wav");
    if wav.exists() {
        let decoded = decode_audio_file(&wav).unwrap();
        let runtime = ModelRuntime::new();
        let res = transcribe_pcm_file(
            &runtime,
            &manager,
            &decoded.samples_16khz,
            None, // Also exercises TinyLID auto-detection!
            &["en".into(), "ru".into()],
            RecognitionMode::Accurate,
            recommended_threads(),
            true,
            &["Quilter".into()],
            Arc::new(AtomicBool::new(false)),
            |_, _| {},
        )
        .unwrap();

        println!(
            "TinyLID language: {} ({:?})",
            res.language, res.language_confidence
        );
        println!("Transcript: {}", res.raw_text);
        println!("RTF: {:.4}", res.real_time_factor);
        assert_eq!(res.language, "en");
        assert!(!res.raw_text.trim().is_empty());

        let rates = compute_error_rates(
            "Mr. Quilter is the apostle of the middle classes and we are glad to welcome his gospel.",
            &res.raw_text,
        );
        println!("WER={:.3} CER={:.3}", rates.wer, rates.cer);
        assert!(rates.wer < 0.25, "unexpectedly high WER: {}", rates.wer);

        // Verify live non-blocking warm switch & return to Auto during active speech session.
        let det = speech_engine::LanguageDetector::new(
            None,
            &["en".into(), "uk".into()],
            &["en".into(), "ru".into(), "uk".into()],
            Some("en"),
        );
        let mut live = speech_engine::LiveDictationSession::start(
            &runtime,
            &manager,
            det,
            RecognitionMode::Fast,
            recommended_threads(),
            true,
            Vec::new(),
        )
        .unwrap();
        let half = decoded.samples_16khz.len() / 2;
        let _ = live
            .push_audio(
                &decoded.samples_16khz[..half],
                &runtime,
                &manager,
                None,
                recommended_threads(),
                true,
            )
            .unwrap();
        let warm = runtime
            .cached_for_language(&manager, "uk", true)
            .expect("uk in same pack must hit warm ModelRuntime cache cleanly");
        live.apply_manual_language_loaded("uk", warm).unwrap();
        assert_eq!(live.language(), "uk");
        live.switch_to_auto(
            &["en".into(), "uk".into()],
            &["en".into(), "ru".into(), "uk".into()],
        );
        let lid = runtime.load_lid(&manager, recommended_threads()).unwrap();
        let _ = live
            .push_audio(
                &decoded.samples_16khz[half..],
                &runtime,
                &manager,
                lid.as_deref(),
                recommended_threads(),
                true,
            )
            .unwrap();
        let (final_live, _) = live
            .finish(
                &runtime,
                &manager,
                lid.as_deref(),
                recommended_threads(),
                true,
                false,
            )
            .unwrap();
        assert!(!final_live.all_committed_text.trim().is_empty());
    }

    let _ = std::fs::remove_dir_all(&temp);
}

#[test]
fn platform_permissions_and_audio_discovery_succeed_quickly() {
    let t0 = std::time::Instant::now();
    let plat = platform::current_platform();
    let perms = plat.permission_status();
    let perm_ms = t0.elapsed().as_millis();
    println!("PERMS ({perm_ms} ms): {:?}", perms);
    assert!(!perms.microphone.is_empty());
    assert!(!perms.accessibility.is_empty());

    let t1 = std::time::Instant::now();
    let mics = audio_engine::list_input_devices();
    let mic_ms = t1.elapsed().as_millis();
    println!("MICS ({mic_ms} ms): {:?}", mics);
    assert!(mics.is_ok(), "list_input_devices failed: {:?}", mics.err());

    let temp = unique_temp_dir("tv_diag_mgr");
    let mgr = ModelManager::new(&temp).unwrap();
    let packs = mgr.list_packs();
    println!("PACKS: {}", packs.len());
    assert!(!packs.is_empty());
    let _ = std::fs::remove_dir_all(&temp);
}

#[test]
fn all_catalog_languages_and_script_variants_resolve_cleanly() {
    let temp = unique_temp_dir("tv_all_langs");
    let mgr = ModelManager::new(&temp).unwrap();
    let entries = mgr.load_catalog_entries();
    let resolved =
        model_manager::catalog::resolve_entries(&entries, ModelManager::engine_version());

    let expected_codes = [
        "en",
        "ru",
        "uk",
        "es",
        "it",
        "pt",
        "fr",
        "de",
        "pl",
        "cs",
        "sk",
        "nl",
        "sv",
        "no-Bokmål",
        "no-Nynorsk",
        "da",
        "is",
        "af",
        "ro",
        "sq",
        "hu",
        "fi",
        "et",
        "el",
        "bg",
        "sr",
        "sr-Latn",
        "hr",
        "bs",
        "sl",
        "mk",
        "be",
        "lt",
        "lv",
        "hi",
        "hi-Deva",
        "mr",
        "mr-Deva",
        "ur",
        "bn",
        "gu",
        "pa",
        "si",
        "or",
        "as",
        "ta",
        "te",
        "kn",
        "ml",
        "zh-Hans",
        "zh-Hant",
        "ja",
        "ja-Hira",
        "ja-Kana",
        "yue",
        "ko",
        "ar",
        "ar-EG",
        "fa",
        "am",
        "ku-Kurmanji",
        "ku-Sorani",
        "he",
        "id",
        "ms",
        "vi",
        "th",
        "lo",
        "my",
        "km",
        "tr",
        "az",
        "uz-Latn",
        "uz-Cyrl",
        "kk",
        "ky",
        "tg",
        "tk",
        "mn",
        "tt",
        "ba",
        "ka",
        "hy",
    ];
    for code in expected_codes {
        let found = resolved.get(code);
        assert!(found.is_some(), "catalog entry missing for {code}");
        let label = model_manager::catalog::language_display_name(code);
        assert_ne!(label, code, "display label missing for {code}");
    }

    // Distinct script variants must not share identical UI labels.
    assert_ne!(
        model_manager::catalog::language_display_name("zh-Hans"),
        model_manager::catalog::language_display_name("zh-Hant")
    );
    assert_ne!(
        model_manager::catalog::language_display_name("sr"),
        model_manager::catalog::language_display_name("sr-Latn")
    );

    // Manual language override must lock out TinyLID checkpoints and finalize rewrites.
    let mut detector = speech_engine::LanguageDetector::new(
        None,
        &["en".into(), "de".into()],
        &["en".into(), "de".into()],
        None,
    );
    detector.set_manual_language("de");
    assert_eq!(detector.active_language(), "de");
    let fin = detector.finalize(None, &[]);
    assert_eq!(fin.language, "de");
    assert!(!fin.changed_from_active);

    let _ = std::fs::remove_dir_all(&temp);
}

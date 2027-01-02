//! Official TinyASR `models.json` resolution, pinned Hugging Face LFS SHA-256 digests,
//! and human-readable language / script metadata.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Raw entry format matching `TelegramMessenger/TinyASR/resolve/main/models.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogEntry {
    pub languages: Vec<String>,
    pub model: String,
    pub version: u32,
}

/// Resolved best entry per normalized language code.
#[derive(Debug, Clone, Default)]
pub struct ResolvedCatalog {
    pub best: BTreeMap<String, CatalogEntry>,
}

impl ResolvedCatalog {
    /// Looks up the resolved catalog entry for `code` ignoring case and `-`/`_` differences.
    #[must_use]
    pub fn get(&self, code: &str) -> Option<&CatalogEntry> {
        let norm = normalize_code(code);
        if let Some(found) = self.best.get(&norm) {
            return Some(found);
        }
        let base = norm.split('-').next().unwrap_or(&norm);
        self.best
            .iter()
            .find(|(k, _)| k.split('-').next().unwrap_or(k.as_str()) == base)
            .map(|(_, v)| v)
    }
}

/// Normalizes a language tag for comparison (`_` -> `-`, lowercase).
#[must_use]
pub fn normalize_code(code: &str) -> String {
    code.trim().replace('_', "-").to_ascii_lowercase()
}

/// Implements TinyASR's exact `resolve(entries, tinyasr_version())` rule:
/// - Ignore entries where `version > lib_version`.
/// - For each language code, keep the entry with highest `version` (first wins on tie).
#[must_use]
pub fn resolve_entries(entries: &[CatalogEntry], lib_version: u32) -> ResolvedCatalog {
    let mut best: BTreeMap<String, CatalogEntry> = BTreeMap::new();
    for entry in entries {
        if entry.version > lib_version {
            continue;
        }
        for code in &entry.languages {
            let norm = normalize_code(code);
            let replace = match best.get(&norm) {
                None => true,
                Some(prev) => entry.version > prev.version,
            };
            if replace {
                best.insert(norm, entry.clone());
            }
        }
    }
    ResolvedCatalog { best }
}

/// Pinned compressed archive size & LFS SHA-256 checksum from `TelegramMessenger/TinyASR`
/// commit `688bb321efd4609a4ff1378647faba0a6ce4e48e`.
#[derive(Debug, Clone, Copy)]
pub struct PinnedAsset {
    pub file_name: &'static str,
    pub size: u64,
    pub sha256: &'static str,
}

const PINNED_ASSETS: &[PinnedAsset] = &[
    PinnedAsset {
        file_name: "silero_vad.onnx.gz",
        size: 1936861,
        sha256: "4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13",
    },
    PinnedAsset {
        file_name: "tinylid.bin.gz",
        size: 3877996,
        sha256: "40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876",
    },
    PinnedAsset {
        file_name: "tinypar.tpar.gz",
        size: 714826,
        sha256: "cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50",
    },
    PinnedAsset {
        file_name: "en-ru-uk.tzf.gz",
        size: 33400935,
        sha256: "5215d4e6c90b9c119f1267862d83833ba5b6ea9c28c5df4ebefe4265e26f2f53",
    },
    PinnedAsset {
        file_name: "en-es-it-pt.tzf.gz",
        size: 32201841,
        sha256: "7f2dcfcf16abd076769291aff538afa48ae08697c1ec69b90c7b9896f28b2e20",
    },
    PinnedAsset {
        file_name: "fr-de.tzf.gz",
        size: 32274593,
        sha256: "bad824503ae2250abab9004e36e863746e540209e01200a2294314e185a6b226",
    },
    PinnedAsset {
        file_name: "pl-cs-sk.tzf.gz",
        size: 31813763,
        sha256: "66ecf9a7b787e9dc77e8b1eb56357e38f309101ea8c531825b34961f8da891fd",
    },
    PinnedAsset {
        file_name: "nl-sv-no-da-is-af.tzf.gz",
        size: 38278216,
        sha256: "f3953e13b986071c11fc333ae6d9ca973fc0a67e9364fb5203e4ac7082e8d234",
    },
    PinnedAsset {
        file_name: "ro-sq.tzf.gz",
        size: 36809390,
        sha256: "3ded1e7a2330cf38ebabbf1521d90f91ab6f3c32fbf01be009910fc190546d91",
    },
    PinnedAsset {
        file_name: "hu-fi-et.tzf.gz",
        size: 37774766,
        sha256: "1a9748a89206e1dd0d34111d36e9c26e6ce81118da9258287601adcaaebca353",
    },
    PinnedAsset {
        file_name: "el.tzf.gz",
        size: 35845004,
        sha256: "d3f8672c1908d2bcc34c92ee33b32ea89deea0c0e94559b923d5b4a7f3cc2361",
    },
    PinnedAsset {
        file_name: "bg-sr-hr-bs-sl-mk.tzf.gz",
        size: 36792910,
        sha256: "5a0818f88129b4ca15a6e5684901329a056661d9b8b8025d69ac8bb242d9d189",
    },
    PinnedAsset {
        file_name: "be.tzf.gz",
        size: 36771925,
        sha256: "550c75a2e67f7d9a8f9a294a30d174ea3d4e6823035ce7905581f034c406f744",
    },
    PinnedAsset {
        file_name: "lt-lv.tzf.gz",
        size: 36807639,
        sha256: "908d833e27a77289c20ff114b9567e45836d33eb7b79af037df649906b7d6991",
    },
    PinnedAsset {
        file_name: "hi-mr-ur.tzf.gz",
        size: 31845582,
        sha256: "e3e961db0dfb0fc7508b70015280a1e7aae97d5a458840ca08b7d475e59a94ed",
    },
    PinnedAsset {
        file_name: "bn.tzf.gz",
        size: 35834382,
        sha256: "acf676cdf33b97072f83224a5af7af105f1a4d86d7e448b6a4afc5d387cba791",
    },
    PinnedAsset {
        file_name: "gu-bn-pa-si-or-as.tzf.gz",
        size: 38290793,
        sha256: "5199fb8981ed019731d7baa1b078043607814b9c10ee76f0ef741a4583d9c83d",
    },
    PinnedAsset {
        file_name: "ta-te-kn-ml.tzf.gz",
        size: 38749394,
        sha256: "650a602c38c3472f0edc7aed79419fa059dc1b8887dc2e49e2333503add04853",
    },
    PinnedAsset {
        file_name: "zh.tzf.gz",
        size: 37248428,
        sha256: "533cd1ccf30fc6f4e0308dfa81f80f0323bacc51a927c1850a24e7a8e176bb59",
    },
    PinnedAsset {
        file_name: "ja.tzf.gz",
        size: 38764152,
        sha256: "a45ae9ceefd835f445129186d305162ee40a2c7603b2c8bd762e4a51cbb303d7",
    },
    PinnedAsset {
        file_name: "yue.tzf.gz",
        size: 39728127,
        sha256: "8e7cce5aed5c546930259bb7f0eb5073b72194c2a403775b5b30e00c32fec29e",
    },
    PinnedAsset {
        file_name: "ko.tzf.gz",
        size: 37771646,
        sha256: "90628502ceb88b0d06f7d47a0d01f2a2c5be7ff5df940050c8a58837396a24f0",
    },
    PinnedAsset {
        file_name: "ar.tzf.gz",
        size: 31288180,
        sha256: "ab77dcb6a17fd2b4b0d0ecf1534f6b1147ab28dbabcd6e5a4c4340bdd5eeb4e3",
    },
    PinnedAsset {
        file_name: "fa.tzf.gz",
        size: 35815690,
        sha256: "88dce8f9af55e337f325834222808017fe5764a35e5a8ac52375b4779808e71f",
    },
    PinnedAsset {
        file_name: "am.tzf.gz",
        size: 36730123,
        sha256: "51a75b6df8bdc1b1d220015c5a9849499dfe63b8e1c59b7e9d4fa5777f6bb827",
    },
    PinnedAsset {
        file_name: "ku.tzf.gz",
        size: 36787158,
        sha256: "142e1985f19571e75761fecd7d40d27d67f6c21090e4245cdebbb28205b08ae8",
    },
    PinnedAsset {
        file_name: "he.tzf.gz",
        size: 37799563,
        sha256: "dcda824d137c690816796803af6dfccaab82beb3a1d9387e446803b12aa2d365",
    },
    PinnedAsset {
        file_name: "id-ms.tzf.gz",
        size: 31307736,
        sha256: "5f4dc3a9a59b4ffbac3dfcef3cbd487c1859cb3967f38c1400e7a85230ae7eac",
    },
    PinnedAsset {
        file_name: "vi.tzf.gz",
        size: 36794068,
        sha256: "57435cb0ccc03aabd571b15fe550dcb5474f7abc75d4e7f541aaa7d5cf6d25fe",
    },
    PinnedAsset {
        file_name: "th-lo.tzf.gz",
        size: 36804870,
        sha256: "0293cfe94a3a344c308365e348570427d6436f7bcc737da961d69eedc4c2b7d8",
    },
    PinnedAsset {
        file_name: "my.tzf.gz",
        size: 35838550,
        sha256: "d0deec7b8c745e5f66424c3b98e745d300b0c5f881372a040216dfcbdffda7ce",
    },
    PinnedAsset {
        file_name: "en-km.tzf.gz",
        size: 30127841,
        sha256: "3c967ecf85208ef859f8610084df306b844f01a82f072aeda1413f960774d590",
    },
    PinnedAsset {
        file_name: "tr-az.tzf.gz",
        size: 31313496,
        sha256: "8c24de3262e4615cb0734a32be7ebf9e48eaddf60d9a9bfd4f95d16bb0691a78",
    },
    PinnedAsset {
        file_name: "uz.tzf.gz",
        size: 34192838,
        sha256: "28593eb4d94907077162a508c3953913e25ee1ae7e1c49888812e86e4a955546",
    },
    PinnedAsset {
        file_name: "kk-ky.tzf.gz",
        size: 37766858,
        sha256: "9af0bc3bb49824d7c5e02a9f81118b19d5d8984af75479a8ab18e8e0ccc7bd12",
    },
    PinnedAsset {
        file_name: "tg.tzf.gz",
        size: 36742394,
        sha256: "362f72d70df36b7c7dfeb78b440165d2c3035468dcb39eed0997aa371ebe2f69",
    },
    PinnedAsset {
        file_name: "tk.tzf.gz",
        size: 36778359,
        sha256: "17c8a03f92f6a80f3d20536fea81b685b8fe801f7b2226c767cf0f27fb27c967",
    },
    PinnedAsset {
        file_name: "mn.tzf.gz",
        size: 36715471,
        sha256: "4ad0c074a4996f2e7de27a96504b5967fb53dc218b1c701c7c7b34d87f50f295",
    },
    PinnedAsset {
        file_name: "tt-ba.tzf.gz",
        size: 37754681,
        sha256: "3417ec872ce7cd9fff0935534a01d788d05b66d5c3e1b6c84f2b46d020442052",
    },
    PinnedAsset {
        file_name: "ka-hy.tzf.gz",
        size: 36813389,
        sha256: "28977ea8f4dae34968e1bc8f717dc8c34773fdbad97e5991c4fa369e22e5d73b",
    },
];

/// Looks up pinned compressed byte size and SHA-256 hash by archive file name.
#[must_use]
pub fn pinned_asset_info(file_name: &str) -> Option<PinnedAsset> {
    PINNED_ASSETS
        .iter()
        .copied()
        .find(|a| a.file_name == file_name)
}

/// Embedded official `models.json` fallback snapshot for offline catalog listing.
#[must_use]
pub fn bundled_default_entries() -> Vec<CatalogEntry> {
    let raw = include_str!("../../../third_party/tinyasr/models.json");
    serde_json::from_str(raw).unwrap_or_default()
}

/// Friendly English display names for TinyASR language and helper codes.
#[must_use]
pub fn language_display_name(code: &str) -> String {
    match normalize_code(code).as_str() {
        "silero-vad" => "Silero VAD (Voice Detection)".into(),
        "tinylid" => "TinyLID (Language Detection)".into(),
        "tinypar" => "TinyPar (Paragraph Formatting)".into(),
        "en" => "English".into(),
        "ru" => "Russian".into(),
        "uk" => "Ukrainian".into(),
        "es" => "Spanish".into(),
        "it" => "Italian".into(),
        "pt" => "Portuguese".into(),
        "fr" => "French".into(),
        "de" => "German".into(),
        "pl" => "Polish".into(),
        "cs" => "Czech".into(),
        "sk" => "Slovak".into(),
        "nl" => "Dutch".into(),
        "sv" => "Swedish".into(),
        "no-bokmål" | "no-bokmal" => "Norwegian (Bokmål)".into(),
        "no" => "Norwegian".into(),
        "no-nynorsk" => "Norwegian (Nynorsk)".into(),
        "da" => "Danish".into(),
        "is" => "Icelandic".into(),
        "af" => "Afrikaans".into(),
        "ro" => "Romanian".into(),
        "sq" => "Albanian".into(),
        "hu" => "Hungarian".into(),
        "fi" => "Finnish".into(),
        "et" => "Estonian".into(),
        "el" => "Greek".into(),
        "bg" => "Bulgarian".into(),
        "sr" => "Serbian (Cyrillic)".into(),
        "sr-latn" => "Serbian (Latin)".into(),
        "hr" => "Croatian".into(),
        "bs" => "Bosnian".into(),
        "sl" => "Slovenian".into(),
        "mk" => "Macedonian".into(),
        "be" => "Belarusian".into(),
        "lt" => "Lithuanian".into(),
        "lv" => "Latvian".into(),
        "hi" => "Hindi".into(),
        "hi-deva" => "Hindi (Devanagari)".into(),
        "mr" => "Marathi".into(),
        "mr-deva" => "Marathi (Devanagari)".into(),
        "ur" => "Urdu".into(),
        "bn" => "Bengali".into(),
        "gu" => "Gujarati".into(),
        "pa" => "Punjabi".into(),
        "si" => "Sinhala".into(),
        "or" => "Odia".into(),
        "as" => "Assamese".into(),
        "ta" => "Tamil".into(),
        "te" => "Telugu".into(),
        "kn" => "Kannada".into(),
        "ml" => "Malayalam".into(),
        "zh-hans" => "Chinese (Simplified)".into(),
        "zh-hant" => "Chinese (Traditional)".into(),
        "zh" => "Chinese".into(),
        "ja" => "Japanese".into(),
        "ja-hira" => "Japanese (Hiragana)".into(),
        "ja-kana" => "Japanese (Katakana)".into(),
        "yue" => "Cantonese".into(),
        "ko" => "Korean".into(),
        "ar" => "Arabic (Standard)".into(),
        "ar-eg" => "Arabic (Egyptian)".into(),
        "ar-levantine" => "Arabic (Levantine)".into(),
        "ar-gulf" => "Arabic (Gulf)".into(),
        "ar-iq" => "Arabic (Iraqi)".into(),
        "ar-ma" => "Arabic (Moroccan)".into(),
        "ar-dz" => "Arabic (Algerian)".into(),
        "ar-tn" => "Arabic (Tunisian)".into(),
        "ar-ly" => "Arabic (Libyan)".into(),
        "ar-sd" => "Arabic (Sudanese)".into(),
        "ar-ye" => "Arabic (Yemeni)".into(),
        "ar-mr" => "Arabic (Mauritanian)".into(),
        "fa" => "Persian".into(),
        "am" => "Amharic".into(),
        "ku-kurmanji" => "Kurdish (Kurmanji)".into(),
        "ku-sorani" => "Kurdish (Sorani)".into(),
        "ku" => "Kurdish".into(),
        "he" => "Hebrew".into(),
        "id" => "Indonesian".into(),
        "ms" => "Malay".into(),
        "vi" => "Vietnamese".into(),
        "th" => "Thai".into(),
        "lo" => "Lao".into(),
        "my" => "Burmese".into(),
        "km" => "Khmer".into(),
        "tr" => "Turkish".into(),
        "az" => "Azerbaijani".into(),
        "uz-latn" => "Uzbek (Latin)".into(),
        "uz-latin-russian" => "Uzbek (Latin / Cyrillic Mix)".into(),
        "uz-cyrl" => "Uzbek (Cyrillic)".into(),
        "uz" => "Uzbek".into(),
        "kk" => "Kazakh".into(),
        "ky" => "Kyrgyz".into(),
        "tg" => "Tajik".into(),
        "tk" => "Turkmen".into(),
        "mn" => "Mongolian".into(),
        "tt" => "Tatar".into(),
        "ba" => "Bashkir".into(),
        "ka" => "Georgian".into(),
        "hy" => "Armenian".into(),
        _ => code.to_string(),
    }
}

/// Normalizes verbose dialect/script tags into concise TinyLID candidate codes when registering packs.
#[must_use]
pub fn primary_favorite_code(code: &str) -> String {
    let norm = normalize_code(code);
    if norm.starts_with("ar-") {
        return "ar".into();
    }
    if norm.starts_with("hi-") {
        return "hi".into();
    }
    if norm.starts_with("mr-") {
        return "mr".into();
    }
    if norm.starts_with("ja-") {
        return "ja".into();
    }
    code.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_highest_compatible_version_per_code() {
        let entries = vec![
            CatalogEntry {
                languages: vec!["en".into(), "ru".into(), "uk".into()],
                model: "https://example.com/v10.tzf.gz".into(),
                version: 10,
            },
            CatalogEntry {
                languages: vec!["uk".into()],
                model: "https://example.com/v11.tzf.gz".into(),
                version: 11,
            },
        ];
        let res10 = resolve_entries(&entries, 10);
        assert_eq!(res10.get("uk").unwrap().version, 10);
        let res11 = resolve_entries(&entries, 11);
        assert_eq!(res11.get("uk").unwrap().version, 11);
        assert_eq!(res11.get("en").unwrap().version, 10);
    }
}

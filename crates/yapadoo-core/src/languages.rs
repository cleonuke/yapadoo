//! Which model pack each language needs. Packs are downloaded one at a time, when a language is first chosen.

/// Where the packs come from. Pinned, so the checksums below always match.
pub const MODEL_BASE_URL: &str = "https://raw.githubusercontent.com/dkaraush/tinyasr/c2e03f26442ab2e4b9e14c3919a85eede2f86d84/models";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Language {
    /// The code to pass to [`crate::Engine::dictate`].
    pub code: &'static str,
    pub name: &'static str,
    /// What its speakers call it.
    pub native: &'static str,
    /// The name of its [`Pack`].
    pub pack: &'static str,
}

/// One downloadable model: `{MODEL_BASE_URL}/{name}.tzf.gz`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pack {
    pub name: &'static str,
    pub gz_sha256: &'static str,
    pub gz_bytes: u64,
}

pub fn language(code: &str) -> Option<&'static Language> {
    LANGUAGES.iter().find(|l| l.code == code)
}

impl Language {
    pub fn pack(&self) -> &'static Pack {
        PACKS
            .iter()
            .find(|p| p.name == self.pack)
            .expect("every language has a pack (tested)")
    }
}

/// One file to fetch: `{MODEL_BASE_URL}/{file}.gz`, unzipped to `file`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Download {
    pub file: String,
    pub gz_sha256: &'static str,
    pub gz_bytes: u64,
}

pub const VAD_FILE: &str = "silero_vad.onnx";
pub const DETECTOR_FILE: &str = "tinylid.bin";

/// Every file needed to dictate in the languages with these codes. Languages that share a pack share a file.
/// The language detector is always included, so that adding a second language later just works.
pub fn downloads(codes: &[&str]) -> Vec<Download> {
    let mut files = vec![
        Download {
            file: VAD_FILE.into(),
            gz_sha256: "4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13",
            gz_bytes: 1936861,
        },
        Download {
            file: DETECTOR_FILE.into(),
            gz_sha256: "3c5a84e8ef21c8245f07a9fe1f3ea2c0bf1366b2a2db7ecc26668d491ecf8e79",
            gz_bytes: 3878012,
        },
    ];
    for pack in codes.iter().filter_map(|code| language(code)).map(Language::pack) {
        if !files.iter().any(|f| f.file == pack.file()) {
            files.push(Download {
                file: pack.file(),
                gz_sha256: pack.gz_sha256,
                gz_bytes: pack.gz_bytes,
            });
        }
    }
    files
}

impl Pack {
    pub fn file(&self) -> String {
        format!("{}.tzf", self.name)
    }
}

/// Our code for a system locale such as "bn_BD", if we have the language.
pub fn code_for_locale(locale: &str) -> Option<&'static str> {
    let mut parts = locale.split(['-', '_']);
    let tag = parts.next()?.to_lowercase();
    let traditional = parts.any(|p| ["Hant", "TW", "HK", "MO"].contains(&p));
    let wanted = match tag.as_str() {
        "zh" if traditional => "zh-Hant",
        "zh" => "zh-Hans",
        "nb" | "no" => "no-Bokmål",
        "nn" => "no-Nynorsk",
        "ckb" => "ku-Sorani",
        tag => tag,
    };
    let prefix = format!("{wanted}-");
    LANGUAGES
        .iter()
        .map(|l| l.code)
        .find(|code| *code == wanted || code.starts_with(&prefix))
}

/// Sorted by name, for showing in a list.
pub const LANGUAGES: &[Language] = &[
    Language {
        code: "af",
        name: "Afrikaans",
        native: "Afrikaans",
        pack: "nl-sv-no-da-is-af",
    },
    Language {
        code: "sq",
        name: "Albanian",
        native: "Shqip",
        pack: "ro-sq",
    },
    Language {
        code: "am",
        name: "Amharic",
        native: "አማርኛ",
        pack: "am",
    },
    Language {
        code: "ar",
        name: "Arabic",
        native: "العربية",
        pack: "ar",
    },
    Language {
        code: "hy",
        name: "Armenian",
        native: "Հայերեն",
        pack: "ka-hy",
    },
    Language {
        code: "as",
        name: "Assamese",
        native: "অসমীয়া",
        pack: "gu-bn-pa-si-or-as",
    },
    Language {
        code: "az",
        name: "Azerbaijani",
        native: "Azərbaycanca",
        pack: "tr-az",
    },
    Language {
        code: "bn",
        name: "Bangla",
        native: "বাংলা",
        pack: "bn",
    },
    Language {
        code: "ba",
        name: "Bashkir",
        native: "Башҡортса",
        pack: "tt-ba",
    },
    Language {
        code: "be",
        name: "Belarusian",
        native: "Беларуская",
        pack: "be",
    },
    Language {
        code: "bs",
        name: "Bosnian",
        native: "Bosanski",
        pack: "bg-sr-hr-bs-sl-mk",
    },
    Language {
        code: "bg",
        name: "Bulgarian",
        native: "Български",
        pack: "bg-sr-hr-bs-sl-mk",
    },
    Language {
        code: "my",
        name: "Burmese",
        native: "မြန်မာ",
        pack: "my",
    },
    Language {
        code: "yue",
        name: "Cantonese",
        native: "粵語",
        pack: "yue",
    },
    Language {
        code: "zh-Hans",
        name: "Chinese (Simplified)",
        native: "中文（简体）",
        pack: "zh",
    },
    Language {
        code: "zh-Hant",
        name: "Chinese (Traditional)",
        native: "中文（繁體）",
        pack: "zh",
    },
    Language {
        code: "hr",
        name: "Croatian",
        native: "Hrvatski",
        pack: "bg-sr-hr-bs-sl-mk",
    },
    Language {
        code: "cs",
        name: "Czech",
        native: "Čeština",
        pack: "pl-cs-sk",
    },
    Language {
        code: "da",
        name: "Danish",
        native: "Dansk",
        pack: "nl-sv-no-da-is-af",
    },
    Language {
        code: "nl",
        name: "Dutch",
        native: "Nederlands",
        pack: "nl-sv-no-da-is-af",
    },
    Language {
        code: "en",
        name: "English",
        native: "English",
        pack: "en-ru-uk",
    },
    Language {
        code: "et",
        name: "Estonian",
        native: "Eesti",
        pack: "hu-fi-et",
    },
    Language {
        code: "fi",
        name: "Finnish",
        native: "Suomi",
        pack: "hu-fi-et",
    },
    Language {
        code: "fr",
        name: "French",
        native: "Français",
        pack: "fr-de",
    },
    Language {
        code: "ka",
        name: "Georgian",
        native: "ქართული",
        pack: "ka-hy",
    },
    Language {
        code: "de",
        name: "German",
        native: "Deutsch",
        pack: "fr-de",
    },
    Language {
        code: "el",
        name: "Greek",
        native: "Ελληνικά",
        pack: "el",
    },
    Language {
        code: "gu",
        name: "Gujarati",
        native: "ગુજરાતી",
        pack: "gu-bn-pa-si-or-as",
    },
    Language {
        code: "he",
        name: "Hebrew",
        native: "עברית",
        pack: "he",
    },
    Language {
        code: "hi",
        name: "Hindi",
        native: "हिन्दी",
        pack: "hi-mr-ur",
    },
    Language {
        code: "hu",
        name: "Hungarian",
        native: "Magyar",
        pack: "hu-fi-et",
    },
    Language {
        code: "is",
        name: "Icelandic",
        native: "Íslenska",
        pack: "nl-sv-no-da-is-af",
    },
    Language {
        code: "id",
        name: "Indonesian",
        native: "Bahasa Indonesia",
        pack: "id-ms",
    },
    Language {
        code: "it",
        name: "Italian",
        native: "Italiano",
        pack: "en-es-it-pt",
    },
    Language {
        code: "ja",
        name: "Japanese",
        native: "日本語",
        pack: "ja",
    },
    Language {
        code: "kn",
        name: "Kannada",
        native: "ಕನ್ನಡ",
        pack: "ta-te-kn-ml",
    },
    Language {
        code: "kk",
        name: "Kazakh",
        native: "Қазақша",
        pack: "kk-ky",
    },
    Language {
        code: "km",
        name: "Khmer",
        native: "ខ្មែរ",
        pack: "en-km",
    },
    Language {
        code: "ko",
        name: "Korean",
        native: "한국어",
        pack: "ko",
    },
    Language {
        code: "ku-Kurmanji",
        name: "Kurdish (Kurmanji)",
        native: "Kurmancî",
        pack: "ku",
    },
    Language {
        code: "ku-Sorani",
        name: "Kurdish (Sorani)",
        native: "کوردیی ناوەندی",
        pack: "ku",
    },
    Language {
        code: "ky",
        name: "Kyrgyz",
        native: "Кыргызча",
        pack: "kk-ky",
    },
    Language {
        code: "lo",
        name: "Lao",
        native: "ລາວ",
        pack: "th-lo",
    },
    Language {
        code: "lv",
        name: "Latvian",
        native: "Latviešu",
        pack: "lt-lv",
    },
    Language {
        code: "lt",
        name: "Lithuanian",
        native: "Lietuvių",
        pack: "lt-lv",
    },
    Language {
        code: "mk",
        name: "Macedonian",
        native: "Македонски",
        pack: "bg-sr-hr-bs-sl-mk",
    },
    Language {
        code: "ms",
        name: "Malay",
        native: "Bahasa Melayu",
        pack: "id-ms",
    },
    Language {
        code: "ml",
        name: "Malayalam",
        native: "മലയാളം",
        pack: "ta-te-kn-ml",
    },
    Language {
        code: "mr",
        name: "Marathi",
        native: "मराठी",
        pack: "hi-mr-ur",
    },
    Language {
        code: "mn",
        name: "Mongolian",
        native: "Монгол",
        pack: "mn",
    },
    Language {
        code: "no-Bokmål",
        name: "Norwegian (Bokmål)",
        native: "Norsk bokmål",
        pack: "nl-sv-no-da-is-af",
    },
    Language {
        code: "no-Nynorsk",
        name: "Norwegian (Nynorsk)",
        native: "Norsk nynorsk",
        pack: "nl-sv-no-da-is-af",
    },
    Language {
        code: "or",
        name: "Odia",
        native: "ଓଡ଼ିଆ",
        pack: "gu-bn-pa-si-or-as",
    },
    Language {
        code: "fa",
        name: "Persian",
        native: "فارسی",
        pack: "fa",
    },
    Language {
        code: "pl",
        name: "Polish",
        native: "Polski",
        pack: "pl-cs-sk",
    },
    Language {
        code: "pt",
        name: "Portuguese",
        native: "Português",
        pack: "en-es-it-pt",
    },
    Language {
        code: "pa",
        name: "Punjabi",
        native: "ਪੰਜਾਬੀ",
        pack: "gu-bn-pa-si-or-as",
    },
    Language {
        code: "ro",
        name: "Romanian",
        native: "Română",
        pack: "ro-sq",
    },
    Language {
        code: "ru",
        name: "Russian",
        native: "Русский",
        pack: "en-ru-uk",
    },
    Language {
        code: "sr",
        name: "Serbian (Cyrillic)",
        native: "Српски",
        pack: "bg-sr-hr-bs-sl-mk",
    },
    Language {
        code: "sr_latn",
        name: "Serbian (Latin)",
        native: "Srpski",
        pack: "bg-sr-hr-bs-sl-mk",
    },
    Language {
        code: "si",
        name: "Sinhala",
        native: "සිංහල",
        pack: "gu-bn-pa-si-or-as",
    },
    Language {
        code: "sk",
        name: "Slovak",
        native: "Slovenčina",
        pack: "pl-cs-sk",
    },
    Language {
        code: "sl",
        name: "Slovenian",
        native: "Slovenščina",
        pack: "bg-sr-hr-bs-sl-mk",
    },
    Language {
        code: "es",
        name: "Spanish",
        native: "Español",
        pack: "en-es-it-pt",
    },
    Language {
        code: "sv",
        name: "Swedish",
        native: "Svenska",
        pack: "nl-sv-no-da-is-af",
    },
    Language {
        code: "tg",
        name: "Tajik",
        native: "Тоҷикӣ",
        pack: "tg",
    },
    Language {
        code: "ta",
        name: "Tamil",
        native: "தமிழ்",
        pack: "ta-te-kn-ml",
    },
    Language {
        code: "tt",
        name: "Tatar",
        native: "Татарча",
        pack: "tt-ba",
    },
    Language {
        code: "te",
        name: "Telugu",
        native: "తెలుగు",
        pack: "ta-te-kn-ml",
    },
    Language {
        code: "th",
        name: "Thai",
        native: "ไทย",
        pack: "th-lo",
    },
    Language {
        code: "tr",
        name: "Turkish",
        native: "Türkçe",
        pack: "tr-az",
    },
    Language {
        code: "tk",
        name: "Turkmen",
        native: "Türkmençe",
        pack: "tk",
    },
    Language {
        code: "uk",
        name: "Ukrainian",
        native: "Українська",
        pack: "en-ru-uk",
    },
    Language {
        code: "ur",
        name: "Urdu",
        native: "اردو",
        pack: "hi-mr-ur",
    },
    Language {
        code: "uz-Cyrl",
        name: "Uzbek (Cyrillic)",
        native: "Ўзбекча",
        pack: "uz",
    },
    Language {
        code: "uz-Latn",
        name: "Uzbek (Latin)",
        native: "Oʻzbekcha",
        pack: "uz",
    },
    Language {
        code: "vi",
        name: "Vietnamese",
        native: "Tiếng Việt",
        pack: "vi",
    },
];

pub const PACKS: &[Pack] = &[
    Pack {
        name: "am",
        gz_sha256: "51a75b6df8bdc1b1d220015c5a9849499dfe63b8e1c59b7e9d4fa5777f6bb827",
        gz_bytes: 36730123,
    },
    Pack {
        name: "ar",
        gz_sha256: "5fe1ead077de58c3ad899b9ca8f25bf64797872ca8f8a380d41a8ed927e8cbb4",
        gz_bytes: 31288207,
    },
    Pack {
        name: "be",
        gz_sha256: "550c75a2e67f7d9a8f9a294a30d174ea3d4e6823035ce7905581f034c406f744",
        gz_bytes: 36771925,
    },
    Pack {
        name: "bg-sr-hr-bs-sl-mk",
        gz_sha256: "633afa5ce0d5f8395bf340c40d74135e8c688e9039d7a29b2f3793ceb1fe55a9",
        gz_bytes: 36792926,
    },
    Pack {
        name: "bn",
        gz_sha256: "acf676cdf33b97072f83224a5af7af105f1a4d86d7e448b6a4afc5d387cba791",
        gz_bytes: 35834382,
    },
    Pack {
        name: "el",
        gz_sha256: "d3f8672c1908d2bcc34c92ee33b32ea89deea0c0e94559b923d5b4a7f3cc2361",
        gz_bytes: 35845004,
    },
    Pack {
        name: "en-es-it-pt",
        gz_sha256: "7f2dcfcf16abd076769291aff538afa48ae08697c1ec69b90c7b9896f28b2e20",
        gz_bytes: 32201841,
    },
    Pack {
        name: "en-km",
        gz_sha256: "3c967ecf85208ef859f8610084df306b844f01a82f072aeda1413f960774d590",
        gz_bytes: 30127841,
    },
    Pack {
        name: "en-ru-uk",
        gz_sha256: "5215d4e6c90b9c119f1267862d83833ba5b6ea9c28c5df4ebefe4265e26f2f53",
        gz_bytes: 33400935,
    },
    Pack {
        name: "fa",
        gz_sha256: "aaec798b1752cac92070a21f76ade1eb5773d118990345006f92891978a81514",
        gz_bytes: 35815700,
    },
    Pack {
        name: "fr-de",
        gz_sha256: "bad824503ae2250abab9004e36e863746e540209e01200a2294314e185a6b226",
        gz_bytes: 32274593,
    },
    Pack {
        name: "gu-bn-pa-si-or-as",
        gz_sha256: "5199fb8981ed019731d7baa1b078043607814b9c10ee76f0ef741a4583d9c83d",
        gz_bytes: 38290793,
    },
    Pack {
        name: "he",
        gz_sha256: "dcda824d137c690816796803af6dfccaab82beb3a1d9387e446803b12aa2d365",
        gz_bytes: 37799563,
    },
    Pack {
        name: "hi-mr-ur",
        gz_sha256: "5f537351717b1770462a9d5b5c073e02a8f861b7610afcf517f7b7127cff3840",
        gz_bytes: 31845599,
    },
    Pack {
        name: "hu-fi-et",
        gz_sha256: "1a9748a89206e1dd0d34111d36e9c26e6ce81118da9258287601adcaaebca353",
        gz_bytes: 37774766,
    },
    Pack {
        name: "id-ms",
        gz_sha256: "6182c427226c7ac59e92690fb86cde8414eba8ecb41af1d048bfb19d0e552756",
        gz_bytes: 31307751,
    },
    Pack {
        name: "ja",
        gz_sha256: "a45ae9ceefd835f445129186d305162ee40a2c7603b2c8bd762e4a51cbb303d7",
        gz_bytes: 38764152,
    },
    Pack {
        name: "ka-hy",
        gz_sha256: "28977ea8f4dae34968e1bc8f717dc8c34773fdbad97e5991c4fa369e22e5d73b",
        gz_bytes: 36813389,
    },
    Pack {
        name: "kk-ky",
        gz_sha256: "8cebf29c2f128fbbeed46a93681f47303dc80d0418a723671ba56fe2c2da1f06",
        gz_bytes: 37766871,
    },
    Pack {
        name: "ko",
        gz_sha256: "90628502ceb88b0d06f7d47a0d01f2a2c5be7ff5df940050c8a58837396a24f0",
        gz_bytes: 37771646,
    },
    Pack {
        name: "ku",
        gz_sha256: "9036cad19914bbdef6e57e75632c397bfea8a38fa2c247ac07098deb73e4b04a",
        gz_bytes: 36787172,
    },
    Pack {
        name: "lt-lv",
        gz_sha256: "908d833e27a77289c20ff114b9567e45836d33eb7b79af037df649906b7d6991",
        gz_bytes: 36807639,
    },
    Pack {
        name: "mn",
        gz_sha256: "4ad0c074a4996f2e7de27a96504b5967fb53dc218b1c701c7c7b34d87f50f295",
        gz_bytes: 36715471,
    },
    Pack {
        name: "my",
        gz_sha256: "d0deec7b8c745e5f66424c3b98e745d300b0c5f881372a040216dfcbdffda7ce",
        gz_bytes: 35838550,
    },
    Pack {
        name: "nl-sv-no-da-is-af",
        gz_sha256: "f3953e13b986071c11fc333ae6d9ca973fc0a67e9364fb5203e4ac7082e8d234",
        gz_bytes: 38278216,
    },
    Pack {
        name: "pl-cs-sk",
        gz_sha256: "571550b959e5214de3d8426db75cf108eda63bb532795200c32f0838fbb91849",
        gz_bytes: 31813790,
    },
    Pack {
        name: "ro-sq",
        gz_sha256: "3ded1e7a2330cf38ebabbf1521d90f91ab6f3c32fbf01be009910fc190546d91",
        gz_bytes: 36809390,
    },
    Pack {
        name: "ta-te-kn-ml",
        gz_sha256: "650a602c38c3472f0edc7aed79419fa059dc1b8887dc2e49e2333503add04853",
        gz_bytes: 38749394,
    },
    Pack {
        name: "tg",
        gz_sha256: "33eaf337b15c98673606e8865be06aa5847c329aed16fd623ac80cdf46592785",
        gz_bytes: 36742404,
    },
    Pack {
        name: "th-lo",
        gz_sha256: "eb8454822468b5d6b84846cd51ad92b1714278d435cefb818f8b43de68916e5c",
        gz_bytes: 36804890,
    },
    Pack {
        name: "tk",
        gz_sha256: "17c8a03f92f6a80f3d20536fea81b685b8fe801f7b2226c767cf0f27fb27c967",
        gz_bytes: 36778359,
    },
    Pack {
        name: "tr-az",
        gz_sha256: "84120b4649fa4d0d44888ef149d03cac9e4cdfd895d3dd17739f07cc63c85f67",
        gz_bytes: 31313514,
    },
    Pack {
        name: "tt-ba",
        gz_sha256: "ef115fb5378a2dfed47504c39383fb64a57561fdc417044e1732a2959b7feb7c",
        gz_bytes: 37754690,
    },
    Pack {
        name: "uz",
        gz_sha256: "525696fb30a35ca5adb5615faec55553f451b9c2aa5401b33fa15bec2ae833b6",
        gz_bytes: 34192850,
    },
    Pack {
        name: "vi",
        gz_sha256: "3181dd5e2382c447fb09e204b90dd43f5cf93d44dab32ee20bb2b162cee139bb",
        gz_bytes: 36794081,
    },
    Pack {
        name: "yue",
        gz_sha256: "8e7cce5aed5c546930259bb7f0eb5073b72194c2a403775b5b30e00c32fec29e",
        gz_bytes: 39728127,
    },
    Pack {
        name: "zh",
        gz_sha256: "5c381dab6ed388ac485c957835e3fe0d67edaebf00c98163b0666dabab478eea",
        gz_bytes: 37248441,
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn understands_system_locales() {
        for (locale, code) in [
            ("en-US", Some("en")),
            ("bn_BD", Some("bn")),
            ("zh-Hant-HK", Some("zh-Hant")),
            ("zh-CN", Some("zh-Hans")),
            ("nb-NO", Some("no-Bokmål")),
            ("uz", Some("uz-Cyrl")),
            ("C", None),
        ] {
            assert_eq!(code_for_locale(locale), code, "{locale}");
        }
    }

    #[test]
    fn every_language_has_a_pack_and_every_pack_a_language() {
        for l in LANGUAGES {
            l.pack();
            assert_eq!(language(l.code), Some(l), "duplicate code {}", l.code);
        }
        for p in PACKS {
            assert!(LANGUAGES.iter().any(|l| l.pack == p.name), "unused pack {}", p.name);
        }
    }

    #[test]
    fn english_and_bangla_are_separate_packs() {
        assert_eq!(language("en").unwrap().pack, "en-ru-uk");
        assert_eq!(language("bn").unwrap().pack, "bn");
    }

    #[test]
    fn downloads_only_what_the_languages_need() {
        let files = |codes: &[&str]| downloads(codes).into_iter().map(|d| d.file).collect::<Vec<_>>();
        assert_eq!(files(&["bn"]), [VAD_FILE, DETECTOR_FILE, "bn.tzf"]);
        assert_eq!(files(&["en", "ru", "bn"]), [VAD_FILE, DETECTOR_FILE, "en-ru-uk.tzf", "bn.tzf"]);
    }
}

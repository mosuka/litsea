package io.github.mosuka.litsea.example

/**
 * A language of the app.
 *
 * @property label its name, in the language itself
 * @property locale the locale of its texts, which chooses the shapes of the Chinese characters
 * @property model the file name of the model, which the app downloads
 * @property text a text to start with
 */
enum class Sample(
    val label: String,
    val locale: String,
    val model: String,
    val text: String,
) {
    JAPANESE(
        "日本語",
        "ja",
        "japanese_pos.model",
        "昨日、友達と新しいレストランで食事をした。",
    ),
    CHINESE("中文", "zh-Hans", "chinese_pos.model", "我喜欢吃中国菜。"),
    KOREAN("한국어", "ko", "korean_pos.model", "나는 어제 친구와 영화를 보았다."),
    ENGLISH(
        "English",
        "en",
        "english_pos.model",
        "The quick brown fox jumps over the lazy dog.",
    ),
    THAI("ไทย", "th", "thai_pos.model", "วันนี้อากาศดีมาก ฉันจะไปเดินเล่น"),
    CLASSICAL_CHINESE(
        "文言",
        "zh-Hant",
        "classical_chinese_pos.model",
        "學而時習之不亦說乎",
    ),
    VIETNAMESE(
        "Tiếng Việt",
        "vi",
        "vietnamese_pos.model",
        "Hôm nay trời đẹp quá.",
    ),
    CANTONESE("粵語", "zh-Hant-HK", "cantonese_pos.model", "我哋今日去飲茶。"),
    LAO("ລາວ", "lo", "lao_pos.model", "ພວກເຮົາໄປໂຮງຮຽນ"),
    FRENCH("Français", "fr", "french_pos.model", "Je suis allé au marché."),
    CLASSICAL_TIBETAN(
        "ཆོས་སྐད།",
        "bo",
        "classical_tibetan_pos.model",
        "འདི་སྐད་བདག་གིས་ཐོས་པའི་དུས་གཅིག་ན།",
    ),
    SPANISH("Español", "es", "spanish_pos.model", "Voy a comprarlo mañana."),
    PORTUGUESE(
        "Português",
        "pt",
        "portuguese_pos.model",
        "Ela tornou-se médica em 2010.",
    ),
    RUSSIAN(
        "Русский",
        "ru",
        "russian_pos.model",
        "Он родился в 1990 году в Москве.",
    ),
    GERMAN(
        "Deutsch",
        "de",
        "german_pos.model",
        "Sie kam am 3. Mai 1990 nach Köln.",
    ),
    PERSIAN(
        "فارسی",
        "fa",
        "persian_pos.model",
        "کتابش را به من داد.",
    ),
    INDONESIAN(
        "Bahasa Indonesia",
        "id",
        "indonesian_pos.model",
        "Dia menjual rumahnya pada tahun 2010.",
    ),
    HEBREW("עברית", "he", "hebrew_pos.model", "הוא מכר את ביתו בשנת 2010."),
    TURKISH("Türkçe", "tr", "turkish_pos.model", "Dün evdeki kitabı okuyordum, çok güzeldi."),
    ROMANIAN("Română", "ro", "romanian_pos.model", "Ana și-a luat cartea. Mi-a dat-o ieri."),
    DUTCH(
        "Nederlands",
        "nl",
        "dutch_pos.model",
        "'s Avonds las dr. Bos zo'n boek. Hij vond het mooi.",
    ),
    CZECH("Čeština", "cs", "czech_pos.model", "Dne 31. října se zeptal, je-li to pravda."),
    ITALIAN("Italiano", "it", "italian_pos.model", "Dopo l'esame il dott. Rossi vuole andarsene."),
    HINDI("हिन्दी", "hi", "hindi_pos.model", "डॉ. शर्मा अपने माता-पिता के साथ दिल्ली गए।"),
    ARABIC(
        "العربية",
        "ar",
        "arabic_pos.model",
        "وقال د. سامي إنه سيكتب لهم رسالة بعد عودته إلى بيته.",
    ),
    AFRIKAANS(
        "Afrikaans",
        "af",
        "afrikaans_pos.model",
        "Ds. Botha het nie 'n foto van die Suid-Afrikaanse skool gekry nie.",
    ),
    MARATHI(
        "मराठी",
        "mr",
        "marathi_pos.model",
        "डॉ. पाटील यांनी काल पुण्यात आई-वडिलांना एक पुस्तक दिले.",
    ),
    POLISH(
        "Polski",
        "pl",
        "polish_pos.model",
        "Kupiłem książkę przed oddziałem banku i chciałbym ją przeczytać.",
    ),
}

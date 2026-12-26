package io.github.mosuka.litsea.example

import io.github.mosuka.litsea.Language

/**
 * A language of the app.
 *
 * @property language the language of the model
 * @property label its name, in the language itself
 * @property locale the locale of its texts, which chooses the shapes of the Chinese characters
 * @property model the model, in the assets of the app
 * @property text a text to start with
 */
enum class Sample(
    val language: Language,
    val label: String,
    val locale: String,
    val model: String,
    val text: String,
) {
    JAPANESE(
        Language.JAPANESE,
        "日本語",
        "ja",
        "japanese_pos.model",
        "昨日、友達と新しいレストランで食事をした。",
    ),
    CHINESE(Language.CHINESE, "中文", "zh-Hans", "chinese_pos.model", "我喜欢吃中国菜。"),
    KOREAN(Language.KOREAN, "한국어", "ko", "korean_pos.model", "나는 어제 친구와 영화를 보았다."),
    ENGLISH(
        Language.ENGLISH,
        "English",
        "en",
        "english_pos.model",
        "The quick brown fox jumps over the lazy dog.",
    ),
    THAI(Language.THAI, "ไทย", "th", "thai_pos.model", "วันนี้อากาศดีมาก ฉันจะไปเดินเล่น"),
    CLASSICAL_CHINESE(
        Language.CLASSICAL_CHINESE,
        "文言",
        "zh-Hant",
        "classical_chinese_pos.model",
        "學而時習之不亦說乎",
    ),
    VIETNAMESE(
        Language.VIETNAMESE,
        "Tiếng Việt",
        "vi",
        "vietnamese_pos.model",
        "Hôm nay trời đẹp quá.",
    ),
    CANTONESE(Language.CANTONESE, "粵語", "zh-Hant-HK", "cantonese_pos.model", "我哋今日去飲茶。"),
    LAO(Language.LAO, "ລາວ", "lo", "lao_pos.model", "ພວກເຮົາໄປໂຮງຮຽນ"),
    FRENCH(Language.FRENCH, "Français", "fr", "french_pos.model", "Je suis allé au marché."),
    CLASSICAL_TIBETAN(
        Language.CLASSICAL_TIBETAN,
        "ཆོས་སྐད།",
        "bo",
        "classical_tibetan_pos.model",
        "འདི་སྐད་བདག་གིས་ཐོས་པའི་དུས་གཅིག་ན།",
    ),
    SPANISH(Language.SPANISH, "Español", "es", "spanish_pos.model", "Voy a comprarlo mañana."),
    PORTUGUESE(
        Language.PORTUGUESE,
        "Português",
        "pt",
        "portuguese_pos.model",
        "Ela tornou-se médica em 2010.",
    ),
}

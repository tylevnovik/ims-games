//! Keep the original identifiers in filters, localized labels in controls.
use crate::profile::Lang;

impl Lang {
    pub fn genre(self, raw: &str) -> &str {
        if self == Self::En {
            return raw;
        }
        match raw {
            "Action" => "动作",
            "Adventure" => "冒险",
            "RPG" => "角色扮演",
            "Strategy" => "策略",
            "Simulation" => "模拟",
            "Puzzle" => "解谜",
            "Platformer" => "平台跳跃",
            "Arcade" => "街机",
            "Interactive Story" => "互动叙事",
            "First-Person Shooter" => "第一人称射击",
            "Sports" => "体育",
            "Horror" => "恐怖",
            "Turn-Based Strategy" => "回合制策略",
            "Racing" => "竞速",
            "Fighting" => "格斗",
            "Vehicle Combat" => "载具战斗",
            "Real-Time Strategy" => "即时战略",
            "Survival" => "生存",
            "Roguelike" => "类 Rogue",
            "MMO" => "大型多人在线",
            "Music" => "音乐",
            "Third-Person Shooter" => "第三人称射击",
            "Art" => "艺术",
            "Creation" => "创作",
            other => other,
        }
    }

    // The export uses several provider-specific codes, not just BCP 47.
    pub fn review_language(self, code: &str) -> &str {
        match code {
            "en" => self.t("英语", "English"),
            "en-us" => self.t("美式英语", "English (US)"),
            "it-it" => self.t("意大利语", "Italian"),
            "es-es" => self.t("西班牙语", "Spanish"),
            "pt-pt" => self.t("葡萄牙语", "Portuguese"),
            "de-de" => self.t("德语", "German"),
            "fa-fa" => self.t("波斯语", "Persian"),
            "sk-sk" => self.t("斯洛伐克语", "Slovak"),
            "ar-ar" => self.t("阿拉伯语", "Arabic"),
            "fr-fr" => self.t("法语", "French"),
            "pl-pl" => self.t("波兰语", "Polish"),
            "ru-ru" => self.t("俄语", "Russian"),
            "nl-nl" => self.t("荷兰语", "Dutch"),
            "tr-tr" => self.t("土耳其语", "Turkish"),
            "el-el" => self.t("希腊语", "Greek"),
            "cz-cz" => self.t("捷克语", "Czech"),
            "fi-fi" => self.t("芬兰语", "Finnish"),
            "zh-zh" => self.t("中文", "Chinese"),
            "kr-kr" => self.t("韩语", "Korean"),
            "sv-sw" => self.t("瑞典语", "Swedish"),
            "OTHER" => self.t("其他", "Other"),
            "" => self.t("未标注", "Unspecified"),
            other => other,
        }
    }

    pub fn scope_label(self, code: &str, language: bool) -> &str {
        if language || code.is_empty() {
            self.review_language(code)
        } else {
            code
        }
    }
}

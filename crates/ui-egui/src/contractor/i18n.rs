//! Extension catalogs stay beside the adapter; upstream catalog entries take precedence.
//! Keep the Ukrainian reference catalog and Chinese menu coverage complete. Other locales use
//! the host's English fallback.

const UK: &[(&str, &str)] = &[
    ("Contractor", "Будівництво"),
    ("Framing Tool Settings", "Налаштування каркаса"),
    ("Place Lumber", "Розмістити пиломатеріали"),
    ("Place Post / Piling", "Розмістити стійку / палю"),
    ("Convert Selected Lines / Circles", "Перетворити вибрані лінії / кола"),
    ("Repeat at On-center Spacing", "Повторити з міжосьовим кроком"),
    ("Edit Framing Member", "Редагувати елемент каркаса"),
    ("Choose Member Base", "Вибрати основу елемента"),
    ("Butt Lumber End", "З'єднати торець пиломатеріалу"),
    ("Check Framing Collisions", "Перевірити перетини каркаса"),
    ("Framing Members", "Елементи каркаса"),
    ("Framing View", "Вигляд каркаса"),
    ("Plan View", "Вигляд у плані"),
    ("Engineering View", "Інженерний вигляд"),
    ("3D View", "3D-вигляд"),
    ("Export Framing Drawing", "Експортувати креслення каркаса"),
    ("Sample Floor Framing", "Приклад каркаса перекриття"),
];

const ZH: &[(&str, &str)] = &[
    ("Contractor", "施工"),
    ("Framing Tool Settings", "框架工具设置"),
    ("Place Lumber", "放置木材"),
    ("Place Post / Piling", "放置立柱 / 桩"),
    ("Convert Selected Lines / Circles", "转换选定直线 / 圆"),
    ("Repeat at On-center Spacing", "按中心间距重复"),
    ("Edit Framing Member", "编辑框架构件"),
    ("Choose Member Base", "选择构件基准"),
    ("Butt Lumber End", "木材端部对接"),
    ("Check Framing Collisions", "检查框架构件碰撞"),
    ("Framing Members", "框架构件"),
    ("Framing View", "框架视图"),
    ("Plan View", "平面视图"),
    ("Engineering View", "工程视图"),
    ("3D View", "三维视图"),
    ("Export Framing Drawing", "导出框架图纸"),
    ("Sample Floor Framing", "楼板框架示例"),
];

pub(crate) fn entries(language: &str) -> &'static [(&'static str, &'static str)] {
    match language {
        "uk" => UK,
        "zh" => ZH,
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extension_catalogs_are_unique_and_reach_the_host_translator() {
        for language in ["uk", "zh"] {
            let mut seen = std::collections::HashSet::new();
            for &(key, value) in entries(language) {
                assert!(seen.insert(key));
                assert!(!value.is_empty());
                assert_eq!(crate::i18n::tr(language, key), value);
            }
        }
        assert_eq!(crate::i18n::tr("en", "Place Lumber"), "Place Lumber");
    }
}

//! The words of the right-click menu entries (3.x `explorerMenuCaptions.js`).
//! They are written into the registry, so they are plain text and not messages.

/// Language, "shred this", "find this program".
pub const CAPTIONS: [(&str, &str, &str); 40] = [
    ("en", "Shred with Prune", "Find in Prune (uninstall)"),
    ("af", "Versnipper met Prune", "Vind in Prune (deïnstalleer)"),
    ("ar", "تمزيق باستخدام Prune", "بحث في Prune (إلغاء التثبيت)"),
    ("ca", "Tritura amb Prune", "Cerca a Prune (desinstal·la)"),
    ("cs", "Skartovat pomocí Prune", "Najít v Prune (odinstalovat)"),
    ("cy", "Rhwygo gyda Prune", "Canfod yn Prune (dadosod)"),
    ("da", "Makulér med Prune", "Find i Prune (afinstaller)"),
    ("de", "Mit Prune schreddern", "In Prune suchen (deinstallieren)"),
    ("el", "Τεμαχισμός με το Prune", "Εύρεση στο Prune (απεγκατάσταση)"),
    ("es", "Triturar con Prune", "Buscar en Prune (desinstalar)"),
    ("et", "Hävita Prune'iga", "Otsi Prune'ist (desinstalli)"),
    ("fi", "Murskaa Prunella", "Etsi Prunesta (poista)"),
    ("fr", "Détruire avec Prune", "Rechercher dans Prune (désinstaller)"),
    ("he", "מחיקה מאובטחת עם Prune", "חיפוש ב-Prune (הסרה)"),
    ("hu", "Megsemmisítés a Prune-nal", "Keresés a Prune-ban (eltávolítás)"),
    ("id", "Hancurkan dengan Prune", "Cari di Prune (uninstal)"),
    ("is", "Tæta með Prune", "Finna í Prune (fjarlægja)"),
    ("it", "Distruggi con Prune", "Trova in Prune (disinstalla)"),
    ("ja", "Prune でシュレッダー処理", "Prune で検索 (アンインストール)"),
    ("ko", "Prune으로 완전 삭제", "Prune에서 찾기 (제거)"),
    ("lt", "Sunaikinti naudojant Prune", "Rasti programoje Prune (pašalinti)"),
    ("ms", "Carik dengan Prune", "Cari dalam Prune (nyahpasang)"),
    ("nb", "Makuler med Prune", "Finn i Prune (avinstaller)"),
    ("nl", "Versnipperen met Prune", "Zoeken in Prune (verwijderen)"),
    ("pl", "Zniszcz za pomocą Prune", "Znajdź w Prune (odinstaluj)"),
    ("ps", "د Prune سره ټوټه کړئ", "په Prune کې ومومئ (لرې کول)"),
    ("pt-BR", "Triturar com o Prune", "Localizar no Prune (desinstalar)"),
    ("pt", "Triturar com o Prune", "Procurar no Prune (desinstalar)"),
    ("ro", "Distruge cu Prune", "Găsește în Prune (dezinstalează)"),
    ("ru", "Уничтожить с помощью Prune", "Найти в Prune (удалить)"),
    ("sk", "Skartovať pomocou Prune", "Nájsť v Prune (odinštalovať)"),
    ("sq", "Shkatërro me Prune", "Gjej në Prune (çinstalo)"),
    ("sr", "Уништи помоћу Prune", "Пронађи у Prune (деинсталирај)"),
    ("sv", "Strimla med Prune", "Hitta i Prune (avinstallera)"),
    ("th", "ทำลายด้วย Prune", "ค้นหาใน Prune (ถอนการติดตั้ง)"),
    ("tr", "Prune ile parçala", "Prune'da bul (kaldır)"),
    ("uk", "Знищити за допомогою Prune", "Знайти в Prune (видалити)"),
    ("vi", "Hủy bằng Prune", "Tìm trong Prune (gỡ cài đặt)"),
    ("zh-CN", "使用 Prune 粉碎", "在 Prune 中查找（卸载）"),
    ("zh-TW", "使用 Prune 粉碎", "在 Prune 中尋找（解除安裝）"),
];

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Captions {
    pub shred: String,
    pub find: String,
}

/// English for a language that has none.
pub fn captions_for(language: &str) -> Captions {
    let (_, shred, find) = CAPTIONS.iter().find(|(l, ..)| *l == language).unwrap_or(&CAPTIONS[0]);
    Captions { shred: (*shred).into(), find: (*find).into() }
}

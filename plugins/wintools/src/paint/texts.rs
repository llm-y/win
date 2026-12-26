//! The words of Paint.
use super::{bar::Cmd, state::{Paint, Tool}};
use winy_common::{t, tf};

/// The key that takes a tool.
pub(super) fn letter(t: Tool) -> char {
    match t {
        Tool::Select => 'S',
        Tool::Pen => 'P',
        Tool::Marker => 'H',
        Tool::Eraser => 'E',
        Tool::Line => 'L',
        Tool::Arrow => 'A',
        Tool::Box => 'R',
        Tool::Oval => 'O',
        Tool::Text => 'T',
        Tool::Fill => 'F',
        Tool::Pick => 'I',
    }
}

fn tool(x: Tool) -> &'static str {
    match x {
        Tool::Select => t!("Выделить (S)", "Select (S)", ja: "選択 (S)", pt: "Selecionar (S)", zh: "选择 (S)", es: "Seleccionar (S)", de: "Auswählen (S)", fr: "Sélectionner (S)", tr: "Seç (S)", tw: "選取 (S)", ko: "선택 (S)", uk: "Виділити (S)"),
        Tool::Pen => t!("Карандаш (P)", "Pen (P)", ja: "ペン (P)", pt: "Caneta (P)", zh: "画笔 (P)", es: "Lápiz (P)", de: "Stift (P)", fr: "Stylo (P)", tr: "Kalem (P)", tw: "畫筆 (P)", ko: "펜 (P)", uk: "Олівець (P)"),
        Tool::Marker => t!("Маркер (H)", "Highlighter (H)", ja: "蛍光ペン (H)", pt: "Marca-texto (H)", zh: "荧光笔 (H)", es: "Resaltador (H)", de: "Textmarker (H)", fr: "Surligneur (H)", tr: "Vurgulayıcı (H)", tw: "螢光筆 (H)", ko: "형광펜 (H)", uk: "Маркер (H)"),
        Tool::Eraser => t!("Ластик (E)", "Eraser (E)", ja: "消しゴム (E)", pt: "Borracha (E)", zh: "橡皮擦 (E)", es: "Borrador (E)", de: "Radierer (E)", fr: "Gomme (E)", tr: "Silgi (E)", tw: "橡皮擦 (E)", ko: "지우개 (E)", uk: "Гумка (E)"),
        Tool::Line => t!("Линия (L)", "Line (L)", ja: "直線 (L)", pt: "Linha (L)", zh: "直线 (L)", es: "Línea (L)", de: "Linie (L)", fr: "Ligne (L)", tr: "Çizgi (L)", tw: "直線 (L)", ko: "선 (L)", uk: "Лінія (L)"),
        Tool::Arrow => t!("Стрелка (A)", "Arrow (A)", ja: "矢印 (A)", pt: "Seta (A)", zh: "箭头 (A)", es: "Flecha (A)", de: "Pfeil (A)", fr: "Flèche (A)", tr: "Ok (A)", tw: "箭頭 (A)", ko: "화살표 (A)", uk: "Стрілка (A)"),
        Tool::Box => t!("Прямоугольник (R)", "Rectangle (R)", ja: "四角形 (R)", pt: "Retângulo (R)", zh: "矩形 (R)", es: "Rectángulo (R)", de: "Rechteck (R)", fr: "Rectangle (R)", tr: "Dikdörtgen (R)", tw: "矩形 (R)", ko: "사각형 (R)", uk: "Прямокутник (R)"),
        Tool::Oval => t!("Овал (O)", "Oval (O)", ja: "楕円 (O)", pt: "Oval (O)", zh: "椭圆 (O)", es: "Óvalo (O)", de: "Oval (O)", fr: "Ovale (O)", tr: "Oval (O)", tw: "橢圓 (O)", ko: "타원 (O)", uk: "Овал (O)"),
        Tool::Text => t!("Текст (T)", "Text (T)", ja: "テキスト (T)", pt: "Texto (T)", zh: "文字 (T)", es: "Texto (T)", de: "Text (T)", fr: "Texte (T)", tr: "Metin (T)", tw: "文字 (T)", ko: "텍스트 (T)", uk: "Текст (T)"),
        Tool::Fill => t!("Заливка (F)", "Fill (F)", ja: "塗りつぶし (F)", pt: "Preencher (F)", zh: "填充 (F)", es: "Rellenar (F)", de: "Füllen (F)", fr: "Remplir (F)", tr: "Doldur (F)", tw: "填滿 (F)", ko: "채우기 (F)", uk: "Заливка (F)"),
        Tool::Pick => t!("Взять цвет с рисунка (I)", "Pick a colour (I)", ja: "色を拾う (I)", pt: "Capturar cor (I)", zh: "取色 (I)", es: "Tomar un color (I)", de: "Farbe aufnehmen (I)", fr: "Prélever une couleur (I)", tr: "Renk al (I)", tw: "取色 (I)", ko: "색 추출 (I)", uk: "Узяти колір з малюнка (I)"),
    }
}

pub(super) fn hint(c: Cmd) -> &'static str {
    match c {
        Cmd::Tool(x) => tool(x),
        Cmd::New => t!("Новый рисунок (Ctrl+N)", "New picture (Ctrl+N)", ja: "新しい画像 (Ctrl+N)", pt: "Nova imagem (Ctrl+N)", zh: "新建图片 (Ctrl+N)", es: "Imagen nueva (Ctrl+N)", de: "Neues Bild (Strg+N)", fr: "Nouvelle image (Ctrl+N)", tr: "Yeni resim (Ctrl+N)", tw: "新增圖片 (Ctrl+N)", ko: "새 그림 (Ctrl+N)", uk: "Новий малюнок (Ctrl+N)"),
        Cmd::Open => t!("Открыть (Ctrl+O)", "Open (Ctrl+O)", ja: "開く (Ctrl+O)", pt: "Abrir (Ctrl+O)", zh: "打开 (Ctrl+O)", es: "Abrir (Ctrl+O)", de: "Öffnen (Strg+O)", fr: "Ouvrir (Ctrl+O)", tr: "Aç (Ctrl+O)", tw: "開啟 (Ctrl+O)", ko: "열기 (Ctrl+O)", uk: "Відкрити (Ctrl+O)"),
        Cmd::Save => t!("Сохранить (Ctrl+S), как… (Ctrl+Shift+S)", "Save (Ctrl+S), as… (Ctrl+Shift+S)", ja: "保存 (Ctrl+S)、名前を付けて (Ctrl+Shift+S)", pt: "Salvar (Ctrl+S), como… (Ctrl+Shift+S)", zh: "保存 (Ctrl+S)，另存为 (Ctrl+Shift+S)", es: "Guardar (Ctrl+S), como… (Ctrl+Mayús+S)", de: "Speichern (Strg+S), unter … (Strg+Umschalt+S)", fr: "Enregistrer (Ctrl+S), sous… (Ctrl+Maj+S)", tr: "Kaydet (Ctrl+S), farklı… (Ctrl+Shift+S)", tw: "儲存 (Ctrl+S)，另存新檔 (Ctrl+Shift+S)", ko: "저장 (Ctrl+S), 다른 이름으로 (Ctrl+Shift+S)", uk: "Зберегти (Ctrl+S), як… (Ctrl+Shift+S)"),
        Cmd::Undo => t!("Отменить (Ctrl+Z)", "Undo (Ctrl+Z)", ja: "元に戻す (Ctrl+Z)", pt: "Desfazer (Ctrl+Z)", zh: "撤销 (Ctrl+Z)", es: "Deshacer (Ctrl+Z)", de: "Rückgängig (Strg+Z)", fr: "Annuler (Ctrl+Z)", tr: "Geri al (Ctrl+Z)", tw: "復原 (Ctrl+Z)", ko: "실행 취소 (Ctrl+Z)", uk: "Скасувати (Ctrl+Z)"),
        Cmd::Redo => t!("Вернуть (Ctrl+Y)", "Redo (Ctrl+Y)", ja: "やり直し (Ctrl+Y)", pt: "Refazer (Ctrl+Y)", zh: "重做 (Ctrl+Y)", es: "Rehacer (Ctrl+Y)", de: "Wiederholen (Strg+Y)", fr: "Rétablir (Ctrl+Y)", tr: "Yinele (Ctrl+Y)", tw: "取消復原 (Ctrl+Y)", ko: "다시 실행 (Ctrl+Y)", uk: "Повторити (Ctrl+Y)"),
        Cmd::Crop => t!("Обрезать по выделению (Enter)", "Crop to the selection (Enter)", ja: "選択範囲で切り抜く (Enter)", pt: "Cortar pela seleção (Enter)", zh: "裁剪到所选区域 (Enter)", es: "Recortar a la selección (Intro)", de: "Auf die Auswahl zuschneiden (Enter)", fr: "Rogner à la sélection (Entrée)", tr: "Seçime göre kırp (Enter)", tw: "裁剪至選取範圍 (Enter)", ko: "선택 영역으로 자르기 (Enter)", uk: "Обрізати за виділенням (Enter)"),
        Cmd::Turn => t!("Повернуть вправо", "Turn to the right", ja: "右に回転", pt: "Girar à direita", zh: "向右旋转", es: "Girar a la derecha", de: "Nach rechts drehen", fr: "Pivoter à droite", tr: "Sağa döndür", tw: "向右旋轉", ko: "오른쪽으로 회전", uk: "Повернути праворуч"),
        Cmd::Mirror => t!("Отразить", "Mirror", ja: "左右反転", pt: "Espelhar", zh: "水平翻转", es: "Reflejar", de: "Spiegeln", fr: "Miroir", tr: "Aynala", tw: "水平翻轉", ko: "좌우 대칭", uk: "Віддзеркалити"),
        Cmd::Size => t!("Размер: 800 x 600 или 50%", "Size: 800 x 600 or 50%", ja: "サイズ: 800 x 600 または 50%", pt: "Tamanho: 800 x 600 ou 50%", zh: "大小：800 x 600 或 50%", es: "Tamaño: 800 x 600 o 50%", de: "Größe: 800 x 600 oder 50%", fr: "Taille : 800 x 600 ou 50%", tr: "Boyut: 800 x 600 veya 50%", tw: "大小：800 x 600 或 50%", ko: "크기: 800 x 600 또는 50%", uk: "Розмір: 800 x 600 або 50%"),
        Cmd::Width(_) => t!("Толщина и размер букв", "Thickness and size of letters", ja: "線の太さと文字の大きさ", pt: "Espessura e tamanho das letras", zh: "粗细和文字大小", es: "Grosor y tamaño de letra", de: "Dicke und Schriftgröße", fr: "Épaisseur et taille des lettres", tr: "Kalınlık ve yazı boyutu", tw: "粗細與文字大小", ko: "굵기와 글자 크기", uk: "Товщина й розмір літер"),
        Cmd::Colour(_) => t!("Цвет", "Colour", ja: "色", pt: "Cor", zh: "颜色", es: "Color", de: "Farbe", fr: "Couleur", tr: "Renk", tw: "色彩", ko: "색", uk: "Колір"),
        Cmd::OwnColour => t!("Другой цвет…", "Another colour…", ja: "その他の色…", pt: "Outra cor…", zh: "其他颜色…", es: "Otro color…", de: "Andere Farbe …", fr: "Autre couleur…", tr: "Başka renk…", tw: "其他色彩…", ko: "다른 색…", uk: "Інший колір…"),
        _ => "",
    }
}

/// What to do next, at the bottom of the window.
pub(super) fn help(s: &Paint) -> &'static str {
    if s.typing.is_some() {
        return t!("Пишите. Щелчок рядом закончит, Esc отменит", "Type. A click beside it ends it, Esc cancels", ja: "入力してください。横をクリックで確定、Esc で取り消し", pt: "Digite. Um clique ao lado conclui, Esc cancela", zh: "输入文字。点击旁边完成，Esc 取消", es: "Escribe. Un clic al lado termina, Esc cancela", de: "Schreiben. Klick daneben beendet, Esc bricht ab", fr: "Écrivez. Un clic à côté termine, Échap annule", tr: "Yazın. Yanına tıklamak bitirir, Esc iptal eder", tw: "輸入文字。點擊旁邊完成，Esc 取消", ko: "입력하세요. 옆을 클릭하면 완료, Esc는 취소", uk: "Пишіть. Клацання поруч завершить, Esc скасує");
    }
    if s.outline().is_some() {
        return t!("Тяните, чтобы переместить. Enter обрежет, Delete сотрёт", "Drag to move it. Enter crops, Delete clears", ja: "ドラッグで移動、Enter で切り抜き、Delete で消去", pt: "Arraste para mover. Enter corta, Delete apaga", zh: "拖动以移动。Enter 裁剪，Delete 清除", es: "Arrastra para mover. Intro recorta, Supr borra", de: "Ziehen verschiebt. Enter schneidet zu, Entf löscht", fr: "Glissez pour déplacer. Entrée rogne, Suppr efface", tr: "Taşımak için sürükleyin. Enter kırpar, Delete siler", tw: "拖曳以移動。Enter 裁剪，Delete 清除", ko: "끌어서 이동. Enter로 자르기, Delete로 지우기", uk: "Тягніть, щоб перемістити. Enter обріже, Delete зітре");
    }
    tool(s.tool)
}

pub(super) fn keep(name: &str) -> String {
    tf!("Сохранить изменения в «{}»?", "Save the changes to \"{}\"?", ja: "「{}」への変更を保存しますか？", pt: "Salvar as alterações em \"{}\"?", zh: "是否保存对“{}”的更改？", es: "¿Guardar los cambios en «{}»?", de: "Änderungen an „{}“ speichern?", fr: "Enregistrer les modifications de « {} » ?", tr: "\"{}\" değişiklikleri kaydedilsin mi?", tw: "是否儲存對「{}」的變更？", ko: "\"{}\"의 변경 내용을 저장할까요?", uk: "Зберегти зміни в «{}»?", name)
}

pub(super) fn unreadable(name: &str) -> String {
    tf!("Не удалось открыть «{}» как рисунок", "\"{}\" could not be opened as a picture", ja: "「{}」を画像として開けませんでした", pt: "Não foi possível abrir \"{}\" como imagem", zh: "无法将“{}”作为图片打开", es: "No se pudo abrir «{}» como imagen", de: "„{}“ lässt sich nicht als Bild öffnen", fr: "Impossible d’ouvrir « {} » comme image", tr: "\"{}\" resim olarak açılamadı", tw: "無法將「{}」作為圖片開啟", ko: "\"{}\"을(를) 그림으로 열 수 없습니다", uk: "Не вдалося відкрити «{}» як малюнок", name)
}

pub(super) fn bad_size() -> &'static str {
    t!("Размер не понят. Примеры: 800 x 600, 800, 50%", "That is no size. Examples: 800 x 600, 800, 50%", ja: "サイズを認識できません。例: 800 x 600、800、50%", pt: "Tamanho inválido. Exemplos: 800 x 600, 800, 50%", zh: "无法识别大小。示例：800 x 600、800、50%", es: "Tamaño no válido. Ejemplos: 800 x 600, 800, 50%", de: "Das ist keine Größe. Beispiele: 800 x 600, 800, 50%", fr: "Taille non reconnue. Exemples : 800 x 600, 800, 50%", tr: "Boyut anlaşılmadı. Örnekler: 800 x 600, 800, 50%", tw: "無法識別大小。範例：800 x 600、800、50%", ko: "크기를 알 수 없습니다. 예: 800 x 600, 800, 50%", uk: "Розмір не зрозуміло. Приклади: 800 x 600, 800, 50%")
}

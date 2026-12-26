//! Every text of the window, in all languages.
use winy_drop_net::SendError;

pub(super) fn drop_here() -> &'static str {
    t!("Перетащите файлы сюда или выберите их", "Drop files here, or choose them", ja: "ファイルをここにドロップするか、選択してください", pt: "Solte arquivos aqui ou escolha-os", zh: "将文件拖到此处，或选择文件", es: "Suelta archivos aquí o elígelos", de: "Dateien hier ablegen oder auswählen", fr: "Déposez des fichiers ici ou choisissez-les", tr: "Dosyaları buraya bırakın veya seçin", tw: "將檔案拖曳到這裡，或選擇檔案", ko: "여기에 파일을 놓거나 선택하세요", uk: "Перетягніть файли сюди або виберіть їх")
}

pub(super) fn choose() -> &'static str {
    t!("Выбрать", "Choose files", ja: "ファイルを選択", pt: "Escolher", zh: "选择文件", es: "Elegir", de: "Auswählen", fr: "Choisir", tr: "Dosya seç", tw: "選擇檔案", ko: "파일 선택", uk: "Вибрати")
}

pub(super) fn chosen(n: usize) -> String {
    tf!("Выбрано: {n}", "Chosen: {n}", ja: "選択済み: {n}", pt: "Escolhidos: {n}", zh: "已选择：{n}", es: "Elegidos: {n}", de: "Ausgewählt: {n}", fr: "Choisis : {n}", tr: "Seçilen: {n}", tw: "已選擇：{n}", ko: "선택됨: {n}", uk: "Вибрано: {n}")
}

pub(super) fn files(n: usize) -> String {
    tf!("Файлов: {n}", "Files: {n}", ja: "ファイル: {n}", pt: "Arquivos: {n}", zh: "文件：{n}", es: "Archivos: {n}", de: "Dateien: {n}", fr: "Fichiers : {n}", tr: "Dosya: {n}", tw: "檔案：{n}", ko: "파일: {n}", uk: "Файлів: {n}")
}

pub(super) fn devices() -> &'static str {
    t!("Устройства рядом", "Devices nearby", ja: "近くのデバイス", pt: "Dispositivos próximos", zh: "附近的设备", es: "Dispositivos cercanos", de: "Geräte in der Nähe", fr: "Appareils à proximité", tr: "Yakındaki cihazlar", tw: "附近的裝置", ko: "주변 기기", uk: "Пристрої поруч")
}

pub(super) fn search() -> &'static str {
    t!("Искать ещё", "Search again", ja: "もう一度検索", pt: "Procurar de novo", zh: "重新搜索", es: "Buscar de nuevo", de: "Erneut suchen", fr: "Rechercher", tr: "Yeniden ara", tw: "重新搜尋", ko: "다시 검색", uk: "Шукати ще")
}

pub(super) fn nobody() -> &'static str {
    t!("Пока никого.\n\nОткройте на телефоне бесплатное приложение LocalSend или Winy Drop на другом ПК. Оба устройства должны быть в одной сети Wi-Fi.\n\nВсё ещё пусто? Нажмите «Искать ещё» или подключите ПК к точке доступа телефона.", "Nobody yet.\n\nOpen the free app LocalSend on your phone, or Winy Drop on another PC. Both must be on the same Wi-Fi.\n\nStill empty? Press Search again, or connect this PC to your phone's hotspot.", ja: "まだ見つかりません。\n\nスマートフォンで無料アプリ LocalSend を、別の PC では Winy Drop を開いてください。両方が同じ Wi-Fi に接続されている必要があります。\n\n表示されない場合は「もう一度検索」を押すか、この PC をスマートフォンのテザリングに接続してください。", pt: "Ninguém ainda.\n\nAbra o app gratuito LocalSend no celular ou o Winy Drop em outro PC. Os dois precisam estar no mesmo Wi-Fi.\n\nContinua vazio? Clique em Procurar de novo ou conecte este PC ao ponto de acesso do celular.", zh: "还没有设备。\n\n请在手机上打开免费应用 LocalSend，或在另一台电脑上打开 Winy Drop。两台设备必须连接同一个 Wi-Fi。\n\n仍然为空？请点击“重新搜索”，或将此电脑连接到手机热点。", es: "Nadie todavía.\n\nAbre la app gratuita LocalSend en el teléfono o Winy Drop en otro PC. Ambos deben estar en la misma Wi-Fi.\n\n¿Sigue vacío? Pulsa Buscar de nuevo o conecta este PC a la zona Wi-Fi del teléfono.", de: "Noch niemand.\n\nÖffnen Sie die kostenlose App LocalSend auf dem Handy oder Winy Drop auf einem anderen PC. Beide müssen im selben WLAN sein.\n\nImmer noch leer? Klicken Sie auf „Erneut suchen“ oder verbinden Sie diesen PC mit dem Hotspot des Handys.", fr: "Personne pour l’instant.\n\nOuvrez l’application gratuite LocalSend sur le téléphone, ou Winy Drop sur un autre PC. Les deux doivent être sur le même Wi-Fi.\n\nToujours vide ? Cliquez sur Rechercher ou connectez ce PC au partage de connexion du téléphone.", tr: "Henüz kimse yok.\n\nTelefonunuzda ücretsiz LocalSend uygulamasını veya başka bir bilgisayarda Winy Drop'u açın. İkisi de aynı Wi-Fi ağında olmalıdır.\n\nHâlâ boş mu? Yeniden ara'ya basın veya bu bilgisayarı telefonunuzun ortak erişim noktasına bağlayın.", tw: "還沒有裝置。\n\n請在手機上開啟免費應用程式 LocalSend，或在另一台電腦上開啟 Winy Drop。兩台裝置必須連上同一個 Wi-Fi。\n\n仍然沒有？請按「重新搜尋」，或將這台電腦連上手機的熱點。", ko: "아직 기기가 없습니다.\n\n휴대폰에서 무료 앱 LocalSend를, 다른 PC에서는 Winy Drop을 여세요. 두 기기가 같은 Wi-Fi에 있어야 합니다.\n\n계속 비어 있나요? 다시 검색을 누르거나 이 PC를 휴대폰 핫스팟에 연결하세요.", uk: "Поки нікого.\n\nВідкрийте на телефоні безкоштовний застосунок LocalSend або Winy Drop на іншому ПК. Обидва пристрої мають бути в одній мережі Wi-Fi.\n\nДосі порожньо? Натисніть «Шукати ще» або під’єднайте ПК до точки доступу телефону.")
}

pub(super) fn port_taken() -> &'static str {
    t!("Другая программа, вероятно LocalSend, уже принимает файлы. Закройте её и откройте Winy Drop снова.", "Another program, probably LocalSend, is already receiving files. Close it and open Winy Drop again.", ja: "別のプログラム（おそらく LocalSend）がすでにファイルを受信しています。それを閉じてから Winy Drop を開き直してください。", pt: "Outro programa, provavelmente o LocalSend, já está recebendo arquivos. Feche-o e abra o Winy Drop de novo.", zh: "另一个程序（可能是 LocalSend）正在接收文件。请将其关闭，然后重新打开 Winy Drop。", es: "Otro programa, probablemente LocalSend, ya está recibiendo archivos. Ciérralo y vuelve a abrir Winy Drop.", de: "Ein anderes Programm, wahrscheinlich LocalSend, empfängt bereits Dateien. Schließen Sie es und öffnen Sie Winy Drop erneut.", fr: "Un autre programme, probablement LocalSend, reçoit déjà des fichiers. Fermez-le et rouvrez Winy Drop.", tr: "Başka bir program, muhtemelen LocalSend, zaten dosya alıyor. Onu kapatıp Winy Drop'u yeniden açın.", tw: "另一個程式（可能是 LocalSend）正在接收檔案。請將它關閉，然後重新開啟 Winy Drop。", ko: "다른 프로그램(아마도 LocalSend)이 이미 파일을 받고 있습니다. 그 프로그램을 닫고 Winy Drop을 다시 여세요.", uk: "Інша програма, ймовірно LocalSend, уже приймає файли. Закрийте її та відкрийте Winy Drop знову.")
}

pub(super) fn visible(name: &str) -> String {
    tf!("Виден как «{name}», пока открыто это окно", "Visible as {name} while this window is open", ja: "このウィンドウを開いている間、{name} として表示されます", pt: "Visível como {name} enquanto esta janela estiver aberta", zh: "此窗口打开时，其他设备可看到“{name}”", es: "Visible como {name} mientras esta ventana esté abierta", de: "Sichtbar als {name}, solange dieses Fenster offen ist", fr: "Visible sous le nom {name} tant que cette fenêtre est ouverte", tr: "Bu pencere açıkken {name} adıyla görünür", tw: "此視窗開啟時，其他裝置會看到「{name}」", ko: "이 창이 열려 있는 동안 {name}(으)로 표시됩니다", uk: "Видно як «{name}», поки відкрите це вікно")
}

pub(super) fn wants_to_send(name: &str) -> String {
    tf!("{name} хочет отправить файлы", "{name} wants to send you files", ja: "{name} がファイルを送信しようとしています", pt: "{name} quer enviar arquivos", zh: "{name} 想向你发送文件", es: "{name} quiere enviarte archivos", de: "{name} möchte Dateien senden", fr: "{name} veut vous envoyer des fichiers", tr: "{name} size dosya göndermek istiyor", tw: "{name} 想傳送檔案給您", ko: "{name}에서 파일을 보내려고 합니다", uk: "{name} хоче надіслати файли")
}

pub(super) fn accept() -> &'static str {
    t!("Принять", "Accept", ja: "受信", pt: "Aceitar", zh: "接收", es: "Aceptar", de: "Annehmen", fr: "Accepter", tr: "Kabul et", tw: "接收", ko: "받기", uk: "Прийняти")
}

pub(super) fn decline() -> &'static str {
    t!("Отклонить", "Decline", ja: "拒否", pt: "Recusar", zh: "拒绝", es: "Rechazar", de: "Ablehnen", fr: "Refuser", tr: "Reddet", tw: "拒絕", ko: "거부", uk: "Відхилити")
}

pub(super) fn receiving(name: &str) -> String {
    tf!("Приём от {name}", "Receiving from {name}", ja: "{name} から受信中", pt: "Recebendo de {name}", zh: "正在接收来自 {name} 的文件", es: "Recibiendo de {name}", de: "Empfang von {name}", fr: "Réception depuis {name}", tr: "{name} cihazından alınıyor", tw: "正在接收來自 {name} 的檔案", ko: "{name}에서 받는 중", uk: "Приймання від {name}")
}

pub(super) fn waiting(name: &str) -> String {
    tf!("Ожидание ответа: {name}", "Waiting for {name}", ja: "{name} の応答を待っています", pt: "Aguardando {name}", zh: "正在等待 {name}", es: "Esperando a {name}", de: "Warten auf {name}", fr: "En attente de {name}", tr: "{name} bekleniyor", tw: "正在等待 {name}", ko: "{name} 응답 대기 중", uk: "Очікування відповіді: {name}")
}

pub(super) fn waiting_hint() -> &'static str {
    t!("Подтвердите приём на том устройстве.", "Accept the files on that device.", ja: "相手のデバイスで受信を許可してください。", pt: "Aceite os arquivos no outro dispositivo.", zh: "请在对方设备上确认接收。", es: "Acepta los archivos en ese dispositivo.", de: "Nehmen Sie die Dateien auf dem anderen Gerät an.", fr: "Acceptez les fichiers sur l’autre appareil.", tr: "Dosyaları diğer cihazda kabul edin.", tw: "請在對方裝置上確認接收。", ko: "상대 기기에서 파일을 수락하세요.", uk: "Підтвердьте приймання на тому пристрої.")
}

pub(super) fn sending(name: &str) -> String {
    tf!("Отправка на {name}", "Sending to {name}", ja: "{name} に送信中", pt: "Enviando para {name}", zh: "正在发送到 {name}", es: "Enviando a {name}", de: "Senden an {name}", fr: "Envoi vers {name}", tr: "{name} cihazına gönderiliyor", tw: "正在傳送到 {name}", ko: "{name}(으)로 보내는 중", uk: "Надсилання на {name}")
}

pub(super) fn stop() -> &'static str {
    t!("Остановить", "Stop", ja: "停止", pt: "Parar", zh: "停止", es: "Detener", de: "Abbrechen", fr: "Arrêter", tr: "Durdur", tw: "停止", ko: "중지", uk: "Зупинити")
}

pub(super) fn sent(n: usize) -> String {
    tf!("Отправлено файлов: {n}", "Sent, files: {n}", ja: "送信完了: {n}", pt: "Enviados: {n}", zh: "已发送：{n}", es: "Enviados: {n}", de: "Gesendet: {n}", fr: "Envoyés : {n}", tr: "Gönderildi: {n}", tw: "已傳送：{n}", ko: "보냄: {n}", uk: "Надіслано файлів: {n}")
}

pub(super) fn received(n: usize) -> String {
    tf!("Получено файлов: {n}", "Received, files: {n}", ja: "受信完了: {n}", pt: "Recebidos: {n}", zh: "已接收：{n}", es: "Recibidos: {n}", de: "Empfangen: {n}", fr: "Reçus : {n}", tr: "Alındı: {n}", tw: "已接收：{n}", ko: "받음: {n}", uk: "Отримано файлів: {n}")
}

pub(super) fn partly(n: usize, missing: usize) -> String {
    tf!("Получено: {n}, не дошло: {missing}", "Received: {n}, missing: {missing}", ja: "受信: {n}、未受信: {missing}", pt: "Recebidos: {n}, faltando: {missing}", zh: "已接收：{n}，缺少：{missing}", es: "Recibidos: {n}, faltan: {missing}", de: "Empfangen: {n}, fehlend: {missing}", fr: "Reçus : {n}, manquants : {missing}", tr: "Alınan: {n}, eksik: {missing}", tw: "已接收：{n}，缺少：{missing}", ko: "받음: {n}, 누락: {missing}", uk: "Отримано: {n}, не дійшло: {missing}")
}

pub(super) fn nothing_received() -> &'static str {
    t!("Файлы не получены", "No files were received", ja: "ファイルを受信できませんでした", pt: "Nenhum arquivo recebido", zh: "未收到文件", es: "No se recibió ningún archivo", de: "Keine Dateien empfangen", fr: "Aucun fichier reçu", tr: "Hiç dosya alınmadı", tw: "未收到檔案", ko: "받은 파일이 없습니다", uk: "Файли не отримано")
}

pub(super) fn open_folder() -> &'static str {
    t!("Открыть папку", "Open folder", ja: "フォルダーを開く", pt: "Abrir pasta", zh: "打开文件夹", es: "Abrir carpeta", de: "Ordner öffnen", fr: "Ouvrir le dossier", tr: "Klasörü aç", tw: "開啟資料夾", ko: "폴더 열기", uk: "Відкрити папку")
}

pub(super) fn close() -> &'static str {
    t!("Закрыть", "Close", ja: "閉じる", pt: "Fechar", zh: "关闭", es: "Cerrar", de: "Schließen", fr: "Fermer", tr: "Kapat", tw: "關閉", ko: "닫기", uk: "Закрити")
}

pub(super) fn not_sent() -> &'static str {
    t!("Не отправлено", "Not sent", ja: "送信できませんでした", pt: "Não enviado", zh: "未发送", es: "No enviado", de: "Nicht gesendet", fr: "Non envoyé", tr: "Gönderilmedi", tw: "未傳送", ko: "보내지 못함", uk: "Не надіслано")
}

pub(super) fn ask_close() -> &'static str {
    t!("Файлы ещё передаются. Остановить и закрыть?", "Files are still being transferred. Stop and close?", ja: "ファイルを転送中です。停止して閉じますか？", pt: "Ainda há arquivos em transferência. Parar e fechar?", zh: "文件仍在传输。要停止并关闭吗？", es: "Aún se están transfiriendo archivos. ¿Detener y cerrar?", de: "Es werden noch Dateien übertragen. Abbrechen und schließen?", fr: "Des fichiers sont en cours de transfert. Arrêter et fermer ?", tr: "Dosyalar hâlâ aktarılıyor. Durdurulup kapatılsın mı?", tw: "檔案仍在傳輸中。要停止並關閉嗎？", ko: "파일을 아직 전송 중입니다. 중지하고 닫을까요?", uk: "Файли ще передаються. Зупинити й закрити?")
}

pub(super) fn error(e: &SendError) -> String {
    match e {
        SendError::Unreachable => t!("Устройство не отвечает. Откройте на нём приложение снова.", "The device does not answer. Open the app on it again.", ja: "デバイスが応答しません。もう一度アプリを開いてください。", pt: "O dispositivo não responde. Abra o app nele novamente.", zh: "设备没有响应。请在该设备上重新打开应用。", es: "El dispositivo no responde. Vuelve a abrir la app en él.", de: "Das Gerät antwortet nicht. Öffnen Sie dort die App erneut.", fr: "L’appareil ne répond pas. Rouvrez-y l’application.", tr: "Cihaz yanıt vermiyor. Uygulamayı o cihazda yeniden açın.", tw: "裝置沒有回應。請在該裝置上重新開啟應用程式。", ko: "기기가 응답하지 않습니다. 그 기기에서 앱을 다시 여세요.", uk: "Пристрій не відповідає. Відкрийте на ньому застосунок знову.").into(),
        SendError::Declined => t!("Приём отклонён на том устройстве.", "The other device declined.", ja: "相手のデバイスで拒否されました。", pt: "O outro dispositivo recusou.", zh: "对方设备已拒绝。", es: "El otro dispositivo lo rechazó.", de: "Das andere Gerät hat abgelehnt.", fr: "L’autre appareil a refusé.", tr: "Diğer cihaz reddetti.", tw: "對方裝置已拒絕。", ko: "상대 기기에서 거부했습니다.", uk: "На іншому пристрої відхилено.").into(),
        SendError::Busy | SendError::Already => t!("Устройство занято другой передачей. Попробуйте чуть позже.", "The device is busy with another transfer. Try again in a moment.", ja: "デバイスは別の転送を処理中です。しばらくしてからもう一度お試しください。", pt: "O dispositivo está ocupado com outra transferência. Tente daqui a pouco.", zh: "设备正忙于其他传输。请稍后再试。", es: "El dispositivo está ocupado con otra transferencia. Inténtalo en un momento.", de: "Das Gerät ist mit einer anderen Übertragung beschäftigt. Versuchen Sie es gleich noch einmal.", fr: "L’appareil est occupé par un autre transfert. Réessayez dans un instant.", tr: "Cihaz başka bir aktarımla meşgul. Birazdan yeniden deneyin.", tw: "裝置正忙於其他傳輸。請稍後再試。", ko: "기기가 다른 전송을 처리 중입니다. 잠시 후 다시 시도하세요.", uk: "Пристрій зайнятий іншою передачею. Спробуйте трохи згодом.").into(),
        SendError::Pin => t!("Устройство требует PIN. Отключите PIN в настройках LocalSend на нём.", "The device asks for a PIN. Turn the PIN off in its LocalSend settings.", ja: "デバイスが PIN を要求しています。LocalSend の設定で PIN をオフにしてください。", pt: "O dispositivo pede um PIN. Desative o PIN nas configurações do LocalSend dele.", zh: "设备要求输入 PIN。请在其 LocalSend 设置中关闭 PIN。", es: "El dispositivo pide un PIN. Desactívalo en los ajustes de LocalSend.", de: "Das Gerät verlangt eine PIN. Schalten Sie sie dort in den LocalSend-Einstellungen aus.", fr: "L’appareil demande un code PIN. Désactivez-le dans les réglages de LocalSend.", tr: "Cihaz PIN istiyor. LocalSend ayarlarından PIN'i kapatın.", tw: "裝置要求輸入 PIN。請在其 LocalSend 設定中關閉 PIN。", ko: "기기가 PIN을 요구합니다. LocalSend 설정에서 PIN을 끄세요.", uk: "Пристрій вимагає PIN. Вимкніть PIN у налаштуваннях LocalSend на ньому.").into(),
        SendError::NothingToSend => t!("Здесь нет файлов для отправки.", "There are no files in it to send.", ja: "送信するファイルがありません。", pt: "Não há arquivos para enviar.", zh: "没有可发送的文件。", es: "No hay archivos que enviar.", de: "Es gibt keine Dateien zum Senden.", fr: "Il n’y a aucun fichier à envoyer.", tr: "Gönderilecek dosya yok.", tw: "沒有可傳送的檔案。", ko: "보낼 파일이 없습니다.", uk: "Немає файлів для надсилання.").into(),
        SendError::TooMany => t!("Слишком много файлов за один раз. Сожмите папку в ZIP.", "Too many files at once. Compress the folder into a ZIP first.", ja: "一度に送信できるファイル数を超えています。フォルダーを ZIP に圧縮してください。", pt: "Arquivos demais de uma vez. Compacte a pasta em ZIP.", zh: "一次发送的文件过多。请先将文件夹压缩为 ZIP。", es: "Demasiados archivos a la vez. Comprime la carpeta en un ZIP.", de: "Zu viele Dateien auf einmal. Komprimieren Sie den Ordner als ZIP.", fr: "Trop de fichiers à la fois. Compressez le dossier en ZIP.", tr: "Tek seferde çok fazla dosya. Klasörü ZIP olarak sıkıştırın.", tw: "一次傳送的檔案過多。請先將資料夾壓縮為 ZIP。", ko: "한 번에 보내기에는 파일이 너무 많습니다. 폴더를 ZIP으로 압축하세요.", uk: "Забагато файлів за один раз. Стисніть папку в ZIP.").into(),
        SendError::File(name) => tf!("Не удалось прочитать файл: {name}", "This file could not be read: {name}", ja: "ファイルを読み取れませんでした: {name}", pt: "Não foi possível ler o arquivo: {name}", zh: "无法读取文件：{name}", es: "No se pudo leer el archivo: {name}", de: "Datei konnte nicht gelesen werden: {name}", fr: "Impossible de lire le fichier : {name}", tr: "Dosya okunamadı: {name}", tw: "無法讀取檔案：{name}", ko: "파일을 읽을 수 없습니다: {name}", uk: "Не вдалося прочитати файл: {name}"),
        SendError::Stopped | SendError::Failed => t!("Связь прервалась. Попробуйте ещё раз.", "The connection was lost. Try again.", ja: "接続が切れました。もう一度お試しください。", pt: "A conexão caiu. Tente de novo.", zh: "连接已中断。请重试。", es: "Se perdió la conexión. Inténtalo de nuevo.", de: "Die Verbindung wurde unterbrochen. Versuchen Sie es erneut.", fr: "La connexion a été perdue. Réessayez.", tr: "Bağlantı koptu. Yeniden deneyin.", tw: "連線已中斷。請再試一次。", ko: "연결이 끊어졌습니다. 다시 시도하세요.", uk: "З’єднання перервалося. Спробуйте ще раз.").into(),
    }
}

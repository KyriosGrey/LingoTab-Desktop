// Окна программы: главное окно и карточка-уведомление. Создание, размер, масштаб, место на экране,
// общий профиль встроенного браузера. Когда показывать карточку и какого вида, решает таймер в lib.rs.
use tauri::{WebviewUrl, WebviewWindowBuilder};

use super::*;

// Размер окна карточки-уведомления и отступ от края экрана (в логических пикселях).
// Окно прозрачное и на 12 пикселей больше самой карточки с каждой стороны: там рисуется тень.
pub(crate) const CARD_WIDTH: f64 = 400.0;
// Карточка-слово 148 + поля 24. Повторение на 18 выше: у него сверху полоса «LINGOTAB / ПОВТОРЕНИЕ».
// Это высота, с которой окно создаётся; дальше карточка сама подгоняет окно под содержимое (set_card_layout).
pub(crate) const CARD_HEIGHT: f64 = 172.0;
pub(crate) const CARD_REPETITION_HEIGHT: f64 = 190.0;
// Высота карточки-предложения подстраивается под содержимое: карточка сама сообщает её
// командой set_card_layout. Здесь — высота, с которой окно создаётся, и допустимые границы.
pub(crate) const CARD_SENTENCE_HEIGHT: f64 = 300.0;
pub(crate) const CARD_MIN_HEIGHT: f64 = 140.0;
pub(crate) const CARD_MAX_HEIGHT: f64 = 640.0;
pub(crate) const CARD_MARGIN: f64 = 4.0;

// Встроенный браузерный движок (WebView2) ведёт собственный служебный профиль. По умолчанию
// он кладёт его в AppData на системном диске; здесь профиль переносится в data\webview,
// чтобы программа ничего не оставляла за пределами своей папки.
// Параметры запуска отключают то, что движок иначе скачивает и хранит «про запас»
// (модуль DRM, фильтры рекламы, распознавание речи — около 60 МБ) и ограничивают его
// сетевой кэш одним мегабайтом. Первая группа параметров — стандартная для Tauri, её нужно сохранять.
// У всех окон программы папка профиля и параметры должны совпадать.
pub(crate) const WEBVIEW_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection \
    --disable-component-update --disable-background-networking --disk-cache-size=1048576";

pub(crate) fn with_webview_profile<'a>(
    builder: WebviewWindowBuilder<'a, tauri::Wry, AppHandle>,
) -> WebviewWindowBuilder<'a, tauri::Wry, AppHandle> {
    builder
        .data_directory(data_dir().join("webview"))
        .additional_browser_args(WEBVIEW_ARGS)
}

// Масштаб из настроек как множитель. Значение удерживается в разумных границах,
// чтобы испорченный файл настроек не сделал окно невидимо мелким или огромным.
pub(crate) fn scale_factor(percent: u32) -> f64 {
    percent.clamp(70, 150) as f64 / 100.0
}

// Масштаб карточки. Меняет и содержимое (увеличение страницы, как Ctrl + «плюс» в браузере),
// и размер самого окна, поэтому вёрстка карточки от масштаба не зависит.
pub(crate) fn card_scale(app: &AppHandle) -> f64 {
    scale_factor(app.state::<AppState>().settings.lock().unwrap().card_scale)
}

// Высота окна карточки (для масштаба 100%) в зависимости от того, что на ней.
pub(crate) fn card_height(kind: &str) -> f64 {
    match kind {
        "sentence" => CARD_SENTENCE_HEIGHT,
        "repetition" => CARD_REPETITION_HEIGHT,
        _ => CARD_HEIGHT,
    }
}

// Карточка сменила высоту: предложение другой длины, появилось пояснение к ответу или
// карточка вернулась к слову (height = None — обычная высота). Меняем высоту окна и
// пересчитываем место: у угла по умолчанию остаётся на месте нижний край, у выбранного
// пользователем места — верхний, но карточка не выходит за экран.
// height — в пикселях при масштабе 100%, включая поля вокруг карточки.
#[tauri::command]
pub(crate) fn set_card_layout(app: AppHandle, height: Option<f64>) {
    let Some(window) = app.get_webview_window("card") else {
        return;
    };
    let scale = card_scale(&app);
    let height = height
        .map(|value| value.clamp(CARD_MIN_HEIGHT, CARD_MAX_HEIGHT))
        .unwrap_or(CARD_HEIGHT);
    let _ = window.set_size(tauri::LogicalSize::new(CARD_WIDTH * scale, height * scale));
    if let Some((x, y)) = card_logical_position(&app, height) {
        let _ = window.set_position(tauri::LogicalPosition::new(x, y));
    }
}

// Кнопка «Тест» у анимации появления в настройках: карточка-слово появляется сразу.
// Счётчики предложений и повторения не трогаются — это проверка, а не очередная карточка.
// Если карточка уже на экране, она закрывается, и новая появляется заново, чтобы анимацию было видно.
#[tauri::command]
pub(crate) async fn test_card(app: AppHandle) {
    std::thread::spawn(move || {
        if let Some(card) = app.get_webview_window("card") {
            let _ = card.destroy();
            // Окно закрывается не мгновенно: ждём, пока имя «card» освободится.
            for _ in 0..50 {
                if app.get_webview_window("card").is_none() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        }
        build_card(&app, "word");
    });
}

// Создаёт окно карточки заданного вида: "word", "repetition" или "sentence".
pub(crate) fn build_card(app: &AppHandle, kind: &str) {
    let height = card_height(kind);
    let scale = card_scale(app);
    let url = format!("index.html?kind={kind}");
    let mut builder = WebviewWindowBuilder::new(app, "card", WebviewUrl::App(url.into()))
        .title("LingoTab")
        .inner_size(CARD_WIDTH * scale, height * scale)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        // Карточка не должна забирать фокус у программы, в которой работает пользователь.
        .focused(false)
        .focusable(false);

    if let Some((x, y)) = card_logical_position(app, height) {
        builder = builder.position(x, y);
    }

    if let Ok(window) = with_webview_profile(builder).build() {
        let _ = window.set_zoom(scale);
    }
}

// Правый нижний угол рабочей области основного монитора — место карточки по умолчанию.
pub(crate) fn default_card_position(app: &AppHandle, height: f64) -> Option<(f64, f64)> {
    let monitor = app.primary_monitor().ok()??;
    let scale = monitor.scale_factor();
    let area = monitor.work_area();
    let right = (area.position.x as f64 + area.size.width as f64) / scale;
    let bottom = (area.position.y as f64 + area.size.height as f64) / scale;
    let scale = card_scale(app);
    Some((
        right - (CARD_WIDTH + CARD_MARGIN) * scale,
        bottom - (height + CARD_MARGIN) * scale,
    ))
}

// Где показать карточку: в месте, выбранном пользователем, или в углу по умолчанию.
// Сохранённое место используется, только если оно попадает на подключённый монитор:
// иначе после отключения второго экрана карточка появлялась бы за пределами видимого.
// Ограничение: на системах с несколькими мониторами разного масштаба пересчёт
// в логические пиксели может дать небольшое смещение.
pub(crate) fn card_logical_position(app: &AppHandle, card_height: f64) -> Option<(f64, f64)> {
    let saved = app.state::<AppState>().settings.lock().unwrap().card_position;
    if let Some(saved) = saved {
        for monitor in app.available_monitors().unwrap_or_default() {
            let origin = monitor.position();
            let size = monitor.size();
            let inside = saved.x >= origin.x
                && saved.x < origin.x + size.width as i32
                && saved.y >= origin.y
                && saved.y < origin.y + size.height as i32;
            if inside {
                let scale = monitor.scale_factor();
                // Карточка должна помещаться на экране целиком: если её увеличили масштабом
                // или сохранённое место у самого края, сдвигаем её внутрь монитора.
                let card = card_scale(app);
                let width = CARD_WIDTH * card * scale;
                let height = card_height * card * scale;
                // Границы — рабочая область без панели задач, чтобы карточка не ложилась на неё.
                let area = monitor.work_area();
                let (left, top) = (area.position.x as f64, area.position.y as f64);
                let max_x = (left + area.size.width as f64 - width).max(left);
                let max_y = (top + area.size.height as f64 - height).max(top);
                let x = (saved.x as f64).min(max_x);
                let y = (saved.y as f64).min(max_y);
                return Some((x / scale, y / scale));
            }
        }
    }
    default_card_position(app, card_height)
}

// Окно «Место карточки»: та же карточка, но её можно перетащить мышью. В отличие от обычной
// карточки, это окно принимает фокус: пользователь сам его вызвал и работает именно с ним.
pub(crate) fn show_position_card(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("card-position") {
        let _ = window.set_focus();
        return;
    }
    // Обычная карточка мешала бы: закрываем её, если она сейчас на экране.
    if let Some(card) = app.get_webview_window("card") {
        let _ = card.close();
    }

    let scale = card_scale(app);
    let mut builder =
        WebviewWindowBuilder::new(app, "card-position", WebviewUrl::App("index.html".into()))
            .title("LingoTab")
            // Окно выбора места — ровно окно карточки-слова, чтобы место совпадало до пикселя.
            .inner_size(CARD_WIDTH * scale, CARD_HEIGHT * scale)
            .decorations(false)
            .transparent(true)
            .shadow(false)
            .resizable(false)
            .always_on_top(true)
            .skip_taskbar(true);

    if let Some((x, y)) = card_logical_position(app, CARD_HEIGHT) {
        builder = builder.position(x, y);
    }

    if let Ok(window) = with_webview_profile(builder).build() {
        let _ = window.set_zoom(scale);
        let _ = window.set_focus();
    }
}

// Запоминает место карточки (None — сбросить к углу по умолчанию) и сообщает об этом окнам.
pub(crate) fn set_card_position(app: &AppHandle, position: Option<CardPosition>) -> Result<(), String> {
    let state = app.state::<AppState>();
    let updated = {
        let mut settings = state.settings.lock().unwrap();
        settings.card_position = position;
        settings.clone()
    };
    save_settings(&updated)?;
    // Главное окно держит свою копию настроек и должно её обновить.
    let _ = app.emit("settings-changed", ());

    // При сбросе открытые карточки сразу переезжают в угол по умолчанию.
    if position.is_none() {
        for label in ["card", "card-position"] {
            if let Some(window) = app.get_webview_window(label) {
                // Высота открытого окна в логических пикселях при масштабе 100%.
                let height = window
                    .inner_size()
                    .ok()
                    .zip(window.scale_factor().ok())
                    .map(|(size, factor)| size.height as f64 / factor / card_scale(app))
                    .unwrap_or(CARD_HEIGHT);
                if let Some((x, y)) = default_card_position(app, height) {
                    let _ = window.set_position(tauri::LogicalPosition::new(x, y));
                }
            }
        }
    }
    Ok(())
}

#[tauri::command]
pub(crate) async fn start_card_positioning(app: AppHandle) {
    show_position_card(&app);
}

#[tauri::command]
pub(crate) fn save_card_position(app: AppHandle, x: i32, y: i32) -> Result<(), String> {
    set_card_position(&app, Some(CardPosition { x, y }))
}

#[tauri::command]
pub(crate) fn reset_card_position(app: AppHandle) -> Result<(), String> {
    set_card_position(&app, None)
}

// Открывает главное окно на переданном слове (слово приходит уже закодированным для адреса).
pub(crate) fn open_main_window(app: &AppHandle, word: &str) {
    let query = format!("word={word}");
    open_main_with(app, &query, "show-word", &query);
}

// Открывает главное окно на странице («sentences» — страница «Предложения»).
pub(crate) fn open_main_page(app: &AppHandle, page: &str) {
    open_main_with(app, &format!("page={page}"), "show-page", page);
}

// Если главное окно уже открыто, ему отправляется событие; иначе оно создаётся с параметром в адресе.
pub(crate) fn open_main_with(app: &AppHandle, query: &str, event: &str, payload: &str) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.emit(event, payload);
        let _ = window.unminimize();
        let _ = window.set_focus();
        return;
    }

    let url = format!("index.html?{query}");
    // Тема окна задаётся ещё при создании, чтобы системные части окна (тень, меню окна по Alt+Space)
    // сразу были в цвет программы. None — как в системе.
    let theme = match app.state::<AppState>().settings.lock().unwrap().theme.as_str() {
        "light" => Some(tauri::Theme::Light),
        "dark" => Some(tauri::Theme::Dark),
        _ => None,
    };
    // Системной рамки нет: заголовок и кнопки «свернуть / развернуть / закрыть» рисует сама
    // программа в верхней полосе (MainView.vue). Растягивать окно за края по-прежнему можно.
    let builder = WebviewWindowBuilder::new(app, "main", WebviewUrl::App(url.into()))
        .title("LingoTab")
        .theme(theme)
        .decorations(false)
        .inner_size(1040.0, 720.0)
        .min_inner_size(720.0, 520.0);
    if let Ok(window) = with_webview_profile(builder).build() {
        let window_scale = app.state::<AppState>().settings.lock().unwrap().window_scale;
        let _ = window.set_zoom(scale_factor(window_scale));
        // Карточка не забирает фокус, поэтому Windows не считает программу активной
        // и открывает новое окно позади остальных. Выводим его вперёд явно.
        let _ = window.set_focus();
    }
}

#[tauri::command]
pub(crate) async fn open_main(app: AppHandle, word: String, spoiler: Option<String>) {
    // Карточка сообщает, что у неё сейчас спрятано под спойлером: страница слова повторит это.
    // Принимаются только два известных значения, всё остальное значит «ничего не прятать».
    let query = match spoiler.as_deref() {
        Some(mode @ ("word" | "translation")) => format!("word={word}&spoiler={mode}"),
        _ => format!("word={word}"),
    };
    open_main_with(&app, &query, "show-word", &query);
}

#[tauri::command]
pub(crate) async fn open_sentences(app: AppHandle) {
    open_main_page(&app, "sentences");
}

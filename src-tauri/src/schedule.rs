// Расписание карточек: таймер показа, выбор вида следующей карточки (слово, повторение,
// предложение) и первая карточка после окна первого запуска. Само окно карточки — в app_windows.rs.
use super::*;

// Какой будет следующая карточка: "sentence" (предложение), "repetition" (повторение
// выученного) или "word" (обычное слово). Каждая карточка увеличивает оба счётчика; счётчик
// повторения тот же, что в расширении (useRepetition.ts).
// Если в одну карточку пора и предложение, и повторение, показывается предложение,
// а счётчик повторения не сбрасывается: повторение придёт следующей карточкой.
pub(crate) fn next_card_kind_for(app: &AppHandle) -> &'static str {
    let state = app.state::<AppState>();
    let (sentence_every, repetition_frequency) = {
        let settings = state.settings.lock().unwrap();
        (settings.sentence_every, settings.repetition_frequency)
    };

    let sentence_due = sentence_every > 0 && {
        let mut counter = state.sentence_counter.lock().unwrap();
        *counter += 1;
        let due = *counter >= sentence_every;
        if due {
            *counter = 0;
        }
        due
    };

    let repetition_due = repetition_frequency > 0 && {
        let mut counter = state.repetition_counter.lock().unwrap();
        *counter += 1;
        let due = *counter >= repetition_frequency;
        if due && !sentence_due {
            *counter = 0;
        }
        due
    };

    if sentence_due {
        "sentence"
    } else if repetition_due {
        "repetition"
    } else {
        "word"
    }
}

#[tauri::command]
pub(crate) fn next_card_kind(app: AppHandle) -> &'static str {
    next_card_kind_for(&app)
}

// Карточка каждый раз создаётся заново и полностью закрывается после показа:
// пока её нет на экране, встроенный браузер не занимает память.
pub(crate) fn show_card(app: &AppHandle) {
    if app.get_webview_window("card").is_some() {
        return;
    }
    // Вид карточки решается здесь, а не в окне: от него зависит высота окна, и создавать
    // окно сразу нужного размера лучше, чем менять его на глазах у пользователя.
    let kind = next_card_kind_for(app);
    build_card(app, kind);
}

// «Понятно» в окне первого запуска: через секунду (окно успевает закрыться) показывается
// первая карточка, чтобы было видно, о чём шла речь, и отсчёт интервала начинается заново
// с этого момента. Это обычная карточка, а не проверка: счётчики идут как всегда.
#[tauri::command]
pub(crate) fn show_first_card(app: AppHandle) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(1));
        show_card(&app);
        let _ = app.state::<AppState>().settings_changed.send(());
    });
}

// Таймер карточек: живёт в своём потоке всё время работы программы. Сигнал из
// settings_changed (поменяли частоту показа или показали первую карточку) начинает отсчёт заново.
pub(crate) fn start_card_timer(handle: AppHandle, settings_changed_rx: mpsc::Receiver<()>) {
    // Первая карточка всегда приходит через обычный интервал, а не сразу: при автозапуске
    // не мешает, пока система загружается, а при ручном запуске на экране уже окно со словом
    // (решение 30.11.2026; раньше при ручном запуске карточка появлялась сразу).
    let mut skip_next = true;
    std::thread::spawn(move || loop {
        // Пропущенная карточка не догоняется: следующая придёт по расписанию.
        // На паузе карточки по расписанию не показываются (вручную из трея — показываются).
        let paused = handle.state::<AppState>().paused.load(Ordering::Relaxed);
        if !skip_next && !paused && !user_is_busy() {
            show_card(&handle);
        }
        skip_next = false;
        // Ждём интервал из настроек. Если частоту поменяли, ждём заново с новым значением.
        loop {
            let minutes = handle
                .state::<AppState>()
                .settings
                .lock()
                .unwrap()
                .card_interval_minutes
                .max(1);
            if settings_changed_rx
                .recv_timeout(Duration::from_secs(minutes * 60))
                .is_err()
            {
                break;
            }
        }
    });
}

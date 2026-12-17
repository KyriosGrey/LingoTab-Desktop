// «Не мешать»: перед карточкой по расписанию ядро спрашивает Windows, можно ли сейчас
// показывать уведомления. Сюда же относится фокусировка Windows 11.

// Спрашивает у Windows, можно ли сейчас показывать уведомления. «Нельзя» — это
// полноэкранная игра или видео, режим презентации, заблокированный экран, фокусировка Windows 11.
#[cfg(windows)]
pub(crate) fn user_is_busy() -> bool {
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn SHQueryUserNotificationState(state: *mut i32) -> i32;
    }
    const QUNS_ACCEPTS_NOTIFICATIONS: i32 = 5;

    let mut state = 0;
    let succeeded = unsafe { SHQueryUserNotificationState(&mut state) } == 0;
    (succeeded && state != QUNS_ACCEPTS_NOTIFICATIONS) || focus_session_active()
}

// Включена ли фокусировка Windows 11 («Часы» → «Фокусировка»). Старый вопрос выше её не видит.
// На Windows, где такой функции нет, ответ — «нет».
#[cfg(windows)]
pub(crate) fn focus_session_active() -> bool {
    use windows::UI::Shell::FocusSessionManager;
    FocusSessionManager::IsSupported().unwrap_or(false)
        && FocusSessionManager::GetDefault().and_then(|manager| manager.IsFocusActive()).unwrap_or(false)
}

#[cfg(not(windows))]
pub(crate) fn user_is_busy() -> bool {
    false
}

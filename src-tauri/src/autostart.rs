// Автозапуск вместе с Windows. Ровно одна запись «LingoTab» в разделе реестра Run текущего
// пользователя (без служб, планировщика и ярлыков, права администратора не нужны).
// Источник правды — сам реестр, а не settings.json: так переключатель видит и отключение
// на вкладке «Автозагрузка» Диспетчера задач (Windows хранит его в StartupApproved\Run).
#[cfg(windows)]
mod platform {
    use std::os::windows::ffi::OsStrExt;

    const HKEY_CURRENT_USER: isize = -2147483647; // 0x80000001
    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
    const NAME: &str = "LingoTab";
    const REG_SZ: u32 = 1;
    const RRF_RT_REG_SZ: u32 = 0x2;
    const RRF_RT_REG_BINARY: u32 = 0x8;

    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn RegGetValueW(key: isize, sub: *const u16, value: *const u16, flags: u32, kind: *mut u32, data: *mut u8, len: *mut u32) -> i32;
        fn RegSetKeyValueW(key: isize, sub: *const u16, value: *const u16, kind: u32, data: *const u8, len: u32) -> i32;
        fn RegDeleteKeyValueW(key: isize, sub: *const u16, value: *const u16) -> i32;
    }

    fn wide(text: &str) -> Vec<u16> {
        std::ffi::OsStr::new(text).encode_wide().chain(Some(0)).collect()
    }

    fn read(sub: &str, flags: u32) -> Option<Vec<u8>> {
        let (sub, name) = (wide(sub), wide(NAME));
        let mut len = 0u32;
        let status = unsafe {
            RegGetValueW(HKEY_CURRENT_USER, sub.as_ptr(), name.as_ptr(), flags, std::ptr::null_mut(), std::ptr::null_mut(), &mut len)
        };
        if status != 0 {
            return None;
        }
        let mut data = vec![0u8; len as usize];
        let status = unsafe {
            RegGetValueW(HKEY_CURRENT_USER, sub.as_ptr(), name.as_ptr(), flags, std::ptr::null_mut(), data.as_mut_ptr(), &mut len)
        };
        (status == 0).then(|| {
            data.truncate(len as usize);
            data
        })
    }

    fn delete(sub: &str) {
        let (sub, name) = (wide(sub), wide(NAME));
        unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, sub.as_ptr(), name.as_ptr()) };
    }

    // Команда запуска: путь к программе в кавычках и пометка, что запустила её Windows.
    fn command() -> Result<String, String> {
        let exe = std::env::current_exe().map_err(|error| error.to_string())?;
        Ok(format!("\"{}\" --autostart", exe.display()))
    }

    fn write_command() -> Result<(), String> {
        let value = wide(&command()?);
        let (sub, name) = (wide(RUN), wide(NAME));
        let status = unsafe {
            RegSetKeyValueW(HKEY_CURRENT_USER, sub.as_ptr(), name.as_ptr(), REG_SZ, value.as_ptr() as *const u8, (value.len() * 2) as u32)
        };
        if status == 0 { Ok(()) } else { Err(format!("registry error {status}")) }
    }

    // Отключено ли в Диспетчере задач: первый байт записи нечётный (обычно 03 — выкл., 02 — вкл.).
    fn disabled_in_task_manager() -> bool {
        read(APPROVED, RRF_RT_REG_BINARY).is_some_and(|data| data.first().is_some_and(|byte| byte & 1 == 1))
    }

    pub fn is_enabled() -> bool {
        read(RUN, RRF_RT_REG_SZ).is_some() && !disabled_in_task_manager()
    }

    pub fn set(enabled: bool) -> Result<(), String> {
        // Запрет из Диспетчера задач снимается в обоих случаях: при включении он бы мешал,
        // при выключении записи о программе в реестре не должно остаться вовсе.
        delete(APPROVED);
        if enabled { write_command() } else {
            delete(RUN);
            Ok(())
        }
    }

    // Программа переносная: если папку переложили, запись обновляется на новый путь.
    // Ничего не создаёт, если автозапуск выключен.
    pub fn refresh_path() {
        let Some(data) = read(RUN, RRF_RT_REG_SZ) else { return };
        let stored: Vec<u16> = data.chunks_exact(2).map(|pair| u16::from_le_bytes([pair[0], pair[1]])).take_while(|&c| c != 0).collect();
        if command().is_ok_and(|current| String::from_utf16_lossy(&stored) != current) {
            let _ = write_command();
        }
    }
}

#[cfg(not(windows))]
mod platform {
    pub fn is_enabled() -> bool {
        false
    }
    pub fn set(_enabled: bool) -> Result<(), String> {
        Err("autostart is only supported on Windows".into())
    }
    pub fn refresh_path() {}
}

#[tauri::command]
pub(crate) fn get_autostart() -> bool {
    platform::is_enabled()
}

#[tauri::command]
pub(crate) fn set_autostart(enabled: bool) -> Result<(), String> {
    platform::set(enabled)
}

pub(crate) use platform::refresh_path;

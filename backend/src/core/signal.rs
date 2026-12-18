#[cfg(unix)]
pub fn send_reload_signal(pid: u32) -> Result<(), String> {
    let rc = unsafe { libc::kill(pid as libc::pid_t, libc::SIGHUP) };
    if rc == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error().to_string())
    }
}

#[cfg(unix)]
pub fn send_graceful_stop(pid: u32) -> Result<(), String> {
    let rc = unsafe { libc::kill(pid as libc::pid_t, libc::SIGTERM) };
    if rc == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error().to_string())
    }
}

#[cfg(not(unix))]
pub fn send_reload_signal(_pid: u32) -> Result<(), String> {
    Err("SIGHUP is not supported on this platform".to_string())
}

#[cfg(not(unix))]
pub fn send_graceful_stop(_pid: u32) -> Result<(), String> {
    Err("SIGTERM is not supported on this platform".to_string())
}

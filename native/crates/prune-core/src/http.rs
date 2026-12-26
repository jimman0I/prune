//! The one way Prune speaks to another machine: a GET over HTTPS through
//! Windows' own WinHTTP, with the proxy and the certificates Windows is set up
//! with. Only the update check, an update's download and the Organizer's model call
//! it, and only once the person asked for it.
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub status: u16,
    pub body: Vec<u8>,
}

/// The host and the rest of an `https://` address, with nothing odd in it.
fn split(url: &str) -> Option<(&str, &str)> {
    let rest = url.strip_prefix("https://")?;
    let (host, path) = rest.split_at(rest.find('/')?);
    let plain = !host.is_empty() && host.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-');
    plain.then_some((host, path))
}

/// Reads the whole answer into memory; more than `most` bytes is refused.
pub fn get(url: &str, agent: &str, accept: &str, timeout: Duration, most: usize) -> Result<Answer, String> {
    let mut body = Vec::new();
    let status = stream(url, agent, accept, timeout, most as u64, &mut |part, _| {
        body.extend_from_slice(part);
        Ok(())
    })?;
    Ok(Answer { status, body })
}

/// What takes the parts of an answer: some bytes, and the whole length when the
/// server gives one.
pub type Part<'a> = dyn FnMut(&[u8], Option<u64>) -> Result<(), String> + 'a;

/// Hands each part of the answer to `part` as it arrives, with the whole length
/// when the server gives one, and returns the status. More than `most` bytes, an
/// answer that ends early, or an error from `part` stops it. `timeout` is for
/// each step, not for all of it.
#[cfg(windows)]
pub fn stream(
    url: &str,
    agent: &str,
    accept: &str,
    timeout: Duration,
    most: u64,
    part: &mut Part,
) -> Result<u16, String> {
    use std::ffi::c_void;

    use windows::Win32::Networking::WinHttp::{
        WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE, WINHTTP_QUERY_CONTENT_LENGTH,
        WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_FLAG_NUMBER64, WINHTTP_QUERY_STATUS_CODE, WinHttpCloseHandle,
        WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse,
        WinHttpSendRequest, WinHttpSetTimeouts,
    };
    use windows::core::{HSTRING, PCWSTR, w};

    struct Handle(*mut c_void);
    impl Handle {
        fn new(raw: *mut c_void) -> Result<Handle, String> {
            if raw.is_null() { Err(windows::core::Error::from_thread().message()) } else { Ok(Handle(raw)) }
        }
    }
    impl Drop for Handle {
        fn drop(&mut self) {
            // SAFETY: made by WinHTTP, never null, closed once.
            unsafe {
                let _ = WinHttpCloseHandle(self.0);
            }
        }
    }

    let (host, path) = split(url).ok_or("not an https address")?;
    let wait = i32::try_from(timeout.as_millis()).unwrap_or(i32::MAX);
    let said = |e: windows::core::Error| e.message();
    // SAFETY: every string outlives the call it is passed to, every handle is
    // closed after the ones opened from it, and each buffer's length is its own.
    unsafe {
        let session = Handle::new(WinHttpOpen(
            &HSTRING::from(agent),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        ))?;
        WinHttpSetTimeouts(session.0, wait, wait, wait, wait).map_err(said)?;
        let server = Handle::new(WinHttpConnect(session.0, &HSTRING::from(host), 443, 0))?;
        let request = Handle::new(WinHttpOpenRequest(
            server.0,
            w!("GET"),
            &HSTRING::from(path),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        let headers: Vec<u16> = format!("Accept: {accept}\r\n").encode_utf16().collect();
        WinHttpSendRequest(request.0, Some(&headers), None, 0, 0, 0).map_err(said)?;
        WinHttpReceiveResponse(request.0, std::ptr::null_mut()).map_err(said)?;
        let (mut status, mut size) = (0u32, 4u32);
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some((&raw mut status).cast()),
            &mut size,
            std::ptr::null_mut(),
        )
        .map_err(said)?;
        let status = u16::try_from(status).unwrap_or(0);
        let (mut whole, mut size) = (0u64, 8u32);
        let whole = WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_CONTENT_LENGTH | WINHTTP_QUERY_FLAG_NUMBER64,
            PCWSTR::null(),
            Some((&raw mut whole).cast()),
            &mut size,
            std::ptr::null_mut(),
        )
        .is_ok()
        .then_some(whole);
        let mut got = 0u64;
        let mut buffer = vec![0u8; 64 * 1024];
        loop {
            let mut read = 0u32;
            WinHttpReadData(request.0, buffer.as_mut_ptr().cast(), buffer.len() as u32, &mut read).map_err(said)?;
            if read == 0 {
                return if whole.is_some_and(|w| got < w) { Err("the answer ended early".into()) } else { Ok(status) };
            }
            got += u64::from(read);
            if got > most {
                return Err("the answer is too long".into());
            }
            part(&buffer[..read as usize], whole)?;
        }
    }
}

#[cfg(not(windows))]
pub fn stream(url: &str, _: &str, _: &str, _: Duration, _: u64, _: &mut Part) -> Result<u16, String> {
    split(url).ok_or("not an https address")?;
    Err("Windows only".into())
}

#[cfg(test)]
mod tests {
    use super::split;

    #[test]
    fn only_a_plain_https_address_is_asked() {
        assert_eq!(split("https://api.github.com/repos/a/b"), Some(("api.github.com", "/repos/a/b")));
        for bad in ["http://api.github.com/x", "https://a@b.com/x", "https://a.com:81/x", "https:///x", "https://a.com"]
        {
            assert_eq!(split(bad), None, "{bad}");
        }
    }
}

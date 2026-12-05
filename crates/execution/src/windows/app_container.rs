use std::{io, ptr::null_mut};
use windows_sys::Win32::Security::{FreeSid, PSID, SECURITY_CAPABILITIES, Isolation::DeriveAppContainerSidFromAppContainerName};

/// Owns a derived SID, not an active sandbox or a configured profile.
pub struct AppContainerSid(PSID);
impl AppContainerSid {
    /// Borrowed capabilities: no explicit network or other capability grants.
    /// The SID owner must outlive any use of this structure.
    pub fn security_capabilities(&self) -> SECURITY_CAPABILITIES {
        SECURITY_CAPABILITIES { AppContainerSid: self.0, Capabilities: null_mut(), CapabilityCount: 0, Reserved: 0 }
    }
    pub fn derive(name: &str) -> io::Result<Self> {
        if name.is_empty() || name.contains('\0') {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "invalid container name"));
        }
        let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
        let mut sid: PSID = null_mut();
        let hr = unsafe { DeriveAppContainerSidFromAppContainerName(wide.as_ptr(), &mut sid) };
        if hr < 0 || sid.is_null() {
            if !sid.is_null() { unsafe { FreeSid(sid); } }
            return Err(io::Error::other(format!("AppContainer SID derivation failed: {hr:#x}")));
        }
        Ok(Self(sid))
    }
}
impl Drop for AppContainerSid {
    fn drop(&mut self) { unsafe { FreeSid(self.0); } }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn rejects_empty_name() { assert!(AppContainerSid::derive("").is_err()); }
    #[test] fn derives_identity() { assert!(AppContainerSid::derive("Education.Sandbox.Test").is_ok()); }
}

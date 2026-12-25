//! Windows' guard against folder links made without administrator rights
//! (RedirectionGuard). The elevated copy turns it on before it acts, so it can
//! never be led through a junction an ordinary program planted: what is behind
//! one fails with an error instead of being followed. It stays on until the
//! process ends.
use windows::Win32::System::SystemServices::PROCESS_MITIGATION_REDIRECTION_TRUST_POLICY as Policy;
use windows::Win32::System::Threading::{
    GetCurrentProcess, GetProcessMitigationPolicy, ProcessRedirectionTrustPolicy, SetProcessMitigationPolicy,
};

/// `EnforceRedirectionTrust`, the first bit of the policy's flags.
const ENFORCE: u32 = 1;

/// `false` where Windows has no such guard (before Windows 10 21H2): the work
/// is still done, behind the checks each action makes for itself.
pub fn enable() -> bool {
    let mut policy = Policy::default();
    policy.Anonymous.Flags = ENFORCE;
    unsafe {
        SetProcessMitigationPolicy(ProcessRedirectionTrustPolicy, (&raw const policy).cast(), size_of::<Policy>())
    }
    .is_ok()
}

pub fn enabled() -> bool {
    let mut policy = Policy::default();
    unsafe {
        GetProcessMitigationPolicy(
            GetCurrentProcess(),
            ProcessRedirectionTrustPolicy,
            (&raw mut policy).cast(),
            size_of::<Policy>(),
        )
        .is_ok()
            && policy.Anonymous.Flags & ENFORCE != 0
    }
}

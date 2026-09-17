use crate::callback::Callback;
use crate::OverclockProfile;
use std::sync::Mutex;

pub type OverclockProfileChangedCallback = extern "C" fn(OverclockProfile);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplyResult {
    Unchanged,
    Applied,
    Rejected,
    RemoteUnavailable,
}

static CHANGED_CALLBACK: Mutex<Callback<OverclockProfileChangedCallback>> =
    Mutex::new(Callback::new(None));
static APPLY_LOCK: Mutex<()> = Mutex::new(());
/// Last profile known to be applied. `None` when unknown / no override active.
static CURRENT_PROFILE: Mutex<Option<OverclockProfile>> = Mutex::new(None);

fn with_changed_callback<R>(
    f: impl FnOnce(&mut Callback<OverclockProfileChangedCallback>) -> R,
) -> R {
    let mut callback = CHANGED_CALLBACK
        .lock()
        .unwrap_or_else(|err| err.into_inner());
    f(&mut callback)
}

fn cache_profile(profile: Option<OverclockProfile>) {
    *CURRENT_PROFILE
        .lock()
        .unwrap_or_else(|err| err.into_inner()) = profile;
}

/// Compares by resulting clocks, so e.g. `Custom(Rest.config())` matches `Rest`.
fn cached_profile_matches(profile: OverclockProfile) -> bool {
    cached_overclock_profile().is_some_and(|cached| cached.config() == profile.config())
}

fn invoke_changed_callback(profile: OverclockProfile) {
    with_changed_callback(|callback| {
        let _ = callback.invoke((profile,));
    });
}

/// Registers a callback that runs after `apply_profile` changes profile.
pub fn set_overclock_profile_changed_callback(
    callback: OverclockProfileChangedCallback,
) -> Option<OverclockProfileChangedCallback> {
    with_changed_callback(|slot| slot.set(callback))
}

/// Clears the overclock-profile changed callback.
pub fn clear_overclock_profile_changed_callback() -> Option<OverclockProfileChangedCallback> {
    with_changed_callback(|slot| slot.clear())
}

/// Returns the last overclock profile cached by this crate.
pub fn cached_overclock_profile() -> Option<OverclockProfile> {
    *CURRENT_PROFILE
        .lock()
        .unwrap_or_else(|err| err.into_inner())
}

/// Clears the cached overclock-profile value.
pub fn invalidate_cache() {
    cache_profile(None);
}

/// Refreshes the local cache from the clocks currently active at the remote
/// overclock daemon, mapped onto a named preset or `Custom`.
///
/// Returns `None` (and clears the cache) if no override is active.
pub fn sync_from_remote() -> Option<OverclockProfile> {
    if remote_overclocker_enabled() != Some(true) {
        invalidate_cache();
        return None;
    }

    let result = crate::current_overclock_profile();
    cache_profile(result);
    result
}

/// Returns whether the remote ssbusync runtime currently advertises
/// overclocker support.
///
/// This is `Some(false)` when ssbusync is present but disabled overclock
/// control after probing the service, and `None` when ssbusync itself is not
/// available.
pub fn remote_overclocker_enabled() -> Option<bool> {
    crate::env_flags().map(|flags| flags.contains(crate::EnvironmentFlags::OVERCLOCKER))
}

/// Applies the requested overclock profile by sending its clock triple to the
/// remote runtime. The remote no longer deduplicates requests, so this crate's
/// cache is what prevents redundant bridge calls.
pub fn apply_profile(profile: OverclockProfile) -> ApplyResult {
    if remote_overclocker_enabled() != Some(true) {
        invalidate_cache();
        return ApplyResult::RemoteUnavailable;
    }

    if cached_profile_matches(profile) {
        return ApplyResult::Unchanged;
    }

    let _guard = APPLY_LOCK.lock().unwrap_or_else(|err| err.into_inner());
    if cached_profile_matches(profile) {
        return ApplyResult::Unchanged;
    }

    // Re-sync from the daemon in case another client changed the clocks.
    sync_from_remote();
    if cached_profile_matches(profile) {
        return ApplyResult::Unchanged;
    }

    match crate::set_overclock_config(profile.config()) {
        Some(true) => {
            cache_profile(Some(profile));
            invoke_changed_callback(profile);
            ApplyResult::Applied
        }
        Some(false) => ApplyResult::Rejected,
        None => ApplyResult::RemoteUnavailable,
    }
}

/// Clears the active remote overclock profile.
pub fn clear_profile() -> ApplyResult {
    if remote_overclocker_enabled() != Some(true) {
        invalidate_cache();
        return ApplyResult::RemoteUnavailable;
    }

    let _guard = APPLY_LOCK.lock().unwrap_or_else(|err| err.into_inner());

    if crate::current_overclock_config().is_none() {
        invalidate_cache();
        return ApplyResult::Unchanged;
    }

    match crate::clear_overclock_profile() {
        Some(true) => {
            invalidate_cache();
            ApplyResult::Applied
        }
        Some(false) => ApplyResult::Rejected,
        None => ApplyResult::RemoteUnavailable,
    }
}

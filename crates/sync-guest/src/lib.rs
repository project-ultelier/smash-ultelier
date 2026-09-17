use core::sync::atomic::{AtomicUsize, Ordering};
use skyline::nn::ro;

pub mod callback;
pub mod events;
pub mod profile;
pub mod runtime;

pub const SSBUSYNC_API_VERSION: u32 = 3;

pub const SSBUSYNC_INITIALIZED_SYMBOL: &[u8] = b"ssbusync_initialized\0";
pub const SSBUSYNC_API_VERSION_SYMBOL: &[u8] = b"ssbusync_api_version\0";
pub const SSBUSYNC_ENV_GET_FLAGS_SYMBOL: &[u8] = b"ssbusync_env_get_flags\0";
pub const SSBUSYNC_ENV_REPLACE_FLAGS_SYMBOL: &[u8] = b"ssbusync_env_replace_flags\0";
pub const SSBUSYNC_ENV_SET_FLAG_SYMBOL: &[u8] = b"ssbusync_env_set_flag\0";
pub const SSBUSYNC_SET_VANILLA_RUNTIME_SYMBOL: &[u8] = b"ssbusync_set_vanilla_runtime\0";
pub const SSBUSYNC_IS_VANILLA_RUNTIME_SYMBOL: &[u8] = b"ssbusync_is_vanilla_runtime\0";
pub const SSBUSYNC_SET_FPS_BOOST_ENABLED_SYMBOL: &[u8] = b"ssbusync_set_fps_boost_enabled\0";
pub const SSBUSYNC_GET_FPS_BOOST_ENABLED_SYMBOL: &[u8] = b"ssbusync_get_fps_boost_enabled\0";
pub const SSBUSYNC_SET_VSYNC_ENABLED_SYMBOL: &[u8] = b"ssbusync_set_vsync_enabled\0";
pub const SSBUSYNC_GET_VSYNC_ENABLED_SYMBOL: &[u8] = b"ssbusync_get_vsync_enabled\0";
pub const SSBUSYNC_SET_RENDER_OPTS_ENABLED_SYMBOL: &[u8] = b"ssbusync_set_render_opts_enabled\0";
pub const SSBUSYNC_GET_RENDER_OPTS_ENABLED_SYMBOL: &[u8] = b"ssbusync_get_render_opts_enabled\0";
pub const SSBUSYNC_SET_PACER_ENABLED_SYMBOL: &[u8] = b"ssbusync_set_pacer_enabled\0";
pub const SSBUSYNC_GET_PACER_ENABLED_SYMBOL: &[u8] = b"ssbusync_get_pacer_enabled\0";
pub const SSBUSYNC_SET_TRIPLE_BUFFER_ENABLED_SYMBOL: &[u8] =
    b"ssbusync_set_triple_buffer_enabled\0";
pub const SSBUSYNC_GET_TRIPLE_BUFFER_ENABLED_SYMBOL: &[u8] =
    b"ssbusync_get_triple_buffer_enabled\0";
pub const SSBUSYNC_SET_BUFFER_MODE_SYMBOL: &[u8] = b"ssbusync_set_buffer_mode\0";
pub const SSBUSYNC_GET_BUFFER_MODE_SYMBOL: &[u8] = b"ssbusync_get_buffer_mode\0";
pub const SSBUSYNC_SET_INDEX_MODE_SYMBOL: &[u8] = b"ssbusync_set_index_mode\0";
pub const SSBUSYNC_GET_INDEX_MODE_SYMBOL: &[u8] = b"ssbusync_get_index_mode\0";
pub const SSBUSYNC_INSTALL_SYMBOL: &[u8] = b"ssbusync_install\0";
pub const SSBUSYNC_SET_DYNAMIC_RESOLUTION_LEVEL_SYMBOL: &[u8] =
    b"ssbusync_set_dynamic_resolution_level\0";
pub const SSBUSYNC_GET_DYNAMIC_RESOLUTION_LEVEL_SYMBOL: &[u8] =
    b"ssbusync_get_dynamic_resolution_level\0";
pub const SSBUSYNC_GET_DYNAMIC_RESOLUTION_ENABLED_SYMBOL: &[u8] =
    b"ssbusync_get_dynamic_resolution_enabled\0";
pub const SSBUSYNC_SET_DEFAULT_RESOLUTION_LEVEL_SYMBOL: &[u8] =
    b"ssbusync_set_default_resolution_level\0";
pub const SSBUSYNC_GET_DEFAULT_RESOLUTION_LEVEL_SYMBOL: &[u8] =
    b"ssbusync_get_default_resolution_level\0";
pub const SSBUSYNC_GET_DEFAULT_GAME_RESOLUTION_SYMBOL: &[u8] =
    b"ssbusync_get_default_game_resolution\0";
pub const SSBUSYNC_GET_CURRENT_GAME_RESOLUTION_SYMBOL: &[u8] =
    b"ssbusync_get_current_game_resolution\0";
pub const SSBUSYNC_GET_APPARENT_GAME_RESOLUTION_SYMBOL: &[u8] =
    b"ssbusync_get_apparent_game_resolution\0";
pub const SSBUSYNC_PUSH_DYNAMIC_RES_REPORT_SYMBOL: &[u8] = b"ssbusync_push_dynamic_res_report\0";
pub const SSBUSYNC_POP_DYNAMIC_RES_REPORT_SYMBOL: &[u8] = b"ssbusync_pop_dynamic_res_report\0";
pub const SSBUSYNC_CLEAR_ALL_DYNAMIC_RES_REPORT_SYMBOL: &[u8] =
    b"ssbusync_clear_all_dynamic_res_report\0";
pub const SSBUSYNC_SET_OVERCLOCK_CONFIG_SYMBOL: &[u8] = b"ssbusync_set_overclock_config\0";
pub const SSBUSYNC_GET_CURRENT_OVERCLOCK_CONFIG_SYMBOL: &[u8] =
    b"ssbusync_get_current_overclock_config\0";
pub const SSBUSYNC_GET_OVERCLOCK_STATUS_SYMBOL: &[u8] = b"ssbusync_get_overclock_status\0";
pub const SSBUSYNC_CLEAR_OVERCLOCK_PROFILE_SYMBOL: &[u8] = b"ssbusync_clear_overclock_profile\0";
pub const SSBUSYNC_SET_FPS_BOOST_CHANGED_CALLBACK_SYMBOL: &[u8] =
    b"ssbusync_set_fps_boost_changed_callback\0";
pub const SSBUSYNC_SET_VSYNC_CHANGED_CALLBACK_SYMBOL: &[u8] =
    b"ssbusync_set_vsync_changed_callback\0";
pub const SSBUSYNC_SET_RENDER_OPTS_CHANGED_CALLBACK_SYMBOL: &[u8] =
    b"ssbusync_set_render_opts_changed_callback\0";
pub const SSBUSYNC_SET_BUFFER_MODE_CHANGED_CALLBACK_SYMBOL: &[u8] =
    b"ssbusync_set_buffer_mode_changed_callback\0";
pub const SSBUSYNC_SET_INDEX_MODE_CHANGED_CALLBACK_SYMBOL: &[u8] =
    b"ssbusync_set_index_mode_changed_callback\0";
pub const SSBUSYNC_GET_INSTANT_FPS_SYMBOL: &[u8] = b"ssbusync_get_instant_fps\0";
pub const SSBUSYNC_GET_SMOOTH_FPS_SYMBOL: &[u8] = b"ssbusync_get_smooth_fps\0";
pub const SSBUSYNC_GET_INSTANT_FRAMETIME_MS_SYMBOL: &[u8] = b"ssbusync_get_instant_frametime_ms\0";
pub const SSBUSYNC_GET_SMOOTH_FRAMETIME_MS_SYMBOL: &[u8] = b"ssbusync_get_smooth_frametime_ms\0";
pub const SSBUSYNC_GET_FRAMETIME_HISTORY_CAPACITY_SYMBOL: &[u8] =
    b"ssbusync_get_frametime_history_capacity\0";
pub const SSBUSYNC_COPY_FRAMETIME_HISTORY_SYMBOL: &[u8] = b"ssbusync_copy_frametime_history\0";
pub const SSBUSYNC_IS_ONLINE_NEXTENDO_REDIRECT_ACTIVE_SYMBOL: &[u8] =
    b"ssbusync_is_online_nextendo_redirect_active\0";

static SSBUSYNC_INITIALIZED_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_API_VERSION_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_ENV_GET_FLAGS_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_ENV_REPLACE_FLAGS_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_ENV_SET_FLAG_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_SET_VANILLA_RUNTIME_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_IS_VANILLA_RUNTIME_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_SET_FPS_BOOST_ENABLED_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_GET_FPS_BOOST_ENABLED_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_SET_VSYNC_ENABLED_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_GET_VSYNC_ENABLED_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_SET_RENDER_OPTS_ENABLED_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_GET_RENDER_OPTS_ENABLED_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_SET_PACER_ENABLED_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_GET_PACER_ENABLED_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_SET_TRIPLE_BUFFER_ENABLED_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_GET_TRIPLE_BUFFER_ENABLED_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_SET_BUFFER_MODE_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_GET_BUFFER_MODE_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_SET_INDEX_MODE_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_GET_INDEX_MODE_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_INSTALL_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_SET_DYNAMIC_RESOLUTION_LEVEL_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_GET_DYNAMIC_RESOLUTION_LEVEL_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_GET_DYNAMIC_RESOLUTION_ENABLED_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_SET_DEFAULT_RESOLUTION_LEVEL_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_GET_DEFAULT_RESOLUTION_LEVEL_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_GET_DEFAULT_GAME_RESOLUTION_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_GET_CURRENT_GAME_RESOLUTION_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_GET_APPARENT_GAME_RESOLUTION_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_PUSH_DYNAMIC_RES_REPORT_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_POP_DYNAMIC_RES_REPORT_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_CLEAR_ALL_DYNAMIC_RES_REPORT_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_SET_OVERCLOCK_CONFIG_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_GET_CURRENT_OVERCLOCK_CONFIG_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_GET_OVERCLOCK_STATUS_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_CLEAR_OVERCLOCK_PROFILE_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_SET_FPS_BOOST_CHANGED_CALLBACK_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_SET_VSYNC_CHANGED_CALLBACK_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_SET_RENDER_OPTS_CHANGED_CALLBACK_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_SET_BUFFER_MODE_CHANGED_CALLBACK_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_SET_INDEX_MODE_CHANGED_CALLBACK_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_GET_INSTANT_FPS_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_GET_SMOOTH_FPS_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_GET_INSTANT_FRAMETIME_MS_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_GET_SMOOTH_FRAMETIME_MS_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_GET_FRAMETIME_HISTORY_CAPACITY_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_COPY_FRAMETIME_HISTORY_CACHE: AtomicUsize = AtomicUsize::new(0);
static SSBUSYNC_IS_ONLINE_NEXTENDO_REDIRECT_ACTIVE_CACHE: AtomicUsize = AtomicUsize::new(0);

/// Raw callback signature used by the remote ssbusync event registration API.
pub type StateCallback = extern "C" fn(u32);

#[repr(transparent)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EnvironmentFlags(u32);

impl EnvironmentFlags {
    pub const SWAPPING_BUFFER: u32 = 1 << 0;
    pub const SWAPPING_INDEX: u32 = 1 << 1;
    pub const TRIPLE_ENABLED: u32 = 1 << 2;
    pub const INDEX_MODE: u32 = 0b11 << 3;
    pub const VSYNC_ENABLED: u32 = 1 << 5;
    pub const RENDER_OPTS_ENABLED: u32 = 1 << 6;
    pub const PACER_ENABLED: u32 = 1 << 7;
    pub const PROFILING_ENABLED: u32 = 1 << 8;
    pub const SLOW_PACER_BIAS: u32 = 1 << 9;
    pub const OVERCLOCKER: u32 = 1 << 10;
    pub const FPS_BOOST_ENABLED: u32 = 1 << 11;

    #[inline]
    pub const fn new(bits: u32) -> Self {
        Self(bits)
    }

    /// Returns the raw flag bits.
    ///
    /// # Example
    /// ```rust
    /// use ultelier::sync_guest::EnvironmentFlags;
    ///
    /// let flags = EnvironmentFlags::new(EnvironmentFlags::TRIPLE_ENABLED);
    /// assert_eq!(flags.bits(), EnvironmentFlags::TRIPLE_ENABLED);
    /// ```
    #[inline]
    pub const fn bits(self) -> u32 {
        self.0
    }

    /// Tests whether any bits from `mask` are set.
    ///
    /// # Example
    /// ```rust
    /// use ultelier::sync_guest::EnvironmentFlags;
    ///
    /// let flags = EnvironmentFlags::new(EnvironmentFlags::TRIPLE_ENABLED);
    /// assert!(flags.contains(EnvironmentFlags::TRIPLE_ENABLED));
    /// assert!(flags.contains(EnvironmentFlags::VSYNC_ENABLED));
    /// ```
    #[inline]
    pub const fn contains(self, mask: u32) -> bool {
        (self.0 & mask) != 0
    }

    /// Returns a copy of the flags with `mask` enabled or disabled.
    ///
    /// # Example
    /// ```rust
    /// use ultelier::sync_guest::EnvironmentFlags;
    ///
    /// let flags = EnvironmentFlags::default()
    ///     .with(EnvironmentFlags::TRIPLE_ENABLED, true)
    ///     .with(EnvironmentFlags::VSYNC_ENABLED, true);
    ///
    /// assert!(flags.contains(EnvironmentFlags::TRIPLE_ENABLED));
    /// ```
    #[inline]
    pub const fn with(self, mask: u32, value: bool) -> Self {
        if value {
            Self(self.0 | mask)
        } else {
            Self(self.0 & !mask)
        }
    }

    #[inline]
    pub const fn extract_value(self, mask: u32) -> u32 {
        if mask == 0 {
            0
        } else {
            (self.bits() & mask) >> mask.trailing_zeros()
        }
    }

    #[inline]
    pub const fn with_value(self, mask: u32, value: u32) -> Self {
        if mask == 0 {
            self
        } else {
            let shift = mask.trailing_zeros();
            let field = (value << shift) & mask;
            Self::new((self.bits() & !mask) | field)
        }
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct SsbuSyncConfig {
    pub enable_vsync: bool,
    pub enable_render_opts: bool,
    pub enabled_pacer: bool,
    pub slow_pacer_bias: bool,
    pub enable_triple_buffer: bool,
    pub index_mode: IndexMode,
    pub profiling: bool,
    pub overclocker: bool,
}

impl SsbuSyncConfig {
    pub fn vanilla() -> Self {
        Self {
            enable_vsync: true,
            enable_render_opts: false,
            enabled_pacer: true,
            slow_pacer_bias: false,
            enable_triple_buffer: true,
            index_mode: IndexMode::TwoBehind,
            profiling: false,
            overclocker: false,
        }
    }
}

impl Default for SsbuSyncConfig {
    fn default() -> Self {
        Self {
            enable_vsync: false,
            enable_render_opts: true,
            enabled_pacer: true,
            slow_pacer_bias: false,
            enable_triple_buffer: true,
            index_mode: IndexMode::OneBehind,
            profiling: false,
            overclocker: true,
        }
    }
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Remote buffer-ring mode.
pub enum BufferMode {
    Double = 2,
    Triple = 3,
}

impl BufferMode {
    /// Converts the raw remote value into a typed `BufferMode`.
    ///
    /// # Example
    /// ```rust
    /// use ultelier::sync_guest::BufferMode;
    ///
    /// assert_eq!(BufferMode::from_u32(2), Some(BufferMode::Double));
    /// assert_eq!(BufferMode::from_u32(3), Some(BufferMode::Triple));
    /// assert_eq!(BufferMode::from_u32(0), None);
    /// ```
    pub fn from_u32(value: u32) -> Option<Self> {
        match value {
            2 => Some(Self::Double),
            3 => Some(Self::Triple),
            _ => None,
        }
    }
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Remote frame-index policy.
pub enum IndexMode {
    Immediate = 0,
    OneBehind = 1,
    TwoBehind = 2,
}

impl IndexMode {
    /// Return Frame Buffer Index from int
    ///
    /// # Example
    /// ```rust
    /// use ultelier::sync_guest::FrameIndexMode;
    ///
    /// assert_eq!(IndexMode::from_u32(1), Some(IndexMode::OneBehind));
    /// assert_eq!(IndexMode::from_u32(0), Some(IndexMode::Immediate));
    /// assert_eq!(IndexMode::from_u32(99), None);
    /// ```
    pub fn from_u32(value: u32) -> Option<Self> {
        match value {
            0 => Some(Self::Immediate),
            1 => Some(Self::OneBehind),
            2 => Some(Self::TwoBehind),
            _ => None,
        }
    }
}

/// Guest-side overclock profile. ssbusync itself only accepts raw clock triples
/// (see [`OverclockConfig`]); the named presets are a convenience mapping kept
/// here, and `Custom` carries an arbitrary clock triple.
///
/// `#[repr(u32)]` gives this data-carrying enum a defined layout (tag followed
/// by the payload) so it stays FFI-safe for the profile-changed callback.
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverclockProfile {
    PerformanceSingles = 1,
    PerformanceFfa = 2,
    Rest = 3,
    Custom(OverclockConfig) = 4,
}

/// Clock triple in MHz, matching ssbusync's `OverclockConfig` /
/// `SsbuSyncOverclockConfig`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverclockConfig {
    pub cpu_hz: u32,
    pub gpu_hz: u32,
    pub mem_hz: u32,
}

impl OverclockConfig {
    pub const fn new(cpu_hz: u32, gpu_hz: u32, mem_hz: u32) -> Self {
        Self {
            cpu_hz,
            gpu_hz,
            mem_hz,
        }
    }
}

impl Default for OverclockConfig {
    /// Matches ssbusync's `OverclockConfig::default()`.
    fn default() -> Self {
        Self::new(1224, 844, 1728)
    }
}

impl From<OverclockProfile> for OverclockConfig {
    fn from(profile: OverclockProfile) -> Self {
        profile.config()
    }
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ResolutionLevel {
    Res1920x1080 = 0,
    Res1600x900 = 1,
    Res1280x720 = 2,
    Res1024x576 = 3,
    Res854x480 = 4,
}

impl ResolutionLevel {
    pub fn from_u32(value: u32) -> Option<Self> {
        match value {
            0 => Some(Self::Res1920x1080),
            1 => Some(Self::Res1600x900),
            2 => Some(Self::Res1280x720),
            3 => Some(Self::Res1024x576),
            4 => Some(Self::Res854x480),
            _ => None,
        }
    }
    pub fn to_values(&self) -> (u32, u32) {
        match self {
            ResolutionLevel::Res1920x1080 => (1920, 1080),
            ResolutionLevel::Res1600x900 => (1600, 900),
            ResolutionLevel::Res1280x720 => (1280, 720),
            ResolutionLevel::Res1024x576 => (1024, 576),
            ResolutionLevel::Res854x480 => (854, 480),
        }
    }
    pub fn to_resolution(&self) -> Resolution {
        let (width, height) = self.to_values();
        Resolution { width, height }
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Resolution {
    pub width: u32,
    pub height: u32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OverclockStatus {
    pub api_version: u32,
    pub active: u8,
    pub oc_override_applied: u8,
    pub title_match: u8,
    pub hoc_running: u8,
    pub managed_title_id: u64,
    pub foreground_title_id: u64,
    pub last_result: u32,
    pub requested_cpu_hz: u32,
    pub requested_gpu_hz: u32,
    pub requested_mem_hz: u32,
}

impl OverclockProfile {
    /// Named presets, in tag order.
    pub const PRESETS: [OverclockProfile; 3] =
        [Self::PerformanceSingles, Self::PerformanceFfa, Self::Rest];

    /// Return a named preset from its tag. `Custom` cannot be produced this
    /// way since it carries a payload.
    ///
    /// `0` is treated as `PerformanceSingles`
    ///
    /// # Example
    /// ```rust
    /// use ultelier::sync_guest::OverclockProfile;
    ///
    /// assert_eq!(
    ///     OverclockProfile::from_u32(2),
    ///     Some(OverclockProfile::PerformanceFfa)
    /// );
    /// assert_eq!(OverclockProfile::from_u32(4), None);
    /// assert_eq!(OverclockProfile::from_u32(5), None);
    /// ```
    pub fn from_u32(value: u32) -> Option<Self> {
        match value {
            0 | 1 => Some(Self::PerformanceSingles),
            2 => Some(Self::PerformanceFfa),
            3 => Some(Self::Rest),
            _ => None,
        }
    }

    /// Returns the enum tag (`1..=4`).
    pub const fn tag(self) -> u32 {
        match self {
            Self::PerformanceSingles => 1,
            Self::PerformanceFfa => 2,
            Self::Rest => 3,
            Self::Custom(_) => 4,
        }
    }

    /// Returns the clock triple (MHz) this profile maps to.
    pub const fn config(self) -> OverclockConfig {
        match self {
            Self::PerformanceSingles => OverclockConfig::new(1683, 921, 1600),
            Self::PerformanceFfa => OverclockConfig::new(1785, 921, 1600),
            Self::Rest => OverclockConfig::new(816, 691, 1600),
            Self::Custom(config) => config,
        }
    }

    /// Returns the named preset whose clocks exactly match `config`, if any.
    pub fn preset_from_config(config: OverclockConfig) -> Option<Self> {
        Self::PRESETS
            .into_iter()
            .find(|profile| profile.config() == config)
    }

    /// Maps `config` onto a named preset when the clocks match exactly,
    /// otherwise wraps it as `Custom`.
    ///
    /// # Example
    /// ```rust
    /// use ultelier::sync_guest::{OverclockConfig, OverclockProfile};
    ///
    /// assert_eq!(
    ///     OverclockProfile::from_config(OverclockConfig::new(816, 691, 1600)),
    ///     OverclockProfile::Rest
    /// );
    /// let custom = OverclockConfig::new(1020, 768, 1600);
    /// assert_eq!(
    ///     OverclockProfile::from_config(custom),
    ///     OverclockProfile::Custom(custom)
    /// );
    /// ```
    pub fn from_config(config: OverclockConfig) -> Self {
        Self::preset_from_config(config).unwrap_or(Self::Custom(config))
    }
}

fn lookup_symbol_addr(symbol: &'static [u8], cache: &AtomicUsize) -> Option<usize> {
    match cache.load(Ordering::Acquire) {
        0 => {}
        cached => return Some(cached),
    }

    let mut addr = 0usize;
    unsafe {
        if ro::LookupSymbol(&mut addr, symbol.as_ptr()) == 0 && addr != 0 {
            cache.store(addr, Ordering::Release);
            Some(addr)
        } else {
            None
        }
    }
}

fn call_u32(symbol: &'static [u8], cache: &AtomicUsize) -> Option<u32> {
    let addr = lookup_symbol_addr(symbol, cache)?;
    let func: extern "C" fn() -> u32 = unsafe { core::mem::transmute(addr) };
    Some(func())
}

fn call_u64(symbol: &'static [u8], cache: &AtomicUsize) -> Option<u64> {
    let addr = lookup_symbol_addr(symbol, cache)?;
    let func: extern "C" fn() -> u64 = unsafe { core::mem::transmute(addr) };
    Some(func())
}

fn call_f64(symbol: &'static [u8], cache: &AtomicUsize) -> Option<f64> {
    let addr = lookup_symbol_addr(symbol, cache)?;
    let func: extern "C" fn() -> f64 = unsafe { core::mem::transmute(addr) };
    Some(func())
}

fn call_usize(symbol: &'static [u8], cache: &AtomicUsize) -> Option<usize> {
    let addr = lookup_symbol_addr(symbol, cache)?;
    let func: extern "C" fn() -> usize = unsafe { core::mem::transmute(addr) };
    Some(func())
}

fn call_u32_u32(symbol: &'static [u8], value: u32, cache: &AtomicUsize) -> Option<u32> {
    let addr = lookup_symbol_addr(symbol, cache)?;
    let func: extern "C" fn(u32) -> u32 = unsafe { core::mem::transmute(addr) };
    Some(func(value))
}

fn call_i32(symbol: &'static [u8], cache: &AtomicUsize) -> Option<i32> {
    let addr = lookup_symbol_addr(symbol, cache)?;
    let func: extern "C" fn() -> i32 = unsafe { core::mem::transmute(addr) };
    Some(func())
}

fn call_i32_u32(symbol: &'static [u8], value: i32, cache: &AtomicUsize) -> Option<u32> {
    let addr = lookup_symbol_addr(symbol, cache)?;
    let func: extern "C" fn(i32) -> u32 = unsafe { core::mem::transmute(addr) };
    Some(func(value))
}

fn call_u32_u32_u32(
    symbol: &'static [u8],
    first: u32,
    second: u32,
    cache: &AtomicUsize,
) -> Option<u32> {
    let addr = lookup_symbol_addr(symbol, cache)?;
    let func: extern "C" fn(u32, u32) -> u32 = unsafe { core::mem::transmute(addr) };
    Some(func(first, second))
}

fn call_u32x3_u32(
    symbol: &'static [u8],
    first: u32,
    second: u32,
    third: u32,
    cache: &AtomicUsize,
) -> Option<u32> {
    let addr = lookup_symbol_addr(symbol, cache)?;
    let func: extern "C" fn(u32, u32, u32) -> u32 = unsafe { core::mem::transmute(addr) };
    Some(func(first, second, third))
}

fn call_struct<T: Copy>(symbol: &'static [u8], value: T, cache: &AtomicUsize) -> Option<()> {
    let addr = lookup_symbol_addr(symbol, cache)?;
    let func: extern "C" fn(T) = unsafe { core::mem::transmute(addr) };
    func(value);
    Some(())
}

fn call_callback_reg(
    symbol: &'static [u8],
    callback: Option<StateCallback>,
    cache: &AtomicUsize,
) -> Option<u32> {
    let addr = lookup_symbol_addr(symbol, cache)?;
    let func: extern "C" fn(Option<StateCallback>) -> u32 = unsafe { core::mem::transmute(addr) };
    Some(func(callback))
}

fn call_fill_struct<T: Default>(symbol: &'static [u8], cache: &AtomicUsize) -> Option<T> {
    let addr = lookup_symbol_addr(symbol, cache)?;
    let func: extern "C" fn(*mut T) -> u32 = unsafe { core::mem::transmute(addr) };
    let mut value = T::default();
    if func(&mut value as *mut T) != 0 {
        Some(value)
    } else {
        None
    }
}

fn call_copy_f32_slice(
    symbol: &'static [u8],
    out: &mut [f32],
    cache: &AtomicUsize,
) -> Option<usize> {
    let addr = lookup_symbol_addr(symbol, cache)?;
    let func: extern "C" fn(*mut f32, usize) -> usize = unsafe { core::mem::transmute(addr) };
    Some(func(out.as_mut_ptr(), out.len()))
}

/// Returns `true` when the remote ssbusync symbol table is available.
///
/// Warning, this can be inconsistent depending on plugin load order.
///
/// # Example
/// ```ignore
/// if !ultelier::sync_guest::remote_present() {
///     skyline::println!("ssbusync is not loaded");
/// }
/// ```
pub fn remote_present() -> bool {
    lookup_symbol_addr(SSBUSYNC_INITIALIZED_SYMBOL, &SSBUSYNC_INITIALIZED_CACHE).is_some()
}

/// Reads the remote ssbusync status.
///
/// # Example
/// ```ignore
/// if let Some(status) = ultelier::sync_guest::initialized() {
///     skyline::println!("ssbusync initialized = {status}");
/// }
/// ```
pub fn initialized() -> Option<bool> {
    call_u32(SSBUSYNC_INITIALIZED_SYMBOL, &SSBUSYNC_INITIALIZED_CACHE).map(|value| value != 0)
}

/// Reads the remote api version
///
/// # Example
/// ```ignore
/// if let Some(version) = ultelier::sync_guest::api_version() {
///     skyline::println!("ssbusync version = {version}");
/// }
/// ```
pub fn api_version() -> Option<u32> {
    call_u32(SSBUSYNC_API_VERSION_SYMBOL, &SSBUSYNC_API_VERSION_CACHE)
}

/// Requests that the remote plugin install and initialize with the supplied
/// config.
///
/// Returns `None` when the install symbol is unavailable.
pub fn install(config: SsbuSyncConfig) -> Option<()> {
    if let Some(version) = api_version() {
        assert_eq!(SSBUSYNC_API_VERSION, version);
    } else {
        panic!("[ssbusync] Unable to read remote api version");
    }

    call_struct(SSBUSYNC_INSTALL_SYMBOL, config, &SSBUSYNC_INSTALL_CACHE)
}

/// Sets the dynamic resolution level in the remote runtime.
///
/// `Some(level)` enables dynamic resolution: while at least one report pushed via
/// [`push_dynamic_res_report`] is outstanding, the runtime renders at `level` instead of the
/// default level. `None` disables dynamic resolution and drops all outstanding reports.
///
/// Returns `None` if ssbusync is not present, otherwise whether the call succeeded.
pub fn set_dynamic_resolution_level(level: Option<ResolutionLevel>) -> Option<bool> {
    call_i32_u32(
        SSBUSYNC_SET_DYNAMIC_RESOLUTION_LEVEL_SYMBOL,
        level.map_or(-1, |level| level as i32),
        &SSBUSYNC_SET_DYNAMIC_RESOLUTION_LEVEL_CACHE,
    )
    .map(|value| value != 0)
}

/// Reads the configured dynamic resolution level in the remote runtime.
///
/// Returns `None` if ssbusync is not present, `Some(None)` if dynamic resolution is disabled.
pub fn dynamic_resolution_level() -> Option<Option<ResolutionLevel>> {
    call_i32(
        SSBUSYNC_GET_DYNAMIC_RESOLUTION_LEVEL_SYMBOL,
        &SSBUSYNC_GET_DYNAMIC_RESOLUTION_LEVEL_CACHE,
    )
    .map(|value| {
        u32::try_from(value)
            .ok()
            .and_then(ResolutionLevel::from_u32)
    })
}

/// Reads whether dynamic resolution is enabled in the remote runtime.
pub fn dynamic_resolution_enabled() -> Option<bool> {
    call_u32(
        SSBUSYNC_GET_DYNAMIC_RESOLUTION_ENABLED_SYMBOL,
        &SSBUSYNC_GET_DYNAMIC_RESOLUTION_ENABLED_CACHE,
    )
    .map(|value| value != 0)
}

/// Sets the default game resolution level used by the remote runtime.
pub fn set_default_resolution_level(level: ResolutionLevel) -> Option<bool> {
    call_u32_u32(
        SSBUSYNC_SET_DEFAULT_RESOLUTION_LEVEL_SYMBOL,
        level as u32,
        &SSBUSYNC_SET_DEFAULT_RESOLUTION_LEVEL_CACHE,
    )
    .map(|value| value != 0)
}

/// Reads the default game resolution level in the remote runtime.
pub fn default_resolution_level() -> Option<ResolutionLevel> {
    call_u32(
        SSBUSYNC_GET_DEFAULT_RESOLUTION_LEVEL_SYMBOL,
        &SSBUSYNC_GET_DEFAULT_RESOLUTION_LEVEL_CACHE,
    )
    .and_then(ResolutionLevel::from_u32)
}

/// Reads the default game resolution in the remote runtime.
pub fn default_game_resolution() -> Option<Resolution> {
    call_fill_struct(
        SSBUSYNC_GET_DEFAULT_GAME_RESOLUTION_SYMBOL,
        &SSBUSYNC_GET_DEFAULT_GAME_RESOLUTION_CACHE,
    )
}

/// Reads the current game resolution in the remote runtime.
pub fn current_game_resolution() -> Option<Resolution> {
    call_fill_struct(
        SSBUSYNC_GET_CURRENT_GAME_RESOLUTION_SYMBOL,
        &SSBUSYNC_GET_CURRENT_GAME_RESOLUTION_CACHE,
    )
}

/// Reads the apparent game resolution in the remote runtime.
pub fn apparent_game_resolution() -> Option<Resolution> {
    call_fill_struct(
        SSBUSYNC_GET_APPARENT_GAME_RESOLUTION_SYMBOL,
        &SSBUSYNC_GET_APPARENT_GAME_RESOLUTION_CACHE,
    )
}

/// Pushes a dynamic-resolution report into the remote runtime.
///
/// The configured dynamic level (see [`set_dynamic_resolution_level`]) is applied while at
/// least one report is outstanding. Every push must be balanced by a
/// [`pop_dynamic_res_report`].
///
/// Returns `None` if ssbusync is not present, `Some(false)` if dynamic resolution is disabled.
pub fn push_dynamic_res_report() -> Option<bool> {
    call_u32(
        SSBUSYNC_PUSH_DYNAMIC_RES_REPORT_SYMBOL,
        &SSBUSYNC_PUSH_DYNAMIC_RES_REPORT_CACHE,
    )
    .map(|value| value != 0)
}

/// Releases one dynamic-resolution report from the remote runtime.
///
/// Returns `None` if ssbusync is not present, `Some(false)` if dynamic resolution is disabled
/// or there was no outstanding report to release.
pub fn pop_dynamic_res_report() -> Option<bool> {
    call_u32(
        SSBUSYNC_POP_DYNAMIC_RES_REPORT_SYMBOL,
        &SSBUSYNC_POP_DYNAMIC_RES_REPORT_CACHE,
    )
    .map(|value| value != 0)
}

/// Drops all outstanding dynamic-resolution reports from the remote runtime, reverting to the
/// default level. The configured dynamic level stays enabled.
///
/// Returns `None` if ssbusync is not present, `Some(false)` if dynamic resolution is disabled.
pub fn clear_all_dynamic_res_report() -> Option<bool> {
    call_u32(
        SSBUSYNC_CLEAR_ALL_DYNAMIC_RES_REPORT_SYMBOL,
        &SSBUSYNC_CLEAR_ALL_DYNAMIC_RES_REPORT_CACHE,
    )
    .map(|value| value != 0)
}

/// Reads the instantaneous FPS estimate reported by the remote runtime.
pub fn instant_fps() -> Option<u64> {
    call_u64(
        SSBUSYNC_GET_INSTANT_FPS_SYMBOL,
        &SSBUSYNC_GET_INSTANT_FPS_CACHE,
    )
}

/// Reads the smoothed FPS estimate reported by the remote runtime.
pub fn smooth_fps() -> Option<u64> {
    call_u64(
        SSBUSYNC_GET_SMOOTH_FPS_SYMBOL,
        &SSBUSYNC_GET_SMOOTH_FPS_CACHE,
    )
}

/// Reads the instantaneous frametime in milliseconds reported by the remote runtime.
pub fn instant_frametime_ms() -> Option<f64> {
    call_f64(
        SSBUSYNC_GET_INSTANT_FRAMETIME_MS_SYMBOL,
        &SSBUSYNC_GET_INSTANT_FRAMETIME_MS_CACHE,
    )
}

/// Reads the smoothed frametime in milliseconds reported by the remote runtime.
pub fn smooth_frametime_ms() -> Option<f64> {
    call_f64(
        SSBUSYNC_GET_SMOOTH_FRAMETIME_MS_SYMBOL,
        &SSBUSYNC_GET_SMOOTH_FRAMETIME_MS_CACHE,
    )
}

/// Returns the remote frametime-history ring capacity.
pub fn frametime_history_capacity() -> Option<usize> {
    call_usize(
        SSBUSYNC_GET_FRAMETIME_HISTORY_CAPACITY_SYMBOL,
        &SSBUSYNC_GET_FRAMETIME_HISTORY_CAPACITY_CACHE,
    )
}

/// Copies recent frametime samples into `out` and returns the copied sample count.
pub fn copy_frametime_history(out: &mut [f32]) -> Option<usize> {
    if out.is_empty() {
        return Some(0);
    }
    call_copy_f32_slice(
        SSBUSYNC_COPY_FRAMETIME_HISTORY_SYMBOL,
        out,
        &SSBUSYNC_COPY_FRAMETIME_HISTORY_CACHE,
    )
}

/// Fetches the current environment flags for ssbusync.
///
/// # Example
/// ```ignore
/// use ultelier::sync_guest::EnvironmentFlags;
///
/// if let Some(flags) = ultelier::sync_guest::env_flags() {
///     if flags.contains(EnvironmentFlags::TRIPLE_ENABLED) {
///         skyline::println!("triple buffering is active");
///     }
/// }
/// ```
pub fn env_flags() -> Option<EnvironmentFlags> {
    call_u32(SSBUSYNC_ENV_GET_FLAGS_SYMBOL, &SSBUSYNC_ENV_GET_FLAGS_CACHE)
        .map(EnvironmentFlags::new)
}

/// Replaces the full environment flags and returns it.
///
/// Prefer `set_env_flag` when you only need to toggle a single bit.
///
/// # Example
/// ```ignore
/// use ultelier::sync_guest::EnvironmentFlags;
///
/// let desired = EnvironmentFlags::default()
///     .with(EnvironmentFlags::TRIPLE_ENABLED, true)
///     .with(EnvironmentFlags::VSYNC_DISABLED, false);
///
/// let previous = ultelier::sync_guest::replace_env_flags(desired);
/// ```
pub fn replace_env_flags(flags: EnvironmentFlags) -> Option<EnvironmentFlags> {
    call_u32_u32(
        SSBUSYNC_ENV_REPLACE_FLAGS_SYMBOL,
        flags.bits(),
        &SSBUSYNC_ENV_REPLACE_FLAGS_CACHE,
    )
    .map(EnvironmentFlags::new)
}

/// Toggles a single environment flag bit and returns the updated flag set.
///
/// # Example
/// ```ignore
/// use ultelier::sync_guest::EnvironmentFlags;
///
/// let updated = ultelier::sync_guest::set_env_flag(EnvironmentFlags::TRIPLE_ENABLED, true);
/// ```
pub fn set_env_flag(mask: u32, enabled: bool) -> Option<EnvironmentFlags> {
    call_u32_u32_u32(
        SSBUSYNC_ENV_SET_FLAG_SYMBOL,
        mask,
        u32::from(enabled),
        &SSBUSYNC_ENV_SET_FLAG_CACHE,
    )
    .map(EnvironmentFlags::new)
}

/// Convenience functions to disable all optimizations and set the runtime to vanilla
///
/// # Example
/// ```ignore
/// let applied = ultelier::sync_guest::set_vanilla_runtime();
/// ```
pub fn set_vanilla_runtime() -> Option<bool> {
    call_u32(
        SSBUSYNC_SET_VANILLA_RUNTIME_SYMBOL,
        &SSBUSYNC_SET_VANILLA_RUNTIME_CACHE,
    )
    .map(|value| value != 0)
}

/// Reads whether the runtime is vanilla or not.
pub fn is_vanilla_runtime() -> Option<bool> {
    call_u32(
        SSBUSYNC_IS_VANILLA_RUNTIME_SYMBOL,
        &SSBUSYNC_IS_VANILLA_RUNTIME_CACHE,
    )
    .map(|value| value != 0)
}

/// Enables or disables FPS boost in the remote runtime.
pub fn set_fps_boost_enabled(enabled: bool) -> Option<bool> {
    call_u32_u32(
        SSBUSYNC_SET_FPS_BOOST_ENABLED_SYMBOL,
        u32::from(enabled),
        &SSBUSYNC_SET_FPS_BOOST_ENABLED_CACHE,
    )
    .map(|value| value != 0)
}

/// Reads whether FPS boost is enabled in the remote runtime.
pub fn fps_boost_enabled() -> Option<bool> {
    call_u32(
        SSBUSYNC_GET_FPS_BOOST_ENABLED_SYMBOL,
        &SSBUSYNC_GET_FPS_BOOST_ENABLED_CACHE,
    )
    .map(|value| value != 0)
}

/// Enables or disables vsync in the remote runtime.
///
/// # Example
/// ```ignore
/// let applied = ultelier::sync_guest::set_vsync_enabled(false);
/// ```
pub fn set_vsync_enabled(enabled: bool) -> Option<bool> {
    call_u32_u32(
        SSBUSYNC_SET_VSYNC_ENABLED_SYMBOL,
        u32::from(enabled),
        &SSBUSYNC_SET_VSYNC_ENABLED_CACHE,
    )
    .map(|value| value != 0)
}

/// Reads whether vsync is enabled in the remote runtime.
pub fn vsync_enabled() -> Option<bool> {
    call_u32(
        SSBUSYNC_GET_VSYNC_ENABLED_SYMBOL,
        &SSBUSYNC_GET_VSYNC_ENABLED_CACHE,
    )
    .map(|value| value != 0)
}

/// Enables or disables render-opts in the remote runtime.
///
/// # Example
/// ```ignore
/// let applied = ultelier::sync_guest::set_render_opts_enabled(true);
/// ```
pub fn set_render_opts_enabled(enabled: bool) -> Option<bool> {
    call_u32_u32(
        SSBUSYNC_SET_RENDER_OPTS_ENABLED_SYMBOL,
        u32::from(enabled),
        &SSBUSYNC_SET_RENDER_OPTS_ENABLED_CACHE,
    )
    .map(|value| value != 0)
}

/// Reads whether render-opts are enabled in the remote runtime.
pub fn render_opts_enabled() -> Option<bool> {
    call_u32(
        SSBUSYNC_GET_RENDER_OPTS_ENABLED_SYMBOL,
        &SSBUSYNC_GET_RENDER_OPTS_ENABLED_CACHE,
    )
    .map(|value| value != 0)
}

/// Enables or disables the pacer in the remote runtime.
///
/// # Example
/// ```ignore
/// let applied = ultelier::sync_guest::set_pacer_enabled(true);
/// ```
pub fn set_pacer_enabled(enabled: bool) -> Option<bool> {
    call_u32_u32(
        SSBUSYNC_SET_PACER_ENABLED_SYMBOL,
        u32::from(enabled),
        &SSBUSYNC_SET_PACER_ENABLED_CACHE,
    )
    .map(|value| value != 0)
}

/// Reads whether the pacer is enabled in the remote runtime.
pub fn pacer_enabled() -> Option<bool> {
    call_u32(
        SSBUSYNC_GET_PACER_ENABLED_SYMBOL,
        &SSBUSYNC_GET_PACER_ENABLED_CACHE,
    )
    .map(|value| value != 0)
}

/// Convenience wrapper for switching between the live double- and triple-buffer
/// modes exposed by ssbusync.
///
/// This is equivalent to calling `set_buffer_mode(BufferMode::Triple)` when
/// `enabled` is `true` and `set_buffer_mode(BufferMode::Double)` when `enabled`
/// is `false`.
///
/// If an external event publisher emits the desired mode every frame, do not
/// forward that event here every frame. Cache the last applied state in the
/// caller and only issue the remote call when the mode changes.
///
/// # Example
/// ```ignore
/// let applied = ultelier::sync_guest::set_triple_buffer_enabled(true);
/// ```
pub fn set_triple_buffer_enabled(enabled: bool) -> Option<bool> {
    call_u32_u32(
        SSBUSYNC_SET_TRIPLE_BUFFER_ENABLED_SYMBOL,
        u32::from(enabled),
        &SSBUSYNC_SET_TRIPLE_BUFFER_ENABLED_CACHE,
    )
    .map(|value| value != 0)
}

/// Reads whether triple buffering is enabled in the remote runtime.
pub fn triple_buffer_enabled() -> Option<bool> {
    call_u32(
        SSBUSYNC_GET_TRIPLE_BUFFER_ENABLED_SYMBOL,
        &SSBUSYNC_GET_TRIPLE_BUFFER_ENABLED_CACHE,
    )
    .map(|value| value != 0)
}

/// Requests a live buffer-ring transition to double or triple buffering.
///
/// Use this when you want ssbusync to switch the active NVN window texture
/// count between the normal triple-buffered path and the lower-latency
/// double-buffered path.
///
/// This is different from the internal frame-index override:
/// - `set_buffer_mode(...)` changes the intended buffer-ring mode.
/// - the frame-index override changes only the frame-index policy.
///
/// For event-driven control, the fast path is edge-triggered: publish your
/// desired mode every frame if you want, but only call this function when the
/// desired value changes.
///
/// # Example
/// ```ignore
/// use ultelier::sync_guest::{self as sync, BufferMode};
///
/// #[derive(Default)]
/// struct BufferModeController {
///     last_applied: Option<BufferMode>,
/// }
///
/// impl BufferModeController {
///     fn apply(&mut self, desired: BufferMode) {
///         if self.last_applied == Some(desired) {
///             return;
///         }
///
///         if sync::set_buffer_mode(desired) == Some(true) {
///             self.last_applied = Some(desired);
///         }
///     }
/// }
///
/// let mut controller = BufferModeController::default();
/// controller.apply(BufferMode::Double);
/// controller.apply(BufferMode::Triple);
/// ```
pub fn set_buffer_mode(mode: BufferMode) -> Option<bool> {
    call_u32_u32(
        SSBUSYNC_SET_BUFFER_MODE_SYMBOL,
        mode as u32,
        &SSBUSYNC_SET_BUFFER_MODE_CACHE,
    )
    .map(|value| value != 0)
}

/// Reads the current remote buffer mode.
pub fn buffer_mode() -> Option<BufferMode> {
    call_u32(
        SSBUSYNC_GET_BUFFER_MODE_SYMBOL,
        &SSBUSYNC_GET_BUFFER_MODE_CACHE,
    )
    .and_then(BufferMode::from_u32)
}

/// Overrides the frame-index policy used by ssbusync.
///
/// This does not by itself request a double/triple buffer-ring transition.
/// Use it when you explicitly want to force the frame-index mode after the
/// runtime is already active.
///
/// In most remote-control flows, call `set_buffer_mode(...)` for real
/// double/triple swaps.
///
/// This is intended for internal/debug control paths only.
/// As with `set_buffer_mode(...)`, cache the last applied value locally and
/// only forward changes across the symbol boundary.
#[doc(hidden)]
pub fn set_index_mode(mode: IndexMode) -> Option<bool> {
    call_u32_u32(
        SSBUSYNC_SET_INDEX_MODE_SYMBOL,
        mode as u32,
        &SSBUSYNC_SET_INDEX_MODE_CACHE,
    )
    .map(|value| value != 0)
}

/// Reads the current remote index mode.
pub fn index_mode() -> Option<IndexMode> {
    call_u32(
        SSBUSYNC_GET_INDEX_MODE_SYMBOL,
        &SSBUSYNC_GET_INDEX_MODE_CACHE,
    )
    .and_then(IndexMode::from_u32)
}

/// Requests a specific clock triple (MHz) from the remote runtime.
///
/// Returns `None` when ssbusync is unavailable, otherwise whether the bridge
/// accepted the request.
///
/// # Example
/// ```ignore
/// use ultelier::sync_guest::OverclockConfig;
///
/// let applied = ultelier::sync_guest::set_overclock_config(OverclockConfig::new(1683, 921, 1600));
/// ```
pub fn set_overclock_config(config: OverclockConfig) -> Option<bool> {
    call_u32x3_u32(
        SSBUSYNC_SET_OVERCLOCK_CONFIG_SYMBOL,
        config.cpu_hz,
        config.gpu_hz,
        config.mem_hz,
        &SSBUSYNC_SET_OVERCLOCK_CONFIG_CACHE,
    )
    .map(|value| value != 0)
}

/// Requests the clocks mapped to a guest-side overclock preset.
///
/// Equivalent to `set_overclock_config(profile.config())`.
///
/// # Example
/// ```ignore
/// use ultelier::sync_guest::OverclockProfile;
///
/// let applied = ultelier::sync_guest::set_overclock_profile(OverclockProfile::PerformanceSingles);
/// ```
pub fn set_overclock_profile(profile: OverclockProfile) -> Option<bool> {
    set_overclock_config(profile.config())
}

/// Reads the clock triple (MHz) currently requested at the overclock daemon.
///
/// Returns `None` when ssbusync is unavailable or no override is active.
///
/// # Example
/// ```ignore
/// if let Some(config) = ultelier::sync_guest::current_overclock_config() {
///     skyline::println!("cpu={} gpu={} mem={}", config.cpu_hz, config.gpu_hz, config.mem_hz);
/// }
/// ```
pub fn current_overclock_config() -> Option<OverclockConfig> {
    call_fill_struct(
        SSBUSYNC_GET_CURRENT_OVERCLOCK_CONFIG_SYMBOL,
        &SSBUSYNC_GET_CURRENT_OVERCLOCK_CONFIG_CACHE,
    )
}

/// Reads the current remote clocks and maps them onto a guest-side profile
/// (a named preset when the clocks match one, otherwise `Custom`).
///
/// Returns `None` when ssbusync is unavailable or no override is active.
pub fn current_overclock_profile() -> Option<OverclockProfile> {
    current_overclock_config().map(OverclockProfile::from_config)
}

/// Requests that the remote runtime clear any active overclock override.
pub fn clear_overclock_profile() -> Option<bool> {
    call_u32(
        SSBUSYNC_CLEAR_OVERCLOCK_PROFILE_SYMBOL,
        &SSBUSYNC_CLEAR_OVERCLOCK_PROFILE_CACHE,
    )
    .map(|value| value != 0)
}

/// Fetches the current overclock status block from the remote runtime.
///
/// # Example
/// ```ignore
/// if let Some(status) = ultelier::sync_guest::current_overclock_status() {
///     skyline::println!(
///         "overclock cpu={} gpu={} mem={}",
///         status.requested_cpu_hz,
///         status.requested_gpu_hz,
///         status.requested_mem_hz
///     );
/// }
/// ```
pub fn current_overclock_status() -> Option<OverclockStatus> {
    call_fill_struct(
        SSBUSYNC_GET_OVERCLOCK_STATUS_SYMBOL,
        &SSBUSYNC_GET_OVERCLOCK_STATUS_CACHE,
    )
}

/// Registers a raw `u32` callback for remote FPS boost change notifications.
///
/// Pass `None` to unregister the callback.
pub fn set_fps_boost_changed_callback(callback: Option<StateCallback>) -> Option<bool> {
    call_callback_reg(
        SSBUSYNC_SET_FPS_BOOST_CHANGED_CALLBACK_SYMBOL,
        callback,
        &SSBUSYNC_SET_FPS_BOOST_CHANGED_CALLBACK_CACHE,
    )
    .map(|value| value != 0)
}

/// Clears the raw FPS boost callback.
pub fn clear_fps_boost_changed_callback() -> Option<bool> {
    set_fps_boost_changed_callback(None)
}

/// Registers a raw `u32` callback for remote vsync-change notifications.
///
/// Pass `None` to unregister the callback.
///
/// # Example
/// ```ignore
/// extern "C" fn on_vsync_changed(raw: u32) {
///     skyline::println!("vsync enabled = {}", raw != 0);
/// }
///
/// let registered = ultelier::sync_guest::set_vsync_changed_callback(Some(on_vsync_changed));
/// ```
pub fn set_vsync_changed_callback(callback: Option<StateCallback>) -> Option<bool> {
    call_callback_reg(
        SSBUSYNC_SET_VSYNC_CHANGED_CALLBACK_SYMBOL,
        callback,
        &SSBUSYNC_SET_VSYNC_CHANGED_CALLBACK_CACHE,
    )
    .map(|value| value != 0)
}

/// Clears the raw vsync-change callback.
///
/// # Example
/// ```ignore
/// let cleared = ultelier::sync_guest::clear_vsync_changed_callback();
/// ```
pub fn clear_vsync_changed_callback() -> Option<bool> {
    set_vsync_changed_callback(None)
}

/// Registers a raw `u32` callback for remote render optimization change notifications.
///
/// Pass `None` to unregister the callback.
///
/// # Example
/// ```ignore
/// extern "C" fn on_render_opts_changed(raw: u32) {
///     skyline::println!("render opts enabled = {}", raw != 0);
/// }
///
/// let registered = ultelier::sync_guest::set_render_opts_callback(Some(on_render_opts_changed));
/// ```
pub fn set_render_opts_changed_callback(callback: Option<StateCallback>) -> Option<bool> {
    call_callback_reg(
        SSBUSYNC_SET_RENDER_OPTS_CHANGED_CALLBACK_SYMBOL,
        callback,
        &SSBUSYNC_SET_RENDER_OPTS_CHANGED_CALLBACK_CACHE,
    )
    .map(|value| value != 0)
}

/// Clears the raw render optimization change callback.
///
/// # Example
/// ```ignore
/// let cleared = ultelier::sync_guest::clear_render_opts_changed_callback();
/// ```
pub fn clear_render_opts_changed_callback() -> Option<bool> {
    set_render_opts_changed_callback(None)
}

/// Registers a raw `u32` callback for remote buffer-mode changes.
///
/// Pass `None` to unregister the callback.
///
/// # Example
/// ```ignore
/// extern "C" fn on_buffer_mode_changed(raw: u32) {
///     skyline::println!("buffer mode changed to raw value {raw}");
/// }
///
/// let registered =
///     ultelier::sync_guest::set_buffer_mode_changed_callback(Some(on_buffer_mode_changed));
/// ```
pub fn set_buffer_mode_changed_callback(callback: Option<StateCallback>) -> Option<bool> {
    call_callback_reg(
        SSBUSYNC_SET_BUFFER_MODE_CHANGED_CALLBACK_SYMBOL,
        callback,
        &SSBUSYNC_SET_BUFFER_MODE_CHANGED_CALLBACK_CACHE,
    )
    .map(|value| value != 0)
}

/// Clears the raw buffer-mode callback.
///
/// # Example
/// ```ignore
/// let cleared = ultelier::sync_guest::clear_buffer_mode_changed_callback();
/// ```
pub fn clear_buffer_mode_changed_callback() -> Option<bool> {
    set_buffer_mode_changed_callback(None)
}
/// Registers a raw `u32` callback for remote index-mode changes.
///
/// Pass `None` to unregister the callback.
///
/// # Example
/// ```ignore
/// extern "C" fn on_index_mode_changed(raw: u32) {
///     skyline::println!("index mode changed to raw value {raw}");
/// }
///
/// let registered =
///     ultelier::sync_guest::set_index_mode_changed_callback(Some(on_index_mode_changed));
/// ```
pub fn set_index_mode_changed_callback(callback: Option<StateCallback>) -> Option<bool> {
    call_callback_reg(
        SSBUSYNC_SET_INDEX_MODE_CHANGED_CALLBACK_SYMBOL,
        callback,
        &SSBUSYNC_SET_INDEX_MODE_CHANGED_CALLBACK_CACHE,
    )
    .map(|value| value != 0)
}

/// Clears the raw index-mode callback.
///
/// # Example
/// ```ignore
/// let cleared = ultelier::sync_guest::clear_index_mode_changed_callback();
/// ```
pub fn clear_index_mode_changed_callback() -> Option<bool> {
    set_index_mode_changed_callback(None)
}

/// Returns true if Nextendo online redirect is active.
///
/// # Example
/// ```ignore
/// let is_active = ultelier::sync_guest::is_online_nextendo_redirect_active();
/// ```
pub fn is_online_nextendo_redirect_active() -> Option<bool> {
    call_u32(
        SSBUSYNC_IS_ONLINE_NEXTENDO_REDIRECT_ACTIVE_SYMBOL,
        &SSBUSYNC_IS_ONLINE_NEXTENDO_REDIRECT_ACTIVE_CACHE,
    )
    .map(|value| value != 0)
}

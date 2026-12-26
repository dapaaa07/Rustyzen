use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeMap;
use std::time::Instant;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const APP_VERSION_KEY: &str = "0_1_1";
pub const RELEASES_API_URL: &str = "https://api.github.com/repos/dapaaa07/Rustyzen/releases";
pub const RELEASES_PAGE_URL: &str = "https://github.com/dapaaa07/Rustyzen/releases";
pub const PATREON_URL: &str = "https://www.patreon.com/ryzencontrollerteam";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Cpu,
    Gpu,
    Power,
    Status,
    Presets,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RyzenTab {
    Cpu,
    Gpu,
    Power,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum RyzenAdjArg {
    #[serde(rename = "--psi0-current=")]
    Psi0Current,
    #[serde(rename = "--vrmmax-current=")]
    VrmmaxCurrent,
    #[serde(rename = "--min-gfxclk=")]
    MinGfxclk,
    #[serde(rename = "--max-gfxclk=")]
    MaxGfxclk,
    #[serde(rename = "--min-fclk-frequency=")]
    MinFclkFrequency,
    #[serde(rename = "--max-fclk-frequency=")]
    MaxFclkFrequency,
    #[serde(rename = "--tctl-temp=")]
    TctlTemp,
    #[serde(rename = "--stapm-limit=")]
    StapmLimit,
    #[serde(rename = "--stapm-time=")]
    StapmTime,
    #[serde(rename = "--fast-limit=")]
    FastLimit,
    #[serde(rename = "--slow-time=")]
    SlowTime,
    #[serde(rename = "--slow-limit=")]
    SlowLimit,
}

impl RyzenAdjArg {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Psi0Current => "--psi0-current=",
            Self::VrmmaxCurrent => "--vrmmax-current=",
            Self::MinGfxclk => "--min-gfxclk=",
            Self::MaxGfxclk => "--max-gfxclk=",
            Self::MinFclkFrequency => "--min-fclk-frequency=",
            Self::MaxFclkFrequency => "--max-fclk-frequency=",
            Self::TctlTemp => "--tctl-temp=",
            Self::StapmLimit => "--stapm-limit=",
            Self::StapmTime => "--stapm-time=",
            Self::FastLimit => "--fast-limit=",
            Self::SlowTime => "--slow-time=",
            Self::SlowLimit => "--slow-limit=",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RyzenAdjConverter {
    ToHex,
    RoundTen,
    ToThousand,
    None,
}

#[derive(Debug, Clone, Copy)]
pub struct RyzenAdjOptionDef {
    pub arg: RyzenAdjArg,
    pub tab: RyzenTab,
    pub label_key: &'static str,
    pub label_fallback: &'static str,
    pub desc_key: &'static str,
    pub desc_fallback: &'static str,
    pub min: i32,
    pub max: i32,
    pub step: i32,
    pub default: i32,
    pub converter: RyzenAdjConverter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RyzenAdjOptionValue {
    pub enabled: bool,
    pub value: i32,
}

pub type RyzenAdjOptionList = BTreeMap<RyzenAdjArg, RyzenAdjOptionValue>;
pub type PresetMap = BTreeMap<String, RyzenAdjOptionList>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LightMode {
    #[default]
    Light,
    Dark,
}

impl LightMode {
    pub fn toggle(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    En,
    Id,
    Es,
    Fr,
    Ch,
    De,
    Tr,
    Ru,
    Ua,
    Ko,
}

impl Language {
    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Id => "id",
            Self::Es => "es",
            Self::Fr => "fr",
            Self::Ch => "ch",
            Self::De => "de",
            Self::Tr => "tr",
            Self::Ru => "ru",
            Self::Ua => "ua",
            Self::Ko => "ko",
        }
    }

    pub fn native_name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Id => "Bahasa Indonesia",
            Self::Es => "Spanish",
            Self::Fr => "Français",
            Self::Ch => "简体中文",
            Self::De => "Deutsch",
            Self::Tr => "Türkçe",
            Self::Ru => "Русский",
            Self::Ua => "Українська",
            Self::Ko => "한국어",
        }
    }

    pub fn all() -> &'static [Language] {
        &[
            Self::En,
            Self::Id,
            Self::Es,
            Self::Fr,
            Self::Ch,
            Self::De,
            Self::Tr,
            Self::Ru,
            Self::Ua,
            Self::Ko,
        ]
    }
}

fn de_number_or_false<'de, D>(deserializer: D) -> Result<u32, D::Error>
where
    D: Deserializer<'de>,
{
    let val = serde_json::Value::deserialize(deserializer)?;
    match val {
        serde_json::Value::Number(n) => Ok(n.as_u64().unwrap_or(0) as u32),
        serde_json::Value::String(s) => Ok(s.parse::<u32>().unwrap_or(0)),
        _ => Ok(0),
    }
}

fn ser_reapply<S>(val: &u32, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    if *val == 0 {
        serializer.serialize_bool(false)
    } else {
        serializer.serialize_u32(*val)
    }
}

fn de_string_or_false<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    let val = serde_json::Value::deserialize(deserializer)?;
    match val {
        serde_json::Value::String(s) => Ok(s),
        _ => Ok(String::new()),
    }
}

fn ser_string_or_false<S>(val: &String, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    if val.is_empty() {
        serializer.serialize_bool(false)
    } else {
        serializer.serialize_str(val)
    }
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    #[serde(default)]
    pub auto_start_on_boot: bool,
    #[serde(default = "default_true")]
    pub auto_check_updates: bool,
    #[serde(default)]
    pub minimize_on_launch: bool,
    #[serde(default)]
    pub minimize_to_tray: bool,
    #[serde(default, deserialize_with = "de_number_or_false", serialize_with = "ser_reapply")]
    pub re_apply_periodically: u32,
    #[serde(default = "default_status_interval", deserialize_with = "de_status_interval")]
    pub status_update_interval: u32,
    #[serde(default)]
    pub ryzen_adj_path: String,
    #[serde(default, deserialize_with = "de_string_or_false", serialize_with = "ser_string_or_false")]
    pub on_laptop_plugged_in: String,
    #[serde(default, deserialize_with = "de_string_or_false", serialize_with = "ser_string_or_false")]
    pub on_laptop_plugged_out: String,
    #[serde(default, deserialize_with = "de_string_or_false", serialize_with = "ser_string_or_false")]
    pub on_rc_start: String,
    #[serde(default, deserialize_with = "de_string_or_false", serialize_with = "ser_string_or_false")]
    pub on_session_resume: String,
}

fn default_status_interval() -> u32 {
    2000
}

fn de_status_interval<'de, D>(deserializer: D) -> Result<u32, D::Error>
where
    D: Deserializer<'de>,
{
    let val = serde_json::Value::deserialize(deserializer)?;
    match val {
        serde_json::Value::Number(n) => Ok(n.as_u64().unwrap_or(2000) as u32),
        serde_json::Value::String(s) => Ok(s.parse::<u32>().unwrap_or(2000)),
        _ => Ok(2000),
    }
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            auto_start_on_boot: false,
            auto_check_updates: true,
            minimize_on_launch: false,
            minimize_to_tray: false,
            re_apply_periodically: 0,
            status_update_interval: 2000,
            ryzen_adj_path: String::new(),
            on_laptop_plugged_in: String::new(),
            on_laptop_plugged_out: String::new(),
            on_rc_start: String::new(),
            on_session_resume: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppContextData {
    pub latest_settings: RyzenAdjOptionList,
    pub current_settings: RyzenAdjOptionList,
    #[serde(default)]
    pub presets: PresetMap,
    #[serde(default)]
    pub settings: AppSettings,
}

#[derive(Debug, Clone, Default)]
pub struct GpuControllerInfo {
    pub vendor: String,
    pub model: String,
    pub vram_mb: u64,
    pub vram_dynamic: bool,
    pub bus: String,
}

#[derive(Debug, Clone, Default)]
pub struct SysInfoState {
    pub loaded: bool,
    pub error: Option<String>,
    pub system_manufacturer: String,
    pub system_model: String,
    pub system_version: String,
    pub bios_version: String,
    pub bios_revision: String,
    pub mem_total_bytes: u64,
    pub cpu_manufacturer: String,
    pub cpu_brand: String,
    pub cpu_speed_max: String,
    pub cpu_physical_cores: u32,
    pub cpu_cores: u32,
    pub gpu_controllers: Vec<GpuControllerInfo>,
    pub signature: Option<String>,
    pub permissive_signature: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusFetchState {
    Init,
    Valid,
    PermissionError,
    GenericError,
}

#[derive(Debug, Clone)]
pub struct StatusData {
    pub state: StatusFetchState,
    pub values: BTreeMap<String, f64>,
    pub raw_order: Vec<String>,
    pub show_raw_data: bool,
}

impl Default for StatusData {
    fn default() -> Self {
        Self {
            state: StatusFetchState::Init,
            values: BTreeMap::new(),
            raw_order: Vec::new(),
            show_raw_data: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotifStatus {
    Primary,
    Success,
    Warning,
    Danger,
}

#[derive(Debug, Clone)]
pub struct ToastNotification {
    pub message: String,
    pub status: NotifStatus,
    pub group: Option<String>,
    pub created_at: Instant,
    pub timeout_ms: u64,
}

#[derive(Debug, Clone)]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub name: String,
    pub body: String,
    pub html_url: String,
    pub download_url: Option<String>,
}

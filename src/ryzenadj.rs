use crate::types::{
    RyzenAdjArg, RyzenAdjConverter, RyzenAdjOptionDef, RyzenAdjOptionList, RyzenAdjOptionValue,
    RyzenTab,
};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub const RYZEN_ADJ_OPTIONS: &[RyzenAdjOptionDef] = &[
    RyzenAdjOptionDef {
        arg: RyzenAdjArg::Psi0Current,
        tab: RyzenTab::Power,
        label_key: "ryzenAdj.psi0Current.label",
        label_fallback: "PSI0 Current Limit (mA)",
        desc_key: "ryzenAdj.psi0Current.desc",
        desc_fallback: "The limit of current we let the motherboard deliver to the PSI0.",
        min: 20,
        max: 150,
        step: 1,
        default: 20,
        converter: RyzenAdjConverter::ToHex,
    },
    RyzenAdjOptionDef {
        arg: RyzenAdjArg::VrmmaxCurrent,
        tab: RyzenTab::Power,
        label_key: "ryzenAdj.vrmmaxCurrent.label",
        label_fallback: "VRM Current (A)",
        desc_key: "ryzenAdj.vrmmaxCurrent.desc",
        desc_fallback: "The limit of current we let the motherboard deliver to the CPU.",
        min: 20,
        max: 150,
        step: 1,
        default: 45,
        converter: RyzenAdjConverter::ToThousand,
    },
    RyzenAdjOptionDef {
        arg: RyzenAdjArg::MinGfxclk,
        tab: RyzenTab::Gpu,
        label_key: "ryzenAdj.minGfxclk.label",
        label_fallback: "Minimum Vega iGPU Clock Frequency (Mhz)",
        desc_key: "ryzenAdj.minGfxclk.desc",
        desc_fallback: "The minimum clock speed the integrated (Vega) GPU is allowed to run at.",
        min: 400,
        max: 2200,
        step: 1,
        default: 400,
        converter: RyzenAdjConverter::RoundTen,
    },
    RyzenAdjOptionDef {
        arg: RyzenAdjArg::MaxGfxclk,
        tab: RyzenTab::Gpu,
        label_key: "ryzenAdj.maxGfxclk.label",
        label_fallback: "Maximum Vega iGPU Clock Frequency (Mhz)",
        desc_key: "ryzenAdj.maxGfxclk.desc",
        desc_fallback: "The maximum clock speed the integrated (Vega) GPU is allowed to run at.",
        min: 400,
        max: 2200,
        step: 1,
        default: 2200,
        converter: RyzenAdjConverter::RoundTen,
    },
    RyzenAdjOptionDef {
        arg: RyzenAdjArg::MinFclkFrequency,
        tab: RyzenTab::Gpu,
        label_key: "ryzenAdj.minFclkFrequency.label",
        label_fallback: "Minimum Infinity Fabric frequency (Mhz)",
        desc_key: "ryzenAdj.minFclkFrequency.desc",
        desc_fallback: "Infinity Fabric is AMD's marketing term for the bus connection that connects processor dies (GPU/CPU). This define the bus's min. clock limit.",
        min: 400,
        max: 2133,
        step: 1,
        default: 800,
        converter: RyzenAdjConverter::None,
    },
    RyzenAdjOptionDef {
        arg: RyzenAdjArg::MaxFclkFrequency,
        tab: RyzenTab::Gpu,
        label_key: "ryzenAdj.maxFclkFrequency.label",
        label_fallback: "Maximum Infinity Fabric frequency (Mhz)",
        desc_key: "ryzenAdj.maxFclkFrequency.desc",
        desc_fallback: "Infinity Fabric is AMD's marketing term for the bus connection that connects processor dies (GPU/CPU). This define the bus's max. clock limit.",
        min: 400,
        max: 2133,
        step: 1,
        default: 1200,
        converter: RyzenAdjConverter::None,
    },
    RyzenAdjOptionDef {
        arg: RyzenAdjArg::TctlTemp,
        tab: RyzenTab::Cpu,
        label_key: "ryzenAdj.tctlTemp.label",
        label_fallback: "Temperature Limit (°C)",
        desc_key: "ryzenAdj.tctlTemp.desc",
        desc_fallback: "The temperature the CPU can reach before boost levels off.",
        min: 50,
        max: 105,
        step: 1,
        default: 85,
        converter: RyzenAdjConverter::None,
    },
    RyzenAdjOptionDef {
        arg: RyzenAdjArg::StapmLimit,
        tab: RyzenTab::Cpu,
        label_key: "ryzenAdj.stapmLimit.label",
        label_fallback: "CPU TDP (W)",
        desc_key: "ryzenAdj.stapmLimit.desc",
        desc_fallback: "Skin Temperature Aware Power Management. This will define the socket power package limit which is used to manage the device boost period.",
        min: 3,
        max: 100,
        step: 1,
        default: 25,
        converter: RyzenAdjConverter::ToThousand,
    },
    RyzenAdjOptionDef {
        arg: RyzenAdjArg::StapmTime,
        tab: RyzenTab::Cpu,
        label_key: "ryzenAdj.stapmTime.label",
        label_fallback: "Long Boost Duration",
        desc_key: "ryzenAdj.stapmTime.desc",
        desc_fallback: "Skin Temperature Aware Power Management. This will define the boost period to be used.",
        min: 1,
        max: 3600,
        step: 1,
        default: 900,
        converter: RyzenAdjConverter::None,
    },
    RyzenAdjOptionDef {
        arg: RyzenAdjArg::FastLimit,
        tab: RyzenTab::Cpu,
        label_key: "ryzenAdj.fastLimit.label",
        label_fallback: "Long Boost TDP (W)",
        desc_key: "ryzenAdj.fastLimit.desc",
        desc_fallback: "The amount of power the CPU can draw while boost levels on.",
        min: 3,
        max: 100,
        step: 1,
        default: 25,
        converter: RyzenAdjConverter::ToThousand,
    },
    RyzenAdjOptionDef {
        arg: RyzenAdjArg::SlowTime,
        tab: RyzenTab::Cpu,
        label_key: "ryzenAdj.slowTime.label",
        label_fallback: "Short Boost Duration ",
        desc_key: "ryzenAdj.slowTime.desc",
        desc_fallback: "This define the period to be used out of boost period to deliver a constant power to be delivered to the socket.",
        min: 1,
        max: 1000,
        step: 1,
        default: 60,
        converter: RyzenAdjConverter::None,
    },
    RyzenAdjOptionDef {
        arg: RyzenAdjArg::SlowLimit,
        tab: RyzenTab::Cpu,
        label_key: "ryzenAdj.slowLimit.label",
        label_fallback: "Short Boost TDP (W)",
        desc_key: "ryzenAdj.slowLimit.desc",
        desc_fallback: "The amount of power the CPU can draw while boost levels off.",
        min: 3,
        max: 100,
        step: 1,
        default: 10,
        converter: RyzenAdjConverter::ToThousand,
    },
];

pub fn get_option_def(arg: RyzenAdjArg) -> &'static RyzenAdjOptionDef {
    RYZEN_ADJ_OPTIONS
        .iter()
        .find(|d| d.arg == arg)
        .expect("all RyzenAdjArg variants have definitions")
}

pub fn default_preset() -> RyzenAdjOptionList {
    let mut map = BTreeMap::new();
    for def in RYZEN_ADJ_OPTIONS {
        map.insert(
            def.arg,
            RyzenAdjOptionValue {
                enabled: false,
                value: def.default,
            },
        );
    }
    map
}

pub fn value_converter(converter: RyzenAdjConverter, value: i32) -> String {
    match converter {
        RyzenAdjConverter::ToHex => {
            let v: i64 = if value < 0 {
                0xFFFF_FFFFi64 + (value as i64) * 1000 + 1
            } else {
                value as i64
            };
            format!("0x{:X}", v)
        }
        RyzenAdjConverter::RoundTen => {
            let rounded = ((value as f64 / 10.0) * 10.0).round() as i32;
            rounded.to_string()
        }
        RyzenAdjConverter::ToThousand => ((value as i64) * 1000).to_string(),
        RyzenAdjConverter::None => value.to_string(),
    }
}

pub fn create_ryzenadj_command_line(preset: &RyzenAdjOptionList) -> Vec<String> {
    let mut args = Vec::new();
    for (arg, opt_val) in preset {
        if !opt_val.enabled {
            continue;
        }
        let def = get_option_def(*arg);
        args.push(format!("{}{}", arg.as_str(), value_converter(def.converter, opt_val.value)));
    }
    args
}

pub fn is_preset_valid(preset: &RyzenAdjOptionList) -> bool {
    for (arg, opt_val) in preset {
        let def = get_option_def(*arg);
        if opt_val.value < def.min || opt_val.value > def.max {
            return false;
        }
    }
    true
}

pub fn get_ryzenadj_executable_path(custom_path: &str) -> PathBuf {
    if !custom_path.trim().is_empty() {
        return PathBuf::from(custom_path.trim());
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let candidate = dir.join("bin").join("ryzenadj.exe");
            if candidate.exists() {
                return candidate;
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        let candidate = cwd.join("bin").join("ryzenadj.exe");
        if candidate.exists() {
            return candidate;
        }
    }
    PathBuf::from("bin\\ryzenadj.exe")
}

pub fn run_ryzenadj_process(exe_path: &Path, args: &[String]) -> Result<String, String> {
    let mut cmd = Command::new(exe_path);
    cmd.args(args);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let output = cmd.output().map_err(|e| format!("Failed to spawn ryzenadj: {e}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let combined = if stderr.is_empty() {
        stdout.clone()
    } else if stdout.is_empty() {
        stderr.clone()
    } else {
        format!("{stdout}\n{stderr}")
    };

    if output.status.success() {
        if combined.is_empty() {
            Ok("no output".to_string())
        } else {
            Ok(combined)
        }
    } else {
        Err(combined)
    }
}

pub fn execute_ryzenadj_with_retry(exe_path: &Path, args: &[String], retries: u8) -> Result<String, String> {
    let mut attempts = retries.max(1);
    let mut last_err = String::new();
    while attempts > 0 {
        match run_ryzenadj_process(exe_path, args) {
            Ok(out) => return Ok(out),
            Err(e) => {
                last_err = e;
                attempts -= 1;
            }
        }
    }
    Err(last_err)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_value_converters() {
        assert_eq!(value_converter(RyzenAdjConverter::ToHex, 20), "0x14");
        assert_eq!(value_converter(RyzenAdjConverter::ToThousand, 25), "25000");
        assert_eq!(value_converter(RyzenAdjConverter::RoundTen, 405), "405");
        assert_eq!(value_converter(RyzenAdjConverter::None, 85), "85");
    }

    #[test]
    fn test_command_line_generation_and_validation() {
        let mut preset = default_preset();
        assert!(is_preset_valid(&preset));
        assert!(create_ryzenadj_command_line(&preset).is_empty());

        preset.insert(
            RyzenAdjArg::StapmLimit,
            RyzenAdjOptionValue {
                enabled: true,
                value: 25,
            },
        );
        preset.insert(
            RyzenAdjArg::TctlTemp,
            RyzenAdjOptionValue {
                enabled: true,
                value: 85,
            },
        );
        let cmd = create_ryzenadj_command_line(&preset);
        assert_eq!(cmd, vec!["--tctl-temp=85", "--stapm-limit=25000"]);

        preset.insert(
            RyzenAdjArg::TctlTemp,
            RyzenAdjOptionValue {
                enabled: true,
                value: 999,
            },
        );
        assert!(!is_preset_valid(&preset));
    }
}

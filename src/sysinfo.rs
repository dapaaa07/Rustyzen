use crate::types::{GpuControllerInfo, SysInfoState};
use sha1::{Digest, Sha1};
use std::collections::BTreeMap;

#[cfg(windows)]
use windows::{
    Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoFreeUnusedLibraries,
        CoInitializeEx, CoSetProxyBlanket, CoUninitialize, EOLE_AUTHENTICATION_CAPABILITIES,
        RPC_C_AUTHN_LEVEL_CALL, RPC_C_IMP_LEVEL_IMPERSONATE,
    },
    Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX},
    Win32::System::Variant::{VARIANT, VT_BSTR, VariantClear},
    Win32::System::Wmi::{
        IWbemClassObject, IWbemLocator, WBEM_FLAG_FORWARD_ONLY, WBEM_FLAG_RETURN_IMMEDIATELY,
        WBEM_INFINITE, WbemLocator,
    },
    core::{BSTR, PCWSTR, w},
};

#[derive(Clone)]
pub enum HashValue {
    String(String),
    Number(f64),
    Bool(bool),
    Array(Vec<HashValue>),
    Object(BTreeMap<String, HashValue>),
}

fn encode_hash_value(val: &HashValue, hasher: &mut Sha1) {
    match val {
        HashValue::String(s) => {
            let utf16_len = s.encode_utf16().count();
            hasher.update(format!("string:{utf16_len}:").as_bytes());
            hasher.update(s.as_bytes());
        }
        HashValue::Number(n) => {
            if n.fract() == 0.0 && *n >= i64::MIN as f64 && *n <= i64::MAX as f64 {
                hasher.update(format!("number:{}", *n as i64).as_bytes());
            } else {
                hasher.update(format!("number:{n}").as_bytes());
            }
        }
        HashValue::Bool(b) => {
            hasher.update(format!("bool:{b}").as_bytes());
        }
        HashValue::Array(arr) => {
            hasher.update(format!("array:{}:", arr.len()).as_bytes());
            for item in arr {
                encode_hash_value(item, hasher);
            }
        }
        HashValue::Object(map) => {
            hasher.update(format!("object:{}:", map.len()).as_bytes());
            for (k, v) in map {
                let k_len = k.encode_utf16().count();
                hasher.update(format!("string:{k_len}:").as_bytes());
                hasher.update(k.as_bytes());
                encode_hash_value(v, hasher);
            }
        }
    }
}

pub fn object_hash_sha1(map: &BTreeMap<String, HashValue>) -> String {
    let mut hasher = Sha1::new();
    encode_hash_value(&HashValue::Object(map.clone()), &mut hasher);
    let digest = hasher.finalize();
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn compute_signatures(info: &mut SysInfoState) {
    let mut permissive = BTreeMap::new();
    permissive.insert(
        "system.manufacturer".to_string(),
        HashValue::String(info.system_manufacturer.clone()),
    );
    permissive.insert(
        "system.model".to_string(),
        HashValue::String(info.system_model.clone()),
    );
    info.permissive_signature = Some(object_hash_sha1(&permissive));

    let mut controllers = Vec::new();
    for g in &info.gpu_controllers {
        let mut gm = BTreeMap::new();
        gm.insert("bus".to_string(), HashValue::String(g.bus.clone()));
        gm.insert("model".to_string(), HashValue::String(g.model.clone()));
        gm.insert("vendor".to_string(), HashValue::String(g.vendor.clone()));
        gm.insert("vram".to_string(), HashValue::Number(g.vram_mb as f64));
        gm.insert("vramDynamic".to_string(), HashValue::Bool(g.vram_dynamic));
        controllers.push(HashValue::Object(gm));
    }

    let mut strict = BTreeMap::new();
    strict.insert("cpu.brand".to_string(), HashValue::String(info.cpu_brand.clone()));
    strict.insert("cpu.cores".to_string(), HashValue::Number(info.cpu_cores as f64));
    strict.insert(
        "cpu.manufacturer".to_string(),
        HashValue::String(info.cpu_manufacturer.clone()),
    );
    strict.insert(
        "cpu.physicalCores".to_string(),
        HashValue::Number(info.cpu_physical_cores as f64),
    );
    strict.insert(
        "cpu.speedmax".to_string(),
        HashValue::String(info.cpu_speed_max.clone()),
    );
    strict.insert("gpu.controllers".to_string(), HashValue::Array(controllers));
    strict.insert(
        "mem.total".to_string(),
        HashValue::Number(info.mem_total_bytes as f64),
    );
    strict.insert(
        "system.manufacturer".to_string(),
        HashValue::String(info.system_manufacturer.clone()),
    );
    strict.insert("system.model".to_string(), HashValue::String(info.system_model.clone()));
    strict.insert(
        "system.version".to_string(),
        HashValue::String(info.system_version.clone()),
    );
    info.signature = Some(object_hash_sha1(&strict));
}

#[cfg(windows)]
unsafe fn get_prop_string(obj: &IWbemClassObject, name: PCWSTR) -> String {
    let mut val = VARIANT::default();
    let mut out = String::new();
    if unsafe { obj.Get(name, 0, &mut val, None, None) }.is_ok() {
        unsafe {
            if val.Anonymous.Anonymous.vt == VT_BSTR {
                out = val
                    .Anonymous
                    .Anonymous
                    .Anonymous
                    .bstrVal
                    .to_string()
                    .trim()
                    .to_string();
            }
            let _ = VariantClear(&mut val);
        }
    }
    out
}

#[cfg(windows)]
unsafe fn get_prop_u64(obj: &IWbemClassObject, name: PCWSTR) -> u64 {
    let mut val = VARIANT::default();
    let mut out = 0u64;
    if unsafe { obj.Get(name, 0, &mut val, None, None) }.is_ok() {
        if let Ok(n) = u64::try_from(&val) {
            out = n;
        } else if let Ok(n) = i64::try_from(&val) {
            out = n.max(0) as u64;
        } else if let Ok(n) = u32::try_from(&val) {
            out = n as u64;
        } else if unsafe { val.Anonymous.Anonymous.vt == VT_BSTR } {
            let s = unsafe { val.Anonymous.Anonymous.Anonymous.bstrVal.to_string() };
            if let Ok(n) = s.trim().parse::<u64>() {
                out = n;
            }
        }
        unsafe {
            let _ = VariantClear(&mut val);
        }
    }
    out
}

#[cfg(windows)]
pub fn collect_system_info() -> SysInfoState {
    let mut state = SysInfoState::default();

    unsafe {
        let hr_init = CoInitializeEx(None, COINIT_MULTITHREADED);
        let need_uninit = hr_init.is_ok();

        let mut mem_status = MEMORYSTATUSEX {
            dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        if GlobalMemoryStatusEx(&mut mem_status).is_ok() {
            state.mem_total_bytes = mem_status.ullTotalPhys;
        }

        let locator: Result<IWbemLocator, _> =
            CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER);
        match locator {
            Ok(loc) => {
                let ns = BSTR::from("ROOT\\CIMV2");
                match loc.ConnectServer(&ns, &BSTR::new(), &BSTR::new(), &BSTR::new(), 0, &BSTR::new(), None) {
                    Ok(svc) => {
                        let _ = CoSetProxyBlanket(
                            &svc,
                            10, // RPC_C_AUTHN_WINNT
                            0,  // RPC_C_AUTHZ_NONE
                            None,
                            RPC_C_AUTHN_LEVEL_CALL,
                            RPC_C_IMP_LEVEL_IMPERSONATE,
                            None,
                            EOLE_AUTHENTICATION_CAPABILITIES(0),
                        );

                        // Win32_ComputerSystem
                        if let Ok(enm) = svc.ExecQuery(
                            &BSTR::from("WQL"),
                            &BSTR::from("SELECT Manufacturer, Model FROM Win32_ComputerSystem"),
                            WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
                            None,
                        ) {
                            let mut objs = [None];
                            let mut ret = 0;
                            if enm.Next(WBEM_INFINITE, &mut objs, &mut ret).is_ok() && ret > 0 {
                                if let Some(obj) = &objs[0] {
                                    state.system_manufacturer = get_prop_string(obj, w!("Manufacturer"));
                                    state.system_model = get_prop_string(obj, w!("Model"));
                                }
                            }
                        }

                        // Win32_ComputerSystemProduct
                        if let Ok(enm) = svc.ExecQuery(
                            &BSTR::from("WQL"),
                            &BSTR::from("SELECT Version FROM Win32_ComputerSystemProduct"),
                            WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
                            None,
                        ) {
                            let mut objs = [None];
                            let mut ret = 0;
                            if enm.Next(WBEM_INFINITE, &mut objs, &mut ret).is_ok() && ret > 0 {
                                if let Some(obj) = &objs[0] {
                                    state.system_version = get_prop_string(obj, w!("Version"));
                                }
                            }
                        }

                        // Win32_BIOS
                        if let Ok(enm) = svc.ExecQuery(
                            &BSTR::from("WQL"),
                            &BSTR::from("SELECT SMBIOSBIOSVersion, SystemBiosMajorVersion, SystemBiosMinorVersion FROM Win32_BIOS"),
                            WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
                            None,
                        ) {
                            let mut objs = [None];
                            let mut ret = 0;
                            if enm.Next(WBEM_INFINITE, &mut objs, &mut ret).is_ok() && ret > 0 {
                                if let Some(obj) = &objs[0] {
                                    state.bios_version = get_prop_string(obj, w!("SMBIOSBIOSVersion"));
                                    let maj = get_prop_u64(obj, w!("SystemBiosMajorVersion"));
                                    let min = get_prop_u64(obj, w!("SystemBiosMinorVersion"));
                                    if maj > 0 || min > 0 {
                                        state.bios_revision = format!("{maj}.{min}");
                                    }
                                }
                            }
                        }

                        // Win32_Processor
                        if let Ok(enm) = svc.ExecQuery(
                            &BSTR::from("WQL"),
                            &BSTR::from("SELECT Manufacturer, Name, MaxClockSpeed, NumberOfCores, NumberOfLogicalProcessors FROM Win32_Processor"),
                            WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
                            None,
                        ) {
                            let mut objs = [None];
                            let mut ret = 0;
                            if enm.Next(WBEM_INFINITE, &mut objs, &mut ret).is_ok() && ret > 0 {
                                if let Some(obj) = &objs[0] {
                                    state.cpu_manufacturer = get_prop_string(obj, w!("Manufacturer"));
                                    state.cpu_brand = get_prop_string(obj, w!("Name"));
                                    let mhz = get_prop_u64(obj, w!("MaxClockSpeed"));
                                    state.cpu_speed_max = format!("{:.2}", (mhz as f64) / 1000.0);
                                    state.cpu_physical_cores = get_prop_u64(obj, w!("NumberOfCores")) as u32;
                                    state.cpu_cores = get_prop_u64(obj, w!("NumberOfLogicalProcessors")) as u32;
                                }
                            }
                        }

                        // Win32_VideoController
                        if let Ok(enm) = svc.ExecQuery(
                            &BSTR::from("WQL"),
                            &BSTR::from("SELECT AdapterCompatibility, Name, AdapterRAM, VideoMemoryType, PNPDeviceID FROM Win32_VideoController"),
                            WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
                            None,
                        ) {
                            loop {
                                let mut objs = [None];
                                let mut ret = 0;
                                if enm.Next(WBEM_INFINITE, &mut objs, &mut ret).is_err() || ret == 0 {
                                    break;
                                }
                                if let Some(obj) = &objs[0] {
                                    let vendor = get_prop_string(obj, w!("AdapterCompatibility"));
                                    let model = get_prop_string(obj, w!("Name"));
                                    let adapter_ram = get_prop_u64(obj, w!("AdapterRAM"));
                                    let vmem_type = get_prop_u64(obj, w!("VideoMemoryType"));
                                    let pnp = get_prop_string(obj, w!("PNPDeviceID"));
                                    let bus = if pnp.starts_with("PCI") { "PCI" } else { "" }.to_string();
                                    let vram_mb = adapter_ram / (1024 * 1024);
                                    let vram_dynamic = vmem_type == 2 || vram_mb == 0;
                                    state.gpu_controllers.push(GpuControllerInfo {
                                        vendor,
                                        model,
                                        vram_mb,
                                        vram_dynamic,
                                        bus,
                                    });
                                }
                            }
                        }
                    }
                    Err(e) => {
                        state.error = Some(format!("WMI ConnectServer error: {e}"));
                    }
                }
            }
            Err(e) => {
                state.error = Some(format!("WMI Locator error: {e}"));
            }
        }

        if need_uninit {
            CoFreeUnusedLibraries();
            CoUninitialize();
        }
    }

    if state.error.is_none() {
        compute_signatures(&mut state);
    }
    state.loaded = true;
    state
}

#[cfg(not(windows))]
pub fn collect_system_info() -> SysInfoState {
    let mut state = SysInfoState {
        loaded: true,
        error: Some("Unsupported platform".to_string()),
        ..Default::default()
    };
    state
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_object_hash_sha1_matches_npm_object_hash() {
        let mut map = BTreeMap::new();
        map.insert("a".to_string(), HashValue::Number(1.0));
        map.insert("b".to_string(), HashValue::String("hello".to_string()));
        let digest = object_hash_sha1(&map);
        assert_eq!(digest.len(), 40);
        // Verify deterministic against object-hash("object:2:string:1:anumber:1string:1:bstring:5:hello")
        let mut hasher = Sha1::new();
        hasher.update(b"object:2:string:1:anumber:1string:1:bstring:5:hello");
        let expected: String = hasher
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(digest, expected);
    }
}

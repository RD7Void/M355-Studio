/* Rust | device.rs | Win32 | Windows */
use std::{
    ffi::c_void,
    ptr::{null, null_mut},
};
use windows_sys::{
    Win32::{
        Devices::{
            DeviceAndDriverInstallation::{
                CM_GET_DEVICE_INTERFACE_LIST_PRESENT, CM_Get_Device_Interface_List_SizeW,
                CM_Get_Device_Interface_ListW, CR_BUFFER_SMALL, CR_SUCCESS,
            },
            HumanInterfaceDevice::{HidD_GetFeature, HidD_GetHidGuid, HidD_SetFeature},
        },
        Foundation::{CloseHandle, GENERIC_READ, GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE},
        Storage::FileSystem::{CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING},
        UI::WindowsAndMessaging::{
            SPI_GETMOUSE, SPI_GETMOUSESPEED, SPI_GETWHEELSCROLLLINES, SPI_SETMOUSE,
            SPI_SETMOUSESPEED, SPI_SETWHEELSCROLLLINES, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE,
            SystemParametersInfoW,
        },
    },
    core::GUID,
};

pub const FEATURE_COLLECTION: &str = "mi_01&col04";

pub fn interfaces() -> Result<Vec<String>, String> {
    let mut guid = GUID::default();
    unsafe { HidD_GetHidGuid(&mut guid) };
    let flags = CM_GET_DEVICE_INTERFACE_LIST_PRESENT;
    for _ in 0..3 {
        let mut length = 0;
        let result =
            unsafe { CM_Get_Device_Interface_List_SizeW(&mut length, &guid, null(), flags) };
        if result != CR_SUCCESS {
            return Err(format!("ConfigMgr 0x{result:02X}"));
        }
        let mut paths = vec![0u16; length as usize];
        let result = unsafe {
            CM_Get_Device_Interface_ListW(&guid, null(), paths.as_mut_ptr(), length, flags)
        };
        if result == CR_BUFFER_SMALL {
            continue;
        }
        if result != CR_SUCCESS {
            return Err(format!("ConfigMgr 0x{result:02X}"));
        }
        let mut matches: Vec<_> = paths
            .split(|&ch| ch == 0)
            .take_while(|path| !path.is_empty())
            .map(String::from_utf16_lossy)
            .filter(|path| path.to_ascii_lowercase().contains("vid_30fa&pid_1340"))
            .collect();
        matches.sort();
        return Ok(matches);
    }
    Err("A lista USB mudou durante a leitura. Atualize o diagnóstico.".into())
}

pub fn read_feature(path: &str) -> std::io::Result<[u8; 8]> {
    let wide: Vec<u16> = path.encode_utf16().chain([0]).collect();
    let handle = unsafe {
        CreateFileW(
            wide.as_ptr(),
            GENERIC_READ,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            null(),
            OPEN_EXISTING,
            0,
            null_mut(),
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        return Err(std::io::Error::last_os_error());
    }
    let mut report = [7, 0, 0, 0, 0, 0, 0, 0];
    let ok = unsafe { HidD_GetFeature(handle, report.as_mut_ptr().cast(), report.len() as u32) };
    let result = if ok {
        Ok(report)
    } else {
        Err(std::io::Error::last_os_error())
    };
    unsafe { CloseHandle(handle) };
    result
}

pub fn pointer() -> std::io::Result<(i32, [i32; 3])> {
    let mut speed = 0i32;
    let mut acceleration = [0i32; 3];
    let ok = unsafe {
        SystemParametersInfoW(SPI_GETMOUSESPEED, 0, (&mut speed as *mut i32).cast(), 0) != 0
            && SystemParametersInfoW(SPI_GETMOUSE, 0, acceleration.as_mut_ptr().cast(), 0) != 0
    };
    if ok {
        Ok((speed, acceleration))
    } else {
        Err(std::io::Error::last_os_error())
    }
}

pub fn apply_pointer(speed: i32, mut acceleration: [i32; 3]) -> Result<(), String> {
    let (old_speed, _) = pointer().map_err(|error| error.to_string())?;
    let flags = SPIF_UPDATEINIFILE | SPIF_SENDCHANGE;
    unsafe {
        if SystemParametersInfoW(SPI_SETMOUSESPEED, 0, speed as usize as *mut c_void, flags) == 0 {
            return Err(std::io::Error::last_os_error().to_string());
        }
        if SystemParametersInfoW(SPI_SETMOUSE, 0, acceleration.as_mut_ptr().cast(), flags) == 0 {
            let error = std::io::Error::last_os_error();
            if SystemParametersInfoW(
                SPI_SETMOUSESPEED,
                0,
                old_speed as usize as *mut c_void,
                flags,
            ) == 0
            {
                return Err(format!(
                    "{error}. A restauração da velocidade anterior também falhou."
                ));
            }
            return Err(error.to_string());
        }
    }
    Ok(())
}

pub fn wheel() -> std::io::Result<u32> {
    let mut lines = 0u32;
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETWHEELSCROLLLINES,
            0,
            (&mut lines as *mut u32).cast(),
            0,
        )
    };
    if ok != 0 {
        Ok(lines)
    } else {
        Err(std::io::Error::last_os_error())
    }
}

pub fn apply_wheel(lines: u32) -> std::io::Result<()> {
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_SETWHEELSCROLLLINES,
            lines,
            null_mut(),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    };
    if ok != 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

struct FeatureHandle(HANDLE);

impl Drop for FeatureHandle {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

const RATE_BLOCK: u8 = 0x18;
const RATE_INDEX: usize = 6;
const BLOCK_LAST_INDEX: u8 = 7;
const RATE_CODES: [u8; 4] = [0, 1, 3, 7];
pub const RATES: [u16; 4] = [1000, 500, 250, 125];

impl FeatureHandle {
    fn open() -> Result<Self, String> {
        let mut paths = interfaces()?
            .into_iter()
            .filter(|path| path.to_ascii_lowercase().contains(FEATURE_COLLECTION));
        let path = paths
            .next()
            .ok_or("Interface de configuração do M355 indisponível.")?;
        if paths.next().is_some() {
            return Err("Mais de um M355 conectado.".into());
        }
        let wide: Vec<_> = path.encode_utf16().chain([0]).collect();
        let handle = unsafe {
            CreateFileW(
                wide.as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                null(),
                OPEN_EXISTING,
                0,
                null_mut(),
            )
        };
        if handle == INVALID_HANDLE_VALUE {
            return Err(std::io::Error::last_os_error().to_string());
        }
        Ok(Self(handle))
    }

    fn send(&self, mut report: [u8; 8]) -> Result<(), String> {
        if unsafe { HidD_SetFeature(self.0, report.as_mut_ptr().cast(), 8) } {
            Ok(())
        } else {
            Err(std::io::Error::last_os_error().to_string())
        }
    }

    fn read_block(&self, address: u8) -> Result<[u8; 8], String> {
        let result = (|| {
            for i in 0..8 {
                self.send([7, 0x18, 3, i, address, 0, 0, BLOCK_LAST_INDEX])?;
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            self.send([7, 0x18, 0, 0, address, 0, 0, 0])?;
            let mut bytes = [0; 8];
            for (index, byte) in bytes.iter_mut().enumerate() {
                let mut request = [7, 0x18, 5, index as u8, address, 0, 0, BLOCK_LAST_INDEX];
                self.send(request)?;
                std::thread::sleep(std::time::Duration::from_millis(2));
                if !unsafe { HidD_GetFeature(self.0, request.as_mut_ptr().cast(), 8) } {
                    return Err(std::io::Error::last_os_error().to_string());
                }
                if request[0] != 7 {
                    return Err("O mouse devolveu outro identificador HID.".into());
                }
                *byte = request[1];
            }
            Ok(bytes)
        })();
        let reset = self.send([7, 0x18, 0, 0, 0, 0, 0, 0]);
        let bytes = result?;
        reset?;
        Ok(bytes)
    }

    fn write_block(&self, address: u8, bytes: [u8; 8]) -> Result<(), String> {
        let result = (|| {
            for (index, byte) in bytes.into_iter().enumerate() {
                self.send([7, 0x18, 3, index as u8, address, 0, byte, BLOCK_LAST_INDEX])?;
            }
            std::thread::sleep(std::time::Duration::from_millis(4));
            self.send([7, 0x18, 9, 0, address, 0, 0, BLOCK_LAST_INDEX])?;
            std::thread::sleep(std::time::Duration::from_millis(2));
            self.send([7, 0x18, 0, 0, address, 0, 0, 0])?;
            self.send([7, 0x18, 16, 0, 0, 0, 0, 0])?;
            std::thread::sleep(std::time::Duration::from_millis(5));
            Ok::<_, String>(())
        })();
        let reset = self.send([7, 0x18, 0, 0, 0, 0, 0, 0]);
        result.and(reset)
    }
}

fn polling_hz(code: u8) -> Result<u16, String> {
    RATE_CODES
        .iter()
        .position(|&value| value == (code & 0x7f))
        .map(|index| RATES[index])
        .ok_or_else(|| format!("Código de taxa USB ainda indisponível no Studio: 0x{code:02X}."))
}

pub fn polling_rate(requested: Option<u16>) -> Result<u16, String> {
    let handle = FeatureHandle::open()?;
    let original = handle.read_block(RATE_BLOCK)?;
    let Some(hz) = requested else {
        return polling_hz(original[RATE_INDEX]);
    };
    let code = RATES
        .iter()
        .position(|&rate| rate == hz)
        .ok_or("Taxa USB desconhecida.")?;
    polling_hz(original[RATE_INDEX])?;
    let mut updated = original;
    updated[RATE_INDEX] = (original[RATE_INDEX] & 0x80) | RATE_CODES[code];
    if updated == original {
        return Ok(hz);
    }
    if let Err(error) = handle.write_block(RATE_BLOCK, updated).and_then(|()| {
        if handle.read_block(RATE_BLOCK)? == updated {
            Ok(())
        } else {
            Err("O bloco relido não corresponde ao bloco enviado.".into())
        }
    }) {
        let restored = handle
            .write_block(RATE_BLOCK, original)
            .and_then(|()| handle.read_block(RATE_BLOCK));
        return Err(match restored {
            Ok(block) if block == original => {
                format!("{error} Bloco original restaurado e confirmado.")
            }
            _ => format!("{error} Não foi possível confirmar a restauração do bloco original."),
        });
    }
    Ok(hz)
}

const BUTTON_SLOTS: [usize; 9] = [0, 2, 1, 4, 3, 5, 6, 7, 8];
const BUTTON_BLOCKS: [u8; 2] = [8, 16];
pub const BUTTON_ACTIONS: [(u8, &str); 9] = [
    (33, "Clique esquerdo"),
    (34, "Clique central"),
    (35, "Clique direito"),
    (36, "Voltar"),
    (37, "Avançar"),
    (44, "DPI +"),
    (39, "DPI −"),
    (43, "Mostrar área de trabalho"),
    (41, "Disparo"),
];

pub fn buttons(requested: Option<([u8; 9], [u8; 9])>) -> Result<[u8; 9], String> {
    let handle = FeatureHandle::open()?;
    let original = [
        handle.read_block(BUTTON_BLOCKS[0])?,
        handle.read_block(BUTTON_BLOCKS[1])?,
    ];
    let current = BUTTON_SLOTS.map(|slot| original[slot / 8][slot % 8]);
    let Some((expected, desired)) = requested else {
        return Ok(current);
    };
    if expected != current {
        return Err("O mapeamento mudou. Releia o mouse antes de aplicar.".into());
    }
    if !desired.contains(&33) || !desired.contains(&35) {
        return Err("Mantenha ao menos um clique esquerdo e um direito.".into());
    }
    let mut updated = original;
    for (index, slot) in BUTTON_SLOTS.into_iter().enumerate() {
        if desired[index] != current[index]
            && !BUTTON_ACTIONS
                .iter()
                .any(|&(code, _)| code == desired[index])
        {
            return Err("Ação de botão indisponível.".into());
        }
        updated[slot / 8][slot % 8] = desired[index];
    }
    let mut touched = Vec::new();
    let apply = (|| {
        for (index, address) in BUTTON_BLOCKS.into_iter().enumerate() {
            if updated[index] == original[index] {
                continue;
            }
            touched.push(index);
            handle.write_block(address, updated[index])?;
            if handle.read_block(address)? != updated[index] {
                return Err("A releitura do mapeamento diferiu do bloco enviado.".to_owned());
            }
        }
        Ok(())
    })();
    if let Err(error) = apply {
        let mut restored = true;
        for index in touched.into_iter().rev() {
            let address = BUTTON_BLOCKS[index];
            let result = handle
                .write_block(address, original[index])
                .and_then(|()| handle.read_block(address));
            restored &= result.is_ok_and(|value| value == original[index]);
        }
        return Err(if restored {
            format!("{error} Mapeamento anterior restaurado.")
        } else {
            format!("{error} A restauração do mapeamento anterior não foi confirmada.")
        });
    }
    Ok(desired)
}

// The legacy slider omits report code 11 (between 2000 and 2400 DPI).
pub const DPI_STEPS: [(u8, u16); 17] = [
    (1, 200),
    (2, 400),
    (3, 600),
    (4, 800),
    (5, 1000),
    (6, 1200),
    (7, 1400),
    (8, 1600),
    (9, 1800),
    (10, 2000),
    (12, 2400),
    (13, 3200),
    (14, 4000),
    (15, 4800),
    (16, 5600),
    (17, 6400),
    (18, 7200),
];

#[derive(Clone, Copy, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct Dpi {
    pub codes: [u8; 4],
    pub enabled: u8,
    pub active: u8,
}

impl Default for Dpi {
    fn default() -> Self {
        Self {
            codes: [6, 12, 15, 18],
            enabled: 15,
            active: 0,
        }
    }
}

impl Dpi {
    fn decode(blocks: [[u8; 8]; 2]) -> Self {
        let codes = std::array::from_fn(|index| {
            let shift = if index % 2 == 0 { 4 } else { 0 };
            let nibble = (blocks[0][5 + index / 2] >> shift) & 15;
            nibble | (((blocks[0][3] >> index) & 1) << 4)
        });
        Self {
            codes,
            enabled: blocks[1][1] & 15,
            active: blocks[1][0] & 7,
        }
    }

    fn encode(self, previous: Self, blocks: &mut [[u8; 8]; 2]) -> Result<(), String> {
        if self.enabled == 0
            || self.enabled > 15
            || self.active >= 4
            || self.enabled & (1 << self.active) == 0
        {
            return Err("Select an enabled DPI stage.".into());
        }
        for (index, code) in self.codes.into_iter().enumerate() {
            if code == previous.codes[index] {
                continue;
            }
            if !DPI_STEPS.iter().any(|&(value, _)| value == code) {
                return Err("Unsupported DPI step.".into());
            }
            let high_mask = 1 << index;
            blocks[0][3] = (blocks[0][3] & !high_mask) | ((code >> 4) << index);
            let shift = if index % 2 == 0 { 4 } else { 0 };
            let byte = &mut blocks[0][5 + index / 2];
            *byte = (*byte & !(15 << shift)) | ((code & 15) << shift);
        }
        blocks[1][0] = (blocks[1][0] & !7) | self.active;
        blocks[1][1] = (blocks[1][1] & !15) | self.enabled;
        Ok(())
    }
}

pub fn advanced_values(requested: Option<(u16, Dpi)>) -> Result<(u16, Dpi), String> {
    let handle = FeatureHandle::open()?;
    let addresses = [0x10, RATE_BLOCK];
    let before = [
        handle.read_block(addresses[0])?,
        handle.read_block(addresses[1])?,
    ];
    let fire = u16::from_le_bytes([before[1][2], before[1][3]]).saturating_mul(8);
    let dpi = Dpi::decode(before);
    let Some((next_fire, next_dpi)) = requested else {
        return Ok((fire, dpi));
    };
    if [
        handle.read_block(addresses[0])?,
        handle.read_block(addresses[1])?,
    ] != before
    {
        return Err("The DPI settings changed during the read. Try applying again.".into());
    }
    let mut after = before;
    if next_fire != fire {
        if !(8..=296).contains(&next_fire) || !next_fire.is_multiple_of(8) {
            return Err("Fire speed must be 8–296 ms in increments of 8 ms.".into());
        }
        let [lo, hi] = (next_fire / 8).to_le_bytes();
        after[1][2] = lo;
        after[1][3] = hi;
    }
    if next_dpi != dpi {
        next_dpi.encode(dpi, &mut after)?;
    }
    let mut touched = Vec::new();
    let result = (|| {
        for (index, address) in addresses.into_iter().enumerate() {
            if after[index] == before[index] {
                continue;
            }
            touched.push(index);
            handle.write_block(address, after[index])?;
            if handle.read_block(address)? != after[index] {
                return Err("Advanced setting read-back mismatch.".to_owned());
            }
        }
        Ok(())
    })();
    if let Err(error) = result {
        let mut restored = false;
        for _ in 0..3 {
            restored = true;
            for &index in touched.iter().rev() {
                let address = addresses[index];
                let result = handle
                    .write_block(address, before[index])
                    .and_then(|()| handle.read_block(address));
                restored &= result.is_ok_and(|value| value == before[index]);
            }
            if restored {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        return Err(format!("{error} Restoration confirmed: {restored}."));
    }
    Ok((next_fire, next_dpi))
}

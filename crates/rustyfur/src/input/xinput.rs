use super::GamepadState;
use glam::Vec2;

#[repr(C)]
#[derive(Default)]
struct XInputState {
    packet: u32,
    buttons: u16,
    left_trigger: u8,
    right_trigger: u8,
    left_x: i16,
    left_y: i16,
    right_x: i16,
    right_y: i16,
}

#[link(name = "Xinput9_1_0")]
extern "system" {
    fn XInputGetState(slot: u32, state: *mut XInputState) -> u32;
}

fn poll(slot: u32) -> Option<GamepadState> {
    sample(slot).map(|p| p.0)
}
pub(super) fn sample(slot: u32) -> Option<(GamepadState, GamepadState)> {
    let mut state = XInputState::default();
    // The state is writable for the duration of the call and matches XINPUT_STATE.
    let error = unsafe { XInputGetState(slot, &mut state) };
    if error != 0 {
        return None;
    }
    let state_filtered = GamepadState {
        buttons: state.buttons,
        left_trigger: f32::from(state.left_trigger) / 255.0,
        right_trigger: f32::from(state.right_trigger) / 255.0,
        left_stick: stick(state.left_x, state.left_y, 7849.0),
        right_stick: stick(state.right_x, state.right_y, 8689.0),
    };

    let raw = GamepadState {
        left_stick: Vec2::new(raw_axis(state.left_x), raw_axis(state.left_y)),
        right_stick: Vec2::new(raw_axis(state.right_x), raw_axis(state.right_y)),
        ..state_filtered
    };
    Some((state_filtered, raw))
}

fn raw_axis(v: i16) -> f32 {
    (f32::from(v) / 32767.).max(-1.)
}

fn stick(x: i16, y: i16, deadzone: f32) -> Vec2 {
    let axis = Vec2::new(f32::from(x), f32::from(y));
    let length = axis.length();
    if length <= deadzone {
        return Vec2::ZERO;
    }
    axis / length * ((length - deadzone) / (32767.0 - deadzone)).min(1.0)
}

fn product_name(vendor: u16, product: u16) -> Option<String> {
    use windows_sys::Win32::System::Registry::{
        RegGetValueW, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ,
    };
    // WinMM returns the driver's generic name even for identified HID devices.
    // Unity uses the Xbox Bluetooth profile for Microsoft's 02E0 device.
    if (vendor, product) == (0x045e, 0x02e0) {
        return Some("Xbox Bluetooth Gamepad".into());
    }
    let path: Vec<u16> = format!(
        r"System\CurrentControlSet\Control\MediaProperties\PrivateProperties\Joystick\OEM\VID_{vendor:04X}&PID_{product:04X}"
    ).encode_utf16().chain([0]).collect();
    for root in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
        let mut buf = [0u16; 512];
        let mut bytes = std::mem::size_of_val(&buf) as u32;
        // Both keys are predefined. The path is NUL terminated and the
        // buffer is writable for the byte count passed to RegGetValueW.
        let status = unsafe {
            RegGetValueW(
                root,
                path.as_ptr(),
                windows_sys::core::w!("OEMName"),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                buf.as_mut_ptr().cast(),
                &mut bytes,
            )
        };
        if status == 0 && buf[0] != 0 {
            let end = buf.iter().position(|&n| n == 0).unwrap_or(buf.len());
            return Some(String::from_utf16_lossy(&buf[..end]));
        }
    }
    None
}

pub(super) fn joystick_names() -> Vec<String> {
    use windows_sys::Win32::Media::Multimedia::{joyGetDevCapsW, JOYCAPSW};
    // Use the same slot and connectivity check as the legacy button path.
    super::slot_names((0..16).map(|id| {
        if position(id).is_none() {
            return (id < 4 && poll(id).is_some()).then(|| "XInput Controller".to_owned());
        }
        let mut caps = JOYCAPSW::default();
        // The caller owns the fixed-size output buffer for the whole call.
        if unsafe {
            joyGetDevCapsW(
                id as usize,
                &mut caps,
                std::mem::size_of::<JOYCAPSW>() as u32,
            )
        } != 0
        {
            return Some(String::new());
        }
        if let Some(name) = product_name(caps.wMid, caps.wPid) {
            return Some(name);
        }
        let name = caps.szPname;
        Some(String::from_utf16_lossy(
            &name[..name.iter().position(|&n| n == 0).unwrap_or(name.len())],
        ))
    }))
}

fn position(slot: u32) -> Option<windows_sys::Win32::Media::Multimedia::JOYINFOEX> {
    use windows_sys::Win32::Media::Multimedia::{
        joyGetPosEx, JOYINFOEX, JOY_RETURNBUTTONS, JOY_RETURNR, JOY_RETURNU, JOY_RETURNV,
        JOY_RETURNX, JOY_RETURNY, JOY_RETURNZ,
    };
    let mut state = JOYINFOEX {
        dwSize: std::mem::size_of::<JOYINFOEX>() as u32,
        dwFlags: (JOY_RETURNBUTTONS
            | JOY_RETURNX
            | JOY_RETURNY
            | JOY_RETURNZ
            | JOY_RETURNR
            | JOY_RETURNU
            | JOY_RETURNV) as u32,
        ..Default::default()
    };
    // WinMM returns calibrated unsigned positions and a button bitset in
    // a caller-owned JOYINFOEX. Y increases downwards on this backend.
    if unsafe { joyGetPosEx(slot, &mut state) } != 0 {
        return None;
    }
    Some(state)
}

pub(super) fn legacy_sample(slot: u32) -> Option<(u32, GamepadState)> {
    use windows_sys::Win32::Media::Multimedia::{joyGetDevCapsW, JOYCAPSW};
    let state = position(slot)?;
    let mut caps = JOYCAPSW::default();
    // The buffer remains valid for the entire synchronous call.
    if unsafe {
        joyGetDevCapsW(
            slot as usize,
            &mut caps,
            std::mem::size_of::<JOYCAPSW>() as u32,
        )
    } != 0
    {
        caps = JOYCAPSW {
            wXmax: 65535,
            wYmax: 65535,
            ..Default::default()
        };
    }
    Some((state.dwButtons, calibrated(state, caps)))
}

fn calibrated(
    state: windows_sys::Win32::Media::Multimedia::JOYINFOEX,
    caps: windows_sys::Win32::Media::Multimedia::JOYCAPSW,
) -> GamepadState {
    use windows_sys::Win32::Media::Multimedia::{
        JOYCAPS_HASR, JOYCAPS_HASU, JOYCAPS_HASV, JOYCAPS_HASZ,
    };
    let axis = |v: u32, min: u32, max: u32| super::legacy_axis(v.into(), min.into(), max.into());
    let trigger = |v: u32, min: u32, max: u32| {
        if max > min {
            v.clamp(min, max).saturating_sub(min) as f32 / (max - min) as f32
        } else {
            0.
        }
    };
    let mut pad = GamepadState {
        left_stick: Vec2::new(
            axis(state.dwXpos, caps.wXmin, caps.wXmax),
            -axis(state.dwYpos, caps.wYmin, caps.wYmax),
        ),
        ..Default::default()
    };
    if caps.wCaps & JOYCAPS_HASZ != 0 {
        pad.right_stick.x = axis(state.dwZpos, caps.wZmin, caps.wZmax);
    }
    if caps.wCaps & JOYCAPS_HASR != 0 {
        pad.right_stick.y = -axis(state.dwRpos, caps.wRmin, caps.wRmax);
    }
    if caps.wCaps & JOYCAPS_HASU != 0 {
        pad.left_trigger = trigger(state.dwUpos, caps.wUmin, caps.wUmax);
    }
    if caps.wCaps & JOYCAPS_HASV != 0 {
        pad.right_trigger = trigger(state.dwVpos, caps.wVmin, caps.wVmax);
    }
    pad
}

#[test]
fn driver_ranges_and_sparse_optional_axes() {
    use windows_sys::Win32::Media::Multimedia::{JOYCAPSW, JOYCAPS_HASR, JOYCAPS_HASV, JOYINFOEX};
    let caps = JOYCAPSW {
        wCaps: JOYCAPS_HASR | JOYCAPS_HASV,
        wXmin: 100,
        wXmax: 900,
        wYmax: 255,
        wZmax: 1023,
        wRmax: 100,
        wUmax: 1,
        wVmin: 20,
        wVmax: 100,
        ..Default::default()
    };
    let raw = JOYINFOEX {
        dwXpos: 700,
        dwYpos: 128,
        dwZpos: 1023,
        dwRpos: 101,
        dwUpos: 1,
        dwVpos: 40,
        ..Default::default()
    };
    let pad = calibrated(raw, caps);
    assert_eq!(pad.left_stick, Vec2::new(0.5, 0.));
    assert_eq!(pad.right_stick, Vec2::new(0., -1.));
    assert_eq!((pad.left_trigger, pad.right_trigger), (0., 0.25));
}

#[test]
fn unity_player_legacy_stick_samples() {
    use crate::input::{named::NamedInput2D, Input};
    use crate::project_data::InputMaps;
    let maps = InputMaps::default();
    let mut input = Input::default();
    let mut named = NamedInput2D::default();
    let mut count = 0;
    for line in include_str!("unity_legacy_stick.txt").lines() {
        let mut values = line.split_whitespace();
        let mut axis = || raw_axis(values.next().unwrap().parse().unwrap());
        input.legacy_axes[0] = Some(GamepadState {
            left_stick: Vec2::new(axis(), axis()),
            ..Default::default()
        });
        named.update(&input, &maps, None, 1. / 60.);
        for actual in [
            named.axis_raw("Horizontal"),
            named.axis_raw("Vertical"),
            named.axis("Horizontal"),
            named.axis("Vertical"),
        ] {
            let expected = values.next().unwrap().parse::<f32>().unwrap();
            assert!((actual - expected).abs() < 2e-6, "{line} -> {actual}");
        }
        count += 1;
    }
    assert!(count >= 1400);
    assert_eq!(
        product_name(0x045e, 0x02e0).as_deref(),
        Some("Xbox Bluetooth Gamepad")
    );
    println!(
        "Unity stick samples {count}, current devices {:?}",
        joystick_names()
    );
}

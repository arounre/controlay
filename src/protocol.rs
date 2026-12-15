use vigem_rust::{Ds4ButtonFlags, Ds4Dpad, Ds4Report, Ds4SpecialButton, X360Button, X360Report};

use crate::config::RawDeadzone;

pub const PKT_STATE: u8 = 0x01;
pub const PKT_BATTERY: u8 = 0x02;

/// Length of a `PKT_STATE` datagram without touchpad data.
pub const PKT_STATE_BASE_LEN: usize = 14;

/// Length of a `PKT_STATE` datagram that carries the touchpad flag byte.
const PKT_STATE_TOUCH_LEN: usize = 15;

/// Offset of the optional touchpad flag byte, appended after the base packet.
const PKT_TOUCH_FLAGS_OFFSET: usize = 14;

/// Set while the DS4 touchpad click is held.
const TOUCH_FLAG_CLICK: u8 = 0x01;

#[inline]
fn scale_axis(val: i16, invert: bool) -> u8 {
    let scaled = ((val as i32 + 32768) >> 8) as u8;
    if invert { !scaled } else { scaled }
}

pub fn get_empty_x360_report() -> X360Report {
    X360Report::default()
}

pub fn get_empty_ds4_report() -> Ds4Report {
    let mut report = Ds4Report::default();

    // Neutral stick positions are 128 for ds4
    report.thumb_lx = 128;
    report.thumb_ly = 128;
    report.thumb_rx = 128;
    report.thumb_ry = 128;
    report.set_dpad(Ds4Dpad::Neutral);

    report
}

pub fn parse_ds4_state(data: &[u8], deadzone: &RawDeadzone) -> Ds4Report {
    let mut gamepad = Ds4Report::default();
    let x360 = X360Button::from_bits_retain(u16::from_le_bytes([data[0], data[1]]));

    let mut ds4_btns = Ds4ButtonFlags::empty();

    if x360.contains(X360Button::A) {
        ds4_btns |= Ds4ButtonFlags::CROSS;
    }
    if x360.contains(X360Button::B) {
        ds4_btns |= Ds4ButtonFlags::CIRCLE;
    }
    if x360.contains(X360Button::X) {
        ds4_btns |= Ds4ButtonFlags::SQUARE;
    }
    if x360.contains(X360Button::Y) {
        ds4_btns |= Ds4ButtonFlags::TRIANGLE;
    }
    if x360.contains(X360Button::LEFT_SHOULDER) {
        ds4_btns |= Ds4ButtonFlags::SHOULDER_LEFT;
    }
    if x360.contains(X360Button::RIGHT_SHOULDER) {
        ds4_btns |= Ds4ButtonFlags::SHOULDER_RIGHT;
    }
    if x360.contains(X360Button::LEFT_THUMB) {
        ds4_btns |= Ds4ButtonFlags::THUMB_LEFT;
    }
    if x360.contains(X360Button::RIGHT_THUMB) {
        ds4_btns |= Ds4ButtonFlags::THUMB_RIGHT;
    }
    if x360.contains(X360Button::START) {
        ds4_btns |= Ds4ButtonFlags::OPTIONS;
    }
    if x360.contains(X360Button::BACK) {
        ds4_btns |= Ds4ButtonFlags::SHARE;
    }

    // Ds4Buttons preserves the D-pad nibble when OR-ing flag bits.
    gamepad.buttons |= ds4_btns;

    if x360.contains(X360Button::GUIDE) {
        gamepad.special |= Ds4SpecialButton::PS;
    }

    gamepad.set_dpad(
        match (
            x360.contains(X360Button::DPAD_UP),
            x360.contains(X360Button::DPAD_DOWN),
            x360.contains(X360Button::DPAD_LEFT),
            x360.contains(X360Button::DPAD_RIGHT),
        ) {
            (true, _, false, true) => Ds4Dpad::NorthEast,
            (true, _, true, false) => Ds4Dpad::NorthWest,
            (true, _, false, false) => Ds4Dpad::North,
            (false, true, false, true) => Ds4Dpad::SouthEast,
            (false, true, true, false) => Ds4Dpad::SouthWest,
            (false, true, false, false) => Ds4Dpad::South,
            (false, false, false, true) => Ds4Dpad::East,
            (false, false, true, false) => Ds4Dpad::West,
            _ => Ds4Dpad::Neutral,
        },
    );

    gamepad.trigger_left = data[2];
    gamepad.trigger_right = data[3];

    gamepad.thumb_lx = scale_axis(
        deadzone.apply(i16::from_le_bytes([data[4], data[5]])),
        false,
    );
    gamepad.thumb_ly = scale_axis(deadzone.apply(i16::from_le_bytes([data[6], data[7]])), true);
    gamepad.thumb_rx = scale_axis(
        deadzone.apply(i16::from_le_bytes([data[8], data[9]])),
        false,
    );
    gamepad.thumb_ry = scale_axis(
        deadzone.apply(i16::from_le_bytes([data[10], data[11]])),
        true,
    );

    gamepad
}

pub fn parse_x360_state(data: &[u8], deadzone: &RawDeadzone) -> X360Report {
    let read_axis = |offset: usize| -> i16 {
        deadzone.apply(i16::from_le_bytes([data[offset], data[offset + 1]]))
    };

    X360Report {
        buttons: X360Button::from_bits_retain(u16::from_le_bytes([data[0], data[1]])),
        left_trigger: data[2],
        right_trigger: data[3],
        thumb_lx: read_axis(4),
        thumb_ly: read_axis(6),
        thumb_rx: read_axis(8),
        thumb_ry: read_axis(10),
    }
}

/// Reads the optional touchpad flag byte from a `PKT_STATE` datagram.
///
/// Older clients send 14-byte packets with no flag byte, which always report
/// `false`. Only bit 0 is defined; reserved bits are ignored. The slice must be
/// trimmed to the datagram's real length, with no receive-buffer padding.
pub fn parse_touch_click(packet: &[u8]) -> bool {
    if packet.len() < PKT_STATE_TOUCH_LEN {
        return false;
    }

    packet[PKT_TOUCH_FLAGS_OFFSET] & TOUCH_FLAG_CLICK != 0
}

/// Applies the touchpad click state to a DS4 report.
///
/// The flag is a level, and the driver consumes full snapshots, so a held click
/// stays down as long as each packet keeps reporting it.
pub fn apply_touch_click(report: &mut Ds4Report, click: bool) {
    if click {
        report.special |= Ds4SpecialButton::TOUCHPAD;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{DeadzoneConfig, RawDeadzone};

    fn packet(len: usize) -> Vec<u8> {
        let mut packet = vec![0u8; len];
        if !packet.is_empty() {
            packet[0] = PKT_STATE;
        }
        packet
    }

    fn deadzone() -> RawDeadzone {
        RawDeadzone::from(DeadzoneConfig::default())
    }

    #[test]
    fn old_packet_reports_no_touch_click() {
        assert!(!parse_touch_click(&packet(PKT_STATE_BASE_LEN)));
    }

    #[test]
    fn clear_flag_reports_no_touch_click() {
        let mut packet = packet(PKT_STATE_TOUCH_LEN);
        packet[PKT_TOUCH_FLAGS_OFFSET] = 0x00;
        assert!(!parse_touch_click(&packet));
    }

    #[test]
    fn click_flag_reports_held() {
        let mut packet = packet(PKT_STATE_TOUCH_LEN);
        packet[PKT_TOUCH_FLAGS_OFFSET] = TOUCH_FLAG_CLICK;
        assert!(parse_touch_click(&packet));
    }

    #[test]
    fn reserved_flag_bits_are_ignored() {
        let mut packet = packet(PKT_STATE_TOUCH_LEN);

        packet[PKT_TOUCH_FLAGS_OFFSET] = 0xFE;
        assert!(!parse_touch_click(&packet));

        packet[PKT_TOUCH_FLAGS_OFFSET] = 0xFF;
        assert!(parse_touch_click(&packet));
    }

    #[test]
    fn trailing_bytes_do_not_hide_the_flag() {
        let mut packet = packet(20);
        packet[PKT_TOUCH_FLAGS_OFFSET] = TOUCH_FLAG_CLICK;
        assert!(parse_touch_click(&packet));
    }

    #[test]
    fn short_packets_are_not_held() {
        for len in 0..PKT_STATE_TOUCH_LEN {
            assert!(
                !parse_touch_click(&packet(len)),
                "len {len} must not be held"
            );
        }
    }

    #[test]
    fn padded_buffer_without_a_flag_is_not_held() {
        assert!(!parse_touch_click(&[0u8; 64]));
    }

    #[test]
    fn touch_click_sets_the_touchpad_bit() {
        let mut report = get_empty_ds4_report();
        apply_touch_click(&mut report, true);
        assert!(report.special.contains(Ds4SpecialButton::TOUCHPAD));
    }

    #[test]
    fn released_state_does_not_set_the_touchpad_bit() {
        let mut report = get_empty_ds4_report();
        apply_touch_click(&mut report, false);
        assert!(!report.special.contains(Ds4SpecialButton::TOUCHPAD));
    }

    #[test]
    fn touch_click_preserves_the_ps_button() {
        let mut report = get_empty_ds4_report();
        report.special |= Ds4SpecialButton::PS;

        apply_touch_click(&mut report, true);

        assert!(report.special.contains(Ds4SpecialButton::PS));
        assert!(report.special.contains(Ds4SpecialButton::TOUCHPAD));
    }

    #[test]
    fn base_state_parsing_ignores_the_touch_flag() {
        let mut packet = packet(PKT_STATE_BASE_LEN);
        packet[2..4].copy_from_slice(&X360Button::GUIDE.bits().to_le_bytes());

        let report = parse_ds4_state(&packet[2..], &deadzone());

        assert!(report.special.contains(Ds4SpecialButton::PS));
        assert!(!report.special.contains(Ds4SpecialButton::TOUCHPAD));
    }
}

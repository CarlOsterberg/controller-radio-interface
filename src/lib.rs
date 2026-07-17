#![no_std]

//! Wire format for Xbox controller input, shared between the transmitting
//! side (reads evdev, calls `serialize`) and the receiving side (reads the
//! radio, calls `deserialize`).
//!
//! Layout (little-endian, 17 bytes):
//!   [0]      version       u8  (see `FORMAT_VERSION`)
//!   [1..3]   left_x        i16
//!   [3..5]   left_y        i16
//!   [5..7]   right_x       i16
//!   [7..9]   right_y       i16
//!   [9..11]  left_trigger  i16
//!   [11..13] right_trigger i16
//!   [13]     dpad_x        i8  (-1 / 0 / 1)
//!   [14]     dpad_y        i8  (-1 / 0 / 1)
//!   [15..17] buttons       u16 bitmask (see `Button::bit`)
//!
//! Physical layout, and which `Button`/`Axis` variant each control reports:
//!
//! ```text
//!
//!             ┌────────────────────────────────────────────────┐
//!             │  LB                                        RB  │   Button::LeftBumper / RightBumper
//!             │  LT )                                    ( RT  │   Axis::LeftTrigger / RightTrigger  (i16, pressure)
//!             │                                                │
//! D-Pad:      │      ▲       Select         Start       Y      │   Button::Select / Start
//! Axis::DPadX │   ◀     ▶                            X     B   │   Button::North / West / East / South
//! / DPadY     │      ▼                                  A      │
//! (-1/0/1)    │             (●)                (●)             │   Axis::LeftStickX/Y, RightStickX/Y (i16)
//!             └────────────────────────────────────────────────┘
//!                LeftStick, click=       RightStick, click=
//!                Button::LeftThumb       Button::RightThumb
//!                stick click = Button::LeftThumb/RightThumb
//! ```

#[cfg(test)]
extern crate std;

pub const PACKET_SIZE: usize = 17;

/// Wire format version. Bump this whenever the byte layout changes;
/// `deserialize` rejects any buffer whose version byte doesn't match.
pub const FORMAT_VERSION: u8 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Button {
    South,
    East,
    North,
    West,
    LeftBumper,
    RightBumper,
    Start,
    Select,
    LeftThumb,
    RightThumb,
}

impl Button {
    pub const ALL: [Button; 10] = [
        Button::South,
        Button::East,
        Button::North,
        Button::West,
        Button::LeftBumper,
        Button::RightBumper,
        Button::Start,
        Button::Select,
        Button::LeftThumb,
        Button::RightThumb,
    ];

    fn bit(self) -> u16 {
        1 << match self {
            Button::South => 0,
            Button::East => 1,
            Button::North => 2,
            Button::West => 3,
            Button::LeftBumper => 4,
            Button::RightBumper => 5,
            Button::Start => 6,
            Button::Select => 7,
            Button::LeftThumb => 8,
            Button::RightThumb => 9,
        }
    }
}

impl core::fmt::Display for Button {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Button::South => "A",
            Button::East => "B",
            Button::North => "Y",
            Button::West => "X",
            Button::LeftBumper => "LB",
            Button::RightBumper => "RB",
            Button::Start => "Start",
            Button::Select => "Select",
            Button::LeftThumb => "L3",
            Button::RightThumb => "R3",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Axis {
    LeftStickX,
    LeftStickY,
    RightStickX,
    RightStickY,
    LeftTrigger,
    RightTrigger,
    DPadX,
    DPadY,
}

/// One field of a `ControllerState`, sized for matching:
///
/// ```
/// use controller_radio_interface::{ControllerField, Button};
///
/// let field = ControllerField::Button(Button::South, true);
/// match field {
///     ControllerField::Button(Button::South, true) => {}
///     ControllerField::LeftStick(_x, _y) => {}
///     _ => {}
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ControllerField {
    LeftStick(i16, i16),
    RightStick(i16, i16),
    LeftTrigger(i16),
    RightTrigger(i16),
    DPad(i8, i8),
    Button(Button, bool),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum DeserializeError {
    TooShort { expected: usize, got: usize },
    UnsupportedVersion { expected: u8, got: u8 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct ControllerState {
    left_x: i16,
    left_y: i16,
    right_x: i16,
    right_y: i16,
    left_trigger: i16,
    right_trigger: i16,
    dpad_x: i8,
    dpad_y: i8,
    buttons: u16,
}

impl ControllerState {
    pub fn new() -> ControllerState {
        ControllerState
        {
            left_x: 0,
            left_y: 0,
            right_x: 0,
            right_y: 0,
            left_trigger: 0,
            right_trigger: 0,
            dpad_x: 0,
            dpad_y: 0,
            buttons: 0,
        }
    }

    pub fn set_axis(&mut self, axis: Axis, value: i16) {
        match axis {
            Axis::LeftStickX => self.left_x = value,
            Axis::LeftStickY => self.left_y = value,
            Axis::RightStickX => self.right_x = value,
            Axis::RightStickY => self.right_y = value,
            Axis::LeftTrigger => self.left_trigger = value,
            Axis::RightTrigger => self.right_trigger = value,
            Axis::DPadX => self.dpad_x = value as i8,
            Axis::DPadY => self.dpad_y = value as i8,
        }
    }

    pub fn set_button(&mut self, button: Button, pressed: bool) {
        if pressed {
            self.buttons |= button.bit();
        } else {
            self.buttons &= !button.bit();
        }
    }

    pub fn is_pressed(&self, button: Button) -> bool {
        self.buttons & button.bit() != 0
    }

    /// Every field of the state, for matching over with a `for` loop.
    pub fn fields(&self) -> impl Iterator<Item = ControllerField> + '_ {
        let sticks = [
            ControllerField::LeftStick(self.left_x, self.left_y),
            ControllerField::RightStick(self.right_x, self.right_y),
            ControllerField::LeftTrigger(self.left_trigger),
            ControllerField::RightTrigger(self.right_trigger),
            ControllerField::DPad(self.dpad_x, self.dpad_y),
        ];
        sticks
            .into_iter()
            .chain(Button::ALL.map(|b| ControllerField::Button(b, self.is_pressed(b))))
    }

    pub fn serialize(&self) -> [u8; PACKET_SIZE] {
        let mut buf = [0u8; PACKET_SIZE];
        buf[0] = FORMAT_VERSION;
        let axes = [
            self.left_x,
            self.left_y,
            self.right_x,
            self.right_y,
            self.left_trigger,
            self.right_trigger,
        ];
        for (i, v) in axes.iter().enumerate() {
            buf[1 + i * 2..1 + i * 2 + 2].copy_from_slice(&v.to_le_bytes());
        }
        buf[13] = self.dpad_x as u8;
        buf[14] = self.dpad_y as u8;
        buf[15..17].copy_from_slice(&self.buttons.to_le_bytes());
        buf
    }

    /// Reads the first [`PACKET_SIZE`] bytes of `buf`; trailing bytes (e.g.
    /// radio payload padding) are ignored. Rejects buffers whose version
    /// byte doesn't match [`FORMAT_VERSION`].
    pub fn deserialize(buf: &[u8]) -> Result<Self, DeserializeError> {
        if buf.len() < PACKET_SIZE {
            return Err(DeserializeError::TooShort {
                expected: PACKET_SIZE,
                got: buf.len(),
            });
        }
        if buf[0] != FORMAT_VERSION {
            return Err(DeserializeError::UnsupportedVersion {
                expected: FORMAT_VERSION,
                got: buf[0],
            });
        }
        let axis = |i: usize| i16::from_le_bytes([buf[1 + i * 2], buf[1 + i * 2 + 1]]);
        Ok(ControllerState {
            left_x: axis(0),
            left_y: axis(1),
            right_x: axis(2),
            right_y: axis(3),
            left_trigger: axis(4),
            right_trigger: axis(5),
            dpad_x: buf[13] as i8,
            dpad_y: buf[14] as i8,
            buttons: u16::from_le_bytes([buf[15], buf[16]]),
        })
    }
}

impl core::fmt::Display for ControllerState {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "LStick=({}, {}) RStick=({}, {}) LT={} RT={} DPad=({}, {}) Buttons=[",
            self.left_x,
            self.left_y,
            self.right_x,
            self.right_y,
            self.left_trigger,
            self.right_trigger,
            self.dpad_x,
            self.dpad_y,
        )?;
        let mut pressed = Button::ALL.into_iter().filter(|&b| self.is_pressed(b));
        if let Some(first) = pressed.next() {
            write!(f, "{first}")?;
            for button in pressed {
                write!(f, ",{button}")?;
            }
        }
        write!(f, "]")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::string::ToString;

    #[test]
    fn roundtrip() {
        let mut state = ControllerState::default();
        state.set_axis(Axis::LeftStickX, -12345);
        state.set_axis(Axis::RightTrigger, 32000);
        state.set_axis(Axis::DPadY, -1);
        state.set_button(Button::South, true);
        state.set_button(Button::Start, true);

        let bytes = state.serialize();
        let back = ControllerState::deserialize(&bytes).unwrap();
        assert_eq!(state, back);
    }

    #[test]
    fn roundtrip_ignores_trailing_padding() {
        let state = ControllerState::default();
        let mut padded = [0u8; 32];
        padded[..PACKET_SIZE].copy_from_slice(&state.serialize());
        assert_eq!(ControllerState::deserialize(&padded).unwrap(), state);
    }

    #[test]
    fn deserialize_rejects_short_buffer() {
        let err = ControllerState::deserialize(&[0u8; 4]).unwrap_err();
        assert_eq!(
            err,
            DeserializeError::TooShort { expected: PACKET_SIZE, got: 4 }
        );
    }

    #[test]
    fn deserialize_rejects_unsupported_version() {
        let mut bytes = ControllerState::default().serialize();
        bytes[0] = FORMAT_VERSION + 1;
        let err = ControllerState::deserialize(&bytes).unwrap_err();
        assert_eq!(
            err,
            DeserializeError::UnsupportedVersion { expected: FORMAT_VERSION, got: FORMAT_VERSION + 1 }
        );
    }

    #[test]
    fn display_lists_pressed_buttons_by_name() {
        let mut state = ControllerState::default();
        state.set_axis(Axis::LeftStickX, 100);
        state.set_button(Button::South, true);
        state.set_button(Button::Start, true);

        let text = state.to_string();
        assert!(text.contains("LStick=(100, 0)"));
        assert!(text.contains("Buttons=[A,Start]"));
    }

    #[test]
    fn buttons_are_independent_bits() {
        let mut state = ControllerState::default();
        state.set_button(Button::South, true);
        state.set_button(Button::East, true);
        state.set_button(Button::South, false);

        assert!(!state.is_pressed(Button::South));
        assert!(state.is_pressed(Button::East));
    }

    #[test]
    fn fields_match_ergonomically() {
        let mut state = ControllerState::default();
        state.set_axis(Axis::LeftStickX, 100);
        state.set_button(Button::South, true);

        let mut saw_left_stick = false;
        let mut saw_south_pressed = false;
        for field in state.fields() {
            match field {
                ControllerField::LeftStick(x, _y) => {
                    saw_left_stick = true;
                    assert_eq!(x, 100);
                }
                ControllerField::Button(Button::South, true) => saw_south_pressed = true,
                _ => {}
            }
        }
        assert!(saw_left_stick);
        assert!(saw_south_pressed);
    }
}
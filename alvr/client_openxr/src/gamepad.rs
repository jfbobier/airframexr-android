//! Local lobby controls for Android gamepads. Gameplay uses a gamepad paired with the PC.
#[cfg(any(test, target_os = "android"))]
use alvr_graphics::PanelPage;
use alvr_graphics::{PanelButton, PanelState};
#[cfg(target_os = "android")]
use std::{collections::VecDeque, sync::Mutex};

#[cfg(any(test, target_os = "android"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Command {
    Previous,
    Next,
    Select,
    Back,
}

// Queue only while the lobby is active. Discard pending input when the session changes.
#[cfg(target_os = "android")]
static INPUT: Mutex<Option<VecDeque<Command>>> = Mutex::new(None);

#[cfg(target_os = "android")]
pub fn set_lobby(active: bool) {
    if alvr_system_info::PICO_BUILD {
        *INPUT.lock().unwrap() = active.then(VecDeque::new);
    }
}

#[cfg(target_os = "android")]
pub fn handle(
    event: &android_activity::input::InputEvent,
    hat: &mut Option<bool>,
) -> android_activity::InputStatus {
    use android_activity::{
        input::{Axis, InputEvent, KeyAction, Keycode, Source},
        InputStatus::{Handled, Unhandled},
    };
    if !alvr_system_info::PICO_BUILD {
        return Unhandled;
    }
    let mut pending = INPUT.lock().unwrap();
    let Some(queue) = pending.as_mut() else {
        *hat = None;
        return Unhandled;
    };
    let command = match event {
        InputEvent::KeyEvent(key)
            if matches!(
                key.source(),
                Source::Gamepad | Source::Joystick | Source::Dpad
            ) =>
        {
            let action = match key.key_code() {
                Keycode::DpadUp | Keycode::DpadLeft => Command::Previous,
                Keycode::DpadDown | Keycode::DpadRight => Command::Next,
                Keycode::ButtonA | Keycode::DpadCenter => Command::Select,
                Keycode::ButtonB => Command::Back,
                _ => return Unhandled,
            };
            if key.action() != KeyAction::Down || key.repeat_count() != 0 {
                return Handled;
            }
            action
        }
        InputEvent::MotionEvent(motion)
            if motion.source() == Source::Joystick && motion.pointer_count() > 0 =>
        {
            let p = motion.pointer_at_index(0);
            let (x, y) = (p.axis_value(Axis::HatX), p.axis_value(Axis::HatY));
            let axis = if x.abs() > y.abs() { x } else { y };
            let direction = (axis.abs() > 0.5).then_some(axis > 0.0);
            if direction == *hat {
                return Unhandled;
            }
            *hat = direction;
            match direction {
                Some(true) => Command::Next,
                Some(false) => Command::Previous,
                None => return Handled,
            }
        }
        _ => return Unhandled,
    };
    if queue.len() < 16 {
        queue.push_back(command);
    }
    Handled
}

#[derive(Default)]
pub struct Navigation {
    focus: Option<PanelButton>,
}

impl Navigation {
    #[cfg(any(test, target_os = "android"))]
    fn apply(&mut self, state: &mut PanelState, command: Command) {
        use PanelButton::*;
        const HOME: [PanelButton; 7] = [Wifi, Seated, Standing, Minus, Plus, Reset, Report];
        if state.page != PanelPage::Home {
            if matches!(command, Command::Select | Command::Back) {
                state.activate(Back);
                self.focus = Some(Wifi);
            } else {
                self.focus = Some(Back);
            }
            return;
        }
        match command {
            Command::Previous | Command::Next => {
                let forward = command == Command::Next;
                let step = if forward { 1 } else { HOME.len() - 1 };
                let start = HOME
                    .iter()
                    .position(|b| Some(*b) == self.focus)
                    .unwrap_or(if forward { HOME.len() - 1 } else { 0 });
                self.focus = (1..=HOME.len())
                    .map(|n| HOME[(start + n * step) % HOME.len()])
                    .find(|&b| state.enabled(b));
            }
            Command::Select => {
                if let Some(button) = self.focus {
                    state.activate(button);
                    if state.page != PanelPage::Home {
                        self.focus = Some(Back);
                    }
                } else {
                    self.focus = Some(Wifi);
                }
            }
            Command::Back => self.focus = None,
        }
    }

    pub fn update(&mut self, state: &mut PanelState, pointer_click: bool) {
        if pointer_click {
            self.focus = None;
        }
        #[cfg(target_os = "android")]
        if let Some(queue) = INPUT.lock().unwrap().as_mut() {
            for command in queue.drain(..) {
                self.apply(state, command);
            }
        }
        if let Some(button) = self.focus {
            state.hovered = Some(button);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn navigate_without_a_motion_controller() {
        use Command::*;
        let mut nav = Navigation::default();
        let mut state = PanelState::default();
        nav.apply(&mut state, Previous);
        assert_eq!(nav.focus, Some(PanelButton::Plus)); // no report or reset yet
        nav.apply(&mut state, Select);
        assert_eq!(state.heights.offset(), 1);
        nav.apply(&mut state, Next);
        assert_eq!(nav.focus, Some(PanelButton::Reset));
        nav.apply(&mut state, Select);
        assert_eq!(state.heights.offset(), 0);
        nav.apply(&mut state, Next);
        nav.apply(&mut state, Select);
        assert_eq!(state.page, PanelPage::Wifi);
        nav.apply(&mut state, Back);
        assert_eq!(state.page, PanelPage::Home);
        nav.update(&mut state, true);
        assert_eq!(nav.focus, None);
    }
}

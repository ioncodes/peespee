const ANALOG_CENTER: u8 = 128;
const ANALOG_RANGE: f32 = 127.0;

pub struct Controller {
    pub buttons: Buttons,
    pub lx: u8,
    pub ly: u8,
    pub rx: u8,
    pub ry: u8,
}

impl Controller {
    pub fn new() -> Self {
        Self {
            buttons: Buttons::zeroed(),
            lx: ANALOG_CENTER,
            ly: ANALOG_CENTER,
            rx: ANALOG_CENTER,
            ry: ANALOG_CENTER,
        }
    }

    pub fn set_button(&mut self, button: Button, pressed: bool) {
        match button {
            Button::Select => self.buttons.set_select(pressed),
            Button::Start => self.buttons.set_start(pressed),
            Button::Up => self.buttons.set_up(pressed),
            Button::Right => self.buttons.set_right(pressed),
            Button::Down => self.buttons.set_down(pressed),
            Button::Left => self.buttons.set_left(pressed),
            Button::LeftTrigger => self.buttons.set_left_trigger(pressed),
            Button::RightTrigger => self.buttons.set_right_trigger(pressed),
            Button::Triangle => self.buttons.set_triangle(pressed),
            Button::Circle => self.buttons.set_circle(pressed),
            Button::Cross => self.buttons.set_cross(pressed),
            Button::Square => self.buttons.set_square(pressed),
        }
    }

    pub fn set_analog(&mut self, x: f32, y: f32) {
        self.lx = (ANALOG_CENTER as f32 + x * ANALOG_RANGE) as u8;
        self.ly = (ANALOG_CENTER as f32 + y * ANALOG_RANGE) as u8;
    }
}

#[chapa::bitfield(u32, order = lsb0)]
pub struct Buttons {
    #[bits(0)]
    pub select: bool,
    #[bits(3)]
    pub start: bool,
    #[bits(4)]
    pub up: bool,
    #[bits(5)]
    pub right: bool,
    #[bits(6)]
    pub down: bool,
    #[bits(7)]
    pub left: bool,
    #[bits(8)]
    pub left_trigger: bool,
    #[bits(9)]
    pub right_trigger: bool,
    #[bits(12)]
    pub triangle: bool,
    #[bits(13)]
    pub circle: bool,
    #[bits(14)]
    pub cross: bool,
    #[bits(15)]
    pub square: bool,
    #[bits(16)]
    pub home: bool,
    #[bits(17)]
    pub hold: bool,
    #[bits(18)]
    pub wlan_up: bool,
    #[bits(19)]
    pub remote: bool,
    #[bits(20)]
    pub volume_up: bool,
    #[bits(21)]
    pub volume_down: bool,
    #[bits(22)]
    pub screen: bool,
    #[bits(23)]
    pub note: bool,
    #[bits(24)]
    pub disc: bool,
    #[bits(25)]
    pub memory_stick: bool,
}

#[derive(Clone, Copy, Debug)]
pub enum Button {
    Select,
    Start,
    Up,
    Right,
    Down,
    Left,
    LeftTrigger,
    RightTrigger,
    Triangle,
    Circle,
    Cross,
    Square,
}

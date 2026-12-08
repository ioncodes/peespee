pub struct Pgf {
    font_data: Vec<u8>,
    font_size: u32,
}

impl Pgf {
    pub fn new(font_data: Vec<u8>, font_size: u32) -> Self {
        Self { font_data, font_size }
    }
}

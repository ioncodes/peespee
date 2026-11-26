pub struct GraphicsEngine {
    display_list: Vec<u32>
}

impl GraphicsEngine {
    pub fn new() -> Self {
        Self {
            display_list: Vec::new(),
        }
    }

    pub fn queue_display_list(&mut self, list: Vec<u32>) {
        self.display_list = list;
        println!("Queued display list: {:08X?}", self.display_list);
    }
}
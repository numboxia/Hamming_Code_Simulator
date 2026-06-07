use crate::hamming;

#[derive(PartialEq)]
pub enum AppMode {
    Input,
    Simulating,
}

pub struct App {
    pub mode: AppMode,
    pub data_size: usize,
    pub input_buffer: String,
    pub input_data: Vec<bool>,
    pub memory_data: Vec<bool>,
    pub selected_bit: usize,
    pub syndrome: usize,
    pub error_signal: bool,
}

impl App {
    pub fn new() -> Self {
        Self {
            mode: AppMode::Input,
            data_size: 8, // Varsayılan boyut 8
            input_buffer: String::new(),
            input_data: vec![],
            memory_data: vec![],
            selected_bit: 0,
            syndrome: 0,
            error_signal: false,
        }
    }

    pub fn toggle_data_size(&mut self) {
        self.data_size = match self.data_size {
            8 => 16,
            16 => 32,
            _ => 8,
        };
        self.input_buffer.clear();
    }

    pub fn push_input_char(&mut self, c: char) {
        if (c == '0' || c == '1') && self.input_buffer.len() < self.data_size {
            self.input_buffer.push(c);
        }
    }

    pub fn pop_input_char(&mut self) {
        self.input_buffer.pop();
    }

    pub fn submit_input(&mut self) {
        let mut padded = self.input_buffer.clone();
        while padded.len() < self.data_size {
            padded.insert(0, '0');
        }

        self.input_data = padded.chars().rev().map(|c| c == '1').collect();

        self.memory_data = hamming::encode(&self.input_data);
        self.selected_bit = 0;
        self.syndrome = 0;
        self.error_signal = false;
        self.mode = AppMode::Simulating;
    }

    pub fn next_bit(&mut self) {
        if self.selected_bit < self.memory_data.len() - 1 {
            self.selected_bit += 1;
        }
    }

    pub fn previous_bit(&mut self) {
        if self.selected_bit > 0 {
            self.selected_bit -= 1;
        }
    }

    pub fn flip_selected_bit(&mut self) {
        self.memory_data[self.selected_bit] = !self.memory_data[self.selected_bit];
        self.syndrome = hamming::calculate_syndrome(&self.memory_data);
        self.error_signal = self.syndrome != 0;
    }
}

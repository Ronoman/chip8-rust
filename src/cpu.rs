use crate::display::*;
use crate::memory::*;
// use crate::stack::Stack;
// use crate::timers::*;

pub struct CPU<'a> {
    program_counter: u16,
    index_register: u16,
    variable_registers: [u8; 16],

    display: &'a mut Display,
    memory: &'a mut Memory,
}

impl<'a> CPU<'a> {
    pub fn new(display: &'a mut Display, memory: &'a mut Memory) -> Self {
        Self {
            program_counter: 0x200,
            index_register: 0x0,
            variable_registers: [0; 16],
            display,
            memory
        }
    }

    pub fn step(&mut self) -> bool {
        // Fetch
        let instruction = u16::from_be_bytes([
            self.memory.read(self.program_counter as usize),
            self.memory.read((self.program_counter + 1) as usize)
        ]);

        self.program_counter += 2;

        // Decode + Execute
        match instruction {
            // Clear screen
            0x00E0 => self.display.clear(),

            // [1NNN] Jump
            0x1000..=0x1FFF => self.program_counter = instruction & 0x0FFF,

            // [6XNN] Set register VX to NN
            0x6000..=0x6FFF => {
                let register = ((instruction & 0x0F00) >> 8) as u8;
                let value = (instruction & 0x00FF) as u8;

                match self.variable_registers.get_mut(register as usize) {
                    Some(register) => *register = value,
                    _ => panic!("[6XNN] Set register referenced out of bounds register {}.", register)
                }
            }

            // [7XNN] Add value to register VX
            0x7000..=0x7FFF => {
                let register = ((instruction & 0x0F00) >> 8) as u8;
                let value = (instruction & 0x00FF) as u8;

                match self.variable_registers.get_mut(register as usize) {
                    Some(register) => *register += value,
                    _ => panic!("[7XNN] Set register referenced out of bounds register {}.", register)
                }
            }

            // [ANNN] Set index register
            0xA000..=0xAFFF => self.index_register = instruction & 0x0FFF,

            // [DXYN] Display/draw
            0xD000..=0xDFFF => {
                // Register indirection
                let x_register = ((instruction & 0x0F00) >> 8) as u8;
                let y_register = ((instruction & 0x00F0) >> 4) as u8;
                
                // Coordinates
                let x = match self.variable_registers.get(x_register as usize) {
                    Some(register) => *register,
                    _ => panic!("[DXYN] Display/draw referenced out of bounds register {}.", x_register)
                } % self.display.width as u8;

                let y = match self.variable_registers.get(y_register as usize) {
                    Some(register) => *register,
                    _ => panic!("[DXYN] Display/draw referenced out of bounds register {}.", y_register)
                } % self.display.height as u8;

                // Clear flag register
                self.variable_registers[0xF] = 0;

                for n in 0..(instruction & 0x000F) as u8 {
                    let sprite_y = y + n;
                    let sprite_byte = self.memory.read((self.index_register + n as u16) as usize);

                    for pixel_bit in 0..8 {
                        // Do nothing if the sprite bit is 0
                        if sprite_byte & (0x80 >> pixel_bit) == 0 {
                            continue;
                        }

                        let sprite_x = x + pixel_bit;

                        // Stop drawing row if we reach the right edge of the screen
                        if sprite_x >= self.display.width as u8 {
                            break;
                        }

                        // If the pixel is already on, set the flag register to 1.
                        if self.display.is_on(sprite_y as u32, sprite_x as u32) {
                            self.variable_registers[0xF] = 1;
                        }

                        self.display.flip_pixel(sprite_y as u32, sprite_x as u32);
                    }
                }
            }

            // To be implemented
            _ => return true
        };

        self.display.update();

        self.display.is_active()
    }
}

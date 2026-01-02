use crate::display::*;
use crate::memory::*;
use crate::stack::Stack;
use crate::timers::*;
use rand::*;

pub struct CPUOptions {
    shift_sets_vx: bool,
    jump_with_offset_vx: bool,
}

impl Default for CPUOptions {
    fn default() -> Self {
        Self {
            shift_sets_vx: false,
            jump_with_offset_vx: false,
        }
    }
}

pub struct CPU<'a, F>
where
    F: Fn(bool) + Sync + Send + 'static,
{
    program_counter: u16,
    index_register: u16,
    variable_registers: [u8; 16],

    delay_timer: &'a mut TimerCore<F>,
    sound_timer: &'a mut TimerCore<F>,
    display: &'a mut Display,
    memory: &'a mut Memory,
    stack: &'a mut Stack<u16>,

    options: CPUOptions,
}

impl<'a, F> CPU<'a, F>
where
    F: Fn(bool) + Sync + Send + 'static,
{
    pub fn new(
        delay_timer: &'a mut TimerCore<F>,
        sound_timer: &'a mut TimerCore<F>,
        display: &'a mut Display,
        memory: &'a mut Memory,
        stack: &'a mut Stack<u16>,
        options: CPUOptions,
    ) -> Self {
        Self {
            program_counter: 0x200,
            index_register: 0x0,
            variable_registers: [0; 16],
            delay_timer,
            sound_timer,
            display,
            memory,
            stack,
            options,
        }
    }

    fn get_register_reference(&self, register: u8) -> &u8 {
        match self.variable_registers.get(register as usize) {
            Some(register) => register,
            _ => panic!("Attempted to get out of bounds register {}.", register),
        }
    }

    fn get_register_reference_mut(&mut self, register: u8) -> &mut u8 {
        match self.variable_registers.get_mut(register as usize) {
            Some(register) => register,
            _ => panic!("Attempted to get out of bounds register {}.", register),
        }
    }

    fn get_vx_from_third_nibble(&self, instruction: u16) -> &u8 {
        self.get_register_reference(((instruction & 0x0F00) >> 8) as u8)
    }

    fn get_vx_from_third_nibble_mut(&mut self, instruction: u16) -> &mut u8 {
        self.get_register_reference_mut(((instruction & 0x0F00) >> 8) as u8)
    }

    fn get_vx_vy(&self, instruction: u16) -> (&u8, &u8) {
        (
            self.get_register_reference(((instruction & 0x0F00) >> 8) as u8),
            self.get_register_reference(((instruction & 0x00F0) >> 4) as u8),
        )
    }

    pub fn step(&mut self) -> bool {
        // Fetch
        let instruction = u16::from_be_bytes([
            self.memory.read(self.program_counter as usize),
            self.memory.read((self.program_counter + 1) as usize),
        ]);

        // Step to the next instruction for next call of step()
        self.program_counter += 2;

        // Decode + Execute
        match instruction {
            // [00E0] Clear screen
            0x00E0 => self.display.clear(),

            // [00EE] Return from subroutine
            0x00EE => self.program_counter = self.stack.pop(),

            // [1NNN] Jump
            0x1000..=0x1FFF => self.program_counter = instruction & 0x0FFF,

            // [2NNN] Enter into subroutine
            0x2000..=0x2FFF => {
                self.stack.push(self.program_counter);
                self.program_counter = instruction & 0x0FFF;
            }

            // [3XNN] Skip next if VX == NN
            0x3000..=0x3FFF => {
                let vx = self.get_vx_from_third_nibble(instruction);
                let value = (instruction & 0x00FF) as u8;

                if *vx == value {
                    self.program_counter += 2;
                }
            }

            // [4XNN] Skip next if VX != NN
            0x4000..=0x4FFF => {
                let vx = self.get_vx_from_third_nibble(instruction);
                let value = (instruction & 0x00FF) as u8;

                if *vx != value {
                    self.program_counter += 2;
                }
            }

            // [5XY0] Skip next if VX == VY
            0x5000..=0x5FF0 => {
                let (vx, vy) = self.get_vx_vy(instruction);

                if *vx == *vy {
                    self.program_counter += 2;
                }
            }

            // [6XNN] Set register VX to NN
            0x6000..=0x6FFF => {
                let vx = self.get_vx_from_third_nibble_mut(instruction);
                let value = (instruction & 0x00FF) as u8;

                *vx = value
            }

            // [7XNN] Add value to register VX
            0x7000..=0x7FFF => {
                let register = ((instruction & 0x0F00) >> 8) as u8;
                let value = (instruction & 0x00FF) as u8;

                match self.variable_registers.get_mut(register as usize) {
                    Some(register) => *register += value,
                    _ => panic!(
                        "[7XNN] Set register referenced out of bounds register {}.",
                        register
                    ),
                }
            }

            // [8XYZ] Logical and arithmetic operations
            0x8000..=0x8FFF => {
                let value = *self.get_register_reference(((instruction & 0x00F0) >> 4) as u8);
                let shift_sets_vx = self.options.shift_sets_vx;

                let vx = self.get_vx_from_third_nibble_mut(instruction);

                let operation = instruction & 0x000F;
                let mut vf_value = 0;
                match operation {
                    // Set
                    0 => *vx = value,

                    // Binary OR
                    1 => *vx |= value,

                    // Binary AND
                    2 => *vx &= value,

                    // Binary XOR
                    3 => *vx ^= value,

                    // Addition with carry
                    4 => {
                        let new_value = (*vx as u16) + (value as u16);

                        if new_value > 255 {
                            vf_value = 1;
                        }

                        *vx = (new_value % 255) as u8;
                    }

                    // VX - VY with carry on underflow
                    5 => {
                        let new_value = (*vx as i16) - (value as i16);

                        if new_value < 0 {
                            vf_value = 1;
                        }

                        *vx = new_value as u8;
                    }

                    // Shift right
                    6 => {
                        if shift_sets_vx {
                            *vx = value;
                        }

                        vf_value = *vx & 1;
                        *vx >>= 1;
                    }

                    // VY - VX with carry on underflow
                    7 => {
                        let new_value = (value as i16) - (*vx as i16);

                        if new_value < 0 {
                            vf_value = 1;
                        }

                        *vx = new_value as u8;
                    }

                    // Shift left
                    0xE => {
                        if shift_sets_vx {
                            *vx = value;
                        }

                        vf_value = *vx & (1 << 7);
                        *vx <<= 1;
                    }
                    _ => panic!("[8XYZ] Unknown logical/arithmetic operation {}.", operation),
                }

                *vx = value;
                self.variable_registers[0xF] = vf_value;
            }

            // [9XY0] Skip next if VX != VY
            0x9000..=0x9FF0 => {
                let (vx, vy) = self.get_vx_vy(instruction);

                if *vx != *vy {
                    self.program_counter += 2;
                }
            }

            // [ANNN] Set index register
            0xA000..=0xAFFF => self.index_register = instruction & 0x0FFF,

            // [BNNN / BXNN] Jump with offset
            0xB000..=0xBFFF => {
                let mut address = instruction & 0x0FFF;

                if self.options.jump_with_offset_vx {
                    address += *self.get_vx_from_third_nibble(instruction) as u16;
                } else {
                    address += *self.get_register_reference(0) as u16;
                }

                self.program_counter = address;
            }

            // [CXNN] VX & Random
            0xC000..=0xCFFF => {
                let vx = self.get_vx_from_third_nibble_mut(instruction);
                let value = (instruction & 0x00FF) as u8;

                *vx = random_range(0..=u8::MAX) & value;
            }

            // [DXYN] Display/draw
            0xD000..=0xDFFF => {
                // Register indirection
                let (vx, vy) = self.get_vx_vy(instruction);

                // VF and self.display.flip_pixel() must be deferred until after last usages of the above immutable
                // borrows. We don't actually need to update them until the end of sprite processing, so we don't.
                let mut vf_value = 0;
                let mut to_flip = Vec::new();

                for n in 0..(instruction & 0x000F) as u8 {
                    let sprite_y = *vy + n;
                    let sprite_byte = self.memory.read((self.index_register + n as u16) as usize);

                    for pixel_bit in 0..8 {
                        // Do nothing if the sprite bit is 0
                        if sprite_byte & (0x80 >> pixel_bit) == 0 {
                            continue;
                        }

                        let sprite_x = *vx + pixel_bit;

                        // Stop drawing row if we reach the right edge of the screen
                        if sprite_x >= self.display.width as u8 {
                            break;
                        }

                        // If the pixel is already on, set the flag register to 1.
                        if self.display.is_on(sprite_y as u32, sprite_x as u32) {
                            vf_value = 1;
                        }

                        to_flip.push((sprite_y as u32, sprite_x as u32));
                    }
                }

                // All immutable borrows are complete, so begin mutable borrows of display and variable registers.
                for pixel in to_flip {
                    self.display.flip_pixel(pixel.0, pixel.1);
                }

                // Clear flag register
                self.variable_registers[0xF] = vf_value;
            }

            // [EX9E / EXA1] Skip if key
            0xE000..=0xEFFF => {}

            // Timers and Add to index
            // We have to sub-match here because VX is the second most significant nibble, so these four instructions overlap.
            0xF000..=0xFFFF => {
                match instruction & 0x00FF {
                    // [FX07] Set VX to delay timer
                    0x07 => {
                        *self.get_vx_from_third_nibble_mut(instruction) = self.delay_timer.get()
                    }

                    // [FX15] Set delay timer to VX
                    0x15 => self
                        .delay_timer
                        .set(*self.get_vx_from_third_nibble(instruction)),

                    // [FX18] Set sound timer to VX
                    0x18 => self
                        .sound_timer
                        .set(*self.get_vx_from_third_nibble(instruction)),

                    // [FX1E] Add to index
                    0x1E => {
                        self.index_register += *self.get_vx_from_third_nibble(instruction) as u16
                    }

                    _ => panic!("Unknown 0xFXNN instruction {}.", instruction),
                }
            }

            // To be implemented
            _ => return true,
        };

        self.display.update();

        self.display.is_active()
    }
}

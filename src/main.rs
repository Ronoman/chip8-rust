mod display;
mod memory;

use crate::display::*;
use crate::memory::Memory;

fn main() {
    let mut memory = Memory::new(4096);
    memory.read(0);
    memory.write(0, 1);
    memory.write(8, 10);
    memory.dump(0..64);

    let rows = 32;
    let cols = 64;

    let mut display = Display::new("CHIP8", cols, rows, 8, PixelColor::default());

    for row in 0..rows {
        for col in 0..cols {
            if col % 5 == 0  && row % 2 == 0 {
                display.flip_pixel(row, col);
            }
        }
    }

    while display.is_active() {
        display.update();
    }
}

mod cpu;
mod display;
mod memory;
mod stack;
mod timers;

extern crate beep;

use crate::cpu::*;
use crate::display::*;
use crate::memory::*;
use crate::stack::Stack;
use crate::timers::*;

use beep::beep;

fn main() {
    let mut delay_timer = TimerCore::new(|_| {});
    let mut sound_timer = TimerCore::new(|active| {
        if active {
            beep(440).unwrap();
        } else {
            beep(0).unwrap();
        }
    });
    let mut stack: Stack<u16> = Stack::new(16);
    let mut memory = Memory::new(4096, MemoryOptions::default());
    memory.load_font("fonts/default.fb");
    memory.load_program("programs/ibm_logo.ch8");

    let rows = 32;
    let cols = 64;

    let mut display = Display::new("CHIP8", cols, rows, 20, PixelColor::default());
    let mut cpu = CPU::new(&mut display, &mut memory, &mut stack, CPUOptions::default());

    loop {
        if !cpu.step() {
            break;
        }
    }
}

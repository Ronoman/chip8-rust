use std::ops::Range;
use std::{
    fs::File,
    io::{BufReader, Read},
};

pub struct MemoryOptions {
    font_start_address: usize,
    program_start_address: usize,
}

pub struct Memory {
    bytes: Vec<u8>,
    size: usize,
    options: MemoryOptions,
}

impl Default for MemoryOptions {
    fn default() -> Self {
        Self {
            font_start_address: 0x50,
            program_start_address: 0x200,
        }
    }
}

impl Memory {
    pub fn new(size: usize, options: MemoryOptions) -> Self {
        Self {
            bytes: vec![0; size],
            size: size,
            options: options,
        }
    }

    pub fn write(&mut self, address: usize, value: u8) {
        assert!(address < self.size, "Write out of bounds.");

        self.bytes[address] = value;
    }

    pub fn write_chunk(&mut self, start_address: usize, bytes: &[u8]) {
        assert!(
            start_address + bytes.len() < self.size,
            "Write out of bounds."
        );

        self.bytes[start_address..start_address + bytes.len()].copy_from_slice(bytes);
    }

    pub fn read(&self, address: usize) -> u8 {
        assert!(address < self.size, "Read out of bounds.");

        self.bytes[address]
    }

    pub fn dump(&self, range: Range<usize>) {
        assert!(
            range.start < self.size,
            "Bottom of dump range is not positive."
        );
        assert!(range.end < self.size, "Top of dump range out of bounds.");

        let (chunks, remainder) = self.bytes[range].as_chunks::<8>();

        for chunk in chunks {
            println!("{:X?}", chunk);
        }

        if remainder != [] {
            println!("{:X?}", remainder);
        }
    }

    fn load_from_file(&mut self, relative_path: &str, start_address: usize) {
        let file = File::open(relative_path)
            .expect(format!("File not found at '{}'.", relative_path).as_str());
        let mut buffer = BufReader::new(file);

        let mut byte_buffer = Vec::new();
        buffer.read_to_end(&mut byte_buffer).unwrap();

        self.write_chunk(start_address, &byte_buffer);
    }

    pub fn load_font(&mut self, relative_path: &str) {
        self.load_from_file(relative_path, self.options.font_start_address);
    }

    pub fn load_program(&mut self, relative_path: &str) {
        self.load_from_file(relative_path, self.options.program_start_address);
    }
}

#[cfg(test)]
mod memory_tests {
    use super::*;
    use rand::*;

    #[test]
    fn initialize_to_zero() {
        for mem_size in [1, 8, 128, 2048, 2_usize.pow(16)] {
            let memory = Memory::new(mem_size, MemoryOptions::default());

            assert!((0..mem_size).all(|address| memory.read(address) == 0));
        }
    }

    #[test]
    fn random_writes_and_reads() {
        let mut random_source = rand::rng();
        for mem_size in [1, 8, 128, 2048, 2_usize.pow(16)] {
            let mut memory = Memory::new(mem_size, MemoryOptions::default());

            for _ in 0..100 {
                let addr = random_source.random_range(0..mem_size);
                let val = random_source.random::<u8>();

                memory.write(addr, val);

                assert_eq!(memory.read(addr), val);

                for other_addr in 0..mem_size {
                    if other_addr == addr {
                        continue;
                    }

                    assert_eq!(memory.read(other_addr), 0);
                }

                memory.write(addr, 0);
            }
        }
    }

    #[test]
    #[should_panic]
    fn oob_high_read() {
        Memory::new(4096, MemoryOptions::default()).read(4097);
    }

    #[test]
    #[should_panic]
    fn oob_high_write() {
        Memory::new(4096, MemoryOptions::default()).write(4097, 1);
    }
}

use std::ops::Range;

pub struct Memory {
    bytes: Vec<u8>,
    size: usize,
}

impl Memory {
    pub fn new(size: usize) -> Self {
        Self {
            bytes: vec![0; size],
            size: size,
        }
    }

    pub fn write(&mut self, address: usize, value: u8) {
        assert!(address < self.size, "Write out of bounds.");

        self.bytes[address] = value;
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
}

#[cfg(test)]
mod memory_tests {
    use super::*;
    use rand::*;

    #[test]
    fn initialize_to_zero() {
        for mem_size in [1, 8, 128, 2048, 2_usize.pow(16)] {
            let memory = Memory::new(mem_size);

            assert!((0..mem_size).all(|address| memory.read(address) == 0));
        }
    }

    #[test]
    fn random_writes_and_reads() {
        let mut random_source = rand::rng();
        for mem_size in [1, 8, 128, 2048, 2_usize.pow(16)] {
            let mut memory = Memory::new(mem_size);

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
        Memory::new(4096).read(4097);
    }
    #[test]
    #[should_panic]
    fn oob_high_write() {
        Memory::new(4096).write(4097, 1);
    }
}

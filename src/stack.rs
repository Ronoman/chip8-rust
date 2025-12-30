pub struct Stack<T> {
    stack: Vec<T>,
    max_size: u16,
}

impl<T> Stack<T> {
    pub fn new(max_size: u16) -> Self {
        Self {
            stack: Vec::with_capacity(max_size as usize),
            max_size: max_size,
        }
    }

    pub fn push(&mut self, value: T) {
        if self.stack.len() == self.max_size.into() {
            panic!("Stack overflow.");
        }

        self.stack.push(value);
    }

    pub fn pop(&mut self) -> T {
        if self.stack.len() == 0 {
            panic!("Stack empty.");
        }

        self.stack.pop().unwrap()
    }
}

#[cfg(test)]
mod stack_tests {
    use super::*;

    #[test]
    fn pushes_and_pops() {
        let mut stack: Stack<u16> = Stack::new(4);

        stack.push(4);
        stack.push(10);

        assert_eq!(stack.pop(), 10);
        assert_eq!(stack.pop(), 4);

        stack.push(5);
        stack.push(32);

        assert_eq!(stack.pop(), 32);
        stack.push(2);
        assert_eq!(stack.pop(), 2);
        assert_eq!(stack.pop(), 5);
    }

    #[test]
    #[should_panic]
    fn stack_overflow() {
        let mut stack: Stack<u16> = Stack::new(2);

        stack.push(1);
        stack.push(1);

        // Panics!
        stack.push(1);
    }

    #[test]
    #[should_panic]
    fn stack_underflow() {
        let mut stack: Stack<&str> = Stack::new(1);

        stack.push("Hello");
        stack.pop();
        stack.pop();
    }
}

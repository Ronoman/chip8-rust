use minifb::{Key, Window, WindowOptions};

pub struct PixelColor {
    off_color: u32,
    on_color: u32,
}

impl Default for PixelColor {
    fn default() -> Self {
        Self {
            off_color: 0x333319,
            on_color: 0xe5ffff,
        }
    }
}

pub struct Display {
    pub width: u32,
    pub height: u32,

    pixel_scale: u32,
    pixel_color: PixelColor,

    buffer: Vec<u32>,
    window: Window,
}

impl Display {
    pub fn new(
        name: &str,
        width: u32,
        height: u32,
        pixel_scale: u32,
        pixel_color: PixelColor,
    ) -> Self {
        let real_width = (width * pixel_scale) as usize;
        let real_height = (height * pixel_scale) as usize;

        let buffer_size = real_width * real_height;

        let buffer: Vec<u32> = vec![pixel_color.off_color; buffer_size];
        let mut window = Window::new(name, real_width, real_height, WindowOptions::default())
            .unwrap_or_else(|e| {
                panic!("{}", e);
            });

        window.set_target_fps(60);

        Self {
            width: width,
            height: height,
            pixel_scale,
            pixel_color,
            buffer: buffer,
            window: window,
        }
    }

    pub fn clear(&mut self) {
        self.buffer.fill(self.pixel_color.off_color);
    }

    fn row_col_to_indices(&self, row: u32, col: u32) -> Vec<u32> {
        let mut pixel_indices: Vec<u32> = Vec::new();

        let real_width = self.width * self.pixel_scale as u32;

        for pixel_row in 0..self.pixel_scale {
            let first_pixel =
                (row * self.pixel_scale + pixel_row) * real_width + col * self.pixel_scale;

            for pixel_col in 0..self.pixel_scale {
                pixel_indices.push(first_pixel + pixel_col);
            }
        }

        pixel_indices
    }

    pub fn is_on(&self, row: u32, col: u32) -> bool {
        let subpixels = self.row_col_to_indices(row, col);
        self.buffer[subpixels[0] as usize] == self.pixel_color.on_color
    }

    pub fn flip_pixel(&mut self, row: u32, col: u32) {
        assert!(row < self.height, "Row out of bounds.");
        assert!(col < self.width, "Col out of bounds.");

        let pixels_to_flip = self.row_col_to_indices(row, col);
        let first = pixels_to_flip[0] as usize;

        let color_to_set = if self.buffer[first] == self.pixel_color.on_color {
            self.pixel_color.off_color
        } else {
            self.pixel_color.on_color
        };

        for pixel in pixels_to_flip {
            self.buffer[pixel as usize] = color_to_set;
        }
    }

    pub fn is_active(&self) -> bool {
        return self.window.is_open() && !self.window.is_key_down(Key::Escape);
    }

    pub fn update(&mut self) {
        self.window
            .update_with_buffer(
                &self.buffer,
                (self.width * self.pixel_scale) as usize,
                (self.height * self.pixel_scale) as usize,
            )
            .unwrap();
    }
}

#[cfg(test)]
mod display_tests {
    use super::*;

    #[test]
    fn test_row_col_to_indices() {
        // Simple case: No pixel scaling
        let display = Display::new("Test display", 16, 16, 1, PixelColor::default());

        // The first pixel should be the 0th element of the buffer
        assert_eq!(display.row_col_to_indices(0, 0), vec![0]);

        // Row 2, column 2 (0 indexing) should return 34 (16 + 16 + 2)
        assert_eq!(display.row_col_to_indices(2, 2), vec![34]);

        // More complex case: Pixel scaling
        let display = Display::new("Test display with scaling", 3, 3, 3, PixelColor::default());

        // Each logical pixel should return 9 actual pixels.
        assert_eq!(
            display.row_col_to_indices(0, 0),
            vec![0, 1, 2, 9, 10, 11, 18, 19, 20]
        );

        assert_eq!(
            display.row_col_to_indices(1, 0),
            vec![27, 28, 29, 36, 37, 38, 45, 46, 47]
        );

        assert_eq!(
            display.row_col_to_indices(2, 2),
            vec![60, 61, 62, 69, 70, 71, 78, 79, 80]
        );

        let display = Display::new("Asymmetric display", 5, 3, 1, PixelColor::default());

        assert_eq!(display.row_col_to_indices(1, 1), vec![6]);

        let display = Display::new("Asymmetric scaled display", 4, 3, 2, PixelColor::default());

        assert_eq!(display.row_col_to_indices(0, 0), vec![0, 1, 8, 9]);

        assert_eq!(display.row_col_to_indices(2, 3), vec![38, 39, 46, 47]);
    }
}

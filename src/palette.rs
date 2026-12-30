pub struct PaletteCycle {
    start: usize,
    end: usize
}

impl PaletteCycle {
    pub fn new(start: usize, end: usize) -> PaletteCycle {
        PaletteCycle { start, end }
    }

    pub fn apply<T>(&self, palette: &mut [T]) -> Result<(), PaletteError>{

        let mut start = self.start;
        let mut end = self.end;
        if self.start > self.end {
            return Err(PaletteError::ReversedRange)
        }
        if palette.is_empty() {
            return Ok(());
        }
        if self.start > palette.len() && self.end > palette.len() {
            let range = (self.end - self.start).min(palette.len());
            end = palette.len();
            start = palette.len()-range;

        }
        palette[start..end].rotate_right(1);
        return Ok(());
    }
}


#[test]
fn test_palette_cycle(){
    let mut palette: [u8; 5] = [10, 20, 30, 40, 50];
    let palette_cycle = PaletteCycle::new(1, 4);
    palette_cycle.apply(&mut palette);
    assert_eq!(palette, [10, 40, 20, 30, 50])

}

#[test]
fn test_palette_reversed(){
    let mut palette: [u8; 5] = [10, 20, 30, 40, 50];
    let palette_cycle = PaletteCycle::new(4, 1);
    let err = palette_cycle.apply(&mut palette);
    assert_eq!(err, Err(PaletteError::ReversedRange))
}

#[derive(Debug, PartialEq)]
pub enum PaletteError {
    ReversedRange,
}
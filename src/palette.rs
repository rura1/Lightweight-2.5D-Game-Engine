pub struct PaletteCycle {
    start: usize,
    end: usize
}

impl PaletteCycle {
    pub fn new(start: usize, end: usize) -> PaletteCycle {
        PaletteCycle { start, end }
    }

    pub fn apply<T>(&self, palette: &mut [T]) -> Result<(), PaletteError>{
        if self.start > self.end {
            return Err(PaletteError::ReversedRange)
        }
        if palette.is_empty() {
            return Ok(());
        }
        palette[self.start..self.end].rotate_right(1);
        return Ok(());
    }

    pub fn cycle_palette<T>(palette: &mut [T]){
    if palette.is_empty() {
        return;
    }
    palette.rotate_right(1);
    
}
}

#[test]
fn test_palette(){
    let mut palette: [u8; 4] = [10, 20, 30, 40];
    PaletteCycle::cycle_palette(&mut palette);
    assert_eq!(palette, [40, 10, 20, 30])
}

#[test]
fn test_palette2(){
    let mut palette: [u8; 2] = [10, 20];
    PaletteCycle::cycle_palette(&mut palette);
    assert_eq!(palette, [20, 10])
}

#[test]
fn test_palette3(){
    let mut palette: [u8; 1] = [10];
    PaletteCycle::cycle_palette(&mut palette);
    assert_eq!(palette, [10])
}

#[test]
fn test_palette4(){
    let mut palette: [u8; 0] = [];
    PaletteCycle::cycle_palette(&mut palette);
    assert!(palette.is_empty());
}

#[test]
fn test_palette_rgb(){
    let mut palette: [(i32, i32, i32); 3] = [(255, 0, 0), (0, 255, 0), (0, 0, 255)];
    PaletteCycle::cycle_palette(&mut palette);
    assert_eq!(palette, [(0, 0, 255), (255, 0, 0), (0, 255, 0)])
}

#[test]
fn test_palette_slice(){
    let mut palette: [u8; 5] = [10, 20, 30, 40, 50];
    PaletteCycle::cycle_palette(&mut palette[1..4]);
    assert_eq!(palette, [10, 40, 20, 30, 50])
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
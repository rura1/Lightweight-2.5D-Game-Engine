use crate::entity;

#[derive(Clone, Copy)]
pub struct Position {
    x: f32,
    y: f32,
    z: f32,
}
impl Position{
    pub const ZERO: Position = Position{
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    
    pub fn new(x: f32, y: f32, z: f32) -> Position {
        Position{
            x: x,
            y: y,
            z: z,
        }
    }
    
    pub fn translate(&mut self, moveto_x:f32, moveto_y:f32, moveto_z:f32) {
        self.x += moveto_x;
        self.y += moveto_y;
        self.z += moveto_z;
    }
    
    pub fn distance_to(&self, other : &Position) -> f32 {
        ((other.x-self.x).powi(2)+(other.y-self.y).powi(2)+(other.z-self.z).powi(2)).sqrt()
    }

    pub fn to_screen(&self) -> (f32, f32) {
        (self.x -self.y, ((self.x+self.y)/2.0)-self.z)
    }
    
}

impl std::fmt::Display for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Position: {}, {}, {}", self.x, self.y, self.z)
    }
}

#[test]
fn test_projection(){
    let pos = Position::new(4.0, 2.0, 1.0);
    assert_eq!(pos.to_screen(), (2.0, 2.0));
}

#[test]
fn test_translate(){
    let mut pos = Position::new(4.0, 2.0, 1.0);
    pos.translate(5.0, 7.0, 1.0);
    assert_eq!((pos.x, pos.y, pos.z), (9.0, 9.0, 2.0));
}

#[test]
fn test_distance(){
    let pos = Position::new(4.0, 2.0, 1.0);
    let pos2 = Position::new(7.0, 6.0, 1.0);
    assert_eq!(pos.distance_to(&pos2), 5.0)
}
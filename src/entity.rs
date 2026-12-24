use crate::Position;

pub struct Entity {
    position: Position,
    health: i32,
}

impl Entity {
    pub fn new(position: Position) -> Entity{
        Self::with_health(position, 100)
    }

    pub fn with_health(position: Position, health: i32) -> Entity{
        Entity { position, health }
    }

    pub fn take_damage(&mut self, damage: i32){
        if (self.health - damage) <= 0 {
            self.health = 0;
        }
        else {
            self.health -= damage;
        }
        
    }

    pub fn translate(&mut self, movement_x : f32, movement_y : f32, movement_z : f32){
        self.position.translate(movement_x, movement_y, movement_z);
    }

    pub fn health(&self) -> i32{
        self.health
    }

    pub fn position(&self) -> Position{
        self.position
    }
}
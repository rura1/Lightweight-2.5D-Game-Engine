use crate::{Position, entity, position};

enum EntityType {
    Static,
    Living { health: i32}
}

pub struct Entity {
    position: Position,
    entity_type: EntityType,
}

impl Entity {
    /// Creates a living entity with 100 health
    /// at the specified world position.
    pub fn new(position: Position) -> Entity{
        Self::with_health(position, 100)
    }

    ///Entity constructor for a Living entity
    pub fn with_health(position: Position, health: i32) -> Entity{
        Entity { position, entity_type: EntityType::Living { health } }
    }

    ///Entity constructor for a Static entity
    pub fn new_static(position: Position) -> Entity{
        Entity { position, entity_type: EntityType::Static }
    }

    ///function called when an entity takes damage.
    /// Non-living entities are unaffected
    pub fn take_damage(&mut self, damage: i32){
        if let EntityType::Living{health} = &mut self.entity_type {
            if (*health - damage) <= 0 {
                    *health = 0;
                }
            else {
                *health -= damage;
            }
        }
    }

    pub fn translate(&mut self, movement_x : f32, movement_y : f32, movement_z : f32){
        self.position.translate(movement_x, movement_y, movement_z);
    }


    ///getter for health. If Entity is Static return None 
    pub fn health(&self) -> Option<i32>{
        match self.entity_type {
            EntityType::Static => None, 
            EntityType::Living { health } => Some(health)
        }
    }

    pub fn position(&self) -> Position{
        self.position
    }
}


#[test]
fn test_damage(){
    let position = Position::new(0.0, 0.0, 0.0);
    let mut entity = Entity::new(position);
    let dmg = 30;
    entity.take_damage(dmg);
    assert_eq!(entity.health(), Some(70))
}

#[test]
fn test_damage2(){
    let position = Position::new(0.0, 0.0, 0.0);
    let mut entity = Entity::with_health(position, 20);
    let dmg = 30;
    entity.take_damage(dmg);
    assert_eq!(entity.health(), Some(0))
}

#[test]
fn test_damage3(){
    let position = Position::new(0.0, 0.0, 0.0);
    let mut entity = Entity::new_static(position);
    let dmg = 30;
    entity.take_damage(dmg);
    assert_eq!(entity.health(), None)
}
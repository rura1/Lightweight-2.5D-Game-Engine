mod position;
mod entity;

use sdl3::event::Event;
use sdl3::keyboard::Keycode;
use sdl3::pixels::Color;
use std::time::Duration;


use position::Position;
use entity::Entity;



fn main(){
    let mut position = Position::ZERO;
    let mut position2: Position = Position::new(5.0, 10.0, 1.0);
    let mut position3: Position = Position::new(7.0, 4.0, 17.0);
    let mut entity1: Entity = Entity::new(position);
    let mut entity2: Entity = Entity::with_health(position2, 87);
    let mut entity3: Entity = Entity::with_health(position3, 54);

    let mut testpos = Position::new(6.0, 5.0, 3.0);
    let mut entity =Entity::new(testpos);
    
    let mut entities: Vec<Entity> = Vec::new();
    entities.push(entity1);
    entities.push(entity2);
    entities.push(entity3);

    for entity in &entities {
        println!("{}, {}", entity.health(), entity.position());
    }

    for entity in &mut entities {
        entity.take_damage(10);
    }
    
    let pos = entity.position();
    entity.translate(5.0, 0.0, 0.0);

    let (x, y) = entity.position().to_screen();
    println!("{} {}", x, y);
    println!("{}", entity.position());

    for entity in &entities {
        println!("{}", entity.health())
    }
    
}
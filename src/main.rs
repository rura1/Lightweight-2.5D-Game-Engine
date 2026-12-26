mod position;
mod entity;
mod palette;

use sdl3::event::Event;
use sdl3::keyboard::Keycode;
use sdl3::pixels::Color;
use std::time::Duration;


use position::Position;
use entity::Entity;
use palette::PaletteCycle;



fn main(){
    let position = Position::ZERO;
    let position2: Position = Position::new(5.0, 10.0, 1.0);
    let position3: Position = Position::new(7.0, 4.0, 17.0);
    let entity1: Entity = Entity::new(position);
    let entity2: Entity = Entity::with_health(position2, 87);
    let entity3: Entity = Entity::with_health(position3, 54);

    let testpos = Position::new(6.0, 5.0, 3.0);
    let mut entity =Entity::new(testpos);
    
    let mut entities: Vec<Entity> = Vec::new();
    entities.push(entity1);
    entities.push(entity2);
    entities.push(entity3);

    /*for entity in &entities {
        println!("{:?}, {}", entity.health(), entity.position());
    }*/



    for entity in &mut entities {
        entity.take_damage(10);
    }

    let mut palette: [u8; 4] = [10, 20, 30, 40];
    PaletteCycle::cycle_palette(&mut palette);
    for val in palette {
        println!("{}", val);
    }


    let pos = entity.position();
    entity.translate(5.0, 0.0, 0.0);

    let (x, y) = entity.position().to_screen();
    //println!("{} {}", x, y);
    //println!("{}", entity.position());

    /*for entity in &entities {
        println!("{:?}", entity.health())
    }*/
    
}



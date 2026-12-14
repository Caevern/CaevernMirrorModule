use std::format;

use caevern_sdk::{
    game::{self, log},
    objects::object::Object,
};

static mut MIRROR: Option<Object> = None;

#[unsafe(no_mangle)]
pub extern "C" fn init() {
    log("Initializing Mirror Module");

    let mirror = game::get_element_by_name("mirror");

    if let Some(mirror) = mirror {
        log(&format!("Mirror ID: {}", mirror.get_id()));
        unsafe {
            MIRROR = Some(mirror);
        }
    } else {
        log("No mirror found");
    }

    log("Mirror Module has started");
}

#[unsafe(no_mangle)]
pub extern "C" fn update(_dt: f32) {
    let mirror = unsafe { MIRROR };

    if let Some(mirror) = mirror {
        let mut rotation = (0.0, 0.0, 0.0);
        let tags = mirror.get_tags();
        for tag in tags {
            if tag.starts_with("rotation_") {
                let mut args = tag.split("_");
                args.next();
                let x = args.next().unwrap_or("0.0").parse::<f32>().unwrap_or(0.0);
                let y = args.next().unwrap_or("0.0").parse::<f32>().unwrap_or(0.0);
                let z = args.next().unwrap_or("0.0").parse::<f32>().unwrap_or(0.0);
                rotation = (x, y, z);
            }
        }
        let position = mirror.get_position();
        game::capture_scene(
            String::from("mirror_result"),
            position.0,
            position.1,
            position.2,
            rotation.0.to_radians(),
            rotation.1.to_radians(),
            rotation.2.to_radians(),
        );
        game::set_image(mirror.get_id(), String::from("mirror_result"));
    }
}

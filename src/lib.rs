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
}

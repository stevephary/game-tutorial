use bevy::app::{App,First, Last, PostStartup, Startup,
PostUpdate, PreStartup, PreUpdate, RunFixedMainLoop,
Update};

fn main() {
    App::new()
        .add_systems(First, first)
        .add_systems(Last, last)
        .add_systems(PostStartup, post_startup)
        .add_systems(PostUpdate, post_update)
        .add_systems(PreStartup, pre_startup)
        .add_systems(PreUpdate, pre_update)
        .add_systems(RunFixedMainLoop, run_fixed_update_loop)
        .add_systems(Startup, startup)
        .add_systems(Update, update)
        .run();
}


fn first() {
    println!("First");
}

fn last() {
    println!("Last");
}

fn post_startup() {
    println!("PostStartup");
}

fn post_update() {
    println!("PostUpdate");
}

fn pre_startup() {
    println!("PreStartup");
}

fn pre_update() {
    println!("PreUpdate");
}

fn run_fixed_update_loop() {
    println!("RunFixedUpdateLoop");
}

fn startup() {
    println!("Startup");
}

fn update() {
    println!("Update");
}
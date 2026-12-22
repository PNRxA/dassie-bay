use godot::prelude::*;
struct Ext;
#[gdextension]
unsafe impl ExtensionLibrary for Ext {}
#[derive(GodotClass)]
#[class(init, base=Node)]
struct Probe { base: Base<Node> }
#[godot_api]
impl INode for Probe { fn ready(&mut self) { godot_print!("probe ok"); } }

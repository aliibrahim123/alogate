use std::collections::HashMap;

pub type Coord = (u32, u32);
pub struct Path {}
pub struct Wire {}
pub struct Comp {}

pub struct Circuit {
	pub schema_id: u32,
	pub name: String,
	pub path: Path,

	pub wires: Vec<Wire>,
	pub comps: Vec<Comp>,
}

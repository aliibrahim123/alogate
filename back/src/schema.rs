use crate::utils::cell_map::CellMap;
mod circuit;

pub struct Schemas {
	pub schemas: CellMap<u32, Schema>,
}

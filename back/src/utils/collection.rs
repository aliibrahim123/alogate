use std::slice::SliceIndex;

pub trait SliceExt<T> {
	fn get_opti<U: SliceIndex<[T]>>(&self, index: U) -> &U::Output;
	fn get_opti_mut<U: SliceIndex<[T]>>(&mut self, index: U) -> &mut U::Output;
	fn set_opti(&mut self, index: usize, value: T);
}

impl<T> SliceExt<T> for [T] {
	fn get_opti<U: SliceIndex<[T]>>(&self, index: U) -> &U::Output {
		#[cfg(debug_assertions)]
		{
			&self[index]
		}
		#[cfg(not(debug_assertions))]
		unsafe {
			self.get_unchecked(index)
		}
	}
	fn get_opti_mut<U: SliceIndex<[T]>>(&mut self, index: U) -> &mut U::Output {
		#[cfg(debug_assertions)]
		{
			&mut self[index]
		}
		#[cfg(not(debug_assertions))]
		unsafe {
			self.get_unchecked_mut(index)
		}
	}
	fn set_opti(&mut self, index: usize, value: T) {
		#[cfg(debug_assertions)]
		{
			self[index] = value;
		}
		#[cfg(not(debug_assertions))]
		unsafe {
			*self.get_unchecked_mut(index) = value;
		}
	}
}

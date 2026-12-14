use std::any::Any;
use std::fmt::Debug;
use std::sync::Arc;

pub trait DebugAny: Any + Debug {
	fn as_any(&self) -> &dyn Any;
	fn as_any_mut(&mut self) -> &mut dyn Any;
	fn dyn_eq(&self, other: &dyn DebugAny) -> bool;
}
impl<T: Any + Debug + PartialEq> DebugAny for T {
	fn as_any(&self) -> &dyn Any { self }
	fn as_any_mut(&mut self) -> &mut dyn Any { self }
	
	fn dyn_eq(&self, other: &dyn DebugAny) -> bool {
		other.as_any().downcast_ref::<T>().map_or(false, |o| self == o)
	}
}

impl PartialEq for dyn DebugAny {
	fn eq(&self, other: &Self) -> bool {
		self.dyn_eq(other)
	}
}

#[derive(Debug, Clone)]
pub struct AnyContainer(Arc<dyn DebugAny + Sync + Send>);

impl AnyContainer {
	pub fn new(value: impl DebugAny + Sync + Send) -> AnyContainer {
		AnyContainer(Arc::new(value))
	}
	
	pub fn empty() -> AnyContainer {
		AnyContainer::new(0u8)
	}
	
	pub fn is_empty(&self) -> bool {
		if let Some(v) = self.as_any().downcast_ref::<u8>() {
			return *v == 0u8;
		}
		false
	}
	
	pub fn get<R: 'static>(&self) -> Option<&R> {
		self.as_any().downcast_ref::<R>()
	}
	
	pub fn get_mut<R: 'static>(&mut self) -> Option<&mut R> {
		self.as_any_mut().downcast_mut::<R>()
	}
	
	// pub fn is<R: 'static>(&self) -> bool {
	// 	self.as_any().is::<R>()
	// }
}

impl PartialEq for AnyContainer {
	fn eq(&self, other: &Self) -> bool {
		self.dyn_eq(other)
	}
}

pub mod sized;
pub use sized::ArrayGuard;
#[cfg(feature = "async_parsing")]
pub use sized::ArrayParse;
pub mod dynamic;
pub use dynamic::{ArraySize, DynamicArray, TryFromArraySize};

#[cfg(feature = "sync_parsing")]
pub use dynamic::DynamicArrayIter;
#[cfg(feature = "async_parsing")]
pub use dynamic::{AsyncDynamicArrayIter, DynamicArrayParse};

pub mod null_terminated;
pub use null_terminated::NullTerminated;

pub mod predicated;
#[cfg(feature = "async_parsing")]
pub use predicated::AsyncPredicatedParse;
pub use predicated::PredicatedArray;

pub trait ArrayBounds<S> {
    const MIN: Option<S> = None;
    const MAX: Option<S> = None;
}

impl<S> ArrayBounds<S> for () {}

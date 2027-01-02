use crate::TryFromArraySize;

#[cfg(feature = "async_parsing")]
pub mod async_reader;
#[cfg(feature = "async_parsing")]
pub use async_reader::{
    AsyncRandomAccessReader, AsyncReadCstr, AsyncReader, AsyncSeek, BackwardsPollReader,
    PollReader, RandomAccessPollReader,
};
#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
pub mod extensions;
#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
pub use extensions::{BacktrackReader, ErrorDetectionReader, TrailingReader};
#[cfg(feature = "sync_parsing")]
pub mod sync_reader;
#[cfg(feature = "sync_parsing")]
pub use sync_reader::{BackwardsReader, RandomAccessReader, Reader};
#[cfg(feature = "provided_readers")]
pub mod provided;
#[cfg(all(feature = "provided_readers", feature = "sync_parsing"))]
pub use provided::FromBytes;
#[cfg(all(feature = "provided_readers", feature = "async_parsing"))]
pub use provided::FromBytesAsync;
#[cfg(feature = "provided_readers")]
pub use provided::InMemoryReader;

pub trait Readable<O> {
    fn offset(&self) -> O;
    fn remaining_size(&self) -> O;

    fn extent(&self) -> crate::Extent<O, O> {
        let offset = self.offset();
        let len = self.remaining_size();
        crate::Extent { offset, len }
    }
}

impl<'a, O, R: Readable<O>> Readable<O> for &'a R {
    fn offset(&self) -> O {
        R::offset(self)
    }

    fn remaining_size(&self) -> O {
        R::remaining_size(self)
    }
}

impl<'a, O, R: Readable<O>> Readable<O> for &'a mut R {
    fn offset(&self) -> O {
        R::offset(self)
    }

    fn remaining_size(&self) -> O {
        R::remaining_size(self)
    }
}

#[cfg(all(
    feature = "provided_readers",
    feature = "std",
    unix,
    feature = "async_parsing"
))]
pub use provided::AsyncFileReader;
#[cfg(all(
    feature = "provided_readers",
    feature = "std",
    unix,
    feature = "sync_parsing"
))]
pub use provided::FileReader;

macro_rules! offset_trait {
   ($($t:path),+ $(,)?) => {
       pub trait Offset: $($t+)+ {}
       impl <T: $($t+)+ > Offset for T {}
    };
}

offset_trait! {
    core::cmp::PartialOrd,
    core::cmp::PartialEq,
    core::ops::Add<Output = Self>,
    core::ops::Sub<Output = Self>,
    CheckedArithmetic,
    TryFrom<usize>,
    TryInto<usize>,
    TryFromArraySize,
    Copy,
}

macro_rules! checked_arithmetic {
    ($($t:ty),* $(,)?) => {
        pub trait CheckedArithmetic: Sized {
            const ZERO: Self;
            fn checked_add(&self, rhs: &Self) -> Option<Self>;
            fn checked_sub(&self, rhs: &Self) -> Option<Self>;
        }

        $(
            impl CheckedArithmetic for $t {
                const ZERO: Self = 0;
                fn checked_add(&self, rhs: &Self) -> Option<Self> {
                    <$t>::checked_add(*self, *rhs)
                }
                fn checked_sub(&self, rhs: &Self) -> Option<Self> {
                    <$t>::checked_sub(*self, *rhs)
                }
            }
        )*
    }
}

checked_arithmetic! {
    u8, u16, u32, u64, usize,
}

/// used for nested parsing
/// e.g swapping out the readers offset for another
/// to be able to backtrack / read ahead to a known position
pub trait SwapOffsets<O> {
    fn swap_offsets(&mut self, offset: &mut O);
    fn swap_offsets_pin(self: core::pin::Pin<&mut Self>, offset: &mut O);
}

impl<'a, O, S: SwapOffsets<O>> SwapOffsets<O> for &'a mut S {
    fn swap_offsets(&mut self, offset: &mut O) {
        S::swap_offsets(self, offset)
    }
    fn swap_offsets_pin(mut self: core::pin::Pin<&mut Self>, offset: &mut O) {
        self.as_mut().swap_offsets(offset)
    }
}

/// used for stealing the current reader in an async state machine
pub trait TakeReader<P, R> {
    fn take_reader(self) -> (R, P);
    fn borrow_reader(&mut self) -> (&mut R, &P);
}

#[macro_export]
macro_rules! impl_take_reader {
    () => {
        fn take_reader(self) -> (R, P) {
            match self {
                Self::Done(reader, opts) => return (reader, opts),
                _ => unreachable!("invalid state"),
            }
        }
    };
}

pub use impl_take_reader;

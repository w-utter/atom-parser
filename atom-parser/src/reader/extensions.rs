#[cfg(feature = "async_parsing")]
use crate::PollReader;
#[cfg(feature = "sync_parsing")]
use crate::Reader;
use crate::{CombinedHasher, IoError, Offset, Readable, SwapOffsets};

#[cfg(feature = "async_parsing")]
use core::pin::Pin;
#[cfg(feature = "async_parsing")]
use core::task::{Context, Poll};

// reader that backtracks to known offsets
// for things like iterating over collections
mod backtrack_reader {
    use super::*;
    pub struct BacktrackReader<O, R: SwapOffsets<O>> {
        pub reader: R,
        stored_offset: O,
    }

    impl<O, R: SwapOffsets<O>> BacktrackReader<O, R> {
        pub fn new(mut reader: R, mut backtrack_to: O) -> Self {
            reader.swap_offsets(&mut backtrack_to);
            Self {
                reader,
                stored_offset: backtrack_to,
            }
        }
    }

    impl<O, R: SwapOffsets<O>> Drop for BacktrackReader<O, R> {
        fn drop(&mut self) {
            self.reader.swap_offsets(&mut self.stored_offset)
        }
    }

    impl<O, S: SwapOffsets<O>> SwapOffsets<O> for BacktrackReader<O, S> {
        fn swap_offsets(&mut self, offset: &mut O) {
            self.reader.swap_offsets(offset)
        }
    }

    impl<O, R: Readable<O> + SwapOffsets<O>> Readable<O> for BacktrackReader<O, R> {
        fn remaining_size(&self) -> O {
            self.reader.remaining_size()
        }
        fn offset(&self) -> O {
            self.reader.offset()
        }
    }

    #[cfg(feature = "sync_parsing")]
    impl<O: Offset, R: Reader<O> + SwapOffsets<O>> Reader<O> for BacktrackReader<O, R> {
        fn read(&mut self, bytes: &mut [u8]) -> Result<(), IoError> {
            self.reader.read(bytes)
        }

        fn try_peek<F: FnOnce(&[u8; M]) -> Result<U, IoError>, U, const M: usize>(
            &mut self,
            f: F,
        ) -> Result<U, IoError> {
            self.reader.try_peek(f)
        }

        fn seek(&mut self, amt: O) -> Result<(), IoError> {
            self.reader.seek(amt)
        }

        #[cfg(feature = "alloc")]
        fn read_extent_in<A: alloc::alloc::Allocator>(
            &self,
            extent: crate::Extent<O, O>,
            alloc: A,
        ) -> Result<alloc::boxed::Box<[u8], A>, crate::ExtentError> {
            self.reader.read_extent_in(extent, alloc)
        }

        fn read_extent_with(
            &self,
            extent: crate::Extent<O, O>,
            buf: &mut [u8],
        ) -> Result<(), IoError> {
            self.reader.read_extent_with(extent, buf)
        }

        fn read_with_hash<H: crate::Hasher>(
            &mut self,
            bytes: &mut [u8],
            hasher: &mut H,
        ) -> Result<(), IoError> {
            self.reader.read_with_hash(bytes, hasher)
        }
        fn seek_with_hash<H: crate::Hasher>(
            &mut self,
            amt: O,
            hasher: &mut H,
        ) -> Result<(), IoError> {
            self.reader.seek_with_hash(amt, hasher)
        }

        fn read_until<
            F: FnMut(&[u8; M]) -> bool,
            const M: usize,
            const ADVANCE_AFTER_PRED: bool,
        >(
            &mut self,
            f: F,
        ) -> Result<O, IoError> {
            self.reader.read_until::<_, _, ADVANCE_AFTER_PRED>(f)
        }
        fn read_until_with_hash<
            F: FnMut(&[u8; M]) -> bool,
            const M: usize,
            H: crate::Hasher,
            const ADVANCE_AFTER_PRED: bool,
        >(
            &mut self,
            f: F,
            hasher: &mut H,
        ) -> Result<O, IoError> {
            self.reader
                .read_until_with_hash::<_, _, _, ADVANCE_AFTER_PRED>(f, hasher)
        }
    }

    #[cfg(feature = "async_parsing")]
    impl<O: Offset + Unpin, R: PollReader<O> + SwapOffsets<O> + Unpin> PollReader<O>
        for BacktrackReader<O, R>
    {
        fn poll_read(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            buf: &mut [u8],
        ) -> Poll<Result<(), IoError>> {
            Pin::new(&mut self.reader).poll_read(cx, buf)
        }

        fn poll_try_peek<F: FnOnce(&[u8; M]) -> Result<R2, IoError>, R2, const M: usize>(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            f: F,
        ) -> Poll<Result<R2, IoError>> {
            Pin::new(&mut self.reader).poll_try_peek(cx, f)
        }

        fn poll_read_until<
            F: FnMut(&[u8; M]) -> bool,
            const M: usize,
            const ADVANCE_AFTER_PRED: bool,
        >(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            f: F,
        ) -> Poll<Result<O, IoError>> {
            Pin::new(&mut self.reader).poll_read_until::<_, _, ADVANCE_AFTER_PRED>(cx, f)
        }

        fn seek_start(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            amt: O,
        ) -> Result<(), IoError> {
            Pin::new(&mut self.reader).seek_start(cx, amt)
        }

        fn poll_seek_complete(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
        ) -> Poll<Result<(), IoError>> {
            Pin::new(&mut self.reader).poll_seek_complete(cx)
        }

        fn poll_read_with_hash<H: crate::Hasher>(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            buf: &mut [u8],
            hasher: &mut H,
        ) -> Poll<Result<(), IoError>> {
            Pin::new(&mut self.reader).poll_read_with_hash(cx, buf, hasher)
        }

        fn poll_read_until_with_hash<
            F: FnMut(&[u8; M]) -> bool,
            const M: usize,
            H: crate::Hasher,
            const ADVANCE_AFTER_PRED: bool,
        >(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            f: F,
            hasher: &mut H,
        ) -> Poll<Result<O, IoError>> {
            Pin::new(&mut self.reader)
                .poll_read_until_with_hash::<_, _, _, ADVANCE_AFTER_PRED>(cx, f, hasher)
        }
        fn seek_start_with_hash<H: crate::Hasher>(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            amt: O,
            hasher: &mut H,
        ) -> Result<(), IoError> {
            Pin::new(&mut self.reader).seek_start_with_hash(cx, amt, hasher)
        }
        fn poll_seek_complete_with_hash<H: crate::Hasher>(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            hasher: &mut H,
        ) -> Poll<Result<(), IoError>> {
            Pin::new(&mut self.reader).poll_seek_complete_with_hash(cx, hasher)
        }

        #[cfg(feature = "alloc")]
        fn poll_read_extent<A: alloc::alloc::Allocator>(
            mut self: Pin<&mut Self>,
            extent: &crate::Extent<O, O>,
            buf: &mut alloc::vec::Vec<u8, A>,
            cx: &mut Context<'_>,
        ) -> Poll<Result<(), crate::ExtentError>> {
            Pin::new(&mut self.reader).poll_read_extent(extent, buf, cx)
        }

        fn poll_read_extent_with(
            mut self: Pin<&mut Self>,
            extent: &crate::Extent<O, O>,
            buf: &mut [u8],
            cx: &mut Context<'_>,
        ) -> Poll<Result<(), crate::IoError>> {
            Pin::new(&mut self.reader).poll_read_extent_with(extent, buf, cx)
        }
    }
}
pub use backtrack_reader::*;

// reader with a capped size
// mostly for nested parsing when sizes are known
// e.g nested atoms
mod trailing_reader {
    pub use super::*;
    pub struct TrailingReader<O, R> {
        pub reader: R,
        max_offset: O,
    }

    impl<O, R> TrailingReader<O, R> {
        pub fn new(reader: R, max_offset: O) -> Self {
            Self { reader, max_offset }
        }
    }

    impl<O, S: SwapOffsets<O>> SwapOffsets<O> for TrailingReader<O, S> {
        fn swap_offsets(&mut self, offset: &mut O) {
            self.reader.swap_offsets(offset)
        }
    }

    impl<O: Offset, R: Readable<O>> Readable<O> for TrailingReader<O, R> {
        fn remaining_size(&self) -> O {
            self.max_offset
                .checked_sub(&self.reader.offset())
                .unwrap_or(O::ZERO)
        }
        fn offset(&self) -> O {
            self.reader.offset()
        }
    }

    #[cfg(feature = "sync_parsing")]
    impl<O: Offset, R: Reader<O>> Reader<O> for TrailingReader<O, R> {
        fn read(&mut self, bytes: &mut [u8]) -> Result<(), IoError> {
            let res: Result<O, _> = bytes.len().try_into();
            match res {
                Ok(len) if len > self.remaining_size() => {
                    return Err(IoError::UnexpectedEndOfData);
                }
                Err(_) => {
                    return Err(IoError::Io(core::io::ErrorKind::FileTooLarge.into()));
                }
                _ => (),
            }

            self.reader.read(bytes)?;
            Ok(())
        }

        fn try_peek<F: FnOnce(&[u8; M]) -> Result<U, IoError>, U, const M: usize>(
            &mut self,
            f: F,
        ) -> Result<U, IoError> {
            self.reader.try_peek(f)
        }

        fn seek(&mut self, amt: O) -> Result<(), IoError> {
            if amt > self.remaining_size() {
                return Err(IoError::UnexpectedEndOfData);
            }
            self.reader.seek(amt)?;
            Ok(())
        }

        #[cfg(feature = "alloc")]
        fn read_extent_in<A: alloc::alloc::Allocator>(
            &self,
            extent: crate::Extent<O, O>,
            alloc: A,
        ) -> Result<alloc::boxed::Box<[u8], A>, crate::ExtentError> {
            self.reader.read_extent_in(extent, alloc)
        }

        fn read_extent_with(
            &self,
            extent: crate::Extent<O, O>,
            buf: &mut [u8],
        ) -> Result<(), IoError> {
            self.reader.read_extent_with(extent, buf)
        }

        fn read_with_hash<H: crate::Hasher>(
            &mut self,
            bytes: &mut [u8],
            hasher: &mut H,
        ) -> Result<(), IoError> {
            let res: Result<O, _> = bytes.len().try_into();
            match res {
                Ok(len) if len > self.remaining_size() => {
                    return Err(IoError::UnexpectedEndOfData);
                }
                Err(_) => {
                    return Err(IoError::Io(core::io::ErrorKind::FileTooLarge.into()));
                }
                _ => (),
            }

            self.reader.read_with_hash(bytes, hasher)?;
            Ok(())
        }
        fn seek_with_hash<H: crate::Hasher>(
            &mut self,
            amt: O,
            hasher: &mut H,
        ) -> Result<(), IoError> {
            if amt > self.remaining_size() {
                return Err(IoError::UnexpectedEndOfData);
            }
            self.reader.seek_with_hash(amt, hasher)
        }

        fn read_until<
            F: FnMut(&[u8; M]) -> bool,
            const M: usize,
            const ADVANCE_AFTER_PRED: bool,
        >(
            &mut self,
            f: F,
        ) -> Result<O, IoError> {
            let remaining = self.remaining_size();
            let len = self.reader.read_until::<_, _, ADVANCE_AFTER_PRED>(f)?;

            if len > remaining {
                return Err(IoError::UnexpectedEndOfData);
            }
            Ok(len)
        }
        fn read_until_with_hash<
            F: FnMut(&[u8; M]) -> bool,
            const M: usize,
            H: crate::Hasher,
            const ADVANCE_AFTER_PRED: bool,
        >(
            &mut self,
            f: F,
            hasher: &mut H,
        ) -> Result<O, IoError> {
            let remaining = self.remaining_size();
            let len = self
                .reader
                .read_until_with_hash::<_, _, _, ADVANCE_AFTER_PRED>(f, hasher)?;

            if len > remaining {
                return Err(IoError::UnexpectedEndOfData);
            }
            Ok(len)
        }
    }

    #[cfg(feature = "async_parsing")]
    impl<O: Offset + Unpin, R: PollReader<O> + Unpin> PollReader<O> for TrailingReader<O, R> {
        fn poll_read(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            buf: &mut [u8],
        ) -> Poll<Result<(), IoError>> {
            let res: Result<O, _> = buf.len().try_into();
            match res {
                Ok(len) if len > self.remaining_size() => {
                    return Poll::Ready(Err(IoError::UnexpectedEndOfData));
                }
                Err(_) => {
                    return Poll::Ready(Err(IoError::Io(core::io::ErrorKind::FileTooLarge.into())));
                }
                _ => (),
            }

            Pin::new(&mut self.reader).poll_read(cx, buf)
        }

        fn poll_try_peek<F: FnOnce(&[u8; M]) -> Result<R2, IoError>, R2, const M: usize>(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            f: F,
        ) -> Poll<Result<R2, IoError>> {
            let res: Result<O, _> = M.try_into();
            match res {
                Ok(len) if len > self.remaining_size() => {
                    return Poll::Ready(Err(IoError::UnexpectedEndOfData));
                }
                Err(_) => {
                    return Poll::Ready(Err(IoError::Io(core::io::ErrorKind::FileTooLarge.into())));
                }
                _ => (),
            }
            Pin::new(&mut self.reader).poll_try_peek(cx, f)
        }

        fn poll_read_until<
            F: FnMut(&[u8; M]) -> bool,
            const M: usize,
            const ADVANCE_AFTER_PRED: bool,
        >(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            f: F,
        ) -> Poll<Result<O, IoError>> {
            // let remaining = self.remaining_size();
            let len = core::task::ready!(
                Pin::new(&mut self.reader).poll_read_until::<_, _, ADVANCE_AFTER_PRED>(cx, f)
            )?;

            // FIXME: for any checked async read with multiple await points
            // ex read_until, any hash fn, etc. the stored remaining lenght will not be valid
            // since the remaining length is gotten every time (e.g its not held across await points)
            // it would need to be stored in the state of the reader to be able to properly work
            /*
            if len > remaining {
                return Poll::Ready(Err(IoError::UnexpectedEndOfData));
            }
            */
            Poll::Ready(Ok(len))
        }

        fn seek_start(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            amt: O,
        ) -> Result<(), IoError> {
            if amt > self.remaining_size() {
                return Err(IoError::UnexpectedEndOfData);
            }
            Pin::new(&mut self.reader).seek_start(cx, amt)
        }

        fn poll_seek_complete(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
        ) -> Poll<Result<(), IoError>> {
            Pin::new(&mut self.reader).poll_seek_complete(cx)
        }

        fn poll_read_with_hash<H: crate::Hasher>(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            buf: &mut [u8],
            hasher: &mut H,
        ) -> Poll<Result<(), IoError>> {
            let res: Result<O, _> = buf.len().try_into();
            match res {
                Ok(len) if len > self.remaining_size() => {
                    return Poll::Ready(Err(IoError::UnexpectedEndOfData));
                }
                Err(_) => {
                    return Poll::Ready(Err(IoError::Io(core::io::ErrorKind::FileTooLarge.into())));
                }
                _ => (),
            }

            Pin::new(&mut self.reader).poll_read_with_hash(cx, buf, hasher)
        }
        fn poll_read_until_with_hash<
            F: FnMut(&[u8; M]) -> bool,
            const M: usize,
            H: crate::Hasher,
            const ADVANCE_AFTER_PRED: bool,
        >(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            f: F,
            hasher: &mut H,
        ) -> Poll<Result<O, IoError>> {
            let remaining = self.remaining_size();
            let len = core::task::ready!(
                Pin::new(&mut self.reader)
                    .poll_read_until_with_hash::<_, _, _, ADVANCE_AFTER_PRED>(cx, f, hasher)
            )?;

            if len > remaining {
                return Poll::Ready(Err(IoError::UnexpectedEndOfData));
            }
            Poll::Ready(Ok(len))
        }

        fn seek_start_with_hash<H: crate::Hasher>(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            amt: O,
            hasher: &mut H,
        ) -> Result<(), IoError> {
            if amt > self.remaining_size() {
                return Err(IoError::UnexpectedEndOfData);
            }
            Pin::new(&mut self.reader).seek_start_with_hash(cx, amt, hasher)
        }
        fn poll_seek_complete_with_hash<H: crate::Hasher>(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            hasher: &mut H,
        ) -> Poll<Result<(), IoError>> {
            Pin::new(&mut self.reader).poll_seek_complete_with_hash(cx, hasher)
        }

        #[cfg(feature = "alloc")]
        fn poll_read_extent<A: alloc::alloc::Allocator>(
            mut self: Pin<&mut Self>,
            extent: &crate::Extent<O, O>,
            buf: &mut alloc::vec::Vec<u8, A>,
            cx: &mut Context<'_>,
        ) -> Poll<Result<(), crate::ExtentError>> {
            Pin::new(&mut self.reader).poll_read_extent(extent, buf, cx)
        }

        fn poll_read_extent_with(
            mut self: Pin<&mut Self>,
            extent: &crate::Extent<O, O>,
            buf: &mut [u8],
            cx: &mut Context<'_>,
        ) -> Poll<Result<(), crate::IoError>> {
            Pin::new(&mut self.reader).poll_read_extent_with(extent, buf, cx)
        }
    }
}
pub use trailing_reader::*;

impl<O: core::ops::Add<Output = O> + Copy, R: SwapOffsets<O>>
    BacktrackReader<O, TrailingReader<O, R>>
{
    pub fn from_extent(reader: R, extent: crate::Extent<O, O>) -> Self {
        let crate::Extent { offset, len } = extent;
        let max_offset = offset + len;
        BacktrackReader::new(TrailingReader::new(reader, max_offset), offset)
    }
}

mod error_detection_reader {
    pub use super::*;
    pub struct ErrorDetectionReader<H, R> {
        hasher: H,
        reader: R,
    }

    impl<H, R> ErrorDetectionReader<H, R> {
        pub fn new_with(reader: R, hasher: H) -> Self {
            Self { hasher, reader }
        }

        pub fn split(self) -> (H, R) {
            (self.hasher, self.reader)
        }

        pub fn reader(&mut self) -> &mut R {
            &mut self.reader
        }
    }

    impl<H, O, R: Readable<O>> Readable<O> for ErrorDetectionReader<H, R> {
        fn remaining_size(&self) -> O {
            self.reader.remaining_size()
        }
        fn offset(&self) -> O {
            self.reader.offset()
        }
    }

    #[cfg(feature = "sync_parsing")]
    impl<H: crate::Hasher, O: Offset, R: Reader<O>> Reader<O> for ErrorDetectionReader<H, R> {
        fn read(&mut self, bytes: &mut [u8]) -> Result<(), IoError> {
            self.reader.read_with_hash(bytes, &mut self.hasher)
        }

        fn try_peek<F: FnOnce(&[u8; M]) -> Result<U, IoError>, U, const M: usize>(
            &mut self,
            f: F,
        ) -> Result<U, IoError> {
            self.reader.try_peek(f)
        }

        fn seek(&mut self, amt: O) -> Result<(), IoError> {
            self.reader.seek_with_hash(amt, &mut self.hasher)
        }

        #[cfg(feature = "alloc")]
        fn read_extent_in<A: alloc::alloc::Allocator>(
            &self,
            _: crate::Extent<O, O>,
            _: A,
        ) -> Result<alloc::boxed::Box<[u8], A>, crate::ExtentError> {
            panic!("cannot use read_extent_in with ErrorDetectionReader")
        }

        fn read_extent_with(&self, _: crate::Extent<O, O>, _: &mut [u8]) -> Result<(), IoError> {
            panic!("cannot use read_extent_with with ErrorDetectionReader")
        }

        fn read_with_hash<H2: crate::Hasher>(
            &mut self,
            bytes: &mut [u8],
            hash: &mut H2,
        ) -> Result<(), IoError> {
            let mut combined = CombinedHasher::combine_hashes(&mut self.hasher, hash);
            self.reader.read_with_hash(bytes, &mut combined)
        }
        fn seek_with_hash<H2: crate::Hasher>(
            &mut self,
            amt: O,
            hash: &mut H2,
        ) -> Result<(), IoError> {
            let mut combined = CombinedHasher::combine_hashes(&mut self.hasher, hash);
            self.reader.seek_with_hash(amt, &mut combined)
        }

        fn read_until<
            F: FnMut(&[u8; M]) -> bool,
            const M: usize,
            const ADVANCE_AFTER_PRED: bool,
        >(
            &mut self,
            f: F,
        ) -> Result<O, IoError> {
            self.reader
                .read_until_with_hash::<_, _, _, ADVANCE_AFTER_PRED>(f, &mut self.hasher)
        }
        fn read_until_with_hash<
            F: FnMut(&[u8; M]) -> bool,
            const M: usize,
            H2: crate::Hasher,
            const ADVANCE_AFTER_PRED: bool,
        >(
            &mut self,
            f: F,
            hasher: &mut H2,
        ) -> Result<O, IoError> {
            let mut combined = CombinedHasher::combine_hashes(&mut self.hasher, hasher);
            self.reader
                .read_until_with_hash::<_, _, _, ADVANCE_AFTER_PRED>(f, &mut combined)
        }
    }

    #[cfg(feature = "async_parsing")]
    impl<H: crate::hash::FullHasher + Unpin, O: Offset + Unpin, R: PollReader<O> + Unpin>
        PollReader<O> for ErrorDetectionReader<H, R>
    {
        fn poll_read(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            buf: &mut [u8],
        ) -> Poll<Result<(), IoError>> {
            let Self { reader, hasher } = &mut *self;
            let mut hasher = hasher;
            Pin::new(reader).poll_read_with_hash(cx, buf, &mut hasher)
        }

        fn poll_try_peek<F: FnOnce(&[u8; M]) -> Result<R2, IoError>, R2, const M: usize>(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            f: F,
        ) -> Poll<Result<R2, IoError>> {
            Pin::new(&mut self.reader).poll_try_peek(cx, f)
        }

        fn poll_read_until<
            F: FnMut(&[u8; M]) -> bool,
            const M: usize,
            const ADVANCE_AFTER_PRED: bool,
        >(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            f: F,
        ) -> Poll<Result<O, IoError>> {
            let Self { reader, hasher } = &mut *self;
            let mut hasher = hasher;
            Pin::new(reader).poll_read_until_with_hash::<_, _, _, ADVANCE_AFTER_PRED>(
                cx,
                f,
                &mut hasher,
            )
        }

        fn seek_start(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            amt: O,
        ) -> Result<(), IoError> {
            let Self { reader, hasher } = &mut *self;
            let mut hasher = hasher;
            Pin::new(reader).seek_start_with_hash(cx, amt, &mut hasher)
        }

        fn poll_seek_complete(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
        ) -> Poll<Result<(), IoError>> {
            let Self { reader, hasher } = &mut *self;
            let mut hasher = hasher;
            Pin::new(reader).poll_seek_complete_with_hash(cx, &mut hasher)
        }

        fn poll_read_with_hash<H2: crate::Hasher>(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            buf: &mut [u8],
            hash: &mut H2,
        ) -> Poll<Result<(), IoError>> {
            let Self { reader, hasher } = &mut *self;
            let mut hasher = hasher;
            let mut combined = CombinedHasher::combine_hashes(&mut hasher, hash);
            Pin::new(reader).poll_read_with_hash(cx, buf, &mut combined)
        }
        fn poll_read_until_with_hash<
            F: FnMut(&[u8; M]) -> bool,
            const M: usize,
            H2: crate::Hasher,
            const ADVANCE_AFTER_PRED: bool,
        >(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            f: F,
            hash: &mut H2,
        ) -> Poll<Result<O, IoError>> {
            let Self { reader, hasher } = &mut *self;
            let mut hasher = hasher;
            let mut combined = CombinedHasher::combine_hashes(&mut hasher, hash);
            Pin::new(reader).poll_read_until_with_hash::<_, _, _, ADVANCE_AFTER_PRED>(
                cx,
                f,
                &mut combined,
            )
        }

        fn seek_start_with_hash<H2: crate::Hasher>(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            amt: O,
            hash: &mut H2,
        ) -> Result<(), IoError> {
            let Self { reader, hasher } = &mut *self;
            let mut hasher = hasher;
            let mut combined = CombinedHasher::combine_hashes(&mut hasher, hash);
            Pin::new(reader).seek_start_with_hash(cx, amt, &mut combined)
        }
        fn poll_seek_complete_with_hash<H2: crate::Hasher>(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            hash: &mut H2,
        ) -> Poll<Result<(), IoError>> {
            let Self { reader, hasher } = &mut *self;
            let mut hasher = hasher;
            let mut combined = CombinedHasher::combine_hashes(&mut hasher, hash);
            Pin::new(reader).poll_seek_complete_with_hash(cx, &mut combined)
        }

        #[cfg(feature = "alloc")]
        fn poll_read_extent<A: alloc::alloc::Allocator>(
            self: Pin<&mut Self>,
            _: &crate::Extent<O, O>,
            _: &mut alloc::vec::Vec<u8, A>,
            _: &mut Context<'_>,
        ) -> Poll<Result<(), crate::ExtentError>> {
            panic!("cannot use poll_read_extent with ErrorDetectionReader")
        }

        fn poll_read_extent_with(
            self: Pin<&mut Self>,
            _: &crate::Extent<O, O>,
            _: &mut [u8],
            _: &mut Context<'_>,
        ) -> Poll<Result<(), crate::IoError>> {
            panic!("cannot use poll_read_extent_with with ErrorDetectionReader")
        }
    }
}
pub use error_detection_reader::*;

mod backwards_reader {
    pub use super::*;

    pub struct BackwardReader<R> {
        reader: R,
    }

    impl<R> BackwardReader<R> {
        pub fn new(reader: R) -> Self {
            Self { reader }
        }
    }

    impl<O: Offset, R: Readable<O>> Readable<O> for BackwardReader<R> {
        fn remaining_size(&self) -> O {
            self.reader.offset()
        }
        fn offset(&self) -> O {
            self.reader.remaining_size()
        }
    }

    impl<O, S: SwapOffsets<O>> SwapOffsets<O> for BackwardReader<S> {
        fn swap_offsets(&mut self, offset: &mut O) {
            self.reader.swap_offsets(offset)
        }
    }

    #[cfg(feature = "sync_parsing")]
    use crate::BackwardsReader;
    #[cfg(feature = "sync_parsing")]
    impl<O: Offset, R: BackwardsReader<O>> Reader<O> for BackwardReader<R> {
        fn read(&mut self, bytes: &mut [u8]) -> Result<(), IoError> {
            self.reader.read_back(bytes)
        }

        fn try_peek<F: FnOnce(&[u8; M]) -> Result<R2, IoError>, R2, const M: usize>(
            &mut self,
            f: F,
        ) -> Result<R2, IoError> {
            self.reader.try_peek_back(f)
        }

        fn read_until<
            F: FnMut(&[u8; M]) -> bool,
            const M: usize,
            const ADVANCE_AFTER_PRED: bool,
        >(
            &mut self,
            f: F,
        ) -> Result<O, IoError> {
            self.reader.read_back_until::<_, _, ADVANCE_AFTER_PRED>(f)
        }

        fn read_until_with_hash<
            F: FnMut(&[u8; M]) -> bool,
            const M: usize,
            H: crate::Hasher,
            const ADVANCE_AFTER_PRED: bool,
        >(
            &mut self,
            f: F,
            hasher: &mut H,
        ) -> Result<O, IoError> {
            self.reader
                .read_back_until_with_hash::<_, _, _, ADVANCE_AFTER_PRED>(f, hasher)
        }

        fn seek(&mut self, amt: O) -> Result<(), IoError> {
            self.reader.seek_back(amt)
        }

        fn read_with_hash<H: crate::Hasher>(
            &mut self,
            bytes: &mut [u8],
            hasher: &mut H,
        ) -> Result<(), IoError> {
            self.reader.read_back_with_hash(bytes, hasher)
        }

        fn seek_with_hash<H: crate::Hasher>(
            &mut self,
            amt: O,
            hasher: &mut H,
        ) -> Result<(), IoError> {
            self.reader.seek_back_with_hash(amt, hasher)
        }

        #[cfg(feature = "alloc")]
        fn read_extent_in<A: alloc::alloc::Allocator>(
            &self,
            extent: crate::Extent<O, O>,
            alloc: A,
        ) -> Result<alloc::boxed::Box<[u8], A>, crate::ExtentError> {
            self.reader.read_extent_in(extent, alloc)
        }

        fn read_extent_with(
            &self,
            extent: crate::Extent<O, O>,
            buf: &mut [u8],
        ) -> Result<(), IoError> {
            self.reader.read_extent_with(extent, buf)
        }
    }

    #[cfg(feature = "async_parsing")]
    use crate::BackwardsPollReader;
    #[cfg(feature = "async_parsing")]
    impl<O: Offset, R: BackwardsPollReader<O> + Unpin> PollReader<O> for BackwardReader<R> {
        fn poll_read(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            buf: &mut [u8],
        ) -> Poll<Result<(), IoError>> {
            Pin::new(&mut self.reader).poll_read_back(cx, buf)
        }

        fn poll_try_peek<F: FnOnce(&[u8; M]) -> Result<R2, IoError>, R2, const M: usize>(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            f: F,
        ) -> Poll<Result<R2, IoError>> {
            Pin::new(&mut self.reader).poll_try_peek_back(cx, f)
        }

        fn poll_read_until<
            F: FnMut(&[u8; M]) -> bool,
            const M: usize,
            const ADVANCE_AFTER_PRED: bool,
        >(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            f: F,
        ) -> Poll<Result<O, IoError>> {
            Pin::new(&mut self.reader).poll_read_back_until::<_, _, ADVANCE_AFTER_PRED>(cx, f)
        }

        fn poll_read_until_with_hash<
            F: FnMut(&[u8; M]) -> bool,
            const M: usize,
            H: crate::Hasher,
            const ADVANCE_AFTER_PRED: bool,
        >(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            f: F,
            hasher: &mut H,
        ) -> Poll<Result<O, IoError>> {
            Pin::new(&mut self.reader)
                .poll_read_back_until_with_hash::<_, _, _, ADVANCE_AFTER_PRED>(cx, f, hasher)
        }

        fn seek_start(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            amt: O,
        ) -> Result<(), IoError> {
            Pin::new(&mut self.reader).seek_back_start(cx, amt)
        }
        fn poll_seek_complete(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
        ) -> Poll<Result<(), IoError>> {
            Pin::new(&mut self.reader).poll_seek_back_complete(cx)
        }

        fn poll_read_with_hash<H: crate::Hasher>(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            buf: &mut [u8],
            hasher: &mut H,
        ) -> Poll<Result<(), IoError>> {
            Pin::new(&mut self.reader).poll_read_back_with_hash(cx, buf, hasher)
        }

        fn seek_start_with_hash<H: crate::Hasher>(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            amt: O,
            hasher: &mut H,
        ) -> Result<(), IoError> {
            Pin::new(&mut self.reader).seek_back_start_with_hash(cx, amt, hasher)
        }

        fn poll_seek_complete_with_hash<H: crate::Hasher>(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            hasher: &mut H,
        ) -> Poll<Result<(), IoError>> {
            Pin::new(&mut self.reader).poll_seek_back_complete_with_hash(cx, hasher)
        }

        #[cfg(feature = "alloc")]
        fn poll_read_extent<A: alloc::alloc::Allocator>(
            mut self: Pin<&mut Self>,
            extent: &crate::Extent<O, O>,
            buf: &mut alloc::vec::Vec<u8, A>,
            cx: &mut Context<'_>,
        ) -> Poll<Result<(), crate::ExtentError>> {
            Pin::new(&mut self.reader).poll_read_extent(extent, buf, cx)
        }

        fn poll_read_extent_with(
            mut self: Pin<&mut Self>,
            extent: &crate::Extent<O, O>,
            buf: &mut [u8],
            cx: &mut Context<'_>,
        ) -> Poll<Result<(), crate::IoError>> {
            Pin::new(&mut self.reader).poll_read_extent_with(extent, buf, cx)
        }
    }
}
pub use backwards_reader::*;

impl<O: core::ops::Add<Output = O> + Copy, R: SwapOffsets<O> + Readable<O>>
    BacktrackReader<O, BackwardReader<R>>
{
    pub fn from_end(reader: R) -> Self {
        let end = reader.offset() + reader.remaining_size();
        BacktrackReader::new(BackwardReader::new(reader), end)
    }
}

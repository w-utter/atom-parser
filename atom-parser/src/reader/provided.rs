mod in_memory {
    #[cfg(any(feature = "async_parsing", feature = "sync_parsing"))]
    use crate::IoError;
    #[cfg(feature = "async_parsing")]
    use crate::{BackwardsPollReader, PollReader, RandomAccessPollReader};
    #[cfg(feature = "sync_parsing")]
    use crate::{BackwardsReader, RandomAccessReader, Reader};
    use crate::{Readable, SwapOffsets};

    #[cfg(feature = "async_parsing")]
    use core::pin::Pin;
    #[cfg(feature = "async_parsing")]
    use core::task::{Context, Poll};

    #[cfg(not(feature = "alloc"))]
    pub enum Bytes<'a> {
        Borrowed(&'a [u8]),
    }

    #[cfg(feature = "alloc")]
    pub enum Bytes<'a, A: alloc::alloc::Allocator = alloc::alloc::Global> {
        Borrowed(&'a [u8]),
        #[cfg(feature = "alloc")]
        Owned(alloc::vec::Vec<u8, A>),
    }

    #[cfg(feature = "alloc")]
    impl<'a, A: alloc::alloc::Allocator> Bytes<'a, A> {
        fn bytes(&self) -> &[u8] {
            match self {
                Self::Borrowed(b) => b,
                Self::Owned(o) => o.as_ref(),
            }
        }
    }

    #[cfg(not(feature = "alloc"))]
    impl<'a> Bytes<'a> {
        fn bytes(&self) -> &[u8] {
            match self {
                Self::Borrowed(b) => b,
            }
        }
    }

    #[cfg(feature = "alloc")]
    pub struct InMemoryReader<'a, A: alloc::alloc::Allocator = alloc::alloc::Global> {
        bytes: Bytes<'a, A>,
        offset: usize,
    }

    #[cfg(not(feature = "alloc"))]
    pub struct InMemoryReader<'a> {
        bytes: Bytes<'a>,
        offset: usize,
    }

    impl InMemoryReader<'_> {
        #[cfg(feature = "std")]
        pub fn from_path<P: AsRef<std::path::Path>>(p: P) -> Result<Self, IoError> {
            let bytes = std::fs::read(p)?;
            Ok(Self {
                bytes: Bytes::Owned(bytes),
                offset: 0,
            })
        }

        pub fn from_bytes<'a>(bytes: &'a [u8]) -> InMemoryReader<'a> {
            InMemoryReader {
                offset: 0,
                bytes: Bytes::Borrowed(bytes),
            }
        }

        #[cfg(feature = "alloc")]
        pub fn from_buf<A: alloc::alloc::Allocator>(
            buf: alloc::vec::Vec<u8, A>,
        ) -> InMemoryReader<'static, A> {
            InMemoryReader {
                offset: 0,
                bytes: Bytes::Owned(buf),
            }
        }
    }

    impl SwapOffsets<usize> for InMemoryReader<'_> {
        fn swap_offsets(&mut self, offset: &mut usize) {
            core::mem::swap(&mut self.offset, offset)
        }
    }

    impl Readable<usize> for InMemoryReader<'_> {
        fn remaining_size(&self) -> usize {
            self.bytes
                .bytes()
                .len()
                .checked_sub(self.offset)
                .unwrap_or_default()
        }
        fn offset(&self) -> usize {
            core::cmp::min(self.offset, self.bytes.bytes().len())
        }
    }

    #[cfg(feature = "sync_parsing")]
    impl Reader<usize> for InMemoryReader<'_> {
        fn read(&mut self, bytes: &mut [u8]) -> Result<(), IoError> {
            let remaining = Readable::remaining_size(self);
            if remaining < bytes.len() {
                return Err(IoError::UnexpectedEndOfData);
            }
            bytes.copy_from_slice(&self.bytes.bytes()[self.offset..self.offset + bytes.len()]);
            self.offset += bytes.len();
            Ok(())
        }

        fn try_peek<F: FnOnce(&[u8; M]) -> Result<U, IoError>, U, const M: usize>(
            &mut self,
            f: F,
        ) -> Result<U, IoError> {
            self.bytes.bytes()[self.offset..]
                .first_chunk()
                .map(f)
                .ok_or(IoError::UnexpectedEndOfData)?
        }

        fn seek(&mut self, amt: usize) -> Result<(), IoError> {
            let remaining = Readable::remaining_size(self);
            if amt > remaining {
                return Err(IoError::UnexpectedEndOfData);
            }
            self.offset += amt;
            Ok(())
        }

        fn read_with_hash<H: crate::Hasher>(
            &mut self,
            bytes: &mut [u8],
            hasher: &mut H,
        ) -> Result<(), IoError> {
            self.read(bytes)?;
            hasher.hash(bytes);
            Ok(())
        }
        fn seek_with_hash<H: crate::Hasher>(
            &mut self,
            amt: usize,
            hasher: &mut H,
        ) -> Result<(), IoError> {
            let starting_offset = self.offset;
            self.seek(amt)?;
            let ending_offset = self.offset;
            hasher.hash(&self.bytes.bytes()[starting_offset..ending_offset]);
            Ok(())
        }

        fn read_until<
            F: FnMut(&[u8; M]) -> bool,
            const M: usize,
            const ADVANCE_AFTER_PRED: bool,
        >(
            &mut self,
            mut f: F,
        ) -> Result<usize, IoError> {
            let bytes = &self.bytes.bytes()[self.offset..];
            let out_len = bytes
                .array_windows::<M>()
                .position(|bytes| f(bytes))
                .ok_or(IoError::UnexpectedEndOfData)?;
            let mut len = out_len;

            if ADVANCE_AFTER_PRED {
                len += M;
            }
            self.offset += len;
            Ok(out_len)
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
        ) -> Result<usize, IoError> {
            let starting_offset = self.offset;
            let res = self.read_until::<_, _, ADVANCE_AFTER_PRED>(f)?;
            let ending_offset = self.offset;
            hasher.hash(&self.bytes.bytes()[starting_offset..ending_offset]);
            Ok(res)
        }
    }

    #[cfg(feature = "sync_parsing")]
    impl RandomAccessReader<usize> for InMemoryReader<'_> {
        #[cfg(feature = "alloc")]
        fn read_extent_in<A: alloc::alloc::Allocator>(
            &self,
            extent: crate::Extent<usize, usize>,
            alloc: A,
        ) -> Result<alloc::boxed::Box<[u8], A>, crate::ExtentError> {
            if extent.offset + extent.len > self.bytes.bytes().len() {
                return Err(crate::ExtentError::Io(IoError::UnexpectedEndOfData));
            }

            let bytes = &self.bytes.bytes()[extent.offset..(extent.offset + extent.len)];

            let mut v = alloc::vec::Vec::new_in(alloc);
            v.try_reserve_exact(bytes.len())
                .map_err(|_| alloc::alloc::AllocError)?;
            v.extend_from_slice(bytes);
            Ok(v.into_boxed_slice())
        }

        fn read_extent_with(
            &self,
            extent: crate::Extent<usize, usize>,
            buf: &mut [u8],
        ) -> Result<(), IoError> {
            if extent.offset + extent.len > self.bytes.bytes().len() {
                return Err(IoError::UnexpectedEndOfData);
            }
            let bytes = &self.bytes.bytes()[extent.offset..(extent.offset + extent.len)];
            if bytes.len() > buf.len() {
                return Err(IoError::Io(core::io::ErrorKind::InvalidData.into()));
            }
            buf[..bytes.len()].copy_from_slice(bytes);
            Ok(())
        }
    }

    #[cfg(feature = "sync_parsing")]
    impl BackwardsReader<usize> for InMemoryReader<'_> {
        fn read_back(&mut self, bytes: &mut [u8]) -> Result<(), IoError> {
            let remaining = Readable::offset(self);
            if remaining < bytes.len() {
                return Err(IoError::UnexpectedEndOfData);
            }
            bytes.copy_from_slice(&self.bytes.bytes()[self.offset - bytes.len()..self.offset]);
            self.offset -= bytes.len();
            Ok(())
        }

        fn try_peek_back<F: FnOnce(&[u8; M]) -> Result<U, IoError>, U, const M: usize>(
            &mut self,
            f: F,
        ) -> Result<U, IoError> {
            self.bytes.bytes()[..self.offset]
                .last_chunk()
                .map(f)
                .ok_or(IoError::UnexpectedEndOfData)?
        }

        fn seek_back(&mut self, amt: usize) -> Result<(), IoError> {
            let remaining = Readable::offset(self);
            if amt > remaining {
                return Err(IoError::UnexpectedEndOfData);
            }
            self.offset -= amt;
            Ok(())
        }

        fn read_back_with_hash<H: crate::Hasher>(
            &mut self,
            bytes: &mut [u8],
            hasher: &mut H,
        ) -> Result<(), IoError> {
            self.read(bytes)?;
            hasher.hash(bytes);
            Ok(())
        }
        fn seek_back_with_hash<H: crate::Hasher>(
            &mut self,
            amt: usize,
            hasher: &mut H,
        ) -> Result<(), IoError> {
            let starting_offset = self.offset;
            self.seek_back(amt)?;
            let ending_offset = self.offset;
            hasher.hash(&self.bytes.bytes()[ending_offset..starting_offset]);
            Ok(())
        }

        fn read_back_until<
            F: FnMut(&[u8; M]) -> bool,
            const M: usize,
            const ADVANCE_AFTER_PRED: bool,
        >(
            &mut self,
            mut f: F,
        ) -> Result<usize, IoError> {
            let bytes = &self.bytes.bytes()[..self.offset];
            let out_len = bytes
                .array_windows::<M>()
                .rev()
                .position(|bytes| f(bytes))
                .ok_or(IoError::UnexpectedEndOfData)?;
            let mut len = out_len;

            if ADVANCE_AFTER_PRED {
                len += M;
            }
            self.offset -= len;
            Ok(out_len)
        }

        fn read_back_until_with_hash<
            F: FnMut(&[u8; M]) -> bool,
            const M: usize,
            H: crate::Hasher,
            const ADVANCE_AFTER_PRED: bool,
        >(
            &mut self,
            f: F,
            hasher: &mut H,
        ) -> Result<usize, IoError> {
            let starting_offset = self.offset;
            let res = self.read_back_until::<_, _, ADVANCE_AFTER_PRED>(f)?;
            let ending_offset = self.offset;
            hasher.hash(&self.bytes.bytes()[ending_offset..starting_offset]);
            Ok(res)
        }
    }

    #[cfg(feature = "async_parsing")]
    impl PollReader<usize> for InMemoryReader<'_> {
        fn poll_read(
            mut self: core::pin::Pin<&mut Self>,
            _: &mut core::task::Context<'_>,
            buf: &mut [u8],
        ) -> core::task::Poll<Result<(), IoError>> {
            let remaining = Readable::remaining_size(&*self);
            if remaining < buf.len() {
                return core::task::Poll::Ready(Err(IoError::UnexpectedEndOfData));
            }

            buf.copy_from_slice(&self.bytes.bytes()[self.offset..self.offset + buf.len()]);
            self.offset += buf.len();

            core::task::Poll::Ready(Ok(()))
        }

        fn poll_try_peek<F: FnOnce(&[u8; M]) -> Result<R2, IoError>, R2, const M: usize>(
            self: core::pin::Pin<&mut Self>,
            _: &mut core::task::Context<'_>,
            f: F,
        ) -> core::task::Poll<Result<R2, IoError>> {
            core::task::Poll::Ready(
                self.bytes.bytes()[self.offset..]
                    .first_chunk()
                    .map(f)
                    .ok_or(IoError::UnexpectedEndOfData)?,
            )
        }

        fn poll_read_until<
            F: FnMut(&[u8; M]) -> bool,
            const M: usize,
            const ADVANCE_AFTER_PRED: bool,
        >(
            mut self: core::pin::Pin<&mut Self>,
            _: &mut core::task::Context<'_>,
            mut f: F,
        ) -> core::task::Poll<Result<usize, IoError>> {
            let bytes = &self.bytes.bytes()[self.offset..];
            let out_len = bytes
                .array_windows::<M>()
                .position(|bytes| f(bytes))
                .ok_or(IoError::UnexpectedEndOfData)?;
            let mut len = out_len;

            if ADVANCE_AFTER_PRED {
                len += M;
            }
            self.offset += len;
            core::task::Poll::Ready(Ok(out_len))
        }

        fn poll_read_until_with_hash<
            F: FnMut(&[u8; M]) -> bool,
            const M: usize,
            H: crate::Hasher,
            const ADVANCE_AFTER_PRED: bool,
        >(
            mut self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
            f: F,
            hasher: &mut H,
        ) -> core::task::Poll<Result<usize, IoError>> {
            let starting_offset = self.offset;
            let res = core::task::ready!(
                self.as_mut()
                    .poll_read_until::<_, _, ADVANCE_AFTER_PRED>(cx, f)
            )?;
            let ending_offset = self.offset;
            hasher.hash(&self.bytes.bytes()[starting_offset..ending_offset]);
            core::task::Poll::Ready(Ok(res))
        }

        fn seek_start(
            mut self: core::pin::Pin<&mut Self>,
            _: &mut core::task::Context<'_>,
            amt: usize,
        ) -> Result<(), IoError> {
            let remaining = Readable::remaining_size(&*self);
            if amt > remaining {
                return Err(IoError::UnexpectedEndOfData);
            }

            self.offset += amt;
            Ok(())
        }

        fn poll_seek_complete(
            self: core::pin::Pin<&mut Self>,
            _: &mut core::task::Context<'_>,
        ) -> core::task::Poll<Result<(), IoError>> {
            core::task::Poll::Ready(Ok(()))
        }

        fn poll_read_with_hash<H: crate::Hasher>(
            self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
            buf: &mut [u8],
            hasher: &mut H,
        ) -> core::task::Poll<Result<(), IoError>> {
            core::task::ready!(self.poll_read(cx, buf))?;
            hasher.hash(buf);
            core::task::Poll::Ready(Ok(()))
        }

        fn seek_start_with_hash<H: crate::Hasher>(
            mut self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
            amt: usize,
            hasher: &mut H,
        ) -> Result<(), IoError> {
            let starting_offset = self.offset;
            self.as_mut().seek_start(cx, amt)?;
            let ending_offset = self.offset;
            hasher.hash(&self.bytes.bytes()[starting_offset..ending_offset]);
            Ok(())
        }
        fn poll_seek_complete_with_hash<H: crate::Hasher>(
            self: core::pin::Pin<&mut Self>,
            _: &mut core::task::Context<'_>,
            _: &mut H,
        ) -> core::task::Poll<Result<(), IoError>> {
            core::task::Poll::Ready(Ok(()))
        }
    }

    #[cfg(feature = "async_parsing")]
    impl RandomAccessPollReader<usize> for InMemoryReader<'_> {
        #[cfg(feature = "alloc")]
        fn poll_read_extent<A: alloc::alloc::Allocator>(
            self: core::pin::Pin<&mut Self>,
            extent: &crate::Extent<usize, usize>,
            buf: &mut alloc::vec::Vec<u8, A>,
            _: &mut core::task::Context<'_>,
        ) -> core::task::Poll<Result<(), crate::ExtentError>> {
            if extent.offset + extent.len > self.bytes.bytes().len() {
                return core::task::Poll::Ready(Err(crate::ExtentError::Io(
                    IoError::UnexpectedEndOfData,
                )));
            }

            let bytes = &self.bytes.bytes()[extent.offset..(extent.offset + extent.len)];
            buf.extend_from_slice(bytes);
            core::task::Poll::Ready(Ok(()))
        }

        fn poll_read_extent_with(
            self: core::pin::Pin<&mut Self>,
            extent: &crate::Extent<usize, usize>,
            buf: &mut [u8],
            _: &mut core::task::Context<'_>,
        ) -> core::task::Poll<Result<(), crate::IoError>> {
            if extent.offset + extent.len > self.bytes.bytes().len() {
                return core::task::Poll::Ready(Err(IoError::UnexpectedEndOfData));
            } else if extent.len > buf.len() {
                return core::task::Poll::Ready(Err(IoError::Io(
                    core::io::ErrorKind::InvalidData.into(),
                )));
            }
            let bytes = &self.bytes.bytes()[extent.offset..(extent.offset + extent.len)];

            buf[..bytes.len()].copy_from_slice(bytes);
            core::task::Poll::Ready(Ok(()))
        }
    }

    #[cfg(feature = "async_parsing")]
    impl BackwardsPollReader<usize> for InMemoryReader<'_> {
        fn poll_read_back(
            mut self: Pin<&mut Self>,
            _: &mut Context<'_>,
            bytes: &mut [u8],
        ) -> Poll<Result<(), IoError>> {
            let remaining = Readable::offset(&*self);
            if remaining < bytes.len() {
                return Poll::Ready(Err(IoError::UnexpectedEndOfData));
            }
            bytes.copy_from_slice(&self.bytes.bytes()[self.offset - bytes.len()..self.offset]);
            self.offset -= bytes.len();
            Poll::Ready(Ok(()))
        }

        fn poll_try_peek_back<F: FnOnce(&[u8; M]) -> Result<U, IoError>, U, const M: usize>(
            self: Pin<&mut Self>,
            _: &mut Context<'_>,
            f: F,
        ) -> Poll<Result<U, IoError>> {
            Poll::Ready(
                self.bytes.bytes()[..self.offset]
                    .last_chunk()
                    .map(f)
                    .ok_or(IoError::UnexpectedEndOfData)?,
            )
        }

        fn seek_back_start(
            mut self: Pin<&mut Self>,
            _: &mut Context<'_>,
            amt: usize,
        ) -> Result<(), IoError> {
            let remaining = Readable::offset(&*self);
            if amt > remaining {
                return Err(IoError::UnexpectedEndOfData);
            }
            self.offset -= amt;
            Ok(())
        }

        fn poll_seek_back_complete(
            self: Pin<&mut Self>,
            _: &mut Context<'_>,
        ) -> Poll<Result<(), IoError>> {
            Poll::Ready(Ok(()))
        }

        fn poll_read_back_with_hash<H: crate::Hasher>(
            self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            bytes: &mut [u8],
            hasher: &mut H,
        ) -> Poll<Result<(), IoError>> {
            core::task::ready!(self.poll_read_back(cx, bytes))?;
            hasher.hash(bytes);
            Poll::Ready(Ok(()))
        }
        fn seek_back_start_with_hash<H: crate::Hasher>(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            amt: usize,
            hasher: &mut H,
        ) -> Result<(), IoError> {
            let starting_offset = self.offset;
            Pin::new(&mut *self).seek_back_start(cx, amt)?;
            let ending_offset = self.offset;
            hasher.hash(&self.bytes.bytes()[ending_offset..starting_offset]);
            Ok(())
        }

        fn poll_seek_back_complete_with_hash<H: crate::Hasher>(
            self: Pin<&mut Self>,
            _: &mut Context<'_>,
            _: &mut H,
        ) -> Poll<Result<(), IoError>> {
            Poll::Ready(Ok(()))
        }

        fn poll_read_back_until<
            F: FnMut(&[u8; M]) -> bool,
            const M: usize,
            const ADVANCE_AFTER_PRED: bool,
        >(
            mut self: Pin<&mut Self>,
            _: &mut Context<'_>,
            mut f: F,
        ) -> Poll<Result<usize, IoError>> {
            let bytes = &self.bytes.bytes()[..self.offset];
            let out_len = bytes
                .array_windows::<M>()
                .rev()
                .position(|bytes| f(bytes))
                .ok_or(IoError::UnexpectedEndOfData)?;
            let mut len = out_len;

            if ADVANCE_AFTER_PRED {
                len += M;
            }
            self.offset -= len;
            Poll::Ready(Ok(out_len))
        }

        fn poll_read_back_until_with_hash<
            F: FnMut(&[u8; M]) -> bool,
            const M: usize,
            H: crate::Hasher,
            const ADVANCE_AFTER_PRED: bool,
        >(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            f: F,
            hasher: &mut H,
        ) -> Poll<Result<usize, IoError>> {
            let starting_offset = self.offset;
            let res = core::task::ready!(
                Pin::new(&mut *self).poll_read_back_until::<_, _, ADVANCE_AFTER_PRED>(cx, f)
            )?;
            let ending_offset = self.offset;
            hasher.hash(&self.bytes.bytes()[ending_offset..starting_offset]);
            Poll::Ready(Ok(res))
        }
    }

    #[cfg(feature = "sync_parsing")]
    pub trait FromBytes: crate::Parse<usize> {
        fn from_bytes<P: crate::Options>(
            bytes: &[u8],
            opts: P,
        ) -> Result<<Self as crate::Parsed>::Output<usize>, crate::ParseError> {
            let mut r = InMemoryReader::from_bytes(bytes);
            <Self as crate::Parse<usize>>::parse(&mut r, opts)
        }
    }

    #[cfg(feature = "sync_parsing")]
    impl<T: crate::Parse<usize>> FromBytes for T {}

    #[cfg(feature = "async_parsing")]
    #[allow(async_fn_in_trait)]
    pub trait FromBytesAsync: crate::AsyncParse<usize>
    where
        <Self as crate::Parsed>::Output<usize>: Unpin,
    {
        async fn from_bytes_async<P: crate::Options + Unpin>(
            bytes: &[u8],
            opts: P,
        ) -> Result<<Self as crate::Parsed>::Output<usize>, crate::ParseError> {
            let mut r = InMemoryReader::from_bytes(bytes);
            <Self as crate::AsyncParse<usize>>::parse_async(&mut r, opts).await
        }
    }

    #[cfg(feature = "async_parsing")]
    impl<T: crate::AsyncParse<usize>> FromBytesAsync for T where
        <T as crate::Parsed>::Output<usize>: Unpin
    {
    }
}
pub use in_memory::*;

#[cfg(all(feature = "std", unix))]
mod file_backed {
    use crate::{IoError, Readable, SwapOffsets};

    #[cfg(feature = "async_parsing")]
    use crate::{BackwardsPollReader, PollReader, RandomAccessPollReader};
    #[cfg(feature = "sync_parsing")]
    use crate::{BackwardsReader, RandomAccessReader, Reader};

    pub struct FileReader<F, const N: usize> {
        fd: F,
        buffer: [u8; N],
        file_offset: u64,
        buffer_offset: Option<usize>,
        file_len: u64,
    }

    impl<F: core::borrow::Borrow<std::fs::File>, const N: usize> FileReader<F, N> {
        pub fn new(fd: F, len: u64) -> Self {
            Self {
                fd,
                buffer: [0; N],
                file_offset: 0,
                buffer_offset: None,
                file_len: len,
            }
        }
    }

    impl<F: Clone + core::borrow::Borrow<std::fs::File>, const N: usize> Clone for FileReader<F, N> {
        fn clone(&self) -> Self {
            Self::new(self.fd.clone(), self.file_len)
        }
    }

    impl<const N: usize> FileReader<std::fs::File, N> {
        pub fn from_path<P: core::convert::AsRef<std::path::Path>>(
            path: P,
        ) -> Result<Self, crate::IoError> {
            let fd = std::fs::File::open(path)?;
            let len = fd.metadata()?.len();
            Ok(Self::new(fd, len))
        }
    }

    impl<const N: usize> FileReader<std::sync::Arc<std::fs::File>, N> {
        pub fn from_path_arced<P: core::convert::AsRef<std::path::Path>>(
            path: P,
        ) -> Result<Self, crate::IoError> {
            let fd = std::fs::File::open(path)?;
            let len = fd.metadata()?.len();
            Ok(Self::new(std::sync::Arc::new(fd), len))
        }
    }

    impl<F, const N: usize> SwapOffsets<u64> for FileReader<F, N> {
        fn swap_offsets(&mut self, offset: &mut u64) {
            // remove the offset so that the buffer is invalidated -> new io
            if let Some(offset) = core::mem::take(&mut self.buffer_offset) {
                self.file_offset += offset as u64;
            }
            core::mem::swap(&mut self.file_offset, offset)
        }
    }

    impl<F, const N: usize> Readable<u64> for FileReader<F, N> {
        fn remaining_size(&self) -> u64 {
            self.file_len
                .checked_sub(
                    self.file_offset + self.buffer_offset.map(|ofs| ofs as u64).unwrap_or_default(),
                )
                .unwrap_or_default()
        }
        fn offset(&self) -> u64 {
            core::cmp::min(
                self.file_offset + self.buffer_offset.map(|ofs| ofs as u64).unwrap_or_default(),
                self.file_len,
            )
        }
    }

    #[cfg(feature = "sync_parsing")]
    impl<F: core::borrow::Borrow<std::fs::File>, const N: usize> Reader<u64> for FileReader<F, N> {
        fn read(&mut self, bytes: &mut [u8]) -> Result<(), IoError> {
            let remaining = Readable::remaining_size(self);
            if remaining < bytes.len() as u64 {
                return Err(IoError::UnexpectedEndOfData);
            }

            assert!(
                bytes.len() <= N,
                "more than N bytes read at a time is unsupported at the moment"
            );

            match self.buffer_offset.as_mut() {
                // in cache
                Some(offset) if N.checked_sub(*offset).unwrap_or_default() > bytes.len() => {
                    bytes.copy_from_slice(&self.buffer[*offset..*offset + bytes.len()]);
                    *offset += bytes.len();
                }
                _ => {
                    if let Some(offset) = core::mem::take(&mut self.buffer_offset) {
                        self.file_offset += offset as u64;
                    }
                    let read_buf = &mut self.buffer[..core::cmp::min(remaining as usize, N)];
                    let fd = self.fd.borrow();
                    use std::os::unix::fs::FileExt;
                    fd.read_exact_at(read_buf, self.file_offset)?;

                    bytes.copy_from_slice(&self.buffer[..bytes.len()]);
                    self.buffer_offset = Some(bytes.len());
                }
            }
            Ok(())
        }

        fn try_peek<F2: FnOnce(&[u8; M]) -> Result<U, IoError>, U, const M: usize>(
            &mut self,
            f: F2,
        ) -> Result<U, IoError> {
            let remaining = Readable::remaining_size(self);
            if remaining < M as u64 {
                return Err(IoError::UnexpectedEndOfData);
            }

            assert!(
                M <= N,
                "peeking than N bytes read at a time is unsupported at the moment"
            );

            match self.buffer_offset.as_mut() {
                // in cache
                Some(offset) if N.checked_sub(*offset).unwrap_or_default() > M => {
                    f(self.buffer[*offset..].first_chunk().unwrap())
                }
                _ => {
                    if let Some(offset) = core::mem::replace(&mut self.buffer_offset, Some(0)) {
                        self.file_offset += offset as u64;
                    }
                    let read_buf = &mut self.buffer[..core::cmp::min(remaining as usize, N)];
                    let fd = self.fd.borrow();
                    use std::os::unix::fs::FileExt;
                    fd.read_exact_at(read_buf, self.file_offset)?;

                    f(self.buffer.first_chunk().unwrap())
                }
            }
        }

        fn read_until<
            F2: FnMut(&[u8; M]) -> bool,
            const M: usize,
            const ADVANCE_AFTER_PRED: bool,
        >(
            &mut self,
            mut f: F2,
        ) -> Result<u64, IoError> {
            let mut len = 0;

            if let Some(offset) = self.buffer_offset.as_mut() {
                let bytes = &self.buffer[*offset..];

                if let Some(out_pos) = bytes.array_windows::<M>().position(|bytes| f(bytes)) {
                    let mut pos = out_pos;
                    if ADVANCE_AFTER_PRED {
                        pos += M;
                    }
                    *offset += pos;
                    return Ok(out_pos as u64);
                }
                len = bytes.len();
            }

            let mut withstanding = vec![];
            if let Some(offset) = core::mem::take(&mut self.buffer_offset) {
                withstanding = self.buffer[core::cmp::max((N + 1) - M, offset)..].to_owned();
                self.file_offset += N as u64;
            }

            loop {
                let remaining = Readable::remaining_size(self);
                let read_buf = &mut self.buffer[..core::cmp::min(remaining as usize, N)];

                use std::os::unix::fs::FileExt;
                let fd = self.fd.borrow();
                fd.read_exact_at(read_buf, self.file_offset)?;

                let mut prev_buf = core::mem::take(&mut withstanding);
                if !prev_buf.is_empty() {
                    prev_buf.extend_from_slice(&read_buf[..(M - 1)]);

                    if let Some(offset) = prev_buf.array_windows::<M>().position(|bytes| f(bytes)) {
                        self.file_offset -= offset as u64;
                        len -= offset;

                        if ADVANCE_AFTER_PRED {
                            self.file_offset += M as u64;
                        }
                        self.buffer_offset = None;
                        return Ok(len as u64);
                    }
                }

                if let Some(out_pos) = read_buf.array_windows::<M>().position(|bytes| f(bytes)) {
                    let mut pos = out_pos;
                    if ADVANCE_AFTER_PRED {
                        pos += M;
                    }

                    self.buffer_offset = Some(pos);
                    return Ok((len + out_pos) as u64);
                }
                len += read_buf.len();
                self.file_offset += read_buf.len() as u64;

                withstanding = read_buf[((read_buf.len() + 1) - M)..].to_owned();
            }
        }

        fn read_until_with_hash<
            F2: FnMut(&[u8; M]) -> bool,
            const M: usize,
            H: crate::Hasher,
            const ADVANCE_AFTER_PRED: bool,
        >(
            &mut self,
            mut f: F2,
            hasher: &mut H,
        ) -> Result<u64, IoError> {
            let mut len = 0;

            if let Some(offset) = self.buffer_offset.as_mut() {
                let bytes = &self.buffer[*offset..];

                if let Some(out_pos) = bytes.array_windows::<M>().position(|bytes| f(bytes)) {
                    let mut pos = out_pos;
                    if ADVANCE_AFTER_PRED {
                        pos += M;
                    }
                    hasher.hash(&self.buffer[*offset..*offset + pos]);
                    *offset += pos;
                    return Ok(out_pos as u64);
                }
                len = bytes.len();
            }

            let mut withstanding = vec![];

            if let Some(offset) = core::mem::take(&mut self.buffer_offset) {
                withstanding = self.buffer[core::cmp::max((N + 1) - M, offset)..].to_owned();
                self.file_offset += N as u64;
            }

            loop {
                let remaining = Readable::remaining_size(self);
                let read_buf = &mut self.buffer[..core::cmp::min(remaining as usize, N)];

                use std::os::unix::fs::FileExt;
                let fd = self.fd.borrow();
                fd.read_exact_at(read_buf, self.file_offset)?;

                let mut prev_buf = core::mem::take(&mut withstanding);
                if !prev_buf.is_empty() {
                    prev_buf.extend_from_slice(&read_buf[..(M - 1)]);

                    if let Some(offset) = prev_buf.array_windows::<M>().position(|bytes| f(bytes)) {
                        self.file_offset -= offset as u64;
                        len -= offset;
                        let mut hash_offset = offset;

                        if ADVANCE_AFTER_PRED {
                            self.file_offset += M as u64;
                            hash_offset += M;
                        }
                        hasher.hash(&prev_buf[..hash_offset]);
                        self.buffer_offset = None;
                        return Ok(len as u64);
                    }
                }

                if let Some(out_pos) = read_buf.array_windows::<M>().position(|bytes| f(bytes)) {
                    let mut pos = out_pos;
                    if ADVANCE_AFTER_PRED {
                        pos += M;
                    }
                    hasher.hash(&read_buf[..pos]);

                    self.buffer_offset = Some(pos);
                    return Ok((len + out_pos) as u64);
                }
                len += read_buf.len();
                self.file_offset += read_buf.len() as u64;
                hasher.hash(&read_buf[..((read_buf.len() + 1) - M)]);
                withstanding = read_buf[((read_buf.len() + 1) - M)..].to_owned();
            }
        }

        fn seek(&mut self, amt: u64) -> Result<(), IoError> {
            let remaining = Readable::remaining_size(self);
            if amt > remaining {
                return Err(IoError::UnexpectedEndOfData);
            }

            match self.buffer_offset.as_mut() {
                Some(offset) if N.checked_sub(*offset).unwrap_or_default() as u64 > amt => {
                    *offset += amt as usize;
                }
                _ => {
                    if let Some(offset) = core::mem::take(&mut self.buffer_offset) {
                        self.file_offset += offset as u64;
                    }
                    self.file_offset += amt;
                }
            }
            Ok(())
        }

        fn read_with_hash<H: crate::Hasher>(
            &mut self,
            bytes: &mut [u8],
            hasher: &mut H,
        ) -> Result<(), IoError> {
            self.read(bytes)?;
            hasher.hash(bytes);
            Ok(())
        }

        fn seek_with_hash<H: crate::Hasher>(
            &mut self,
            mut amt: u64,
            hasher: &mut H,
        ) -> Result<(), IoError> {
            let remaining = Readable::remaining_size(self);
            if amt > remaining {
                return Err(IoError::UnexpectedEndOfData);
            }

            match self.buffer_offset.as_mut() {
                Some(offset) if N.checked_sub(*offset).unwrap_or_default() as u64 > amt => {
                    hasher.hash(&self.buffer[*offset..*offset + (amt as usize)]);
                    *offset += amt as usize;
                }
                _ => {
                    if let Some(offset) = core::mem::take(&mut self.buffer_offset) {
                        self.file_offset += offset as u64;
                    }

                    let fd = self.fd.borrow();
                    use std::os::unix::fs::FileExt;
                    loop {
                        let remaining = self.remaining_size() as usize;
                        let read_buf = &mut self.buffer[..core::cmp::min(remaining, N)];

                        fd.read_exact_at(read_buf, self.file_offset)?;
                        if amt < N as u64 {
                            hasher.hash(&mut self.buffer[..(amt as usize)]);
                            self.buffer_offset = Some(amt as usize);
                            break;
                        }
                        hasher.hash(&self.buffer);
                        self.file_offset += N as u64;
                        amt -= N as u64;
                    }
                }
            }
            Ok(())
        }
    }

    #[cfg(feature = "sync_parsing")]
    impl<F: core::borrow::Borrow<std::fs::File>, const N: usize> RandomAccessReader<u64>
        for FileReader<F, N>
    {
        #[cfg(feature = "alloc")]
        fn read_extent_in<A: alloc::alloc::Allocator>(
            &self,
            extent: crate::Extent<u64, u64>,
            alloc: A,
        ) -> Result<alloc::boxed::Box<[u8], A>, crate::ExtentError> {
            if extent.offset + extent.len > self.file_len {
                return Err(crate::ExtentError::Io(IoError::UnexpectedEndOfData));
            }

            let mut v = alloc::vec::Vec::new_in(alloc);
            let len: usize = extent
                .len
                .try_into()
                .map_err(|_| crate::ExtentError::IntegerConversion(crate::TryFromIntError))?;
            v.try_reserve_exact(len)
                .map_err(|_| alloc::alloc::AllocError)?;

            v.extend(core::iter::repeat(0).take(len));

            let fd = self.fd.borrow();
            use std::os::unix::fs::FileExt;
            fd.read_exact_at(v.as_mut_slice(), extent.offset)
                .map_err(|e| crate::IoError::Io(e))?;

            Ok(v.into_boxed_slice())
        }

        fn read_extent_with(
            &self,
            extent: crate::Extent<u64, u64>,
            buf: &mut [u8],
        ) -> Result<(), IoError> {
            if extent.offset + extent.len > self.file_len {
                return Err(IoError::UnexpectedEndOfData);
            } else if extent.len > buf.len() as u64 {
                return Err(IoError::Io(core::io::ErrorKind::InvalidData.into()));
            }

            let bytes = &mut buf[..extent.len as usize];

            let fd = self.fd.borrow();
            use std::os::unix::fs::FileExt;
            fd.read_exact_at(bytes, extent.offset)
                .map_err(|e| crate::IoError::Io(e))?;

            Ok(())
        }
    }

    #[cfg(feature = "sync_parsing")]
    impl<F: core::borrow::Borrow<std::fs::File>, const N: usize> BackwardsReader<u64>
        for FileReader<F, N>
    {
        fn read_back(&mut self, bytes: &mut [u8]) -> Result<(), IoError> {
            let remaining = Readable::offset(self);
            if remaining < bytes.len() as u64 {
                return Err(IoError::UnexpectedEndOfData);
            }

            assert!(
                bytes.len() <= N,
                "more than N bytes read at a time is unsupported at the moment"
            );

            match self.buffer_offset.as_mut() {
                // in cache
                Some(offset) if *offset > bytes.len() => {
                    bytes.copy_from_slice(&self.buffer[*offset - bytes.len()..*offset]);
                    println!("subtracting {} from offset, @ {}", bytes.len(), *offset);
                    *offset -= bytes.len();
                }
                _ => {
                    if let Some(offset) = core::mem::take(&mut self.buffer_offset) {
                        self.file_offset -= offset as u64;
                    }
                    let remaining_size = core::cmp::min(remaining as usize, N);
                    let read_buf = &mut self.buffer[..remaining_size];
                    let fd = self.fd.borrow();
                    use std::os::unix::fs::FileExt;
                    fd.read_exact_at(read_buf, self.file_offset - remaining_size as u64)?;

                    bytes.copy_from_slice(&self.buffer[remaining_size - bytes.len()..]);
                    self.file_offset -= remaining_size as u64;
                    self.buffer_offset = Some(remaining_size - bytes.len());
                }
            }
            Ok(())
        }

        fn try_peek_back<F2: FnOnce(&[u8; M]) -> Result<U, IoError>, U, const M: usize>(
            &mut self,
            f: F2,
        ) -> Result<U, IoError> {
            let remaining = Readable::offset(self);
            if remaining < M as u64 {
                return Err(IoError::UnexpectedEndOfData);
            }

            assert!(
                M <= N,
                "peeking than N bytes read at a time is unsupported at the moment"
            );

            match self.buffer_offset.as_mut() {
                // in cache
                Some(offset) if *offset > M => f(self.buffer[..*offset].last_chunk().unwrap()),
                _ => {
                    let remaining_size = core::cmp::min(remaining as usize, N);
                    if let Some(offset) =
                        core::mem::replace(&mut self.buffer_offset, Some(remaining_size))
                    {
                        self.file_offset -= offset as u64;
                    }
                    let read_buf = &mut self.buffer[..remaining_size];
                    let fd = self.fd.borrow();
                    use std::os::unix::fs::FileExt;
                    fd.read_exact_at(read_buf, self.file_offset - remaining_size as u64)?;
                    self.file_offset -= remaining_size as u64;
                    self.buffer_offset = Some(remaining_size);

                    f(self.buffer.last_chunk().unwrap())
                }
            }
        }

        fn seek_back(&mut self, amt: u64) -> Result<(), IoError> {
            let remaining = Readable::offset(self);
            if amt > remaining {
                return Err(IoError::UnexpectedEndOfData);
            }

            match self.buffer_offset.as_mut() {
                Some(offset) if *offset as u64 > amt => {
                    *offset -= amt as usize;
                }
                _ => {
                    if let Some(offset) = core::mem::take(&mut self.buffer_offset) {
                        self.file_offset -= offset as u64;
                    }
                    self.file_offset -= amt;
                }
            }
            Ok(())
        }

        fn read_back_with_hash<H: crate::Hasher>(
            &mut self,
            bytes: &mut [u8],
            hasher: &mut H,
        ) -> Result<(), IoError> {
            self.read(bytes)?;
            hasher.hash(bytes);
            Ok(())
        }

        fn seek_back_with_hash<H: crate::Hasher>(
            &mut self,
            mut amt: u64,
            hasher: &mut H,
        ) -> Result<(), IoError> {
            let remaining = Readable::offset(self);
            if amt > remaining {
                return Err(IoError::UnexpectedEndOfData);
            }

            match self.buffer_offset.as_mut() {
                Some(offset) if *offset as u64 > amt => {
                    hasher.hash(&self.buffer[*offset - (amt as usize)..*offset]);
                    *offset -= amt as usize;
                }
                _ => {
                    if let Some(offset) = core::mem::take(&mut self.buffer_offset) {
                        self.file_offset -= offset as u64;
                    }

                    let fd = self.fd.borrow();
                    use std::os::unix::fs::FileExt;
                    loop {
                        let remaining = self.offset() as usize;
                        let remaining_size = core::cmp::min(remaining, N);
                        let read_buf = &mut self.buffer[..remaining_size];

                        fd.read_exact_at(read_buf, self.file_offset - remaining_size as u64)?;
                        if amt < N as u64 {
                            hasher.hash(&self.buffer[remaining_size - (amt as usize)..]);
                            self.buffer_offset = Some(remaining_size - (amt as usize));
                            self.file_offset -= remaining_size as u64;
                            break;
                        }
                        hasher.hash(&self.buffer);
                        self.file_offset -= N as u64;
                        amt -= N as u64;
                    }
                }
            }
            Ok(())
        }

        fn read_back_until<
            F2: FnMut(&[u8; M]) -> bool,
            const M: usize,
            const ADVANCE_AFTER_PRED: bool,
        >(
            &mut self,
            mut f: F2,
        ) -> Result<u64, IoError> {
            let mut len = 0;

            if let Some(offset) = self.buffer_offset.as_mut() {
                let bytes = &self.buffer[..*offset];

                if let Some(out_pos) = bytes.array_windows::<M>().rev().position(|bytes| f(bytes)) {
                    let mut pos = out_pos;
                    if ADVANCE_AFTER_PRED {
                        pos += M;
                    }
                    *offset -= pos;
                    return Ok(out_pos as u64);
                }
                len = bytes.len();
            }

            let mut withstanding = vec![];
            if let Some(offset) = core::mem::take(&mut self.buffer_offset) {
                withstanding = self.buffer[..core::cmp::max(M - 1, offset)].to_owned();
                self.file_offset -= N as u64;
            }

            loop {
                let remaining = Readable::offset(self);
                let read_buf = &mut self.buffer[..core::cmp::min(remaining as usize, N)];

                use std::os::unix::fs::FileExt;
                let fd = self.fd.borrow();
                fd.read_exact_at(
                    read_buf,
                    self.file_offset - core::cmp::min(N as u64, remaining),
                )?;

                let mut prev_buf = core::mem::take(&mut withstanding);
                if !prev_buf.is_empty() {
                    prev_buf = prev_buf
                        .splice(0..0, read_buf[(N + 1) - M..].iter().copied())
                        .collect::<Vec<_>>();

                    if let Some(offset) = prev_buf
                        .array_windows::<M>()
                        .rev()
                        .position(|bytes| f(bytes))
                    {
                        self.file_offset += offset as u64;
                        len -= offset;

                        if ADVANCE_AFTER_PRED {
                            self.file_offset -= M as u64;
                        }
                        self.buffer_offset = None;
                        return Ok(len as u64);
                    }
                }

                if let Some(out_pos) = read_buf.array_windows::<M>().position(|bytes| f(bytes)) {
                    let mut pos = out_pos;
                    if ADVANCE_AFTER_PRED {
                        pos += M;
                    }

                    self.buffer_offset = Some((remaining - pos as u64) as usize);
                    self.file_offset -= remaining;
                    return Ok((len + out_pos) as u64);
                }
                len += read_buf.len();
                self.file_offset -= read_buf.len() as u64;

                withstanding = read_buf[..M - 1].to_owned();
            }
        }

        fn read_back_until_with_hash<
            F2: FnMut(&[u8; M]) -> bool,
            const M: usize,
            H: crate::Hasher,
            const ADVANCE_AFTER_PRED: bool,
        >(
            &mut self,
            mut f: F2,
            hasher: &mut H,
        ) -> Result<u64, IoError> {
            let mut len = 0;

            if let Some(offset) = self.buffer_offset.as_mut() {
                let bytes = &self.buffer[..*offset];

                if let Some(out_pos) = bytes.array_windows::<M>().rev().position(|bytes| f(bytes)) {
                    let mut pos = out_pos;
                    if ADVANCE_AFTER_PRED {
                        pos += M;
                    }
                    hasher.hash(&self.buffer[*offset - pos..*offset]);
                    *offset -= pos;
                    return Ok(out_pos as u64);
                }
                len = bytes.len();
            }

            let mut withstanding = vec![];

            if let Some(offset) = core::mem::take(&mut self.buffer_offset) {
                withstanding = self.buffer[core::cmp::max(M - 1, offset)..].to_owned();
                self.file_offset -= N as u64;
            }

            loop {
                let remaining = Readable::remaining_size(self);
                let read_buf = &mut self.buffer[..core::cmp::min(remaining as usize, N)];

                use std::os::unix::fs::FileExt;
                let fd = self.fd.borrow();
                fd.read_exact_at(
                    read_buf,
                    self.file_offset - core::cmp::min(N as u64, remaining),
                )?;

                let mut prev_buf = core::mem::take(&mut withstanding);
                if !prev_buf.is_empty() {
                    prev_buf = prev_buf
                        .splice(0..0, read_buf[(N + 1) - M..].iter().copied())
                        .collect::<Vec<_>>();

                    if let Some(offset) = prev_buf
                        .array_windows::<M>()
                        .rev()
                        .position(|bytes| f(bytes))
                    {
                        self.file_offset += offset as u64;
                        len -= offset;
                        let mut hash_offset = offset;

                        if ADVANCE_AFTER_PRED {
                            self.file_offset -= M as u64;
                            hash_offset += M;
                        }
                        hasher.hash(&prev_buf[(prev_buf.len() - hash_offset)..]);
                        self.buffer_offset = None;
                        return Ok(len as u64);
                    }
                }

                if let Some(out_pos) = read_buf
                    .array_windows::<M>()
                    .rev()
                    .position(|bytes| f(bytes))
                {
                    let mut pos = out_pos;
                    if ADVANCE_AFTER_PRED {
                        pos += M;
                    }
                    hasher.hash(&read_buf[((remaining - pos as u64) as usize)..]);

                    self.buffer_offset = Some((remaining - pos as u64) as usize);
                    self.file_offset -= remaining as u64;
                    return Ok((len + out_pos) as u64);
                }
                len += read_buf.len();
                self.file_offset -= read_buf.len() as u64;
                hasher.hash(&read_buf[(M - 1)..]);
                withstanding = read_buf[(M - 1)..].to_owned();
            }
        }
    }

    pub struct AsyncFileReader<F, const N: usize> {
        fd: F,
        buffer: [u8; N],
        file_offset: u64,
        buffer_offset: Option<usize>,
        file_len: u64,
        io_task: Option<std::thread::JoinHandle<Result<[u8; N], IoError>>>,
        read_until_task: Option<(
            Vec<u8>,
            std::thread::JoinHandle<Result<(u64, [u8; N]), IoError>>,
        )>,
        extent_task: Option<std::thread::JoinHandle<Result<Vec<u8>, IoError>>>,
        seek_hash_task: Option<
            Result<
                (),
                (
                    u64,
                    std::thread::JoinHandle<Result<(u64, Option<usize>, [u8; N]), IoError>>,
                ),
            >,
        >,
        tasks_finished: std::sync::Arc<std::sync::atomic::AtomicU8>,
    }

    impl<F: core::borrow::Borrow<std::fs::File>, const N: usize> AsyncFileReader<F, N> {
        pub fn new(fd: F, len: u64) -> Self {
            Self {
                fd,
                buffer: [0; N],
                file_offset: 0,
                buffer_offset: None,
                file_len: len,
                io_task: None,
                read_until_task: None,
                extent_task: None,
                seek_hash_task: None,
                tasks_finished: std::sync::Arc::new(std::sync::atomic::AtomicU8::from(0)),
            }
        }
        const IO_TASK: u8 = 1 << 0;
        const READ_UNTIL_TASK: u8 = 1 << 1;
        const EXTENT_TASK: u8 = 1 << 2;
        const HASH_SEEK_TASK: u8 = 1 << 3;
    }

    impl<F: Clone + core::borrow::Borrow<std::fs::File>, const N: usize> Clone
        for AsyncFileReader<F, N>
    {
        fn clone(&self) -> Self {
            Self::new(self.fd.clone(), self.file_len)
        }
    }

    impl<F, const N: usize> SwapOffsets<u64> for AsyncFileReader<F, N> {
        fn swap_offsets(&mut self, offset: &mut u64) {
            // remove the offset so that the buffer is invalidated -> new io
            if let Some(offset) = core::mem::take(&mut self.buffer_offset) {
                self.file_offset += offset as u64;
            }
            // drop any task if its pending for whatever reason
            self.io_task = None;
            self.read_until_task = None;
            self.extent_task = None;
            self.tasks_finished
                .store(0, std::sync::atomic::Ordering::SeqCst);
            core::mem::swap(&mut self.file_offset, offset)
        }
    }

    impl<F, const N: usize> Readable<u64> for AsyncFileReader<F, N> {
        fn remaining_size(&self) -> u64 {
            self.file_len
                .checked_sub(
                    self.file_offset + self.buffer_offset.map(|ofs| ofs as u64).unwrap_or_default(),
                )
                .unwrap_or_default()
        }

        fn offset(&self) -> u64 {
            core::cmp::min(
                self.file_offset + self.buffer_offset.map(|ofs| ofs as u64).unwrap_or_default(),
                self.file_len,
            )
        }
    }

    #[cfg(feature = "async_parsing")]
    impl<const N: usize> PollReader<u64> for AsyncFileReader<std::sync::Arc<std::fs::File>, N> {
        fn poll_read(
            mut self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
            buf: &mut [u8],
        ) -> core::task::Poll<Result<(), IoError>> {
            if self.io_task.is_some() {
                if self
                    .tasks_finished
                    .load(std::sync::atomic::Ordering::SeqCst)
                    & Self::IO_TASK
                    == 0
                {
                    return core::task::Poll::Pending;
                }
                // clear finished bit
                self.tasks_finished
                    .fetch_and(!Self::IO_TASK, std::sync::atomic::Ordering::SeqCst);

                let handle = core::mem::take(&mut self.io_task).unwrap();
                let bytes = handle.join().unwrap();
                match bytes {
                    Ok(bytes) => {
                        self.buffer = bytes;
                        buf.copy_from_slice(&self.buffer[..buf.len()]);
                        self.buffer_offset = Some(buf.len());
                        return core::task::Poll::Ready(Ok(()));
                    }
                    Err(e) => {
                        return core::task::Poll::Ready(Err(e));
                    }
                }
            }

            let remaining = Readable::remaining_size(&*self);
            if remaining < buf.len() as u64 {
                return core::task::Poll::Ready(Err(IoError::UnexpectedEndOfData));
            }

            assert!(
                buf.len() <= N,
                "more than N bytes read at a time is unsupported at the moment"
            );

            match self.buffer_offset.as_mut() {
                // in cache
                Some(offset) if N.checked_sub(*offset).unwrap_or_default() > buf.len() => {
                    let ofs = *offset;
                    *offset += buf.len();
                    buf.copy_from_slice(&self.buffer[ofs..ofs + buf.len()]);
                }
                _ => {
                    if let Some(offset) = core::mem::take(&mut self.buffer_offset) {
                        self.file_offset += offset as u64;
                    }

                    let file_offset = self.file_offset;
                    let fd = self.fd.clone();
                    let waker = cx.waker().clone();
                    let tasks_finished = self.tasks_finished.clone();
                    self.io_task = Some(std::thread::spawn(move || {
                        let mut bytes = [0; N];
                        let read_buf = &mut bytes[..core::cmp::min(remaining as usize, N)];

                        use std::os::unix::fs::FileExt;
                        fd.read_exact_at(read_buf, file_offset)?;
                        tasks_finished.fetch_or(Self::IO_TASK, std::sync::atomic::Ordering::SeqCst);
                        waker.wake_by_ref();
                        Ok(bytes)
                    }));
                    return core::task::Poll::Pending;
                }
            }
            core::task::Poll::Ready(Ok(()))
        }

        fn poll_try_peek<F: FnOnce(&[u8; M]) -> Result<R2, IoError>, R2, const M: usize>(
            mut self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
            f: F,
        ) -> core::task::Poll<Result<R2, IoError>> {
            if self.io_task.is_some() {
                if self
                    .tasks_finished
                    .load(std::sync::atomic::Ordering::SeqCst)
                    & Self::IO_TASK
                    == 0
                {
                    return core::task::Poll::Pending;
                }
                // clear finished bit
                self.tasks_finished
                    .fetch_and(!Self::IO_TASK, std::sync::atomic::Ordering::SeqCst);

                let handle = core::mem::take(&mut self.io_task).unwrap();
                let bytes = handle.join().unwrap();
                match bytes {
                    Ok(bytes) => {
                        self.buffer = bytes;
                        return core::task::Poll::Ready(f(self.buffer.first_chunk().unwrap()));
                    }
                    Err(e) => {
                        return core::task::Poll::Ready(Err(e));
                    }
                }
            }

            let remaining = Readable::remaining_size(&*self);
            if remaining < M as u64 {
                return core::task::Poll::Ready(Err(IoError::UnexpectedEndOfData));
            }

            assert!(
                M <= N,
                "more than N bytes peek at a time is unsupported at the moment"
            );

            match self.buffer_offset.as_ref() {
                // in cache
                Some(offset) if N.checked_sub(*offset).unwrap_or_default() > M => {
                    return core::task::Poll::Ready(f(self.buffer[*offset..]
                        .first_chunk()
                        .unwrap()));
                }
                _ => {
                    if let Some(offset) = core::mem::replace(&mut self.buffer_offset, Some(0)) {
                        self.file_offset += offset as u64;
                    }

                    let file_offset = self.file_offset;
                    let fd = self.fd.clone();
                    let waker = cx.waker().clone();
                    let tasks_finished = self.tasks_finished.clone();
                    self.io_task = Some(std::thread::spawn(move || {
                        let mut bytes = [0; N];
                        let read_buf = &mut bytes[..core::cmp::min(remaining as usize, N)];

                        use std::os::unix::fs::FileExt;
                        fd.read_exact_at(read_buf, file_offset)?;
                        tasks_finished.fetch_or(Self::IO_TASK, std::sync::atomic::Ordering::SeqCst);
                        waker.wake_by_ref();
                        Ok(bytes)
                    }));
                    return core::task::Poll::Pending;
                }
            }
        }

        fn poll_read_until<
            F: FnMut(&[u8; M]) -> bool,
            const M: usize,
            const ADVANCE_AFTER_PRED: bool,
        >(
            mut self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
            mut f: F,
        ) -> core::task::Poll<Result<u64, IoError>> {
            if self.read_until_task.is_some() {
                if self
                    .tasks_finished
                    .load(std::sync::atomic::Ordering::SeqCst)
                    & Self::READ_UNTIL_TASK
                    == 0
                {
                    return core::task::Poll::Pending;
                }

                // clear bit
                self.tasks_finished
                    .fetch_and(!Self::READ_UNTIL_TASK, std::sync::atomic::Ordering::SeqCst);

                let (mut prev_buf, handle) = core::mem::take(&mut self.read_until_task).unwrap();

                match handle.join().unwrap() {
                    Ok((mut len, buf)) => {
                        if !prev_buf.is_empty() {
                            prev_buf.extend_from_slice(&buf[..(M - 1)]);

                            if let Some(offset) =
                                prev_buf.array_windows::<M>().position(|bytes| f(bytes))
                            {
                                self.file_offset -= offset as u64;
                                len -= offset as u64;

                                if ADVANCE_AFTER_PRED {
                                    self.file_offset += M as u64;
                                }
                                self.buffer_offset = None;
                                return core::task::Poll::Ready(Ok(len as u64));
                            }
                        }

                        if let Some(out_pos) = buf.array_windows::<M>().position(|bytes| f(bytes)) {
                            let mut pos = out_pos;
                            if ADVANCE_AFTER_PRED {
                                pos += M;
                            }

                            self.buffer_offset = Some(pos);
                            self.buffer = buf;

                            return core::task::Poll::Ready(Ok(len + out_pos as u64));
                        }

                        len += buf.len() as u64;
                        self.file_offset += buf.len() as u64;

                        let withstanding = buf[((buf.len() + 1) - M)..].to_owned();

                        self.read_until_task(cx, len, withstanding);
                        return core::task::Poll::Pending;
                    }
                    Err(e) => return core::task::Poll::Ready(Err(e)),
                }
            }

            let this = &mut *self;
            let mut len = 0;
            if let Some(offset) = this.buffer_offset.as_mut() {
                let bytes = &this.buffer[*offset..];

                if let Some(out_pos) = bytes.array_windows().position(f) {
                    let mut pos = out_pos;
                    if ADVANCE_AFTER_PRED {
                        pos += M;
                    }
                    *offset += pos;
                    return core::task::Poll::Ready(Ok(out_pos as u64));
                }
                len = bytes.len() as u64;
            }

            let mut withstanding = vec![];
            if let Some(offset) = core::mem::take(&mut self.buffer_offset) {
                withstanding = self.buffer[core::cmp::max((N + 1) - M, offset)..].to_owned();
                self.file_offset += N as u64;
            }

            self.read_until_task(cx, len, withstanding);
            core::task::Poll::Pending
        }

        fn seek_start(
            mut self: core::pin::Pin<&mut Self>,
            _: &mut core::task::Context<'_>,
            amt: u64,
        ) -> Result<(), IoError> {
            let remaining = Readable::remaining_size(&*self);
            if amt > remaining {
                return Err(IoError::UnexpectedEndOfData);
            }

            match self.buffer_offset.as_mut() {
                Some(offset) if N.checked_sub(*offset).unwrap_or_default() as u64 > amt => {
                    *offset += amt as usize;
                }
                _ => {
                    if let Some(offset) = core::mem::take(&mut self.buffer_offset) {
                        self.file_offset += offset as u64;
                    }
                    self.file_offset += amt;
                }
            }
            Ok(())
        }

        fn poll_seek_complete(
            self: core::pin::Pin<&mut Self>,
            _: &mut core::task::Context<'_>,
        ) -> core::task::Poll<Result<(), IoError>> {
            core::task::Poll::Ready(Ok(()))
        }

        fn poll_read_with_hash<H: crate::Hasher>(
            self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
            buf: &mut [u8],
            hasher: &mut H,
        ) -> core::task::Poll<Result<(), IoError>> {
            core::task::ready!(self.poll_read(cx, buf))?;
            hasher.hash(buf);
            core::task::Poll::Ready(Ok(()))
        }

        fn poll_read_until_with_hash<
            F: FnMut(&[u8; M]) -> bool,
            const M: usize,
            H: crate::Hasher,
            const ADVANCE_AFTER_PRED: bool,
        >(
            mut self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
            mut f: F,
            hasher: &mut H,
        ) -> core::task::Poll<Result<u64, IoError>> {
            if self.read_until_task.is_some() {
                if self
                    .tasks_finished
                    .load(std::sync::atomic::Ordering::SeqCst)
                    & Self::READ_UNTIL_TASK
                    == 0
                {
                    return core::task::Poll::Pending;
                }

                // clear bit
                self.tasks_finished
                    .fetch_and(!Self::READ_UNTIL_TASK, std::sync::atomic::Ordering::SeqCst);

                let (mut prev_buf, handle) = core::mem::take(&mut self.read_until_task).unwrap();

                match handle.join().unwrap() {
                    Ok((mut len, buf)) => {
                        if !prev_buf.is_empty() {
                            prev_buf.extend_from_slice(&buf[..(M - 1)]);

                            if let Some(offset) =
                                prev_buf.array_windows::<M>().position(|bytes| f(bytes))
                            {
                                let mut hash_pos = offset;
                                self.file_offset -= offset as u64;
                                len -= offset as u64;

                                if ADVANCE_AFTER_PRED {
                                    self.file_offset += M as u64;
                                    hash_pos += M;
                                }
                                hasher.hash(&prev_buf[..hash_pos]);
                                self.buffer_offset = None;
                                return core::task::Poll::Ready(Ok(len as u64));
                            }
                        }

                        self.buffer = buf;

                        if let Some(out_pos) =
                            self.buffer.array_windows::<M>().position(|bytes| f(bytes))
                        {
                            let mut pos = out_pos;
                            if ADVANCE_AFTER_PRED {
                                pos += M;
                            }
                            hasher.hash(&self.buffer[..pos]);

                            self.buffer_offset = Some(pos);
                            self.buffer = buf;

                            return core::task::Poll::Ready(Ok(len + out_pos as u64));
                        }

                        len += self.buffer.len() as u64;
                        self.file_offset += self.buffer.len() as u64;

                        hasher.hash(&self.buffer[..((self.buffer.len() + 1) - M)]);
                        let withstanding = self.buffer[((self.buffer.len() + 1) - M)..].to_owned();

                        self.read_until_task(cx, len, withstanding);
                        return core::task::Poll::Pending;
                    }
                    Err(e) => return core::task::Poll::Ready(Err(e)),
                }
            }

            let this = &mut *self;
            let mut len = 0;
            if let Some(offset) = this.buffer_offset.as_mut() {
                let bytes = &this.buffer[*offset..];

                if let Some(out_pos) = bytes.array_windows().position(f) {
                    let mut pos = out_pos;
                    if ADVANCE_AFTER_PRED {
                        pos += M;
                    }
                    hasher.hash(&this.buffer[*offset..*offset + pos]);
                    *offset += pos;
                    return core::task::Poll::Ready(Ok(out_pos as u64));
                }
                len = bytes.len() as u64;
            }

            let mut withstanding = vec![];
            if let Some(offset) = core::mem::take(&mut self.buffer_offset) {
                withstanding = self.buffer[core::cmp::max((N + 1) - M, offset)..].to_owned();
                self.file_offset += N as u64;
            }

            self.read_until_task(cx, len, withstanding);
            core::task::Poll::Pending
        }

        fn seek_start_with_hash<H: crate::Hasher>(
            mut self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
            amt: u64,
            hasher: &mut H,
        ) -> Result<(), IoError> {
            let remaining = Readable::remaining_size(&*self);
            if amt > remaining {
                return Err(IoError::UnexpectedEndOfData);
            }

            match self.buffer_offset.as_mut() {
                Some(offset) if N.checked_sub(*offset).unwrap_or_default() as u64 > amt => {
                    let start = *offset;
                    *offset += amt as usize;
                    let bytes = &self.buffer[start..start + (amt as usize)];
                    hasher.hash(bytes);
                    self.seek_hash_task = Some(Ok(()));
                }
                _ => {
                    if let Some(offset) = core::mem::take(&mut self.buffer_offset) {
                        self.file_offset += offset as u64;
                    }
                    self.seek_with_hash_task(cx, amt, 0)
                }
            }
            Ok(())
        }

        fn poll_seek_complete_with_hash<H: crate::Hasher>(
            mut self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
            hasher: &mut H,
        ) -> core::task::Poll<Result<(), IoError>> {
            if self.seek_hash_task.is_none() {
                panic!("tried to poll seek completion with hash but no task was in flight")
            }

            let (amt, handle) = match core::mem::take(&mut self.seek_hash_task).unwrap() {
                Ok(_) => return core::task::Poll::Ready(Ok(())),
                Err(io) => {
                    if self
                        .tasks_finished
                        .load(std::sync::atomic::Ordering::SeqCst)
                        & Self::HASH_SEEK_TASK
                        == 0
                    {
                        self.seek_hash_task = Some(Err(io));
                        return core::task::Poll::Pending;
                    }
                    // clear finished bit
                    self.tasks_finished
                        .fetch_and(!Self::HASH_SEEK_TASK, std::sync::atomic::Ordering::SeqCst);

                    io
                }
            };
            let bytes = handle.join().unwrap();
            match bytes {
                Ok((current_amt, max_take_len, bytes)) => {
                    if let Some(max_len) = max_take_len {
                        hasher.hash(&bytes[..max_len]);
                        self.buffer = bytes;
                        self.buffer_offset = Some(max_len);
                        self.file_offset += current_amt;
                        core::task::Poll::Ready(Ok(()))
                    } else {
                        hasher.hash(&bytes);
                        self.seek_with_hash_task(cx, amt, current_amt);
                        core::task::Poll::Pending
                    }
                }
                Err(e) => core::task::Poll::Ready(Err(e)),
            }
        }
    }

    impl<F: core::borrow::Borrow<std::fs::File> + Clone + Send + 'static, const N: usize>
        AsyncFileReader<F, N>
    {
        fn seek_with_hash_task(
            &mut self,
            cx: &mut core::task::Context<'_>,
            amt: u64,
            current_amt: u64,
        ) {
            let file_offset = self.file_offset + current_amt;
            let fd = self.fd.clone();
            let waker = cx.waker().clone();
            let tasks_finished = self.tasks_finished.clone();

            let remaining = self.file_len.checked_sub(file_offset).unwrap_or_default();

            self.seek_hash_task = Some(Err((
                amt,
                std::thread::spawn(move || {
                    let fd = fd.borrow();
                    let mut bytes = [0; N];
                    let read_buf = &mut bytes[..core::cmp::min(remaining as usize, N)];

                    use std::os::unix::fs::FileExt;
                    fd.read_exact_at(read_buf, file_offset)?;
                    tasks_finished
                        .fetch_or(Self::HASH_SEEK_TASK, std::sync::atomic::Ordering::SeqCst);
                    waker.wake_by_ref();
                    Ok(if current_amt + (read_buf.len() as u64) >= amt {
                        (current_amt, Some((amt - current_amt) as usize), bytes)
                    } else {
                        (current_amt + read_buf.len() as u64, None, bytes)
                    })
                }),
            )));
        }

        fn read_until_task(
            &mut self,
            cx: &mut core::task::Context<'_>,
            offset: u64,
            withstanding: Vec<u8>,
        ) {
            let file_offset = self.file_offset;

            let fd = self.fd.clone();
            let waker = cx.waker().clone();
            let tasks_finished = self.tasks_finished.clone();

            let remaining = self.file_len.checked_sub(file_offset).unwrap_or_default();

            self.read_until_task = Some((
                withstanding,
                std::thread::spawn(move || {
                    let fd = fd.borrow();
                    let mut bytes = [0; N];

                    let read_buf = &mut bytes[..core::cmp::min(remaining as usize, N)];

                    use std::os::unix::fs::FileExt;
                    fd.read_exact_at(read_buf, file_offset)?;

                    tasks_finished
                        .fetch_or(Self::READ_UNTIL_TASK, std::sync::atomic::Ordering::SeqCst);
                    waker.wake_by_ref();

                    Ok((offset, bytes))
                }),
            ));
        }

        fn seek_with_hash_task_backwards(
            &mut self,
            cx: &mut core::task::Context<'_>,
            amt: u64,
            current_amt: u64,
        ) {
            let file_offset = self.file_offset - current_amt;
            let fd = self.fd.clone();
            let waker = cx.waker().clone();
            let tasks_finished = self.tasks_finished.clone();

            let remaining = self.file_len.checked_sub(file_offset).unwrap_or_default();

            self.seek_hash_task = Some(Err((
                amt,
                std::thread::spawn(move || {
                    let fd = fd.borrow();
                    let mut bytes = [0; N];
                    let read_buf = &mut bytes[..core::cmp::min(remaining as usize, N)];

                    use std::os::unix::fs::FileExt;
                    fd.read_exact_at(read_buf, file_offset - read_buf.len() as u64)?;
                    tasks_finished
                        .fetch_or(Self::HASH_SEEK_TASK, std::sync::atomic::Ordering::SeqCst);
                    waker.wake_by_ref();
                    Ok(if current_amt + (read_buf.len() as u64) >= amt {
                        (current_amt, Some((amt - current_amt) as usize), bytes)
                    } else {
                        (current_amt + read_buf.len() as u64, None, bytes)
                    })
                }),
            )));
        }

        fn read_until_task_backwards(
            &mut self,
            cx: &mut core::task::Context<'_>,
            offset: u64,
            withstanding: Vec<u8>,
        ) {
            let file_offset = self.file_offset;

            let fd = self.fd.clone();
            let waker = cx.waker().clone();
            let tasks_finished = self.tasks_finished.clone();

            let remaining = file_offset;

            self.read_until_task = Some((
                withstanding,
                std::thread::spawn(move || {
                    let fd = fd.borrow();
                    let mut bytes = [0; N];

                    let read_buf = &mut bytes[..core::cmp::min(remaining as usize, N)];

                    use std::os::unix::fs::FileExt;
                    fd.read_exact_at(read_buf, file_offset - read_buf.len() as u64)?;

                    tasks_finished
                        .fetch_or(Self::READ_UNTIL_TASK, std::sync::atomic::Ordering::SeqCst);
                    waker.wake_by_ref();

                    Ok((offset, bytes))
                }),
            ));
        }
    }

    #[cfg(feature = "async_parsing")]
    impl<const N: usize> BackwardsPollReader<u64>
        for AsyncFileReader<std::sync::Arc<std::fs::File>, N>
    {
        fn poll_read_back(
            mut self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
            buf: &mut [u8],
        ) -> core::task::Poll<Result<(), IoError>> {
            if self.io_task.is_some() {
                if self
                    .tasks_finished
                    .load(std::sync::atomic::Ordering::SeqCst)
                    & Self::IO_TASK
                    == 0
                {
                    return core::task::Poll::Pending;
                }
                // clear finished bit
                self.tasks_finished
                    .fetch_and(!Self::IO_TASK, std::sync::atomic::Ordering::SeqCst);

                let handle = core::mem::take(&mut self.io_task).unwrap();
                let bytes = handle.join().unwrap();
                match bytes {
                    Ok(bytes) => {
                        self.buffer = bytes;
                        buf.copy_from_slice(&self.buffer[(N - buf.len())..]);
                        self.buffer_offset = Some(N - buf.len());
                        self.file_offset -= N as u64;
                        return core::task::Poll::Ready(Ok(()));
                    }
                    Err(e) => {
                        return core::task::Poll::Ready(Err(e));
                    }
                }
            }

            let remaining = Readable::offset(&*self);
            if remaining < buf.len() as u64 {
                return core::task::Poll::Ready(Err(IoError::UnexpectedEndOfData));
            }

            assert!(
                buf.len() <= N,
                "more than N bytes read at a time is unsupported at the moment"
            );

            match self.buffer_offset.as_mut() {
                // in cache
                Some(offset) if *offset > buf.len() => {
                    let ofs = *offset;
                    *offset -= buf.len();
                    buf.copy_from_slice(&self.buffer[ofs - buf.len()..ofs]);
                }
                _ => {
                    if let Some(offset) = core::mem::take(&mut self.buffer_offset) {
                        self.file_offset -= offset as u64;
                    }

                    let file_offset = self.file_offset;
                    let fd = self.fd.clone();
                    let waker = cx.waker().clone();
                    let tasks_finished = self.tasks_finished.clone();
                    self.io_task = Some(std::thread::spawn(move || {
                        let mut bytes = [0; N];
                        let remaining_size = core::cmp::min(remaining as usize, N);
                        let read_buf = &mut bytes[..remaining_size];

                        use std::os::unix::fs::FileExt;
                        fd.read_exact_at(read_buf, file_offset - remaining_size as u64)?;
                        tasks_finished.fetch_or(Self::IO_TASK, std::sync::atomic::Ordering::SeqCst);
                        waker.wake_by_ref();
                        Ok(bytes)
                    }));
                    return core::task::Poll::Pending;
                }
            }
            core::task::Poll::Ready(Ok(()))
        }

        fn poll_try_peek_back<F: FnOnce(&[u8; M]) -> Result<U, IoError>, U, const M: usize>(
            mut self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
            f: F,
        ) -> core::task::Poll<Result<U, IoError>> {
            if self.io_task.is_some() {
                if self
                    .tasks_finished
                    .load(std::sync::atomic::Ordering::SeqCst)
                    & Self::IO_TASK
                    == 0
                {
                    return core::task::Poll::Pending;
                }
                // clear finished bit
                self.tasks_finished
                    .fetch_and(!Self::IO_TASK, std::sync::atomic::Ordering::SeqCst);

                let handle = core::mem::take(&mut self.io_task).unwrap();
                let bytes = handle.join().unwrap();
                match bytes {
                    Ok(bytes) => {
                        self.buffer = bytes;
                        return core::task::Poll::Ready(f(self.buffer.last_chunk().unwrap()));
                    }
                    Err(e) => {
                        return core::task::Poll::Ready(Err(e));
                    }
                }
            }

            let remaining = Readable::offset(&*self);
            if remaining < M as u64 {
                return core::task::Poll::Ready(Err(IoError::UnexpectedEndOfData));
            }

            assert!(
                M <= N,
                "more than N bytes peek at a time is unsupported at the moment"
            );

            match self.buffer_offset.as_ref() {
                // in cache
                Some(offset) if *offset > M => {
                    return core::task::Poll::Ready(f(self.buffer[..*offset]
                        .last_chunk()
                        .unwrap()));
                }
                _ => {
                    if let Some(offset) = core::mem::replace(&mut self.buffer_offset, Some(0)) {
                        self.file_offset -= offset as u64;
                    }

                    let file_offset = self.file_offset;
                    let fd = self.fd.clone();
                    let waker = cx.waker().clone();
                    let tasks_finished = self.tasks_finished.clone();
                    self.io_task = Some(std::thread::spawn(move || {
                        let mut bytes = [0; N];
                        let remaining_size = core::cmp::min(remaining as usize, N);
                        let read_buf = &mut bytes[..remaining_size];

                        use std::os::unix::fs::FileExt;
                        fd.read_exact_at(read_buf, file_offset - remaining_size as u64)?;
                        tasks_finished.fetch_or(Self::IO_TASK, std::sync::atomic::Ordering::SeqCst);
                        waker.wake_by_ref();
                        Ok(bytes)
                    }));
                    return core::task::Poll::Pending;
                }
            }
        }

        fn seek_back_start(
            mut self: core::pin::Pin<&mut Self>,
            _: &mut core::task::Context<'_>,
            amt: u64,
        ) -> Result<(), IoError> {
            let remaining = Readable::offset(&*self);
            if amt > remaining {
                return Err(IoError::UnexpectedEndOfData);
            }

            match self.buffer_offset.as_mut() {
                Some(offset) if *offset as u64 > amt => {
                    *offset -= amt as usize;
                }
                _ => {
                    if let Some(offset) = core::mem::take(&mut self.buffer_offset) {
                        self.file_offset -= offset as u64;
                    }
                    self.file_offset -= amt;
                }
            }
            Ok(())
        }

        fn poll_seek_back_complete(
            self: core::pin::Pin<&mut Self>,
            _: &mut core::task::Context<'_>,
        ) -> core::task::Poll<Result<(), IoError>> {
            core::task::Poll::Ready(Ok(()))
        }

        fn poll_read_back_with_hash<H: crate::Hasher>(
            self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
            buf: &mut [u8],
            hasher: &mut H,
        ) -> core::task::Poll<Result<(), IoError>> {
            core::task::ready!(self.poll_read(cx, buf))?;
            hasher.hash(buf);
            core::task::Poll::Ready(Ok(()))
        }

        fn seek_back_start_with_hash<H: crate::Hasher>(
            mut self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
            amt: u64,
            hasher: &mut H,
        ) -> Result<(), IoError> {
            let remaining = Readable::offset(&*self);
            if amt > remaining {
                return Err(IoError::UnexpectedEndOfData);
            }

            match self.buffer_offset.as_mut() {
                Some(offset) if *offset as u64 > amt => {
                    let start = *offset;
                    *offset -= amt as usize;
                    let bytes = &self.buffer[start - (amt as usize)..start];
                    hasher.hash(bytes);
                    self.seek_hash_task = Some(Ok(()));
                }
                _ => {
                    if let Some(offset) = core::mem::take(&mut self.buffer_offset) {
                        self.file_offset -= offset as u64;
                    }
                    self.seek_with_hash_task_backwards(cx, amt, 0)
                }
            }
            Ok(())
        }

        fn poll_seek_back_complete_with_hash<H: crate::Hasher>(
            mut self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
            hasher: &mut H,
        ) -> core::task::Poll<Result<(), IoError>> {
            if self.seek_hash_task.is_none() {
                panic!("tried to poll seek completion with hash but no task was in flight")
            }

            let (amt, handle) = match core::mem::take(&mut self.seek_hash_task).unwrap() {
                Ok(_) => return core::task::Poll::Ready(Ok(())),
                Err(io) => {
                    if self
                        .tasks_finished
                        .load(std::sync::atomic::Ordering::SeqCst)
                        & Self::HASH_SEEK_TASK
                        == 0
                    {
                        self.seek_hash_task = Some(Err(io));
                        return core::task::Poll::Pending;
                    }
                    // clear finished bit
                    self.tasks_finished
                        .fetch_and(!Self::HASH_SEEK_TASK, std::sync::atomic::Ordering::SeqCst);

                    io
                }
            };
            let bytes = handle.join().unwrap();
            match bytes {
                Ok((current_amt, max_take_len, bytes)) => {
                    if let Some(max_len) = max_take_len {
                        hasher.hash(&bytes[(N - max_len)..]);
                        self.buffer = bytes;
                        self.buffer_offset = Some(N - max_len);
                        self.file_offset -= current_amt;
                        core::task::Poll::Ready(Ok(()))
                    } else {
                        hasher.hash(&bytes);
                        self.seek_with_hash_task_backwards(cx, amt, current_amt);
                        core::task::Poll::Pending
                    }
                }
                Err(e) => core::task::Poll::Ready(Err(e)),
            }
        }

        fn poll_read_back_until<
            F: FnMut(&[u8; M]) -> bool,
            const M: usize,
            const ADVANCE_AFTER_PRED: bool,
        >(
            mut self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
            mut f: F,
        ) -> core::task::Poll<Result<u64, IoError>> {
            if self.read_until_task.is_some() {
                if self
                    .tasks_finished
                    .load(std::sync::atomic::Ordering::SeqCst)
                    & Self::READ_UNTIL_TASK
                    == 0
                {
                    return core::task::Poll::Pending;
                }

                // clear bit
                self.tasks_finished
                    .fetch_and(!Self::READ_UNTIL_TASK, std::sync::atomic::Ordering::SeqCst);

                let (mut prev_buf, handle) = core::mem::take(&mut self.read_until_task).unwrap();

                match handle.join().unwrap() {
                    Ok((mut len, buf)) => {
                        if !prev_buf.is_empty() {
                            prev_buf = prev_buf
                                .splice(0..0, buf[(N + 1) - M..].iter().copied())
                                .collect::<Vec<_>>();

                            if let Some(offset) = prev_buf
                                .array_windows::<M>()
                                .rev()
                                .position(|bytes| f(bytes))
                            {
                                self.file_offset += offset as u64;
                                len -= offset as u64;

                                if ADVANCE_AFTER_PRED {
                                    self.file_offset -= M as u64;
                                }
                                self.buffer_offset = None;
                                return core::task::Poll::Ready(Ok(len as u64));
                            }
                        }

                        if let Some(out_pos) =
                            buf.array_windows::<M>().rev().position(|bytes| f(bytes))
                        {
                            let mut pos = out_pos;
                            if ADVANCE_AFTER_PRED {
                                pos += M;
                            }

                            self.buffer_offset = Some(N - pos);
                            self.file_offset -= N as u64;
                            self.buffer = buf;

                            return core::task::Poll::Ready(Ok(len + out_pos as u64));
                        }

                        len += buf.len() as u64;
                        self.file_offset -= buf.len() as u64;

                        let withstanding = buf[..(M - 1)].to_owned();

                        self.read_until_task_backwards(cx, len, withstanding);
                        return core::task::Poll::Pending;
                    }
                    Err(e) => return core::task::Poll::Ready(Err(e)),
                }
            }

            let this = &mut *self;
            let mut len = 0;
            if let Some(offset) = this.buffer_offset.as_mut() {
                let bytes = &this.buffer[..*offset];

                if let Some(out_pos) = bytes.array_windows().rev().position(f) {
                    let mut pos = out_pos;
                    if ADVANCE_AFTER_PRED {
                        pos += M;
                    }
                    *offset -= pos;
                    return core::task::Poll::Ready(Ok(out_pos as u64));
                }
                len = bytes.len() as u64;
            }

            let mut withstanding = vec![];
            if let Some(offset) = core::mem::take(&mut self.buffer_offset) {
                withstanding = self.buffer[..(M - 1)].to_owned();
                self.file_offset -= offset as u64;
            }

            self.read_until_task_backwards(cx, len, withstanding);
            core::task::Poll::Pending
        }

        fn poll_read_back_until_with_hash<
            F: FnMut(&[u8; M]) -> bool,
            const M: usize,
            H: crate::Hasher,
            const ADVANCE_AFTER_PRED: bool,
        >(
            mut self: core::pin::Pin<&mut Self>,
            cx: &mut core::task::Context<'_>,
            mut f: F,
            hasher: &mut H,
        ) -> core::task::Poll<Result<u64, IoError>> {
            if self.read_until_task.is_some() {
                if self
                    .tasks_finished
                    .load(std::sync::atomic::Ordering::SeqCst)
                    & Self::READ_UNTIL_TASK
                    == 0
                {
                    return core::task::Poll::Pending;
                }

                // clear bit
                self.tasks_finished
                    .fetch_and(!Self::READ_UNTIL_TASK, std::sync::atomic::Ordering::SeqCst);

                let (mut prev_buf, handle) = core::mem::take(&mut self.read_until_task).unwrap();

                match handle.join().unwrap() {
                    Ok((mut len, buf)) => {
                        if !prev_buf.is_empty() {
                            prev_buf = prev_buf
                                .splice(0..0, buf[(N + 1) - M..].iter().copied())
                                .collect::<Vec<_>>();

                            if let Some(offset) = prev_buf
                                .array_windows::<M>()
                                .rev()
                                .position(|bytes| f(bytes))
                            {
                                let mut hash_pos = offset;
                                self.file_offset += offset as u64;
                                len -= offset as u64;

                                if ADVANCE_AFTER_PRED {
                                    self.file_offset -= M as u64;
                                    hash_pos += M;
                                }
                                hasher.hash(&prev_buf[(N - hash_pos)..]);
                                self.buffer_offset = None;
                                return core::task::Poll::Ready(Ok(len as u64));
                            }
                        }

                        self.buffer = buf;

                        if let Some(out_pos) = self
                            .buffer
                            .array_windows::<M>()
                            .rev()
                            .position(|bytes| f(bytes))
                        {
                            let mut pos = out_pos;
                            if ADVANCE_AFTER_PRED {
                                pos += M;
                            }
                            hasher.hash(&self.buffer[(N - pos)..]);

                            self.buffer_offset = Some(N - pos);
                            self.file_offset -= N as u64;
                            self.buffer = buf;

                            return core::task::Poll::Ready(Ok(len + out_pos as u64));
                        }

                        len += self.buffer.len() as u64;
                        self.file_offset -= self.buffer.len() as u64;

                        hasher.hash(&self.buffer[(M - 1)..]);
                        let withstanding = self.buffer[..(M - 1)].to_owned();

                        self.read_until_task_backwards(cx, len, withstanding);
                        return core::task::Poll::Pending;
                    }
                    Err(e) => return core::task::Poll::Ready(Err(e)),
                }
            }

            let this = &mut *self;
            let mut len = 0;
            if let Some(offset) = this.buffer_offset.as_mut() {
                let bytes = &this.buffer[..*offset];

                if let Some(out_pos) = bytes.array_windows().rev().position(f) {
                    let mut pos = out_pos;
                    if ADVANCE_AFTER_PRED {
                        pos += M;
                    }
                    hasher.hash(&this.buffer[*offset - pos..*offset]);
                    *offset -= pos;
                    return core::task::Poll::Ready(Ok(out_pos as u64));
                }
                len = bytes.len() as u64;
            }

            let mut withstanding = vec![];
            if let Some(offset) = core::mem::take(&mut self.buffer_offset) {
                withstanding = self.buffer[..(M - 1)].to_owned();
                self.file_offset -= offset as u64;
            }

            self.read_until_task_backwards(cx, len, withstanding);
            core::task::Poll::Pending
        }
    }

    #[cfg(feature = "async_parsing")]
    impl<const N: usize> RandomAccessPollReader<u64>
        for AsyncFileReader<std::sync::Arc<std::fs::File>, N>
    {
        #[cfg(feature = "alloc")]
        fn poll_read_extent<A: alloc::alloc::Allocator>(
            mut self: core::pin::Pin<&mut Self>,
            extent: &crate::Extent<u64, u64>,
            buf: &mut alloc::vec::Vec<u8, A>,
            cx: &mut core::task::Context<'_>,
        ) -> core::task::Poll<Result<(), crate::ExtentError>> {
            if self.extent_task.is_some() {
                if self
                    .tasks_finished
                    .load(std::sync::atomic::Ordering::SeqCst)
                    & Self::EXTENT_TASK
                    == 0
                {
                    return core::task::Poll::Pending;
                }
                // clear bit
                self.tasks_finished
                    .fetch_and(!Self::EXTENT_TASK, std::sync::atomic::Ordering::SeqCst);

                let bytes = core::mem::take(&mut self.extent_task)
                    .unwrap()
                    .join()
                    .unwrap()?;
                buf.extend_from_slice(&bytes);
                return core::task::Poll::Ready(Ok(()));
            }

            if extent.offset + extent.len > self.file_len {
                return core::task::Poll::Ready(Err(crate::ExtentError::Io(
                    IoError::UnexpectedEndOfData,
                )));
            }

            let extent = extent.clone();
            let waker = cx.waker().clone();
            let fd = self.fd.clone();
            let len = extent.len;
            let tasks_finished = self.tasks_finished.clone();

            self.extent_task = Some(std::thread::spawn(move || {
                let mut v = vec![0; len as usize];
                use std::os::unix::fs::FileExt;
                fd.read_exact_at(v.as_mut_slice(), extent.offset)
                    .map_err(|e| crate::IoError::Io(e))?;
                tasks_finished.fetch_or(Self::EXTENT_TASK, std::sync::atomic::Ordering::SeqCst);
                waker.wake_by_ref();
                Ok(v)
            }));
            core::task::Poll::Pending
        }

        fn poll_read_extent_with(
            mut self: core::pin::Pin<&mut Self>,
            extent: &crate::Extent<u64, u64>,
            buf: &mut [u8],
            cx: &mut core::task::Context<'_>,
        ) -> core::task::Poll<Result<(), crate::IoError>> {
            if self.extent_task.is_some() {
                if self
                    .tasks_finished
                    .load(std::sync::atomic::Ordering::SeqCst)
                    & Self::EXTENT_TASK
                    == 0
                {
                    return core::task::Poll::Pending;
                }
                // clear bit
                self.tasks_finished
                    .fetch_and(!Self::EXTENT_TASK, std::sync::atomic::Ordering::SeqCst);

                let bytes = core::mem::take(&mut self.extent_task)
                    .unwrap()
                    .join()
                    .unwrap()?;

                buf[..bytes.len()].copy_from_slice(&bytes);
                return core::task::Poll::Ready(Ok(()));
            }

            if extent.offset + extent.len > self.file_len {
                return core::task::Poll::Ready(Err(IoError::UnexpectedEndOfData));
            } else if extent.len > buf.len() as u64 {
                return core::task::Poll::Ready(Err(IoError::Io(
                    core::io::ErrorKind::InvalidData.into(),
                )));
            }

            let extent = extent.clone();
            let waker = cx.waker().clone();
            let fd = self.fd.clone();
            let len = extent.len;
            let tasks_finished = self.tasks_finished.clone();

            self.extent_task = Some(std::thread::spawn(move || {
                let mut v = vec![0; len as usize];
                use std::os::unix::fs::FileExt;
                fd.read_exact_at(v.as_mut_slice(), extent.offset)
                    .map_err(|e| crate::IoError::Io(e))?;
                tasks_finished.fetch_or(Self::EXTENT_TASK, std::sync::atomic::Ordering::SeqCst);
                waker.wake_by_ref();
                Ok(v)
            }));
            core::task::Poll::Pending
        }
    }
}

#[cfg(all(feature = "std", unix))]
pub use file_backed::*;

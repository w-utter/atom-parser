use crate::{IoError, Offset};

pub trait Reader<O: Offset>: super::Readable<O> {
    fn read(&mut self, bytes: &mut [u8]) -> Result<(), IoError>;

    fn try_peek<F: FnOnce(&[u8; M]) -> Result<R, IoError>, R, const M: usize>(
        &mut self,
        f: F,
    ) -> Result<R, IoError>;
    fn peek<F: FnOnce(&[u8; M]) -> R, R, const M: usize>(&mut self, f: F) -> Result<R, IoError> {
        self.try_peek(|bytes| Ok(f(bytes)))
    }
    // reads a cstr and returns its length (not including nul)
    // and advances the cursor after the string
    fn read_cstr(&mut self) -> Result<O, IoError> {
        self.read_until::<_, _, true>(|[b]| *b == 0x0)
    }

    fn read_until<F: FnMut(&[u8; M]) -> bool, const M: usize, const ADVANCE_AFTER_PRED: bool>(
        &mut self,
        f: F,
    ) -> Result<O, IoError>;
    fn read_until_with_hash<
        F: FnMut(&[u8; M]) -> bool,
        const M: usize,
        H: crate::Hasher,
        const ADVANCE_AFTER_PRED: bool,
    >(
        &mut self,
        f: F,
        hasher: &mut H,
    ) -> Result<O, IoError>;

    fn seek(&mut self, amt: O) -> Result<(), IoError>;

    fn read_with_hash<H: crate::Hasher>(
        &mut self,
        bytes: &mut [u8],
        hasher: &mut H,
    ) -> Result<(), IoError>;
    fn seek_with_hash<H: crate::Hasher>(&mut self, amt: O, hasher: &mut H) -> Result<(), IoError>;
    fn read_cstr_with_hash<H: crate::Hasher>(&mut self, hasher: &mut H) -> Result<O, IoError> {
        self.read_until_with_hash::<_, _, _, true>(|[b]| *b == 0x0, hasher)
    }

    fn seek_remaining(&mut self) -> Result<(), IoError> {
        self.seek(self.remaining_size())
    }
}

pub trait RandomAccessReader<O: Offset> {
    #[cfg(feature = "alloc")]
    fn read_extent_in<A: alloc::alloc::Allocator>(
        &self,
        extent: crate::Extent<O, O>,
        alloc: A,
    ) -> Result<alloc::boxed::Box<[u8], A>, crate::ExtentError>;
    #[cfg(feature = "alloc")]
    fn read_bytes_in<A: alloc::alloc::Allocator, S1: TryInto<O>, S2: TryInto<O>>(
        &self,
        extent: crate::Extent<S1, S2>,
        alloc: A,
    ) -> Result<alloc::boxed::Box<[u8], A>, crate::ExtentError> {
        let offset = extent
            .offset
            .try_into()
            .map_err(|_| crate::ExtentError::IntegerConversion(crate::TryFromIntError))?;
        let len = extent
            .len
            .try_into()
            .map_err(|_| crate::ExtentError::IntegerConversion(crate::TryFromIntError))?;
        let extent = crate::Extent { offset, len };
        self.read_extent_in(extent, alloc)
    }

    #[cfg(feature = "alloc")]
    fn read_bytes<S1: TryInto<O>, S2: TryInto<O>>(
        &self,
        extent: crate::Extent<S1, S2>,
    ) -> Result<alloc::boxed::Box<[u8]>, crate::ExtentError> {
        self.read_bytes_in(extent, alloc::alloc::Global)
    }

    fn read_extent_with(&self, extent: crate::Extent<O, O>, buf: &mut [u8]) -> Result<(), IoError>;

    fn read_extent<S1: TryInto<O>, S2: TryInto<O>>(
        &self,
        extent: crate::Extent<S1, S2>,
        buf: &mut [u8],
    ) -> Result<(), IoError> {
        let offset = extent
            .offset
            .try_into()
            .map_err(|_| IoError::Io(core::io::ErrorKind::FileTooLarge.into()))?;
        let len = extent
            .len
            .try_into()
            .map_err(|_| IoError::Io(core::io::ErrorKind::FileTooLarge.into()))?;
        let extent = crate::Extent { offset, len };
        self.read_extent_with(extent, buf)
    }
}

impl<'a, O: Offset, R: RandomAccessReader<O>> RandomAccessReader<O> for &'a mut R {
    #[cfg(feature = "alloc")]
    fn read_extent_in<A: alloc::alloc::Allocator>(
        &self,
        extent: crate::Extent<O, O>,
        alloc: A,
    ) -> Result<alloc::boxed::Box<[u8], A>, crate::ExtentError> {
        R::read_extent_in(self, extent, alloc)
    }

    fn read_extent_with(&self, extent: crate::Extent<O, O>, buf: &mut [u8]) -> Result<(), IoError> {
        R::read_extent_with(self, extent, buf)
    }
}

impl<'a, O: Offset, R: Reader<O>> Reader<O> for &'a mut R {
    fn read(&mut self, bytes: &mut [u8]) -> Result<(), IoError> {
        R::read(self, bytes)
    }

    fn try_peek<F: FnOnce(&[u8; M]) -> Result<U, IoError>, U, const M: usize>(
        &mut self,
        f: F,
    ) -> Result<U, IoError> {
        R::try_peek(self, f)
    }

    fn seek(&mut self, amt: O) -> Result<(), IoError> {
        R::seek(self, amt)
    }

    fn read_with_hash<H: crate::Hasher>(
        &mut self,
        bytes: &mut [u8],
        hasher: &mut H,
    ) -> Result<(), IoError> {
        R::read_with_hash(self, bytes, hasher)
    }
    fn seek_with_hash<H: crate::Hasher>(&mut self, amt: O, hasher: &mut H) -> Result<(), IoError> {
        R::seek_with_hash(self, amt, hasher)
    }
    fn read_until<F: FnMut(&[u8; M]) -> bool, const M: usize, const ADVANCE_AFTER_PRED: bool>(
        &mut self,
        f: F,
    ) -> Result<O, IoError> {
        R::read_until::<_, _, ADVANCE_AFTER_PRED>(self, f)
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
        R::read_until_with_hash::<_, _, _, ADVANCE_AFTER_PRED>(self, f, hasher)
    }
}

pub trait BackwardsReader<O: Offset>: Reader<O> {
    fn read_back(&mut self, bytes: &mut [u8]) -> Result<(), IoError>;

    fn try_peek_back<F: FnOnce(&[u8; M]) -> Result<R, IoError>, R, const M: usize>(
        &mut self,
        f: F,
    ) -> Result<R, IoError>;

    fn read_back_until<F: FnMut(&[u8; M]) -> bool, const M: usize, const ADVANCE_AFTER_PRED: bool>(
        &mut self,
        f: F,
    ) -> Result<O, IoError>;
    fn read_back_until_with_hash<
        F: FnMut(&[u8; M]) -> bool,
        const M: usize,
        H: crate::Hasher,
        const ADVANCE_AFTER_PRED: bool,
    >(
        &mut self,
        f: F,
        hasher: &mut H,
    ) -> Result<O, IoError>;

    fn seek_back(&mut self, amt: O) -> Result<(), IoError>;

    fn read_back_with_hash<H: crate::Hasher>(
        &mut self,
        bytes: &mut [u8],
        hasher: &mut H,
    ) -> Result<(), IoError>;
    fn seek_back_with_hash<H: crate::Hasher>(
        &mut self,
        amt: O,
        hasher: &mut H,
    ) -> Result<(), IoError>;
}

impl<'a, O: Offset, R: BackwardsReader<O>> BackwardsReader<O> for &'a mut R {
    fn read_back(&mut self, bytes: &mut [u8]) -> Result<(), IoError> {
        R::read_back(self, bytes)
    }

    fn try_peek_back<F: FnOnce(&[u8; M]) -> Result<R2, IoError>, R2, const M: usize>(
        &mut self,
        f: F,
    ) -> Result<R2, IoError> {
        R::try_peek_back(self, f)
    }

    fn read_back_until<
        F: FnMut(&[u8; M]) -> bool,
        const M: usize,
        const ADVANCE_AFTER_PRED: bool,
    >(
        &mut self,
        f: F,
    ) -> Result<O, IoError> {
        R::read_back_until::<_, _, ADVANCE_AFTER_PRED>(self, f)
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
    ) -> Result<O, IoError> {
        R::read_back_until_with_hash::<_, _, _, ADVANCE_AFTER_PRED>(self, f, hasher)
    }

    fn seek_back(&mut self, amt: O) -> Result<(), IoError> {
        R::seek_back(self, amt)
    }

    fn read_back_with_hash<H: crate::Hasher>(
        &mut self,
        bytes: &mut [u8],
        hasher: &mut H,
    ) -> Result<(), IoError> {
        R::read_back_with_hash(self, bytes, hasher)
    }
    fn seek_back_with_hash<H: crate::Hasher>(
        &mut self,
        amt: O,
        hasher: &mut H,
    ) -> Result<(), IoError> {
        R::seek_back_with_hash(self, amt, hasher)
    }
}

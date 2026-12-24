use crate::{ArrayBounds, Parsed};
#[cfg(feature = "async_parsing")]
use crate::{AsyncIterState, AsyncIterator, AsyncParse, PollReader, TakeReader, impl_take_reader};
#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
use crate::{BacktrackReader, Offset, Options, ParseError, SizedChildren, SwapOffsets};
#[cfg(feature = "sync_parsing")]
use crate::{Parse, Reader};
use core::cmp::Ordering;

pub trait ArraySize: Clone + Copy + core::ops::AddAssign + core::cmp::Ord {
    const ZERO: Self;
    const ONE: Self;
}

pub trait SizedArray: Parsed {
    type Size: ArraySize;
    fn size_cmp<O>(lhs: &Self::Size, rhs: &<Self as Parsed>::Output<O>) -> Ordering;
}

macro_rules! impl_array_size {
    ($($i:ty),*,) => {
        $(
            impl ArraySize for $i {
                const ZERO: Self = 0;
                const ONE: Self = 1;
            }
        )*

        pub trait TryFromArraySize: $(TryFrom<$i> + TryInto<$i>+)+ {}

        impl  <T: $(TryFrom<$i> + TryInto<$i>+)+> TryFromArraySize for T { }

        $(
            impl SizedArray for $i {
                type Size = Self;
                fn size_cmp<O>(lhs: &Self, rhs: &Self) -> Ordering {
                    <$i as core::cmp::Ord>::cmp(lhs, rhs)
                }
            }

            impl SizedArray for core::num::NonZero<$i> {
                type Size = $i;
                fn size_cmp<O>(lhs: &Self::Size, rhs: &Self) -> Ordering {
                    <$i as core::cmp::Ord>::cmp(lhs, &rhs.get())
                }
            }
        )*
    }
}

impl_array_size! {
    u8, u16, u32, u64,
}

pub struct DynamicArray<
    O,
    S: Parsed,
    I,
    const ZERO_RELATIVE: bool,
    B: ArrayBounds<<S as Parsed>::Output<O>> = (),
> {
    size: <S as Parsed>::Output<O>,
    offset: O,
    _pd: core::marker::PhantomData<(I, B)>,
}

impl<O, S: Parsed, I, const ZERO_RELATIVE: bool, B: ArrayBounds<<S as Parsed>::Output<O>>>
    DynamicArray<O, S, I, ZERO_RELATIVE, B>
{
    pub fn len(&self) -> &<S as Parsed>::Output<O> {
        &self.size
    }
}

impl<U, S: Parsed, I, const ZERO_RELATIVE: bool, B: ArrayBounds<<S as Parsed>::Output<U>>> Parsed
    for DynamicArray<U, S, I, ZERO_RELATIVE, B>
{
    type Output<O> = DynamicArray<U, S, I, ZERO_RELATIVE, B>;
}

impl<
    O: core::fmt::Debug,
    S: Parsed,
    I,
    const ZERO_RELATIVE: bool,
    B: ArrayBounds<<S as Parsed>::Output<O>>,
> core::fmt::Debug for DynamicArray<O, S, I, ZERO_RELATIVE, B>
where
    <S as Parsed>::Output<O>: core::fmt::Debug,
{
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("DynamicArray")
            .field("offset", &self.offset)
            .field("size", &self.size)
            .finish()
    }
}

#[cfg(feature = "sync_parsing")]
pub struct DynamicArrayIter<P, O, R: SwapOffsets<O>, S: SizedArray, I, const ZERO_RELATIVE: bool> {
    size: <S as Parsed>::Output<O>,
    current: <S as SizedArray>::Size,
    exhausted: bool,
    pub reader: BacktrackReader<O, R>,
    opts: P,
    _pd: core::marker::PhantomData<I>,
}

#[cfg(feature = "sync_parsing")]
impl<P, O: Offset, R: SwapOffsets<O>, S: SizedArray, I, const ZERO_RELATIVE: bool>
    DynamicArrayIter<P, O, R, S, I, ZERO_RELATIVE>
where
    <S as Parsed>::Output<O>: Copy,
{
    pub fn from_dynamic_array<B: ArrayBounds<<S as Parsed>::Output<O>>>(
        arr: &DynamicArray<O, S, I, ZERO_RELATIVE, B>,
        reader: R,
        opts: P,
    ) -> Self {
        let DynamicArray { offset, size, .. } = arr;
        Self::new(*size, reader, *offset, opts)
    }

    pub fn from_sized_children(children: &SizedChildren<O, S, I>, reader: R, opts: P) -> Self {
        let SizedChildren { len, offset, .. } = children;
        Self::new(*len, reader, *offset, opts)
    }

    fn new(size: <S as Parsed>::Output<O>, reader: R, offset: O, opts: P) -> Self {
        Self {
            size,
            current: <<S as SizedArray>::Size>::ZERO,
            exhausted: false,
            reader: BacktrackReader::new(reader, offset),
            opts,
            _pd: core::marker::PhantomData,
        }
    }

    pub fn reader(&mut self) -> &mut BacktrackReader<O, R> {
        &mut self.reader
    }
}

#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
fn dynamic_array_iter_has_next<const ZERO_RELATIVE: bool, S: SizedArray, O>(
    current: &mut <S as SizedArray>::Size,
    max_size: &<S as Parsed>::Output<O>,
    exhausted: &mut bool,
) -> bool {
    let has_next = if ZERO_RELATIVE {
        // inclusive range
        if *exhausted {
            false
        } else {
            matches!(
                S::size_cmp(current, max_size),
                Ordering::Less | Ordering::Equal
            )
        }
    } else {
        // exclusive range
        matches!(S::size_cmp(current, max_size), Ordering::Less)
    };

    if !has_next {
        return false;
    }

    if ZERO_RELATIVE && matches!(S::size_cmp(current, max_size), Ordering::Equal) {
        *exhausted = true;
    } else {
        *current += <<S as SizedArray>::Size>::ONE;
    }
    true
}

#[cfg(feature = "sync_parsing")]
impl<
    P: Options,
    O: Offset,
    R: Reader<O> + SwapOffsets<O>,
    S: SizedArray,
    I: Parse<O>,
    const ZERO_RELATIVE: bool,
> Iterator for DynamicArrayIter<P, O, R, S, I, ZERO_RELATIVE>
{
    type Item = Result<<I as Parsed>::Output<O>, ParseError>;
    fn next(&mut self) -> Option<Self::Item> {
        let has_next = dynamic_array_iter_has_next::<ZERO_RELATIVE, S, _>(
            &mut self.current,
            &self.size,
            &mut self.exhausted,
        );

        if !has_next {
            return None;
        }
        Some(I::parse(&mut self.reader, &self.opts))
    }
}

#[cfg(feature = "async_parsing")]
pub struct AsyncDynamicArrayIter<
    P: Options + Unpin,
    O: Offset + Unpin,
    R: SwapOffsets<O> + PollReader<O> + Unpin,
    S: SizedArray,
    I: AsyncParse<O>,
    const ZERO_RELATIVE: bool,
> where
    <I as Parsed>::Output<O>: Unpin,
{
    size: <S as Parsed>::Output<O>,
    current: <S as SizedArray>::Size,
    exhausted: bool,

    state: AsyncIterState<P, BacktrackReader<O, R>, I::Fut<P, BacktrackReader<O, R>>>,
}

#[cfg(feature = "async_parsing")]
impl<
    P: Options + Unpin,
    O: Offset + Unpin,
    R: SwapOffsets<O> + PollReader<O> + Unpin,
    S: SizedArray + Parsed,
    I: AsyncParse<O>,
    const ZERO_RELATIVE: bool,
> AsyncDynamicArrayIter<P, O, R, S, I, ZERO_RELATIVE>
where
    <I as Parsed>::Output<O>: Unpin,
    <S as Parsed>::Output<O>: Copy,
{
    pub fn from_dynamic_array<B: ArrayBounds<<S as Parsed>::Output<O>>>(
        arr: &DynamicArray<O, S, I, ZERO_RELATIVE, B>,
        reader: R,
        opts: P,
    ) -> Self {
        let DynamicArray { offset, size, .. } = arr;
        Self::new(*size, reader, *offset, opts)
    }

    pub fn from_sized_children(children: &SizedChildren<O, S, I>, reader: R, opts: P) -> Self {
        let SizedChildren { len, offset, .. } = children;
        Self::new(*len, reader, *offset, opts)
    }

    fn new(size: <S as Parsed>::Output<O>, reader: R, offset: O, opts: P) -> Self {
        let reader = BacktrackReader::new(reader, offset);

        let mut exhausted = false;
        let mut current = <<S as SizedArray>::Size as ArraySize>::ZERO;

        let state = if dynamic_array_iter_has_next::<ZERO_RELATIVE, S, _>(
            &mut current,
            &size,
            &mut exhausted,
        ) {
            AsyncIterState::Iterating(I::create_fut(reader, opts))
        } else {
            AsyncIterState::Done(reader, opts)
        };

        Self {
            size,
            current,
            exhausted,
            state,
        }
    }

    pub fn reader(&mut self) -> &mut BacktrackReader<O, R> {
        let (reader, _) = self.state.borrow_reader();
        reader
    }
}

#[cfg(feature = "async_parsing")]
impl<
    P: Options + Unpin,
    O: Offset + Unpin,
    R: SwapOffsets<O> + PollReader<O> + Unpin,
    S: SizedArray,
    I: AsyncParse<O> + Unpin,
    const ZERO_RELATIVE: bool,
> AsyncIterator for AsyncDynamicArrayIter<P, O, R, S, I, ZERO_RELATIVE>
where
    <I as Parsed>::Output<O>: Unpin,
    <S as Parsed>::Output<O>: Unpin,
    <S as SizedArray>::Size: Unpin,
{
    type Item = Result<<I as Parsed>::Output<O>, ParseError>;
    fn poll_next(
        mut self: core::pin::Pin<&mut Self>,
        ctx: &mut core::task::Context<'_>,
    ) -> core::task::Poll<Option<Self::Item>> {
        use core::pin::Pin;
        use core::task::Poll;

        let this = &mut *self;
        let mut state = core::mem::replace(&mut this.state, AsyncIterState::Empty);
        match state {
            AsyncIterState::Done(r, o) => {
                self.state = AsyncIterState::Done(r, o);
                return Poll::Ready(None);
            }
            AsyncIterState::Iterating(mut i) => match Pin::new(&mut i).poll(ctx) {
                Poll::Pending => {
                    self.state = AsyncIterState::Iterating(i);
                    return Poll::Pending;
                }
                Poll::Ready(res) => {
                    let (reader, opts) = i.take_reader();
                    state = if dynamic_array_iter_has_next::<ZERO_RELATIVE, S, _>(
                        &mut this.current,
                        &this.size,
                        &mut this.exhausted,
                    ) {
                        AsyncIterState::Iterating(I::create_fut(reader, opts))
                    } else {
                        AsyncIterState::Done(reader, opts)
                    };
                    self.state = state;
                    return Poll::Ready(Some(res));
                }
            },
            _ => unreachable!(),
        }
    }
}

#[cfg(feature = "async_parsing")]
impl<
    P: Options + Unpin,
    O: Offset + Unpin,
    R: SwapOffsets<O> + PollReader<O> + Unpin,
    S: SizedArray,
    I: AsyncParse<O> + Unpin,
    const ZERO_RELATIVE: bool,
> TakeReader<P, BacktrackReader<O, R>> for AsyncDynamicArrayIter<P, O, R, S, I, ZERO_RELATIVE>
where
    <I as Parsed>::Output<O>: Unpin,
{
    fn take_reader(self) -> (BacktrackReader<O, R>, P) {
        self.state.take_reader()
    }
    fn borrow_reader(&mut self) -> (&mut BacktrackReader<O, R>, &P) {
        self.state.borrow_reader()
    }
}

#[cfg(feature = "sync_parsing")]
impl<
    O: Offset,
    I: Parse<O>,
    S: SizedArray + Parse<O>,
    const ZERO_RELATIVE: bool,
    B: ArrayBounds<<S as Parsed>::Output<O>>,
> Parse<O> for DynamicArray<O, S, I, ZERO_RELATIVE, B>
where
    <S as Parsed>::Output<O>: PartialOrd,
{
    fn parse<T: Reader<O>, P: Options>(
        reader: &mut T,
        options: P,
    ) -> Result<<Self as Parsed>::Output<O>, ParseError> {
        let size = S::parse(reader, &options)?;

        match (B::MIN, B::MAX) {
            (Some(min), _) if size < min => return Err(ParseError::ArraySizeTooSmall),
            (_, Some(max)) if size > max => return Err(ParseError::ArraySizeTooLarge),
            _ => (),
        }

        let offset = reader.offset();
        let mut current = <<S as SizedArray>::Size>::ZERO;
        let mut exhausted = false;

        while dynamic_array_iter_has_next::<ZERO_RELATIVE, S, _>(
            &mut current,
            &size,
            &mut exhausted,
        ) {
            let _ = I::parse(reader, &options)?;
        }

        Ok(Self {
            size,
            offset,
            _pd: core::marker::PhantomData,
        })
    }
}

#[cfg(feature = "async_parsing")]
pub enum DynamicArrayParse<
    P: Options + Unpin,
    O: Offset + Unpin,
    R: PollReader<O> + Unpin,
    S: SizedArray + AsyncParse<O>,
    I: AsyncParse<O>,
    const ZERO_RELATIVE: bool,
    B,
> where
    <S as Parsed>::Output<O>: Unpin,
    <I as Parsed>::Output<O>: Unpin,
{
    Waiting(
        <S as AsyncParse<O>>::Fut<P, R>,
        core::marker::PhantomData<B>,
    ),
    Iterating {
        offset: O,
        exhausted: bool,
        len: <S as Parsed>::Output<O>,
        idx: <S as SizedArray>::Size,
        fut: <I as AsyncParse<O>>::Fut<P, R>,
    },
    Done(R, P),
    Empty,
}

#[cfg(feature = "async_parsing")]
impl<
    P: Options + Unpin,
    O: Offset + Unpin,
    R: PollReader<O> + Unpin,
    S: SizedArray + AsyncParse<O> + Unpin,
    I: AsyncParse<O> + Unpin,
    const ZERO_RELATIVE: bool,
    B: ArrayBounds<<S as Parsed>::Output<O>> + Unpin,
> Future for DynamicArrayParse<P, O, R, S, I, ZERO_RELATIVE, B>
where
    <S as SizedArray>::Size: Unpin,
    <S as Parsed>::Output<O>: PartialOrd + Unpin,
    <I as Parsed>::Output<O>: Unpin,
{
    type Output = Result<DynamicArray<O, S, I, ZERO_RELATIVE, B>, ParseError>;
    fn poll(
        mut self: core::pin::Pin<&mut Self>,
        cx: &mut core::task::Context<'_>,
    ) -> core::task::Poll<Self::Output> {
        use core::pin::Pin;
        use core::task::Poll;
        loop {
            let this = core::mem::replace(&mut *self, Self::Empty);
            match this {
                Self::Waiting(mut fut, _) => match Pin::new(&mut fut).poll(cx) {
                    Poll::Pending => {
                        *self = Self::Waiting(fut, core::marker::PhantomData);
                        return Poll::Pending;
                    }
                    Poll::Ready(s) => {
                        let (reader, options) = fut.take_reader();
                        let offset = reader.offset();

                        let len = match s {
                            Ok(s) => s,
                            Err(e) => {
                                *self = Self::Done(reader, options);
                                return Poll::Ready(Err(e));
                            }
                        };
                        match (B::MIN, B::MAX) {
                            (Some(min), _) if len < min => {
                                return Poll::Ready(Err(ParseError::ArraySizeTooSmall));
                            }
                            (_, Some(max)) if len > max => {
                                return Poll::Ready(Err(ParseError::ArraySizeTooLarge));
                            }
                            _ => (),
                        }

                        let mut idx = <<S as SizedArray>::Size>::ZERO;
                        let mut exhausted = false;

                        if dynamic_array_iter_has_next::<ZERO_RELATIVE, S, _>(
                            &mut idx,
                            &len,
                            &mut exhausted,
                        ) {
                            *self = Self::Iterating {
                                offset,
                                len,
                                idx,
                                exhausted,
                                fut: I::create_fut(reader, options),
                            }
                        } else {
                            *self = Self::Done(reader, options);
                            return Poll::Ready(Ok(DynamicArray {
                                offset,
                                size: len,
                                _pd: core::marker::PhantomData,
                            }));
                        }
                    }
                },
                Self::Iterating {
                    offset,
                    mut exhausted,
                    len,
                    mut idx,
                    mut fut,
                } => match Pin::new(&mut fut).poll(cx) {
                    Poll::Pending => {
                        *self = Self::Iterating {
                            offset,
                            exhausted,
                            len,
                            idx,
                            fut,
                        }
                    }
                    Poll::Ready(i) => {
                        let (reader, opts) = fut.take_reader();
                        if let Err(e) = i {
                            *self = Self::Done(reader, opts);
                            return Poll::Ready(Err(e));
                        }

                        let has_next = dynamic_array_iter_has_next::<ZERO_RELATIVE, S, _>(
                            &mut idx,
                            &len,
                            &mut exhausted,
                        );
                        if has_next {
                            *self = Self::Iterating {
                                offset,
                                exhausted,
                                len,
                                idx,
                                fut: I::create_fut(reader, opts),
                            };
                            continue;
                        }
                        *self = Self::Done(reader, opts);
                        return Poll::Ready(Ok(DynamicArray {
                            offset,
                            size: len,
                            _pd: core::marker::PhantomData,
                        }));
                    }
                },
                Self::Done(..) => panic!("polled after completion"),
                Self::Empty => unreachable!(),
            }
        }
    }
}

#[cfg(feature = "async_parsing")]
impl<
    P: Options + Unpin,
    O: Offset + Unpin,
    R: PollReader<O> + Unpin,
    S: SizedArray + AsyncParse<O>,
    I: AsyncParse<O>,
    const ZERO_RELATIVE: bool,
    B,
> TakeReader<P, R> for DynamicArrayParse<P, O, R, S, I, ZERO_RELATIVE, B>
where
    <S as Parsed>::Output<O>: Unpin,
    <I as Parsed>::Output<O>: Unpin,
{
    impl_take_reader! {}
    fn borrow_reader(&mut self) -> (&mut R, &P) {
        match self {
            Self::Waiting(f, _) => f.borrow_reader(),
            Self::Iterating { fut, .. } => fut.borrow_reader(),
            Self::Done(r, opts) => (r, opts),
            Self::Empty => unreachable!(),
        }
    }
}

#[cfg(feature = "async_parsing")]
impl<
    O: Offset + Unpin,
    S: SizedArray + AsyncParse<O> + Unpin,
    I: AsyncParse<O> + Unpin,
    const ZERO_RELATIVE: bool,
    B: ArrayBounds<<S as Parsed>::Output<O>> + Unpin,
> AsyncParse<O> for DynamicArray<O, S, I, ZERO_RELATIVE, B>
where
    <I as Parsed>::Output<O>: Unpin,
    <S as SizedArray>::Size: Unpin,
    <S as Parsed>::Output<O>: PartialOrd + Unpin,
{
    type Fut<P: Options + Unpin, R: PollReader<O> + Unpin> =
        DynamicArrayParse<P, O, R, S, I, ZERO_RELATIVE, B>;
    fn create_fut<P: Options + Unpin, R: PollReader<O> + Unpin>(
        reader: R,
        options: P,
    ) -> Self::Fut<P, R> {
        DynamicArrayParse::Waiting(S::create_fut(reader, options), core::marker::PhantomData)
    }
}

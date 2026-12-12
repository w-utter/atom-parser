use crate::Parsed;
#[cfg(feature = "async_parsing")]
use crate::{AsyncIterState, AsyncParse, PollReader, TakeReader};
#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
use crate::{Offset, Options, ParseError};
#[cfg(feature = "sync_parsing")]
use crate::{Parse, Reader};

pub struct ArrayGuard<'a, T, const N: usize> {
    arr: &'a mut [core::mem::MaybeUninit<T>; N],
    initialized: usize,
}

impl<'a, T, const N: usize> ArrayGuard<'a, T, N> {
    pub fn new(arr: &'a mut [core::mem::MaybeUninit<T>; N]) -> Self {
        Self {
            arr,
            initialized: 0,
        }
    }

    pub unsafe fn push(&mut self, item: T) {
        debug_assert!(self.initialized < N, "trying to write past array");
        unsafe {
            let uninit = self.arr.get_unchecked_mut(self.initialized);
            uninit.write(item);
        }
        self.initialized += 1;
    }

    pub fn uninit() -> [core::mem::MaybeUninit<T>; N] {
        [const { core::mem::MaybeUninit::uninit() }; N]
    }

    pub unsafe fn initialize(arr: [core::mem::MaybeUninit<T>; N]) -> [T; N] {
        unsafe { core::mem::MaybeUninit::array_assume_init(arr) }
    }
}

impl<'a, T, const N: usize> Drop for ArrayGuard<'a, T, N> {
    fn drop(&mut self) {
        debug_assert!(self.initialized <= N, "invalid initialized state");
        if self.initialized == N {
            return;
        }

        for item in &mut self.arr[..self.initialized] {
            // SAFETY: only iterating over items that are already initialized
            unsafe { item.assume_init_drop() }
        }
    }
}

impl<const N: usize, I: Parsed> Parsed for [I; N] {
    type Output<O> = [<I as Parsed>::Output<O>; N];
}

#[cfg(feature = "sync_parsing")]
impl<const N: usize, O: Offset, I: Parse<O> + Parsed> Parse<O> for [I; N] {
    fn parse<T: Reader<O>, P: Options>(
        reader: &mut T,
        options: P,
    ) -> Result<<Self as Parsed>::Output<O>, ParseError> {
        let mut arr = ArrayGuard::<<I as Parsed>::Output<O>, N>::uninit();
        {
            let mut guard = ArrayGuard::<_, N>::new(&mut arr);
            for _ in 0..N {
                let item = I::parse(reader, &options)?;
                unsafe {
                    guard.push(item);
                }
            }
        }
        Ok(unsafe { ArrayGuard::initialize(arr) })
    }
}

#[cfg(feature = "async_parsing")]
pub struct ArrayParse<
    P: Options + Unpin,
    O: Offset + Unpin,
    R: PollReader<O> + Unpin,
    I: Parsed + AsyncParse<O> + Unpin,
    const N: usize,
> where
    <I as Parsed>::Output<O>: Unpin,
{
    initialized: usize,
    storage: [core::mem::MaybeUninit<<I as Parsed>::Output<O>>; N],
    state: AsyncIterState<P, R, I::Fut<P, R>>,
    _pd: core::marker::PhantomData<O>,
}

#[cfg(feature = "async_parsing")]
impl<
    P: Options + Unpin,
    O: Offset + Unpin,
    R: PollReader<O> + Unpin,
    I: AsyncParse<O> + Unpin,
    const N: usize,
> Drop for ArrayParse<P, O, R, I, N>
where
    <I as Parsed>::Output<O>: Unpin,
{
    fn drop(&mut self) {
        debug_assert!(self.initialized <= N, "invalid initialized state");
        if self.initialized == N {
            return;
        }

        for item in &mut self.storage[..self.initialized] {
            // SAFETY: only iterating over items that are already initialized
            unsafe { item.assume_init_drop() }
        }
    }
}

#[cfg(feature = "async_parsing")]
impl<
    P: Options + Unpin,
    O: Offset + Unpin,
    R: PollReader<O> + Unpin,
    I: Parsed + AsyncParse<O> + Unpin,
    const N: usize,
> Future for ArrayParse<P, O, R, I, N>
where
    <I as Parsed>::Output<O>: Unpin,
    <I as Parsed>::Output<O>: Unpin,
{
    type Output = Result<[<I as Parsed>::Output<O>; N], ParseError>;
    fn poll(
        mut self: core::pin::Pin<&mut Self>,
        cx: &mut core::task::Context<'_>,
    ) -> core::task::Poll<Self::Output> {
        use core::pin::Pin;
        use core::task::Poll;
        loop {
            match core::mem::replace(&mut self.state, AsyncIterState::Empty) {
                AsyncIterState::Iterating(mut fut) => {
                    match Pin::new(&mut fut).poll(cx) {
                        Poll::Pending => {
                            self.state = AsyncIterState::Iterating(fut);
                            return Poll::Pending;
                        }
                        Poll::Ready(i) => {
                            let (reader, opts) = fut.take_reader();
                            let i = match i {
                                Ok(i) => i,
                                Err(e) => {
                                    self.state = AsyncIterState::Done(reader, opts);
                                    return Poll::Ready(Err(e));
                                }
                            };
                            debug_assert!(self.initialized < N, "trying to write past array");
                            let idx = self.initialized;
                            unsafe {
                                let uninit = self.storage.get_unchecked_mut(idx);
                                uninit.write(i);
                            }
                            self.initialized += 1;
                            if self.initialized == N {
                                self.state = AsyncIterState::Done(reader, opts);
                                let finished = core::mem::replace(
                                    &mut self.storage,
                                    [const { core::mem::MaybeUninit::uninit() }; N],
                                );
                                self.initialized = 0;
                                // SAFETY: all items are initialized
                                let arr = unsafe { ArrayGuard::initialize(finished) };
                                return Poll::Ready(Ok(arr));
                            }
                            self.state = AsyncIterState::Iterating(I::create_fut(reader, opts));
                            continue;
                        }
                    }
                }
                AsyncIterState::Done(r, o) if N == 0 => {
                    self.state = AsyncIterState::Done(r, o);
                    // SAFETY: array is empty
                    return Poll::Ready(Ok(unsafe {
                        ArrayGuard::initialize([const { core::mem::MaybeUninit::uninit() }; N])
                    }));
                }
                _ => panic!("AsyncIterState invalid state"),
            }
        }
    }
}

#[cfg(feature = "async_parsing")]
impl<
    P: Options + Unpin,
    O: Offset + Unpin,
    R: PollReader<O> + Unpin,
    I: AsyncParse<O> + Unpin,
    const N: usize,
> TakeReader<P, R> for ArrayParse<P, O, R, I, N>
where
    <I as Parsed>::Output<O>: Unpin,
{
    fn take_reader(mut self) -> (R, P) {
        let state = core::mem::replace(&mut self.state, AsyncIterState::Empty);
        state.take_reader()
    }
    fn borrow_reader(&mut self) -> (&mut R, &P) {
        self.state.borrow_reader()
    }
}

#[cfg(feature = "async_parsing")]
impl<const N: usize, O: Offset + Unpin, I: Parsed + AsyncParse<O> + Unpin> AsyncParse<O> for [I; N]
where
    <I as Parsed>::Output<O>: Unpin,
{
    type Fut<P: Options + Unpin, R: PollReader<O> + Unpin> = ArrayParse<P, O, R, I, N>;
    fn create_fut<P: Options + Unpin, R: PollReader<O> + Unpin>(
        reader: R,
        options: P,
    ) -> Self::Fut<P, R> {
        let state = if N == 0 {
            AsyncIterState::Done(reader, options)
        } else {
            AsyncIterState::Iterating(I::create_fut(reader, options))
        };

        ArrayParse {
            initialized: 0,
            storage: [const { core::mem::MaybeUninit::uninit() }; N],
            state,
            _pd: core::marker::PhantomData,
        }
    }
}

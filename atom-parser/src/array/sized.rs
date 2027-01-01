use crate::Parsed;
#[cfg(feature = "async_parsing")]
use crate::{AsyncIterState, AsyncParse, PollReader, TakeReader};
#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
use crate::{Offset, Options, ParseError};
#[cfg(feature = "sync_parsing")]
use crate::{Parse, Reader};

pub struct ArrayGuard<T, const N: usize> {
    arr: core::mem::MaybeUninit<[T; N]>,
    initialized: usize,
}

impl<T, const N: usize> ArrayGuard<T, N> {
    pub fn new() -> core::mem::DropGuard<Self, fn(Self)> {
        let arr = Self {
            arr: core::mem::MaybeUninit::uninit(),
            initialized: 0,
        };
        core::mem::DropGuard::new(arr, Self::drop_impl)
    }

    fn drop_impl(mut self) {
        // if initialzed should never be > N
        debug_assert!(self.initialized <= N, "invalid initialized array state");
        // SAFETY: only dropping items that are initialized
        unsafe {
            let arr = core::ptr::slice_from_raw_parts_mut(
                self.arr.as_mut_ptr().cast::<T>(),
                self.initialized,
            );
            core::ptr::drop_in_place(arr);
        }
    }

    pub unsafe fn push(&mut self, item: T) {
        debug_assert!(self.initialized < N, "trying to write past array");
        let ptr = self.arr.as_mut_ptr().cast::<T>();
        unsafe {
            ptr.add(self.initialized).write(item);
        }
        self.initialized += 1;
    }

    pub fn try_push(&mut self, item: T) -> Result<(), T> {
        if self.fully_initialized() {
            return Err(item);
        }
        // SAFETY: will not overwrite buffer since its not fully initialized yet
        unsafe { self.push(item) }
        Ok(())
    }

    pub unsafe fn initialize<F: FnOnce(Self)>(this: core::mem::DropGuard<Self, F>) -> [T; N] {
        let arr = core::mem::DropGuard::dismiss(this);
        debug_assert!(
            arr.initialized == N,
            "trying to initialize array which is not fully initialized"
        );
        unsafe { arr.arr.assume_init() }
    }

    pub fn fully_initialized(&self) -> bool {
        self.initialized == N
    }
}

impl<T, const N: usize> core::ops::Deref for ArrayGuard<T, N> {
    type Target = [T];
    fn deref(&self) -> &Self::Target {
        debug_assert!(
            self.initialized <= N,
            "invalid arrayguard initialized state"
        );
        let arr = core::ptr::slice_from_raw_parts(self.arr.as_ptr().cast::<T>(), self.initialized);
        // SAFETY: self.arr is nonnull & &self.arr[..self.initialized] contains initialized elements
        unsafe { &*arr }
    }
}

impl<T, const N: usize> core::ops::DerefMut for ArrayGuard<T, N> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        debug_assert!(
            self.initialized <= N,
            "invalid arrayguard initialized state"
        );
        let arr = core::ptr::slice_from_raw_parts_mut(
            self.arr.as_mut_ptr().cast::<T>(),
            self.initialized,
        );
        // SAFETY: self.arr is nonnull & &self.arr[..self.initialized] contains initialized elements
        unsafe { &mut *arr }
    }
}

impl<T, const N: usize> core::convert::AsRef<[T]> for ArrayGuard<T, N> {
    fn as_ref(&self) -> &[T] {
        &*self
    }
}

impl<T, const N: usize> core::convert::AsMut<[T]> for ArrayGuard<T, N> {
    fn as_mut(&mut self) -> &mut [T] {
        &mut *self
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
        let mut arr = ArrayGuard::<<I as Parsed>::Output<O>, N>::new();
        for _ in 0..N {
            let item = I::parse(reader, &options)?;
            unsafe {
                arr.push(item);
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
    storage: core::mem::DropGuard<
        ArrayGuard<<I as Parsed>::Output<O>, N>,
        fn(ArrayGuard<<I as Parsed>::Output<O>, N>),
    >,
    state: AsyncIterState<P, R, I::Fut<P, R>>,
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

                            // SAFETY: in bounds & aligned write
                            unsafe {
                                self.storage.push(i);
                            }

                            if self.storage.fully_initialized() {
                                self.state = AsyncIterState::Done(reader, opts);
                                let arr = core::mem::replace(&mut self.storage, ArrayGuard::new());
                                // SAFETY: all items are initialized
                                return Poll::Ready(Ok(unsafe { ArrayGuard::initialize(arr) }));
                            }

                            self.state = AsyncIterState::Iterating(I::create_fut(reader, opts));
                            continue;
                        }
                    }
                }
                AsyncIterState::Done(r, o) if N == 0 => {
                    self.state = AsyncIterState::Done(r, o);
                    // SAFETY: array is empty (=> no items to initialize)
                    return Poll::Ready(Ok(unsafe {
                        core::mem::MaybeUninit::uninit().assume_init()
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
            state,
            storage: ArrayGuard::new(),
        }
    }
}

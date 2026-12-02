// SPDX-License-Identifier: BSD-3-Clause
// Copyright 2024-2026 UxuginPython
pub trait Get<T> {
    fn get(&self) -> T;
}
pub trait Give<T> {
    fn give(&mut self, input: T);
}
pub struct UpdateSignal;
pub trait Wrapper {
    type Inner;
    fn new(inner: Self::Inner) -> Self;
    fn into_inner(self) -> Self::Inner;
}
pub mod wrappers {
    #[repr(transparent)]
    pub struct Normal<T>(pub T);
    impl<T> super::Wrapper for Normal<T> {
        type Inner = T;
        #[inline(always)]
        fn new(inner: T) -> Self {
            Self(inner)
        }
        #[inline(always)]
        fn into_inner(self) -> T {
            self.0
        }
    }
    #[repr(transparent)]
    pub struct Undirected<T>(pub T);
    impl<T> super::Wrapper for Undirected<T> {
        type Inner = T;
        #[inline(always)]
        fn new(inner: T) -> Self {
            Self(inner)
        }
        #[inline(always)]
        fn into_inner(self) -> T {
            self.0
        }
    }
}
pub mod upstream {
    use super::*;
    pub struct RemoveUndirectedWrapper<S> {
        upstream: S,
    }
    impl<T, S: Get<T>> Get<T> for RemoveUndirectedWrapper<S> {
        #[inline(always)]
        fn get(&self) -> T {
            self.upstream.get()
        }
    }
    impl<T, S: Give<wrappers::Normal<T>>> Give<wrappers::Normal<T>> for RemoveUndirectedWrapper<S> {
        #[inline(always)]
        fn give(&mut self, normal_wrapped_input: wrappers::Normal<T>) {
            self.upstream.give(normal_wrapped_input);
        }
    }
    impl<T, S: Give<T>> Give<wrappers::Undirected<T>> for RemoveUndirectedWrapper<S> {
        #[inline(always)]
        fn give(&mut self, undirected_wrapped_input: wrappers::Undirected<T>) {
            self.upstream.give(undirected_wrapped_input.0);
        }
    }
    pub struct RemoveNormalWrapper<S> {
        upstream: S,
    }
    impl<T, S: Get<T>> Get<T> for RemoveNormalWrapper<S> {
        #[inline(always)]
        fn get(&self) -> T {
            self.upstream.get()
        }
    }
    impl<T, S: Give<T>> Give<wrappers::Normal<T>> for RemoveNormalWrapper<S> {
        #[inline(always)]
        fn give(&mut self, normal_wrapped_input: wrappers::Normal<T>) {
            self.upstream.give(normal_wrapped_input.0);
        }
    }
    impl<T, S: Give<wrappers::Undirected<T>>> Give<wrappers::Undirected<T>> for RemoveNormalWrapper<S> {
        #[inline(always)]
        fn give(&mut self, undirected_wrapped_input: wrappers::Undirected<T>) {
            self.upstream.give(undirected_wrapped_input);
        }
    }
    pub struct AddNormalWrapperUnderUndirectedWrapper<S> {
        upstream: S,
    }
    impl<T, S: Get<T>> Get<T> for AddNormalWrapperUnderUndirectedWrapper<S> {
        #[inline(always)]
        fn get(&self) -> T {
            self.upstream.get()
        }
    }
    impl<T, S: Give<wrappers::Normal<T>>> Give<wrappers::Normal<T>>
        for AddNormalWrapperUnderUndirectedWrapper<S>
    {
        #[inline(always)]
        fn give(&mut self, normal_wrapped_input: wrappers::Normal<T>) {
            self.upstream.give(normal_wrapped_input);
        }
    }
    impl<T, S: Give<wrappers::Undirected<wrappers::Normal<T>>>> Give<wrappers::Undirected<T>>
        for AddNormalWrapperUnderUndirectedWrapper<S>
    {
        #[inline(always)]
        fn give(&mut self, undirected_wrapped_input: wrappers::Undirected<T>) {
            self.upstream.give(wrappers::Undirected(wrappers::Normal(
                undirected_wrapped_input.0,
            )));
        }
    }
    pub struct AddNormalWrapper<S> {
        upstream: S,
    }
    impl<T, S: Get<T>> Get<T> for AddNormalWrapper<S> {
        #[inline(always)]
        fn get(&self) -> T {
            self.upstream.get()
        }
    }
    impl<T, S: Give<wrappers::Normal<T>>> Give<T> for AddNormalWrapper<S> {
        #[inline(always)]
        fn give(&mut self, input: T) {
            self.upstream.give(wrappers::Normal(input));
        }
    }
    pub struct NullifyUpdateSignal<S> {
        upstream: S,
    }
    impl<T, S: Get<T>> Get<T> for NullifyUpdateSignal<S> {
        #[inline(always)]
        fn get(&self) -> T {
            self.upstream.get()
        }
    }
    impl<S> Give<UpdateSignal> for NullifyUpdateSignal<S> {
        #[inline(always)]
        fn give(&mut self, _: UpdateSignal) {}
    }
    impl<T, S: Give<wrappers::Normal<T>>> Give<wrappers::Normal<T>> for NullifyUpdateSignal<S> {
        #[inline(always)]
        fn give(&mut self, normal_wrapped_input: wrappers::Normal<T>) {
            self.upstream.give(normal_wrapped_input);
        }
    }
    impl<T, S: Give<wrappers::Undirected<T>>> Give<wrappers::Undirected<T>> for NullifyUpdateSignal<S> {
        #[inline(always)]
        fn give(&mut self, normal_wrapped_input: wrappers::Undirected<T>) {
            self.upstream.give(normal_wrapped_input);
        }
    }
    pub mod any_based {
        use super::*;
        pub struct Downcast<T, S> {
            upstream: S,
            phantom: crate::PhantomData<T>,
        }
        impl<T, U, S: Get<U>> Get<U> for Downcast<T, S> {
            #[inline(always)]
            fn get(&self) -> U {
                self.upstream.get()
            }
        }
        impl<T: Clone + 'static, Q: core::any::Any, S: Give<T>> Give<Q> for Downcast<T, S> {
            #[inline]
            fn give(&mut self, any_input: Q) {
                let ref_any_input = &any_input as &dyn core::any::Any;
                let real_input = ref_any_input
                    .downcast_ref::<T>()
                    .expect("tried to downcast to incorrect type");
                //FIXME: See if you can get rid of this clone call.
                self.upstream.give(real_input.clone());
            }
        }
        pub struct TypeSorter<T, S> {
            upstream: S,
            phantom: crate::PhantomData<T>,
        }
        impl<T, U, S: Get<U>> Get<U> for TypeSorter<T, S> {
            #[inline(always)]
            fn get(&self) -> U {
                self.upstream.get()
            }
        }
        //This is useless because wrappers::Undirected<T> can still implement Any, meaning that the
        //Give implementations on whatever S is would conflict.
        impl<T: Clone + 'static, Q: core::any::Any, S: Give<Q> + Give<wrappers::Undirected<T>>>
            Give<Q> for TypeSorter<T, S>
        {
            #[inline]
            fn give(&mut self, any_input: Q) {
                let ref_any_input = &any_input as &dyn core::any::Any;
                let maybe_concrete_input = ref_any_input.downcast_ref::<T>();
                match maybe_concrete_input {
                    Some(concrete_input) => {
                        //FIXME: See if you can get rid of this clone call.
                        self.upstream
                            .give(wrappers::Undirected(concrete_input.clone()));
                    }
                    None => {
                        self.upstream.give(any_input);
                    }
                }
            }
        }
        pub enum Differentiated<T, Q> {
            Differentiated(T),
            Other(Q),
        }
        pub struct Differentiate<T, S> {
            upstream: S,
            phantom: crate::PhantomData<T>,
        }
        impl<T, U, S: Get<U>> Get<U> for Differentiate<T, S> {
            #[inline(always)]
            fn get(&self) -> U {
                self.upstream.get()
            }
        }
        impl<T: Clone + 'static, Q: core::any::Any, S: Give<Differentiated<T, Q>>> Give<Q>
            for Differentiate<T, S>
        {
            #[inline]
            fn give(&mut self, any_input: Q) {
                let ref_any_input = &any_input as &dyn core::any::Any;
                let maybe_concrete_input = ref_any_input.downcast_ref::<T>();
                let differentiated = match maybe_concrete_input {
                    //FIXME: See if you can get rid of this clone call.
                    Some(concrete_input) => Differentiated::Differentiated(concrete_input.clone()),
                    None => Differentiated::Other(any_input),
                };
                self.upstream.give(differentiated);
            }
        }
    }
}
pub mod downstream {
    use super::*;
    ///Example downstream modifier. Use a real `Integral` stream for actual use.
    pub struct RectangularSum<T, S> {
        upstream: S,
        sum: T,
    }
    impl<T: core::ops::AddAssign, S: Get<T> + Give<UpdateSignal>> Give<UpdateSignal>
        for RectangularSum<T, S>
    {
        #[inline]
        fn give(&mut self, _: UpdateSignal) {
            self.upstream.give(UpdateSignal);
            self.sum += self.upstream.get();
        }
    }
    impl<T: Copy, S> Get<T> for RectangularSum<T, S> {
        #[inline(always)]
        fn get(&self) -> T {
            self.sum
        }
    }
    impl<T: Copy, S> Get<wrappers::Undirected<T>> for RectangularSum<T, S> {
        #[inline(always)]
        fn get(&self) -> wrappers::Undirected<T> {
            wrappers::Undirected(self.get())
        }
    }
    impl<T, U, S: Get<wrappers::Normal<U>>> Get<wrappers::Normal<U>> for RectangularSum<T, S> {
        #[inline(always)]
        fn get(&self) -> wrappers::Normal<U> {
            self.upstream.get()
        }
    }
    impl<T, U, S: Give<wrappers::Normal<U>>> Give<wrappers::Normal<U>> for RectangularSum<T, S> {
        #[inline(always)]
        fn give(&mut self, normal_wrapped_input: wrappers::Normal<U>) {
            self.upstream.give(normal_wrapped_input);
        }
    }
}

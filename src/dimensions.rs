// SPDX-License-Identifier: BSD-3-Clause
// Copyright 2024-2026 UxuginPython
//!RRTK's compile-time dimensional analysis system. This system is simpler than ones like
//![`uom`](https://crates.io/crates/uom), but it serves a similar purpose: to protect users from
//!dimension mismatch errors at compile time without runtime overhead.
//!
//!This is done through a
//![system](compile_time_integer) representing integers as types and adding type parameters to a
//!special struct called [`Quantity`], which is a `#[repr(transparent)]` struct holding only a value
//!at runtime. There are also a few other specialized types for values that are better represented
//!with integers than floating point numbers but still must interact with floating point values.
//!
//!# Unit-correctness
//!Unit-correct code is code that uses the dimensional analysis system correctly. It may be more
//!helpful, though, to think of it as code that does *not* use the dimensional analysis system
//!*incorrectly*. All code using the dimensional analysis system should be unit-correct; otherwise,
//!it is considered to have a bug. There are a few ways that code can be unit-incorrect:
//!- Marking a value with an incorrect unit:
//!  ```
//!  # use rrtk::dimensions::dimension_aliases::MillimeterPerSecond;
//!  let voltage = 5.0;
//!  let speed = MillimeterPerSecond::new(voltage);
//!  ```
//!- Storing a value in an incorrect format:
//!  ```
//!  # use rrtk::dimensions::dimension_aliases::Millimeter;
//!  # use core::mem::transmute;
//!  let raw_distance: f64 = 500.0;
//!  let wrong_distance: Millimeter<i64> = unsafe { transmute(raw_distance) };
//!  ```
//!- Incorrectly implementing one of the traits in the [`transmute_safe`] submodule:
//!  ```
//!  # use rrtk::dimensions::transmute_safe::*;
//!  # use rrtk::compile_time_integer::integer_aliases::*;
//!  struct MyValue(f32);
//!  impl CanRepresent<unit_markers::Nanosecond> for MyValue {}
//!  impl CanRepresent<unit_markers::MillimeterSecond<Pos1, Zero>> for MyValue {}
//!  impl OnlyRepresents for MyValue {
//!      type Unit = unit_markers::Nanosecond;
//!  }
//!  ```
//!
//!# Unit-safety
//!Unit-safe operations make it easier to write unit-correct code by guaranteeing that calling them
//!cannot directly create unit-incorrectness.
//!
//!Unit-safety and memory safety are unconnected technically, but they can be mentally modeled in
//!somewhat similar ways. Like undefined behavior, unit-incorrectness can spread through a program
//!and contaminate other data. Importantly, though, this is always deterministic, defined behavior.
//!Similarly, like safe code never causes undefined behavior, unit-safe code never causes
//!unit-incorrectness. Likewise, unit-unsafe code requires the caller to uphold a precondition to
//!maintain unit-correctness like unsafe code requires a precondition for memory safety.
//!
//!The majority of operations in this module are unit-safe. The most common unit-unsafe operation is
//!initial construction of dimensioned values from raw numbers, which, obviously, requires the
//!caller to ensure that said numbers are of the correct unit. All unit-unsafe operations in RRTK
//!are clearly marked as such in this documentation.
use super::*;
use compile_time_integer::*;
use core::num::NonZero;
//This attribute currently cannot be in the actual file with #![].
#[rustfmt::skip]
pub mod dimension_aliases;
pub use dimension_aliases::*;
///Tools for safely transmuting between different types in the dimension system in certain
///circumstances.
///
///This module is probably the most nuanced part of RRTK, so be careful when implementing these
///traits.
pub mod transmute_safe {
    use super::*;
    ///Marker trait for types that can be used as unit marker types for [`CanRepresent`]'s `U` type
    ///parameter and [`OnlyRepresents::Unit`].
    ///
    ///Unit marker types are zero-sized types representing a unit for a numerical value at the type
    ///level. Unit marker types should never be constructed since they only operate at the type
    ///level. Every possible unit should have one and only one unit marker type representing it. For
    ///nanoseconds, this is [`unit_markers::Nanosecond`]. For any unit composed of exponents of
    ///millimeters and seconds, including the dimensionless unit, this is
    ///[`unit_markers::MillimeterSecond`].
    pub trait UnitMarker {}
    ///[Unit marker](UnitMarker) types to be used as [`CanRepresent`]'s `U` type parameter and
    ///[`OnlyRepresents::Unit`].
    pub mod unit_markers {
        use super::*;
        ///Unit marker type indicating that a numerical type can represent a value with a unit
        ///composed of a certain exponent of millimeters and a certain exponent of seconds.
        ///
        ///This includes the dimensionless unit since it is equal to mm<sup>0</sup>s<sup>0</sup>.
        ///
        ///The types parameters of this type match those of [`Quantity`], and `Quantity` uses it for
        ///its [`CanRepresent`] and [`OnlyRepresents`] implementations.
        pub struct MillimeterSecond<MM: Integer, S: Integer>(PhantomData<MM>, PhantomData<S>);
        impl<MM: Integer, S: Integer> UnitMarker for MillimeterSecond<MM, S> {}
        ///Unit marker type indicating that a numerical type can represent nanoseconds.
        ///
        ///The [`Time`] type is an example of this.
        ///
        ///This struct is `#[non_exhaustive]` not because fields will be added in the future but to
        ///prevent its construction. Unit marker types should never be constructed since they only
        ///operate at the type level. See the documentation of the [`UnitMarker`] trait for more
        ///information.
        #[non_exhaustive]
        pub struct Nanosecond;
        impl UnitMarker for Nanosecond {}
    }
    ///Trait indicating that a numerical value type can represent a value of a certain unit.
    ///
    ///The `U` parameter is equivalent to [`OnlyRepresents::Unit`].
    ///
    ///This trait can be implemented multiple times for the same type, but it must not be
    ///implemented multiple times for any type also implementing [`OnlyRepresents`]. See the
    ///documentation there for more information.
    ///
    ///There is one other requirement for implementing this trait that's a bit more complicated.
    ///Take types `A` and `B` and unit marker type `U`. Let `A` implement [`Transparent<Inner = B>`]
    ///and `CanRepresent<U>`. `B`, since it is `<A as Transparent>::Inner`, must also implement
    ///`CanRepresent<U>`. This requirement exists to ensure that the units of the value represented
    ///by an instance of `A` can carry over to the new `B` value when the `A` is transmuted.
    pub trait CanRepresent<U: UnitMarker> {}
    impl<T, MM: Integer, S: Integer> CanRepresent<unit_markers::MillimeterSecond<MM, S>>
        for Quantity<T, MM, S>
    {
    }
    impl CanRepresent<unit_markers::MillimeterSecond<Zero, Zero>> for DimensionlessInteger {}
    impl CanRepresent<unit_markers::MillimeterSecond<Zero, Zero>> for DimensionlessFraction {}
    impl CanRepresent<unit_markers::Nanosecond> for Time {}
    macro_rules! impl_all_can_represent {
        ($num_type: ty, $($other_impls: ty),+) => {
            impl<U: UnitMarker> CanRepresent<U> for $num_type {}
            impl_all_can_represent!($($other_impls),+);
        };
        ($num_type: ty) => {
            impl<U: UnitMarker> CanRepresent<U> for $num_type {}
        };
    }
    impl_all_can_represent!(
        u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize, f32, f64
    );
    ///Trait indicating that a numerical value type can only represent a value of one certain unit.
    ///
    ///This trait cannot be implemented multiple times for the same type. Furthermore, any type
    ///implementing this trait must not implement [`CanRepresent`] multiple times, i.e., it must
    ///implement `CanRepresent<Self::Unit>` but not any other `CanRepresent<T>`. RRTK reserves the
    ///right to enforce this as a trait bound as a non-breaking change if it becomes possible to do
    ///so in a future version of Rust.
    ///
    ///This has two important implications: Firstly, it means that implementing `OnlyRepresents` is
    ///a promise that one will not add any new `CanRepresent` implementation without a breaking
    ///change. Secondly, it means that implementing `CanRepresent` multiple times is a promise that
    ///one will not implement `OnlyRepresents` without a breaking change.
    pub trait OnlyRepresents: CanRepresent<Self::Unit> {
        ///The unit marker type. See the [`UnitMarker`] trait's documentation for more information.
        type Unit: UnitMarker;
    }
    impl<T, MM: Integer, S: Integer> OnlyRepresents for Quantity<T, MM, S> {
        type Unit = unit_markers::MillimeterSecond<MM, S>;
    }
    impl OnlyRepresents for DimensionlessInteger {
        type Unit = unit_markers::MillimeterSecond<Zero, Zero>;
    }
    impl OnlyRepresents for DimensionlessFraction {
        type Unit = unit_markers::MillimeterSecond<Zero, Zero>;
    }
    impl OnlyRepresents for Time {
        type Unit = unit_markers::Nanosecond;
    }
    ///Trait indicating that it is memory safe to transmute any instance of the implementor to
    ///`Inner` and to transmute any instance of `Inner` to the implementor.
    ///
    ///The intended use for this trait is when a type is `#[repr(transparent)]` to allow transmuting
    ///between the type and the inner type that its representation is identical to.
    ///
    ///When a type implementing `Transparent` is transmuted to its `Transparent::Inner`, the
    ///conceptual value must not change. This is a bit nuanced, so here's an example. Let's define a
    ///type:
    ///```
    ///#[repr(transparent)]
    ///struct Halves(u8);
    ///```
    ///The conceptual value of `Halves` is equal to half the value of its field. It can represent
    ///any integer 0..=127 and any of those integers + 1/2. One of its implementations might look
    ///like this:
    ///```
    ///# struct Halves(u8);
    ///impl From<Halves> for f32 {
    ///    fn from(was: Halves) -> f32 {
    ///        (was.0 as f32) / 2.0
    ///    }
    ///}
    ///# assert_eq!(f32::from(Halves(5)), 2.5);
    ///```
    ///Now, one may look at the `Halves` type and think, "Oh, it's `#[repr(transparent)]`! I can
    ///implement `Transparent<Inner = u8>`." This is incorrect because `Halves` does not represent
    ///the same value as its hypothetical `type Inner = u8;`. If you implemented `Transparent` for
    ///`Halves`, you would be doubling the value every time you transmuted to `u8`.
    ///
    ///
    ///Even though `Halves` may be "transparent" in a *memory* way, it is *not* transparent in a
    ///*value* way. The `Transparent` trait requires both.
    ///
    ///There is also a similar requirement that types implementing `Transparent` must be transparent
    ///in a *unit* way, in addition to value and memory. In short, if a type `T` implements both
    ///`Transparent` and [`CanRepresent<U>`], then `<T as Transparent>::Inner` must also implement
    ///`CanRepresent<U>`. This is explained in more detail in the documentation for [`CanRepresent`].
    pub unsafe trait Transparent: Sized {
        ///The inner type of the `#[repr(transparent)]` of the implementor. It must not ever cause
        ///undefined behavior to transmute between this type and the implementor in either
        ///direction.
        type Inner;
    }
    unsafe impl<T, MM: Integer, S: Integer> Transparent for Quantity<T, MM, S> {
        type Inner = T;
    }
    unsafe impl Transparent for DimensionlessInteger {
        type Inner = i64;
    }
    unsafe impl Transparent for Time {
        type Inner = i64;
    }
    macro_rules! impl_all_transparent {
        ($num_type: ty, $($other_impls: ty),+) => {
            unsafe impl Transparent for $num_type {
                type Inner = Self;
            }
            impl_all_transparent!($($other_impls),+);
        };
        ($num_type: ty) => {
            unsafe impl Transparent for $num_type {
                type Inner = Self;
            }
        };
    }
    impl_all_transparent!(
        u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize, f32, f64
    );
    #[inline]
    const unsafe fn force_transmute<Src: Copy, Dst: Copy>(src: Src) -> Dst {
        #[repr(C)]
        union Transmute<A: Copy, B: Copy> {
            src: A,
            dst: B,
        }
        let transmute = Transmute { src };
        unsafe { transmute.dst }
    }
    ///Allows transmuting between certain types of the dimensional analysis system in safe code.
    ///This function is **unit-unsafe**.
    ///
    ///For a version of this function that *is* unit-safe, see [`transmute_unit_safe`]. That
    ///function is preferred over this one in cases where either can be used.
    ///
    ///Memory safety is enforced by the [`Transparent`] trait bound.
    #[inline(always)]
    pub const fn transmute_memory_safe<A, B>(was: A) -> B
    where
        A: Transparent + Copy,
        B: Transparent<Inner = A::Inner> + Copy,
    {
        unsafe { force_transmute(was) }
    }
    ///Allows transmuting between certain types of the dimensional analysis system in safe code.
    ///This function is identical to [`transmute_memory_safe`] except that it is also **unit-safe**.
    ///
    ///It is recommended to use this function rather than `transmute_memory_safe` where it is
    ///possible.
    ///
    ///Memory safety is enforced by the [`Transparent`] trait bound. Unit-safety is enforced through
    ///the [`OnlyRepresents`] and [`CanRepresent`] trait bounds.
    #[inline(always)]
    pub const fn transmute_unit_safe<A, B>(was: A) -> B
    where
        A: Transparent + Copy + OnlyRepresents,
        B: Transparent<Inner = A::Inner> + Copy + CanRepresent<A::Unit>,
    {
        transmute_memory_safe(was)
    }
}
///A time stored internally in `i64` nanoseconds.
///
///`Time` is often converted to [`Second<f32>`] to interact with quantities of other dimensions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[repr(transparent)]
pub struct Time(i64);
impl Time {
    ///Zero time. You would get this from `Time::from_nanoseconds(0)`.
    pub const ZERO: Self = Time(0);
    ///Construct a `Time` from `i64` nanoseconds, which is how the time is stored internally.
    ///
    ///This function is **unit-unsafe**.
    #[inline(always)]
    pub const fn from_nanoseconds(value: i64) -> Self {
        Self(value)
    }
    ///Construct a `Time` from `f32` seconds.
    ///
    ///This function is **unit-unsafe**.
    #[inline]
    pub const fn from_seconds_f32(value: f32) -> Self {
        Self((value * 1_000_000_000.0) as i64)
    }
    ///Construct a `Time` from [`Quantity`] seconds stored using `f32`.
    #[inline]
    pub fn from_seconds(value: Second<f32>) -> Self {
        Self::from_seconds_f32(value.into_inner())
    }
    ///Get the internal `i64` nanoseconds from the `Time`.
    #[inline(always)]
    pub const fn as_nanoseconds(self) -> i64 {
        self.0
    }
    ///Get the value of the `Time` as `f32` seconds.
    #[inline]
    pub const fn as_seconds_f32(self) -> f32 {
        (self.0 as f32) / 1_000_000_000.0
    }
    ///Get the value of the `Time` as [`Quantity`] seconds stored using `f32`.
    ///Effectively a wrapper for [`as_seconds`](Self::as_seconds).
    #[inline]
    pub const fn as_seconds(self) -> Second<f32> {
        Second::new(self.as_seconds_f32())
    }
}
impl From<Second<f32>> for Time {
    fn from(was: Second<f32>) -> Self {
        Self::from_seconds(was)
    }
}
impl From<Time> for Second<f32> {
    fn from(was: Time) -> Self {
        was.as_seconds()
    }
}
impl Add for Time {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0)
    }
}
impl AddAssign for Time {
    fn add_assign(&mut self, rhs: Self) {
        self.0 += rhs.0;
    }
}
impl Sub for Time {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self(self.0 - rhs.0)
    }
}
impl SubAssign for Time {
    fn sub_assign(&mut self, rhs: Self) {
        self.0 -= rhs.0;
    }
}
impl Neg for Time {
    type Output = Self;
    fn neg(self) -> Self {
        Self(-self.0)
    }
}
impl Mul<DimensionlessInteger> for Time {
    type Output = Self;
    fn mul(self, rhs: DimensionlessInteger) -> Self {
        Self(self.0 * rhs.0)
    }
}
impl MulAssign<DimensionlessInteger> for Time {
    fn mul_assign(&mut self, rhs: DimensionlessInteger) {
        self.0 *= rhs.0;
    }
}
impl Div<DimensionlessInteger> for Time {
    type Output = Self;
    fn div(self, rhs: DimensionlessInteger) -> Self {
        Self(self.0 / rhs.0)
    }
}
impl DivAssign<DimensionlessInteger> for Time {
    fn div_assign(&mut self, rhs: DimensionlessInteger) {
        self.0 /= rhs.0;
    }
}
///Converts the time to `f32` seconds before the operation. This is to make `f32` compatible with
///[`streams::math::IntegralStream`].
///
///This implementation is technically unit-safe since `f32` can have any unit, but it should be used
///with caution.
impl Mul<f32> for Time {
    type Output = f32;
    fn mul(self, rhs: f32) -> f32 {
        self.as_seconds_f32() * rhs
    }
}
///Converts the time to `f32` seconds before the operation.
///
///This implementation is technically unit-safe since `f32` can have any unit, but it should be used
///with caution.
impl Mul<Time> for f32 {
    type Output = Self;
    fn mul(self, rhs: Time) -> Self {
        self * rhs.as_seconds_f32()
    }
}
///Converts the time to `f32` seconds before the operation.
///
///This implementation is technically unit-safe since `f32` can have any unit, but it should be used
///with caution.
impl Div<f32> for Time {
    type Output = f32;
    fn div(self, rhs: f32) -> f32 {
        self.as_seconds_f32() / rhs
    }
}
///Converts the time to `f32` seconds before the operation. This is to make `f32` compatible with
///[`streams::math::DerivativeStream`].
///
///This implementation is technically unit-safe since `f32` can have any unit, but it should be used
///with caution.
impl Div<Time> for f32 {
    type Output = Self;
    fn div(self, rhs: Time) -> Self {
        self / rhs.as_seconds_f32()
    }
}
#[cfg(feature = "num-traits")]
impl num_traits::bounds::Bounded for Time {
    #[inline(always)]
    fn min_value() -> Self {
        Self(i64::MIN)
    }
    #[inline(always)]
    fn max_value() -> Self {
        Self(i64::MAX)
    }
}
#[cfg(feature = "num-traits")]
impl num_traits::identities::Zero for Time {
    #[inline(always)]
    fn zero() -> Self {
        Self::ZERO
    }
    #[inline(always)]
    fn is_zero(&self) -> bool {
        self.0 == 0
    }
}
#[cfg(feature = "num-traits")]
impl num_traits::identities::ConstZero for Time {
    const ZERO: Self = Self::ZERO;
}
#[cfg(feature = "num-traits")]
impl num_traits::ops::inv::Inv for Time {
    type Output = InverseSecond<f32>;
    #[inline]
    fn inv(self) -> InverseSecond<f32> {
        self.as_seconds().inv()
    }
}
#[cfg(feature = "num-traits")]
impl num_traits::ops::checked::CheckedNeg for Time {
    #[inline]
    fn checked_neg(&self) -> Option<Self> {
        self.0.checked_neg().map(|nanoseconds| Self(nanoseconds))
    }
}
macro_rules! impl_checked_op {
    ($trait_name: path, $type_to_impl_for: ty, $method_name: ident) => {
        #[cfg(feature = "num-traits")]
        impl $trait_name for $type_to_impl_for {
            #[inline]
            fn $method_name(&self, rhs: &Self) -> Option<Self> {
                self.0.$method_name(rhs.0).map(|inner| Self(inner))
            }
        }
    };
}
impl_checked_op!(num_traits::ops::checked::CheckedAdd, Time, checked_add);
impl_checked_op!(num_traits::ops::checked::CheckedSub, Time, checked_sub);
#[cfg(feature = "num-traits")]
impl num_traits::cast::AsPrimitive<i64> for Time {
    #[inline(always)]
    fn as_(self) -> i64 {
        self.0
    }
}
///A dimensionless value stored as an integer. Used almost exclusively for when a time, stored
///as an integer, must be multiplied by a constant factor as in numerical integrals and motion
///profiles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[repr(transparent)]
pub struct DimensionlessInteger(pub i64);
impl DimensionlessInteger {
    ///Constructor for [`DimensionlessInteger`].
    ///
    ///This function is **unit-unsafe**.
    #[inline(always)]
    pub const fn new(value: i64) -> Self {
        Self(value)
    }
    ///`x.const_eq(y)` is exactly equivalent to `x == y` except that it works in const contexts.
    #[inline(always)]
    pub const fn const_eq(&self, rhs: &Self) -> bool {
        self.0 == rhs.0
    }
    ///Checks if the integer is zero.
    #[inline(always)]
    pub const fn is_zero(&self) -> bool {
        self.0 == 0
    }
    ///Converts from `DimensionlessInteger` to `Quantity<i64, Zero, Zero>`.
    ///
    ///The following two lines are guaranteed to have the same effect given `DimensionlessInteger`
    ///variable `x`:
    ///```
    ///# use rrtk::*;
    ///# let x = DimensionlessInteger(4);
    ///let y = x.as_quantity();
    ///# assert_eq!(y, dimensions::transmute_safe::transmute_unit_safe(x));
    ///```
    ///```
    ///# use rrtk::*;
    ///# use rrtk::compile_time_integer::Zero;
    ///# let x = DimensionlessInteger(4);
    ///let y: Quantity<i64, Zero, Zero> = dimensions::transmute_safe::transmute_unit_safe(x);
    ///# assert_eq!(y, x.as_quantity());
    ///```
    #[inline(always)]
    pub const fn as_quantity(self) -> Quantity<i64, Zero, Zero> {
        Quantity::new(self.0)
    }
}
///This implementation is **unit-unsafe**.
impl From<i64> for DimensionlessInteger {
    fn from(was: i64) -> Self {
        Self(was)
    }
}
impl From<DimensionlessInteger> for i64 {
    fn from(was: DimensionlessInteger) -> Self {
        was.0
    }
}
impl Add for DimensionlessInteger {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0)
    }
}
impl AddAssign for DimensionlessInteger {
    fn add_assign(&mut self, rhs: Self) {
        self.0 += rhs.0;
    }
}
impl Sub for DimensionlessInteger {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self(self.0 - rhs.0)
    }
}
impl SubAssign for DimensionlessInteger {
    fn sub_assign(&mut self, rhs: Self) {
        self.0 -= rhs.0;
    }
}
impl Mul for DimensionlessInteger {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        Self(self.0 * rhs.0)
    }
}
impl MulAssign for DimensionlessInteger {
    fn mul_assign(&mut self, rhs: Self) {
        self.0 *= rhs.0;
    }
}
impl Div for DimensionlessInteger {
    type Output = DimensionlessFraction;
    fn div(self, rhs: Self) -> DimensionlessFraction {
        DimensionlessFraction::new(self, rhs)
    }
}
impl Neg for DimensionlessInteger {
    type Output = Self;
    fn neg(self) -> Self {
        Self(-self.0)
    }
}
impl Mul<Time> for DimensionlessInteger {
    type Output = Time;
    fn mul(self, rhs: Time) -> Time {
        Time(self.0 * rhs.0)
    }
}
#[cfg(feature = "num-rational")]
impl From<DimensionlessInteger> for num_rational::Rational64 {
    #[inline(always)]
    fn from(was: DimensionlessInteger) -> Self {
        Self::from_integer(was.0)
    }
}
#[cfg(feature = "num-traits")]
impl num_traits::bounds::Bounded for DimensionlessInteger {
    #[inline(always)]
    fn min_value() -> Self {
        Self(i64::MIN)
    }
    #[inline(always)]
    fn max_value() -> Self {
        Self(i64::MAX)
    }
}
#[cfg(feature = "num-traits")]
impl num_traits::identities::Zero for DimensionlessInteger {
    #[inline(always)]
    fn zero() -> Self {
        Self(0)
    }
    #[inline(always)]
    fn is_zero(&self) -> bool {
        self.is_zero()
    }
}
#[cfg(feature = "num-traits")]
impl num_traits::identities::ConstZero for DimensionlessInteger {
    const ZERO: Self = Self(0);
}
#[cfg(feature = "num-traits")]
impl num_traits::identities::One for DimensionlessInteger {
    #[inline(always)]
    fn one() -> Self {
        Self(1)
    }
}
#[cfg(feature = "num-traits")]
impl num_traits::identities::ConstOne for DimensionlessInteger {
    const ONE: Self = Self(1);
}
///This operation panics if the `DimensionlessInteger` is equal to 0.
#[cfg(feature = "num-traits")]
impl num_traits::ops::inv::Inv for DimensionlessInteger {
    type Output = DimensionlessFraction;
    #[inline]
    fn inv(self) -> DimensionlessFraction {
        DimensionlessFraction::from(self).reciprocal()
    }
}
#[cfg(feature = "num-traits")]
impl num_traits::ops::checked::CheckedNeg for DimensionlessInteger {
    #[inline]
    fn checked_neg(&self) -> Option<Self> {
        self.0.checked_neg().map(|inner| Self(inner))
    }
}
impl_checked_op!(
    num_traits::ops::checked::CheckedAdd,
    DimensionlessInteger,
    checked_add
);
impl_checked_op!(
    num_traits::ops::checked::CheckedSub,
    DimensionlessInteger,
    checked_sub
);
impl_checked_op!(
    num_traits::ops::checked::CheckedMul,
    DimensionlessInteger,
    checked_mul
);
#[cfg(feature = "num-traits")]
impl num_traits::cast::AsPrimitive<i64> for DimensionlessInteger {
    #[inline(always)]
    fn as_(self) -> i64 {
        self.0
    }
}
///An exact rational number type for dimensionless values.
///
///There is a memory safety guarantee that the denominator is nonzero. This means that undefined
///behavior immediately occurs if an instance of this type exists with a zero denominator,
///regardless of whether the instance is used in any way.
///
///Note that `DimensionlessFraction` only requires that the fraction value itself be dimensionless;
///the numerator and denominator themselves are not necessarily dimensionless. It is allowed for the
///numerator and denominator to have dimension as long as they have the same units so that the units
///cancel out in the fraction's division. For example, a fraction of millimeters divided by
///millimeters is dimensionless although its numerator and demoninator are not, and
///`DimensionlessFraction` allows this. Furthermore, `DimensionlessFraction` does not store the
///original unit information of its numerator and denominator.
#[derive(Clone, Copy, Debug)]
pub struct DimensionlessFraction(i64, NonZero<i64>);
impl DimensionlessFraction {
    ///Tries to check whether the denominator is zero and panic if it is.
    ///
    ///As long as the denominator is nonzero, this method is guaranteed to have no effect.
    ///Importantly, however, if the denominator *is* zero, undefined behavior has already begun, and
    ///this method cannot do anything about it. It will still try to panic, but nothing is
    ///guaranteed.
    #[inline]
    pub const fn assert_valid(&self) {
        assert!(
            self.1.get() != 0,
            "DimensionlessFraction with zero denominator detected - this indicates undefined behavior"
        );
    }
    ///With debug assertions enabled, identical to [`assert_valid`](Self::assert_valid). With debug
    ///assertions disabled (typically in release mode), NOP.
    #[inline]
    pub const fn debug_assert_valid(&self) {
        debug_assert!(
            self.1.get() != 0,
            "DimensionlessFraction with zero denominator detected - this indicates undefined behavior"
        );
    }
    ///Constructor that panics if the provided denominator is zero.
    ///
    ///Unlike most constructors of dimensioned types, this function **is unit-safe**.
    #[inline]
    pub const fn new<N, D>(num: N, denom: D) -> Self
    where
        N: transmute_safe::Transparent<Inner = i64> + transmute_safe::OnlyRepresents + Copy,
        D: transmute_safe::Transparent<Inner = i64>
            + transmute_safe::OnlyRepresents<Unit = N::Unit>
            + Copy,
    {
        let denom = NonZero::new(transmute_safe::transmute_unit_safe(denom))
            .expect("tried to construct DimensionlessFraction with zero denominator");
        Self(transmute_safe::transmute_unit_safe(num), denom)
    }
    ///Constructor that does **not** verify that the denominator is nonzero.
    ///
    ///Calling this function with a denominator of zero is undefined behavior.
    ///
    ///Unlike most constructors of dimensioned types, this function **is unit-safe** as long as
    ///*memory* safety preconditions are upheld.
    #[inline]
    pub const unsafe fn new_unchecked<N, D>(num: N, denom: D) -> Self
    where
        N: transmute_safe::Transparent<Inner = i64> + transmute_safe::OnlyRepresents + Copy,
        D: transmute_safe::Transparent<Inner = i64>
            + transmute_safe::OnlyRepresents<Unit = N::Unit>
            + Copy,
    {
        Self(transmute_safe::transmute_unit_safe(num), unsafe {
            NonZero::new_unchecked(transmute_safe::transmute_unit_safe(denom))
        })
    }
    ///Constructor from raw `i64` values for numerator and denominator that panics if the provided
    ///denominator is zero.
    ///
    ///This function is **unit-unsafe**.
    #[inline]
    pub const fn from_raw(num: i64, denom: i64) -> Self {
        Self(
            num,
            NonZero::new(denom)
                .expect("tried to construct DimensionlessFraction with zero denominator"),
        )
    }
    ///Constructor from raw `i64` values for numerator and denominator that does **not** verify that
    ///the denominator is nonzero.
    ///
    ///Calling this function with a denominator of zero is undefined behavior.
    ///
    ///This function is **unit-unsafe**.
    #[inline(always)]
    pub const unsafe fn from_raw_unchecked(num: i64, denom: i64) -> Self {
        Self(num, unsafe { NonZero::new_unchecked(denom) })
    }
    ///Constructor from raw `i64` values for numerator and denominator that returns `None` if the
    ///provided denominator is zero.
    ///
    ///This function is **unit-unsafe**.
    #[inline]
    pub const fn try_from_raw(num: i64, denom: i64) -> Option<Self> {
        if denom == 0 {
            None
        } else {
            Some(unsafe { Self::from_raw_unchecked(num, denom) })
        }
    }
    ///Constructor from an `i64` numerator and a `NonZero<i64>` denominator.
    ///
    ///The numerator and denominator are internally stored by `DimensionlessFraction` as these
    ///types, so this is the most efficient constructor. As for safety, it is the caller's
    ///responsibility to make sure that the `NonZero` denominator is valid.
    ///
    ///This function is **unit-unsafe**.
    #[inline(always)]
    pub const fn from_true_raw(num: i64, denom: NonZero<i64>) -> Self {
        Self(num, denom)
    }
    ///Reciprocal function (1/x) that panics if the new denominator is zero.
    #[inline]
    pub const fn reciprocal(&self) -> Self {
        Self::from_raw(self.1.get(), self.0)
    }
    ///Reciprocal function (1/x) that does **not** verify that the new denominator is nonzero.
    ///
    ///Calling this function on a fraction equal to 0 is undefined behavior.
    #[inline(always)]
    pub const unsafe fn reciprocal_unchecked(&self) -> Self {
        unsafe { Self::from_raw_unchecked(self.1.get(), self.0) }
    }
    ///Reciprocal function (1/x) that returns `None` if the new denominator would be zero and `Some`
    ///with the reciprocal value otherwise.
    #[inline(always)]
    pub const fn try_reciprocal(&self) -> Option<Self> {
        if self.0 == 0 {
            None
        } else {
            Some(unsafe { self.reciprocal_unchecked() })
        }
    }
    ///Converts the fraction into a tuple `(numerator, denominator)`.
    ///
    ///The following code is guaranteed to leave mutable [`DimensionlessInteger`] variables `x` and
    ///`y` with the same values that they had before the code was run as long as `y` is nonzero:
    ///```
    ///# use rrtk::{DimensionlessFraction, DimensionlessInteger};
    ///# let mut x = DimensionlessInteger(2);
    ///# let mut y = DimensionlessInteger(3);
    ///let frac = DimensionlessFraction::new(x, y);
    ///(x, y) = frac.into_components();
    ///# assert_eq!(x.0, 2);
    ///# assert_eq!(y.0, 3);
    ///```
    ///
    ///This method is **unit-unsafe**. It is very easy to use it to cause unit-incorrectness, which
    ///is why it's deprecated. This method must only be called on `DimensionlessFraction`s whose
    ///numerator and denominator are also themselves dimensionless. Since `DimensionlessFraction`
    ///does not store the original unit information of its numerator and denominator (and it can't
    ///since that would require adding a type parameter), this method cannot be modified to allow it
    ///to be correct for all `DimensionlessFraction`s.
    ///
    ///Here is an example of how this method can cause subtle unit-incorrectness:
    ///```
    ///# use rrtk::dimensions::*;
    ///let a = Millimeter::new(2_i64);
    ///let b = Millimeter::new(3_i64);
    ///let frac = DimensionlessFraction::new(a, b);
    ///let (x, y) = frac.into_components();
    ///```
    ///Someone unfamiliar with RRTK might reasonably assume that `x == a` and `y == b`, and purely
    ///numerically, that is correct, but `x` and `y` are incorrectly marked as dimensionless whereas
    ///`a` and `b` are in millimeters. [`into_true_components`](Self::into_true_components) is
    ///recommended instead because it does not return types with marked units and so is unit-correct
    ///for all `DimensionlessFraction`s.
    #[deprecated(
        since = "0.7.1",
        note = "This method makes it too easy to cause unit-incorrectness using `DimensionlessFraction`s with dimensioned numerator and denominator. Use `into_true_components` instead. See the documentation for more information."
    )]
    #[inline]
    pub const fn into_components(self) -> (DimensionlessInteger, DimensionlessInteger) {
        (
            DimensionlessInteger(self.0),
            DimensionlessInteger(self.1.get()),
        )
    }
    ///Converts the fraction into a tuple `(numerator, denominator)`.
    ///
    ///Unlike [`into_components`](Self::into_components), this method returns `(i64, NonZero<i64>)`,
    ///which matches the internal representations of the numerator and denominator.
    ///
    ///The following code is guaranteed to leave mutable `i64` variable `x` and mutable
    ///[`NonZero<i64>`] variable `y` with the same values that they had before the code was run:
    ///```
    ///# use rrtk::DimensionlessFraction;
    ///# let mut x = 2_i64;
    ///# let mut y = core::num::NonZero::new(3_i64).expect("literal value 3 is not 0");
    ///let frac = DimensionlessFraction::from_true_raw(x, y);
    ///(x, y) = frac.into_true_components();
    ///# assert_eq!(x, 2);
    ///# assert_eq!(y.get(), 3);
    ///```
    #[inline(always)]
    pub const fn into_true_components(self) -> (i64, NonZero<i64>) {
        (self.0, self.1)
    }
    ///Converts the fraction to its closest `f32` approximation.
    ///There is also a [`From`] implementation that does this.
    #[inline]
    pub const fn as_f32(&self) -> f32 {
        self.0 as f32 / self.1.get() as f32
    }
    ///Converts the fraction to its closest `f64` approximation.
    ///There is also a [`From`] implementation that does this.
    #[inline]
    pub const fn as_f64(&self) -> f64 {
        self.0 as f64 / self.1.get() as f64
    }
    ///Wraps the output of [`as_f32`](Self::as_f32) in a `Dimensionless` wrapper.
    ///There is also a [`From`] implementation that does this.
    #[inline]
    pub const fn as_quantity_f32(&self) -> Dimensionless<f32> {
        Dimensionless::new(self.as_f32())
    }
    ///Wraps the output of [`as_f64`](Self::as_f64) in a `Dimensionless` wrapper.
    ///There is also a [`From`] implementation that does this.
    #[inline]
    pub const fn as_quantity_f64(&self) -> Dimensionless<f64> {
        Dimensionless::new(self.as_f64())
    }
    ///Returns true if the numerators and denominators are directly equal. For example, for
    ///fractions a/b and c/d, the `PartialEq` implementation tests for whether a/b=c/d, but this
    ///method tests whether a=c and b=d.
    #[inline]
    pub const fn raw_eq(&self, rhs: &Self) -> bool {
        self.0 == rhs.0 && self.1.get() == rhs.1.get()
    }
    ///`fraction.neg_extreme()` is exactly like `-fraction` except that it has some extra logic to
    ///avoid overflows.
    ///
    ///`DimensionlessFraction` internally stores its numerator and denominator as `i64`, and there
    ///is one value of `i64`, [`i64::MIN`], that it is not possible to negate without an overflow.
    ///Because of the way `DimensionlessFraction` is designed, it is possible to negate every
    ///`DimensionlessFraction`, including ones with `i64::MIN` numerator or denominator, but it does
    ///require a small amount of overhead for detecting and resolving these edge cases. This is not
    ///done in the `Neg` and `CheckedNeg` (num-traits-only) implementations because it is such a
    ///rare case.
    pub fn neg_extreme(&self) -> Self {
        const NONZERO_I64_MIN: NonZero<i64> =
            NonZero::new(i64::MIN).expect("i64::MIN is negative, not zero");
        const NONZERO_ONE: NonZero<i64> = NonZero::new(1).expect("1 is not 0");
        match self {
            // i64::MIN / i64::MIN = 1, just like with any other number, so we can just hardcode -1
            // for that case.
            Self(i64::MIN, NONZERO_I64_MIN) => Self(-1, NONZERO_ONE),
            Self(i64::MIN, denom) => Self(i64::MIN, -denom),
            Self(num, denom) => Self(-num, *denom),
        }
    }
}
///The default `DimensionlessFraction` is 0, specifically 0/1, to match the other Rust numeric
///types.
impl Default for DimensionlessFraction {
    #[inline(always)]
    fn default() -> Self {
        const { Self::from_raw(0, 1) }
    }
}
impl From<DimensionlessInteger> for DimensionlessFraction {
    fn from(was: DimensionlessInteger) -> Self {
        Self(
            was.0,
            const { NonZero::new(1).expect("literal 1 is not 0") },
        )
    }
}
impl Ord for DimensionlessFraction {
    fn cmp(&self, rhs: &Self) -> core::cmp::Ordering {
        let a = self.0 * rhs.1.get();
        let b = self.1.get() * rhs.0;
        let cmp = a.cmp(&b);
        //This is true if the signs of the denominators match.
        //This assumes that neither denominator is zero.
        if (self.1.get() < 0) == (rhs.1.get() < 0) {
            cmp
        } else {
            cmp.reverse()
        }
    }
}
impl PartialEq for DimensionlessFraction {
    fn eq(&self, rhs: &Self) -> bool {
        self.cmp(rhs) == core::cmp::Ordering::Equal
    }
}
impl Eq for DimensionlessFraction {}
impl PartialOrd for DimensionlessFraction {
    fn partial_cmp(&self, rhs: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(rhs))
    }
}
impl Neg for DimensionlessFraction {
    type Output = Self;
    fn neg(self) -> Self {
        Self(-self.0, self.1)
    }
}
//This change is not considered breaking because The Book says "Relying on integer overflow’s
//wrapping behavior is considered an error."
//https://doc.rust-lang.org/book/ch03-02-data-types.html#integer-overflow
///This implementation panics if the denominator multiplication overflows, even in release mode.
impl Mul for DimensionlessFraction {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        Self(
            self.0 * rhs.0,
            self.1
                .checked_mul(rhs.1)
                .expect("denominator overflow when multiplying DimensionlessFractions"),
        )
    }
}
impl MulAssign for DimensionlessFraction {
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}
impl Div for DimensionlessFraction {
    type Output = Self;
    #[expect(clippy::suspicious_arithmetic_impl)]
    fn div(self, rhs: Self) -> Self {
        self * rhs.reciprocal()
    }
}
impl DivAssign for DimensionlessFraction {
    fn div_assign(&mut self, rhs: Self) {
        *self = *self / rhs;
    }
}
impl Add for DimensionlessFraction {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self::from_raw(
            self.0 * rhs.1.get() + rhs.0 * self.1.get(),
            self.1.get() * rhs.1.get(),
        )
    }
}
impl AddAssign for DimensionlessFraction {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}
impl Sub for DimensionlessFraction {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        self + -rhs
    }
}
impl SubAssign for DimensionlessFraction {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}
impl Mul<DimensionlessInteger> for DimensionlessFraction {
    type Output = Self;
    fn mul(self, rhs: DimensionlessInteger) -> Self {
        Self(self.0 * rhs.0, self.1)
    }
}
impl MulAssign<DimensionlessInteger> for DimensionlessFraction {
    fn mul_assign(&mut self, rhs: DimensionlessInteger) {
        *self = *self * rhs;
    }
}
impl Div<DimensionlessInteger> for DimensionlessFraction {
    type Output = Self;
    #[expect(clippy::suspicious_arithmetic_impl)]
    fn div(self, rhs: DimensionlessInteger) -> Self {
        Self::from_raw(self.0, self.1.get() * rhs.0)
    }
}
impl DivAssign<DimensionlessInteger> for DimensionlessFraction {
    fn div_assign(&mut self, rhs: DimensionlessInteger) {
        *self = *self / rhs;
    }
}
impl Add<DimensionlessInteger> for DimensionlessFraction {
    type Output = Self;
    fn add(self, rhs: DimensionlessInteger) -> Self {
        self + Self::from(rhs)
    }
}
impl AddAssign<DimensionlessInteger> for DimensionlessFraction {
    fn add_assign(&mut self, rhs: DimensionlessInteger) {
        *self = *self + rhs;
    }
}
impl Sub<DimensionlessInteger> for DimensionlessFraction {
    type Output = Self;
    fn sub(self, rhs: DimensionlessInteger) -> Self {
        self + Self::from(-rhs)
    }
}
impl SubAssign<DimensionlessInteger> for DimensionlessFraction {
    fn sub_assign(&mut self, rhs: DimensionlessInteger) {
        *self = *self - rhs;
    }
}
impl Mul<Time> for DimensionlessFraction {
    type Output = Time;
    fn mul(self, rhs: Time) -> Time {
        Time::from_nanoseconds(rhs.as_nanoseconds() * self.0 / self.1.get())
    }
}
impl Mul<DimensionlessFraction> for DimensionlessInteger {
    type Output = DimensionlessFraction;
    fn mul(self, rhs: DimensionlessFraction) -> DimensionlessFraction {
        rhs * self
    }
}
impl Div<DimensionlessFraction> for DimensionlessInteger {
    type Output = DimensionlessFraction;
    #[allow(clippy::suspicious_arithmetic_impl)]
    fn div(self, rhs: DimensionlessFraction) -> DimensionlessFraction {
        self * rhs.reciprocal()
    }
}
impl Mul<DimensionlessFraction> for Time {
    type Output = Self;
    fn mul(self, rhs: DimensionlessFraction) -> Self {
        rhs * self
    }
}
impl MulAssign<DimensionlessFraction> for Time {
    fn mul_assign(&mut self, rhs: DimensionlessFraction) {
        *self = *self * rhs;
    }
}
impl Div<DimensionlessFraction> for Time {
    type Output = Self;
    #[allow(clippy::suspicious_arithmetic_impl)]
    fn div(self, rhs: DimensionlessFraction) -> Self {
        self * rhs.reciprocal()
    }
}
impl DivAssign<DimensionlessFraction> for Time {
    fn div_assign(&mut self, rhs: DimensionlessFraction) {
        *self = *self / rhs;
    }
}
impl Add<DimensionlessFraction> for DimensionlessInteger {
    type Output = DimensionlessFraction;
    fn add(self, rhs: DimensionlessFraction) -> DimensionlessFraction {
        rhs + self
    }
}
impl Sub<DimensionlessFraction> for DimensionlessInteger {
    type Output = DimensionlessFraction;
    fn sub(self, rhs: DimensionlessFraction) -> DimensionlessFraction {
        DimensionlessFraction::from(self) - rhs
    }
}
///This conversion is not lossless.
impl From<DimensionlessFraction> for f32 {
    fn from(was: DimensionlessFraction) -> Self {
        was.as_f32()
    }
}
///This conversion is not lossless.
impl From<DimensionlessFraction> for f64 {
    fn from(was: DimensionlessFraction) -> Self {
        was.as_f64()
    }
}
///This conversion is not lossless.
impl From<DimensionlessFraction> for Dimensionless<f32> {
    fn from(was: DimensionlessFraction) -> Self {
        was.as_quantity_f32()
    }
}
///This conversion is not lossless.
impl From<DimensionlessFraction> for Dimensionless<f64> {
    fn from(was: DimensionlessFraction) -> Self {
        was.as_quantity_f64()
    }
}
///This implementation uses [`num_rational::Ratio::new_raw`] internally; it does not reduce the
///fraction. Call [`num_rational::Ratio::reduced`] to reduce the new `Ratio` if desired.
#[cfg(feature = "num-rational")]
impl From<DimensionlessFraction> for num_rational::Rational64 {
    #[inline]
    fn from(was: DimensionlessFraction) -> Self {
        let components = was.into_true_components();
        Self::new_raw(components.0, components.1.get())
    }
}
///This operation is **unit-unsafe**. It requires the `Ratio` to be dimensionless for
///unit-correctness. The `Err` variant is returned if the `Ratio` has a denominator of 0.
#[cfg(feature = "num-rational")]
impl TryFrom<num_rational::Rational64> for DimensionlessFraction {
    type Error = error::ZeroDivision;
    #[inline]
    fn try_from(was: num_rational::Rational64) -> Result<Self, error::ZeroDivision> {
        let denom = *was.denom();
        if denom == 0 {
            Err(error::ZeroDivision)
        } else {
            let numer = *was.numer();
            //SAFETY: We just verified that the denominator is nonzero, which is the only
            //precondition for from_raw_unchecked.
            Ok(unsafe { Self::from_raw_unchecked(numer, denom) })
        }
    }
}
#[cfg(feature = "num-traits")]
impl num_traits::bounds::Bounded for DimensionlessFraction {
    #[inline(always)]
    fn min_value() -> Self {
        const { Self(i64::MIN, NonZero::new(1).expect("hardcoded 1 is not 0")) }
    }
    ///Because `i64::MIN` has a greater magnitude than `i64::MAX` (specifically,
    ///|`i64::MIN`|=`i64::MAX`+1), this value is defined as `i64::MIN`/-1 rather than `i64::MAX`/1.
    ///Note that this makes the value quite unwieldy.
    #[inline(always)]
    fn max_value() -> Self {
        const { Self(i64::MIN, NonZero::new(-1).expect("hardcoded -1 is not 0")) }
    }
}
#[cfg(feature = "num-traits")]
impl num_traits::identities::Zero for DimensionlessFraction {
    #[inline(always)]
    fn zero() -> Self {
        const { Self::from_raw(0, 1) }
    }
    #[inline(always)]
    fn is_zero(&self) -> bool {
        *self == const { Self::from_raw(0, 1) }
    }
}
#[cfg(feature = "num-traits")]
impl num_traits::identities::ConstZero for DimensionlessFraction {
    const ZERO: Self = Self::from_raw(0, 1);
}
#[cfg(feature = "num-traits")]
impl num_traits::identities::One for DimensionlessFraction {
    #[inline(always)]
    fn one() -> Self {
        const { Self::from_raw(1, 1) }
    }
}
#[cfg(feature = "num-traits")]
impl num_traits::identities::ConstOne for DimensionlessFraction {
    const ONE: Self = Self::from_raw(1, 1);
}
///This operation panics if the `DimensionlessFraction` is equal to 0.
#[cfg(feature = "num-traits")]
impl num_traits::ops::inv::Inv for DimensionlessFraction {
    type Output = Self;
    #[inline(always)]
    fn inv(self) -> Self {
        self.reciprocal()
    }
}
///Also see [`Self::neg_extreme`].
#[cfg(feature = "num-traits")]
impl num_traits::ops::checked::CheckedNeg for DimensionlessFraction {
    #[inline]
    fn checked_neg(&self) -> Option<Self> {
        self.0.checked_neg().map(|value| Self(value, self.1))
    }
}
#[cfg(feature = "num-traits")]
impl num_traits::ops::checked::CheckedMul for DimensionlessFraction {
    #[inline]
    fn checked_mul(&self, rhs: &Self) -> Option<Self> {
        Some(Self(self.0.checked_mul(rhs.0)?, self.1.checked_mul(rhs.1)?))
    }
}
#[cfg(feature = "num-traits")]
impl num_traits::ops::checked::CheckedDiv for DimensionlessFraction {
    #[inline]
    fn checked_div(&self, rhs: &Self) -> Option<Self> {
        use num_traits::CheckedMul;
        self.checked_mul(&rhs.try_reciprocal()?)
    }
}
#[cfg(feature = "num-traits")]
impl num_traits::ops::checked::CheckedAdd for DimensionlessFraction {
    #[inline]
    fn checked_add(&self, rhs: &Self) -> Option<Self> {
        let new_denom = self.1.checked_mul(rhs.1)?;
        let self_num_with_new_denom = self.0.checked_mul(rhs.1.get())?;
        let rhs_num_with_new_denom = rhs.0.checked_mul(self.1.get())?;
        let new_num = self_num_with_new_denom.checked_add(rhs_num_with_new_denom)?;
        Some(Self::from_true_raw(new_num, new_denom))
    }
}
#[cfg(feature = "num-traits")]
impl num_traits::ops::checked::CheckedSub for DimensionlessFraction {
    #[inline]
    fn checked_sub(&self, rhs: &Self) -> Option<Self> {
        use num_traits::CheckedAdd;
        self.checked_add(&rhs.neg_extreme())
    }
}
///Gets the resulting type from multiplying values of two types. (Alias for
///`<$a as Mul<$b>>::Output`.)
///
///This is an important thing to be able to do when writing code that is
///generic over units as, since quantities of different units are different types, the
///fully qualified syntax gets unwieldy quickly when performing multiplication and division.
///
///You should be able to use `rrtk::mul!` and `rrtk::dimensions::mul!` interchangably.
///They are only listed separately due to Rust's special scoping rules for macros that are
///different from those for other items.
#[macro_export]
macro_rules! mul {
    ($a: ty, $b: ty) => {
        <$a as Mul<$b>>::Output
    };
}
pub use mul;
///Gets the resulting type from dividing values of two types. (Alias for
///`<$a as Div<$b>>::Output`.)
///
///This is an important thing to be able to do when writing code that is
///generic over units as, since quantities of different units are different types, the
///fully qualified syntax gets unwieldy quickly when performing multiplication and division.
///
///You should be able to use `rrtk::div!` and `rrtk::dimensions::div!` interchangably.
///They are only listed separately due to Rust's special scoping rules for macros that are
///different from those for other items.
#[macro_export]
macro_rules! div {
    ($a: ty, $b: ty) => {
        <$a as Div<$b>>::Output
    };
}
pub use div;
///A quantity with a unit. Dimensional analysis is performed at compile time through the type
///parameters' representations of unit exponents.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[repr(transparent)]
pub struct Quantity<T, MM: Integer, S: Integer>(PhantomData<MM>, PhantomData<S>, pub(crate) T);
impl<T, MM: Integer, S: Integer> Quantity<T, MM, S> {
    ///Constructor for `Quantity`.
    ///
    ///This function is **unit-unsafe**.
    #[inline(always)]
    pub const fn new(inner: T) -> Self {
        Self(PhantomData, PhantomData, inner)
    }
    //This is not as simple as returning self.2 because of E0493 saying that Quantity's destructor
    //cannot be evaluated at compile-time. Quantity, however, has no Drop impl and is
    //#[repr(transparent)], so "drop glue" is unnecessary. This is the way of telling the compiler
    //that. Also, core::mem::transmute doesn't work because of the generic type.
    ///Converts the `Quantity` into its inner contained object, consuming it.
    #[inline]
    pub const fn into_inner(self) -> T {
        //XXX: This explicitly skips any Drop code for Quantity. It will probably have to stop
        //being const fn if Drop is ever implemented.
        use core::mem::ManuallyDrop;
        let x: ManuallyDrop<Self> = ManuallyDrop::new(self);
        let x_ptr: *const ManuallyDrop<Self> = &raw const x;
        let y_ptr: *const T = x_ptr.cast();
        unsafe { core::ptr::read(y_ptr) }
    }
}
macro_rules! algebraic_impl {
    ($float_type: ty) => {
        #[cfg(feature = "algebraic")]
        impl<MM: Integer, S: Integer> Quantity<$float_type, MM, S> {
            #[inline(always)]
            pub const fn algebraic_add(self, rhs: Self) -> Self {
                Self::new(self.2.algebraic_add(rhs.2))
            }
            #[inline(always)]
            pub const fn algebraic_sub(self, rhs: Self) -> Self {
                Self::new(self.2.algebraic_sub(rhs.2))
            }
            #[inline(always)]
            pub const fn algebraic_mul<RhsMM: Integer, RhsS: Integer>(
                self,
                rhs: Quantity<$float_type, RhsMM, RhsS>,
            ) -> Quantity<$float_type, MM::Plus<RhsMM>, S::Plus<RhsS>> {
                Quantity::new(self.2.algebraic_mul(rhs.2))
            }
            #[inline(always)]
            pub const fn algebraic_div<RhsMM: Integer, RhsS: Integer>(
                self,
                rhs: Quantity<$float_type, RhsMM, RhsS>,
            ) -> Quantity<$float_type, MM::Minus<RhsMM>, S::Minus<RhsS>> {
                Quantity::new(self.2.algebraic_div(rhs.2))
            }
        }
    };
}
algebraic_impl!(f32);
algebraic_impl!(f64);
impl Quantity<i64, Zero, Zero> {
    ///Converts from `Quantity<i64, Zero, Zero>` to `DimensionlessInteger`.
    ///
    ///The following two lines are guaranteed to have the same effect given
    ///`Quantity<i64, Zero, Zero>` variable `x`:
    ///```
    ///# use rrtk::*;
    ///# let x = Dimensionless::new(4_i64);
    ///let y = x.as_dimensionless_integer();
    ///# assert_eq!(y, dimensions::transmute_safe::transmute_unit_safe(x));
    ///```
    ///```
    ///# use rrtk::*;
    ///# let x = Dimensionless::new(4_i64);
    ///let y: DimensionlessInteger = dimensions::transmute_safe::transmute_unit_safe(x);
    ///# assert_eq!(y, x.as_dimensionless_integer());
    ///```
    #[inline(always)]
    pub const fn as_dimensionless_integer(self) -> DimensionlessInteger {
        DimensionlessInteger(self.2)
    }
}
macro_rules! impl_quantity_abs {
    ($t: ty) => {
        impl<MM: Integer, S: Integer> Quantity<$t, MM, S> {
            ///Evaluate the absolute value of the quantity.
            pub const fn abs(self) -> Self {
                Self(PhantomData, PhantomData, self.2.abs())
            }
        }
    };
}
impl_quantity_abs!(f32);
impl_quantity_abs!(f64);
impl_quantity_abs!(i8);
impl_quantity_abs!(i16);
impl_quantity_abs!(i32);
impl_quantity_abs!(i64);
impl_quantity_abs!(i128);
impl_quantity_abs!(isize);
///This implementation is **unit-unsafe** and **deprecated** since RRTK 0.7.2.
impl<T, MM: Integer, S: Integer> From<T> for Quantity<T, MM, S> {
    fn from(was: T) -> Self {
        Self(PhantomData, PhantomData, was)
    }
}
macro_rules! impl_const_ops {
    ($t: ty) => {
        impl<MM: Integer, S: Integer> Quantity<$t, MM, S> {
            ///Exactly like `+` except that it works in a const context.
            #[inline]
            pub const fn add_const(self, rhs: Self) -> Self {
                Quantity::new(self.2 + rhs.2)
            }
            ///Exactly like `+` except that it works in a const context.
            #[inline]
            pub const fn sub_const(self, rhs: Self) -> Self {
                Quantity::new(self.2 - rhs.2)
            }
        }
    };
}
impl_const_ops!(f32);
impl_const_ops!(f64);
impl_const_ops!(u8);
impl_const_ops!(u16);
impl_const_ops!(u32);
impl_const_ops!(u64);
impl_const_ops!(u128);
impl_const_ops!(usize);
impl_const_ops!(i8);
impl_const_ops!(i16);
impl_const_ops!(i32);
impl_const_ops!(i64);
impl_const_ops!(i128);
impl_const_ops!(isize);
//FIXME: E0210
//There's a very similar commented out impl in lib.rs.
/*impl<T, MM: Integer, S: Integer> From<Quantity<T, MM, S>> for T {
    fn from(was: Quantity<T, MM, S>) -> T {
        was.2
    }
}*/
impl<T: Neg<Output = O>, O, MM: Integer, S: Integer> Neg for Quantity<T, MM, S> {
    type Output = Quantity<O, MM, S>;
    fn neg(self) -> Quantity<O, MM, S> {
        Quantity::new(-self.2)
    }
}
impl<T: Add<U, Output = O>, U, O, MM: Integer, S: Integer> Add<Quantity<U, MM, S>>
    for Quantity<T, MM, S>
{
    type Output = Quantity<O, MM, S>;
    fn add(self, rhs: Quantity<U, MM, S>) -> Quantity<O, MM, S> {
        Quantity::from(self.2 + rhs.2)
    }
}
impl<T: AddAssign<U>, U, MM: Integer, S: Integer> AddAssign<Quantity<U, MM, S>>
    for Quantity<T, MM, S>
{
    fn add_assign(&mut self, rhs: Quantity<U, MM, S>) {
        self.2 += rhs.2;
    }
}
impl<T: Sub<U, Output = O>, U, O, MM: Integer, S: Integer> Sub<Quantity<U, MM, S>>
    for Quantity<T, MM, S>
{
    type Output = Quantity<O, MM, S>;
    fn sub(self, rhs: Quantity<U, MM, S>) -> Quantity<O, MM, S> {
        Quantity::from(self.2 - rhs.2)
    }
}
impl<T: SubAssign<U>, U, MM: Integer, S: Integer> SubAssign<Quantity<U, MM, S>>
    for Quantity<T, MM, S>
{
    fn sub_assign(&mut self, rhs: Quantity<U, MM, S>) {
        self.2 -= rhs.2;
    }
}
impl<T: Mul<U, Output = O>, U, O, MM1: Integer, S1: Integer, MM2: Integer, S2: Integer>
    Mul<Quantity<U, MM2, S2>> for Quantity<T, MM1, S1>
{
    type Output = Quantity<O, MM1::Plus<MM2>, S1::Plus<S2>>;
    fn mul(self, rhs: Quantity<U, MM2, S2>) -> Quantity<O, MM1::Plus<MM2>, S1::Plus<S2>> {
        Quantity::from(self.2 * rhs.2)
    }
}
impl<T: MulAssign<U>, U, MM: Integer, S: Integer> MulAssign<Dimensionless<U>>
    for Quantity<T, MM, S>
{
    fn mul_assign(&mut self, rhs: Dimensionless<U>) {
        self.2 *= rhs.2;
    }
}
impl<T: Div<U, Output = O>, U, O, MM1: Integer, S1: Integer, MM2: Integer, S2: Integer>
    Div<Quantity<U, MM2, S2>> for Quantity<T, MM1, S1>
{
    type Output = Quantity<O, MM1::Minus<MM2>, S1::Minus<S2>>;
    fn div(self, rhs: Quantity<U, MM2, S2>) -> Quantity<O, MM1::Minus<MM2>, S1::Minus<S2>> {
        Quantity::from(self.2 / rhs.2)
    }
}
impl<T: DivAssign<U>, U, MM: Integer, S: Integer> DivAssign<Dimensionless<U>>
    for Quantity<T, MM, S>
{
    fn div_assign(&mut self, rhs: Dimensionless<U>) {
        self.2 /= rhs.2;
    }
}
impl<MM: Integer, S: Integer> Mul<Time> for Quantity<f32, MM, S>
where
    //MM + 0 = MM
    MM: Integer<Plus<Zero> = MM>,
{
    type Output = Quantity<f32, MM, S::Plus<OnePlus<Zero>>>;
    fn mul(self, rhs: Time) -> Quantity<f32, MM, S::Plus<OnePlus<Zero>>> {
        self * rhs.as_seconds()
    }
}
impl<MM: Integer, S: Integer> Mul<Quantity<f32, MM, S>> for Time {
    type Output = Quantity<f32, MM, S::PlusOne>;
    fn mul(self, rhs: Quantity<f32, MM, S>) -> Quantity<f32, MM, S::PlusOne> {
        self.as_seconds() * rhs
    }
}
impl<MM: Integer, S: Integer> Div<Time> for Quantity<f32, MM, S>
where
    //MM - 0 = MM
    MM: Integer<Minus<Zero> = MM>,
{
    type Output = Quantity<f32, MM, S::Minus<OnePlus<Zero>>>;
    fn div(self, rhs: Time) -> Quantity<f32, MM, S::Minus<OnePlus<Zero>>> {
        self / rhs.as_seconds()
    }
}
impl<MM: Integer, S: Integer> Div<Quantity<f32, MM, S>> for Time
where
    MM: Integer<Negative = MM>,
{
    //S - 1 = -S + 1
    type Output = Quantity<f32, MM, <<S as Integer>::Negative as Integer>::PlusOne>;
    fn div(
        self,
        rhs: Quantity<f32, MM, S>,
    ) -> Quantity<f32, MM, <<S as Integer>::Negative as Integer>::PlusOne> {
        self.as_seconds() / rhs
    }
}
impl<T: fmt::Display, MM: Integer, S: Integer> fmt::Display for Quantity<T, MM, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} mm^{}s^{}", self.2, MM::as_i8(), S::as_i8())
    }
}
impl<T: stulta::Half, MM: Integer, S: Integer> stulta::Half for Quantity<T, MM, S> {
    fn half(self) -> Self {
        Self::new(self.2.half())
    }
}
impl<T: stulta::AbsoluteValue, MM: Integer, S: Integer> stulta::AbsoluteValue
    for Quantity<T, MM, S>
{
    fn rrtk_abs(self) -> Self {
        Self::new(self.2.rrtk_abs())
    }
}
#[cfg(feature = "num-traits")]
impl<T: num_traits::bounds::LowerBounded, MM: Integer, S: Integer> num_traits::bounds::LowerBounded
    for Quantity<T, MM, S>
{
    #[inline]
    fn min_value() -> Self {
        Self::new(T::min_value())
    }
}
#[cfg(feature = "num-traits")]
impl<T: num_traits::bounds::UpperBounded, MM: Integer, S: Integer> num_traits::bounds::UpperBounded
    for Quantity<T, MM, S>
{
    #[inline]
    fn max_value() -> Self {
        Self::new(T::max_value())
    }
}
#[cfg(feature = "num-traits")]
impl<T: num_traits::identities::Zero, MM: Integer, S: Integer> num_traits::identities::Zero
    for Quantity<T, MM, S>
{
    #[inline]
    fn zero() -> Self {
        Self::new(T::zero())
    }
    fn is_zero(&self) -> bool {
        self.2.is_zero()
    }
}
#[cfg(feature = "num-traits")]
impl<T: num_traits::identities::ConstZero, MM: Integer, S: Integer>
    num_traits::identities::ConstZero for Quantity<T, MM, S>
{
    const ZERO: Self = Self::new(T::ZERO);
}
///`One` and `ConstOne` can only be implemented for dimensionless `Quantity` because the value is
///required to be a multiplicative identity that remains within the same type.
#[cfg(feature = "num-traits")]
impl<T: num_traits::identities::One> num_traits::identities::One for Quantity<T, Zero, Zero> {
    #[inline]
    fn one() -> Self {
        Self::new(T::one())
    }
}
///`One` and `ConstOne` can only be implemented for dimensionless `Quantity` because the value is
///required to be a multiplicative identity that remains within the same type.
#[cfg(feature = "num-traits")]
impl<T: num_traits::identities::ConstOne> num_traits::identities::ConstOne
    for Quantity<T, Zero, Zero>
{
    const ONE: Self = Self::new(T::ONE);
}
#[cfg(feature = "num-traits")]
impl<T, MM, S> num_traits::ops::inv::Inv for Quantity<T, MM, S>
where
    T: num_traits::ops::inv::Inv<Output = T>,
    MM: Integer,
    S: Integer,
{
    type Output = Quantity<T, MM::Negative, S::Negative>;
    #[inline]
    fn inv(self) -> Quantity<T, MM::Negative, S::Negative> {
        Quantity::new(self.2.inv())
    }
}
#[cfg(feature = "num-traits")]
impl<T, MM, S> num_traits::ops::checked::CheckedAdd for Quantity<T, MM, S>
where
    T: num_traits::ops::checked::CheckedAdd,
    MM: Integer,
    S: Integer,
{
    #[inline]
    fn checked_add(&self, rhs: &Self) -> Option<Self> {
        self.2.checked_add(&rhs.2).map(|inner| Self::new(inner))
    }
}
#[cfg(feature = "num-traits")]
impl<T, MM, S> num_traits::ops::checked::CheckedSub for Quantity<T, MM, S>
where
    T: num_traits::ops::checked::CheckedSub,
    MM: Integer,
    S: Integer,
{
    #[inline]
    fn checked_sub(&self, rhs: &Self) -> Option<Self> {
        self.2.checked_sub(&rhs.2).map(|inner| Self::new(inner))
    }
}
#[cfg(feature = "num-traits")]
impl<T, MM, S> num_traits::ops::checked::CheckedNeg for Quantity<T, MM, S>
where
    T: num_traits::ops::checked::CheckedNeg,
    MM: Integer,
    S: Integer,
{
    #[inline]
    fn checked_neg(&self) -> Option<Self> {
        self.2.checked_neg().map(|inner| Self::new(inner))
    }
}
#[cfg(feature = "num-traits")]
impl<T: num_traits::ops::checked::CheckedMul> num_traits::ops::checked::CheckedMul
    for Quantity<T, Zero, Zero>
{
    #[inline]
    fn checked_mul(&self, rhs: &Self) -> Option<Self> {
        self.2.checked_mul(&rhs.2).map(|inner| Self::new(inner))
    }
}
#[cfg(feature = "num-traits")]
impl<T: num_traits::ops::checked::CheckedDiv> num_traits::ops::checked::CheckedDiv
    for Quantity<T, Zero, Zero>
{
    #[inline]
    fn checked_div(&self, rhs: &Self) -> Option<Self> {
        self.2.checked_div(&rhs.2).map(|inner| Self::new(inner))
    }
}
#[cfg(feature = "num-traits")]
impl<T, MM, S> num_traits::cast::AsPrimitive<T> for Quantity<T, MM, S>
where
    T: Copy + 'static,
    MM: Integer + 'static,
    S: Integer + 'static,
{
    #[inline(always)]
    fn as_(self) -> T {
        self.2
    }
}
//FIXME? It is a little weird that this just makes stuff a float when everything could in theory
//stay integer. It's just a lot easier to do one-off types for dimensionless and time quantities
//than it is to maintain a whole other side of the dimensional analysis system for exact values.
//Also, most of this is going to change in 0.8 or 0.9 anyway. Probably it will be changed to a
//system using optional external crates somehow and avoiding these kinds of special cases.
impl Div<Time> for DimensionlessFraction {
    type Output = InverseSecond<f32>;
    fn div(self, rhs: Time) -> InverseSecond<f32> {
        self.as_quantity_f32() / rhs
    }
}
impl From<DimensionlessInteger> for Dimensionless<i64> {
    #[inline(always)]
    fn from(was: DimensionlessInteger) -> Self {
        Self::new(was.0)
    }
}
impl From<Dimensionless<i64>> for DimensionlessInteger {
    #[inline(always)]
    fn from(was: Dimensionless<i64>) -> DimensionlessInteger {
        Self(was.2)
    }
}
#[cfg(feature = "num-traits")]
impl<X, M, B, Y, MM1, S1, MM2, S2>
    num_traits::MulAdd<Quantity<M, MM2, S2>, Quantity<B, MM1::Plus<MM2>, S1::Plus<S2>>>
    for Quantity<X, MM1, S1>
where
    X: num_traits::MulAdd<M, B, Output = Y>,
    MM1: Integer,
    S1: Integer,
    MM2: Integer,
    S2: Integer,
{
    type Output = Quantity<Y, MM1::Plus<MM2>, S1::Plus<S2>>;
    #[inline]
    fn mul_add(
        self,
        m: Quantity<M, MM2, S2>,
        b: Quantity<B, MM1::Plus<MM2>, S1::Plus<S2>>,
    ) -> Quantity<Y, MM1::Plus<MM2>, S1::Plus<S2>> {
        Quantity::new(self.2.mul_add(m.2, b.2))
    }
}
#[cfg(feature = "num-traits")]
impl<X, M, B, MM, S> num_traits::MulAddAssign<Dimensionless<M>, Quantity<B, MM, S>>
    for Quantity<X, MM, S>
where
    X: num_traits::MulAddAssign<M, B>,
    MM: Integer,
    S: Integer,
{
    #[inline(always)]
    fn mul_add_assign(&mut self, m: Dimensionless<M>, b: Quantity<B, MM, S>) {
        self.2.mul_add_assign(m.2, b.2);
    }
}
#[cfg(feature = "num-traits")]
impl<MM: Integer, S: Integer> num_traits::MulAdd<DimensionlessInteger, Self>
    for Quantity<i64, MM, S>
{
    type Output = Self;
    #[inline]
    fn mul_add(self, m: DimensionlessInteger, b: Self) -> Self {
        Self::new(self.2 * m.0 + b.2)
    }
}
#[cfg(feature = "num-traits")]
impl<MM: Integer, S: Integer> num_traits::MulAddAssign<DimensionlessInteger, Self>
    for Quantity<i64, MM, S>
{
    #[inline(always)]
    fn mul_add_assign(&mut self, m: DimensionlessInteger, b: Self) {
        self.2.mul_add_assign(m.0, b.2);
    }
}
#[cfg(feature = "num-traits")]
impl num_traits::MulAdd<DimensionlessInteger, DimensionlessInteger> for Quantity<i64, Zero, Zero> {
    type Output = Self;
    #[inline]
    fn mul_add(self, m: DimensionlessInteger, b: DimensionlessInteger) -> Self {
        Self::new(self.2 * m.0 + b.0)
    }
}
#[cfg(feature = "num-traits")]
impl num_traits::MulAddAssign<DimensionlessInteger, DimensionlessInteger>
    for Quantity<i64, Zero, Zero>
{
    #[inline(always)]
    fn mul_add_assign(&mut self, m: DimensionlessInteger, b: DimensionlessInteger) {
        self.2.mul_add_assign(m.0, b.0)
    }
}
#[cfg(feature = "num-traits")]
impl<MM, S> num_traits::MulAdd<Quantity<i64, MM::Negative, S::Negative>, DimensionlessInteger>
    for Quantity<i64, MM, S>
where
    //These bounds should hold for every Integer, but the compiler doesn't know that.
    MM: Integer<Plus<<MM as Integer>::Negative> = Zero>,
    S: Integer<Plus<<S as Integer>::Negative> = Zero>,
{
    type Output = Quantity<i64, Zero, Zero>;
    #[inline]
    fn mul_add(
        self,
        m: Quantity<i64, MM::Negative, S::Negative>,
        b: DimensionlessInteger,
    ) -> Quantity<i64, Zero, Zero> {
        self * m + Dimensionless::<i64>::from(b)
    }
}
#[cfg(feature = "num-traits")]
impl<M, B> num_traits::MulAdd<M, B> for DimensionlessInteger
where
    M: transmute_safe::Transparent<Inner = i64>
        + transmute_safe::OnlyRepresents<
            Unit = transmute_safe::unit_markers::MillimeterSecond<Zero, Zero>,
        > + Copy,
    B: transmute_safe::Transparent<Inner = i64>
        + transmute_safe::OnlyRepresents<
            Unit = transmute_safe::unit_markers::MillimeterSecond<Zero, Zero>,
        > + Copy,
{
    type Output = Self;
    #[inline]
    fn mul_add(self, m: M, b: B) -> Self {
        let m: DimensionlessInteger = transmute_safe::transmute_unit_safe(m);
        let b: DimensionlessInteger = transmute_safe::transmute_unit_safe(b);
        Self(self.0 * m.0 + b.0)
    }
}
#[cfg(feature = "num-traits")]
impl<M, B> num_traits::MulAddAssign<M, B> for DimensionlessInteger
where
    Self: num_traits::MulAdd<M, B, Output = Self>,
{
    #[inline(always)]
    fn mul_add_assign(&mut self, m: M, b: B) {
        use num_traits::MulAdd;
        *self = self.mul_add(m, b)
    }
}
#[cfg(feature = "num-traits")]
impl num_traits::MulAddAssign<Self, DimensionlessInteger> for Quantity<i64, Zero, Zero> {
    #[inline(always)]
    fn mul_add_assign(&mut self, m: Self, b: DimensionlessInteger) {
        self.2.mul_add_assign(m.2, b.0)
    }
}

use crate::{
    direction::Direction,
    func::Mutate,
    number_traits::{One, Zero},
};
use std::ops::*;

// ------ Types ------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TVec<const N: usize, T>(pub [T; N]);

pub type F32Vec2 = TVec<2, f32>;
pub type I32Vec2 = TVec<2, i32>;
pub type I16Vec2 = TVec<2, i16>;
pub type U16Vec2 = TVec<2, u16>;

// ------ Main Implementations ---------------------------------------------------------------------

#[rustfmt::skip]
impl<const N: usize, T> TVec<N, T> {
    pub fn zero() -> Self where T: Default { Self(std::array::from_fn(|_| T::default())) }
    pub fn one() -> Self  where T: One     { Self(std::array::from_fn(|_| T::one())) }

    pub fn get<const I: usize>(&self) -> &T         { &self.0[I] }
    pub fn set<const I: usize>(&mut self, a: T)     { self.0[I] = a; }
    pub fn with<const I: usize>(self, a: T) -> Self { self.mutate(|s| s.set::<I>(a)) }

    pub fn x(&self) -> &T { self.get::<0>() }
    pub fn y(&self) -> &T { self.get::<1>() }
    pub fn z(&self) -> &T { self.get::<2>() }

    pub fn set_x(&mut self, a: T) { self.set::<0>(a) }
    pub fn set_y(&mut self, a: T) { self.set::<1>(a) }
    pub fn set_z(&mut self, a: T) { self.set::<2>(a) }

    pub fn with_x(self, a: T) -> Self { self.with::<0>(a) }
    pub fn with_y(self, a: T) -> Self { self.with::<1>(a) }
    pub fn with_z(self, a: T) -> Self { self.with::<2>(a) }

    pub fn right() -> Self    where T: Default + One                 { Self::zero().with_x(T::one()) }
    pub fn left() -> Self     where T: Default + One + Neg<Output=T> { Self::zero().with_x(-T::one()) }
    pub fn up() -> Self       where T: Default + One                 { Self::zero().with_y(T::one()) }
    pub fn down() -> Self     where T: Default + One + Neg<Output=T> { Self::zero().with_y(-T::one()) }
    pub fn forward() -> Self  where T: Default + One                 { Self::zero().with_z(T::one()) }
    pub fn backward() -> Self where T: Default + One + Neg<Output=T> { Self::zero().with_z(-T::one()) }

    pub fn map<U>(self, f: impl FnMut(T) -> U) -> TVec<N, U> { TVec(self.0.map(f)) }
    pub fn map2<T2, U>(self, other: TVec<N, T2>, mut f: impl FnMut(T, T2) -> U) -> TVec<N, U> {
        TVec(unsafe {
            self.0.into_iter().zip(other.0)
                .map(|(a,b)| f(a,b))
                // TODO: don't allocate!
                .collect::<Vec<U>>()
                .try_into()
                .unwrap_unchecked()
        })
    }

    pub fn as_mut(&mut self) -> TVec<N, &mut T> { TVec(self.0.each_mut()) }
}

impl<T> TVec<2, T> {
    pub fn from_direction(d: Direction) -> Self
    where
        T: Default + One + Neg<Output = T>,
    {
        match d {
            Direction::Left => Self::left(),
            Direction::Right => Self::right(),
            Direction::Up => Self::up(),
            Direction::Down => Self::down(),
        }
    }
}

// ------ Traits -----------------------------------------------------------------------------------

impl<T: Default + One + Neg<Output = T>> From<Direction> for TVec<2, T> {
    fn from(d: Direction) -> Self {
        Self::from_direction(d)
    }
}

impl<const N: usize, T> From<[T; N]> for TVec<N, T> {
    fn from(a: [T; N]) -> Self {
        Self(a)
    }
}

impl<const N: usize, T: Default> Default for TVec<N, T> {
    fn default() -> Self {
        Self::zero()
    }
}

impl<const N: usize, T: Default> Zero for TVec<N, T> {}

impl<const N: usize, T: One> One for TVec<N, T> {
    fn one() -> Self {
        Self::one()
    }
}

// ------ Operators --------------------------------------------------------------------------------

macro_rules! declare_operator_macro {
    (
        macro $macro_name:ident
        $(where T : $constraint:ident)?
        right: $rhs:ident : $rhs_type:ty
        => $map_fn:ident ( $($map_arg:ident,)? |$($param:ident),+| op($left:expr, $right:expr) )
    ) => {
        macro_rules! $macro_name {
            (
                trait $trait:ident $trait_assign:ident
                fn $fn:ident $fn_assign:ident
                => $op:tt $op_assign:tt
            ) => {
                impl<const N: usize, T: $trait<Output=T>> $trait<$rhs_type> for TVec<N, T>
                    $(where T : $constraint)?
                {
                    type Output = Self;
                    fn $fn(self, $rhs: $rhs_type) -> Self::Output {
                        self.$map_fn($($map_arg,)? |$($param),+| $left $op $right)
                    }
                }
                impl<const N: usize, T: $trait_assign> $trait_assign<$rhs_type> for TVec<N, T>
                    $(where T : $constraint)?
                {
                    fn $fn_assign(&mut self, $rhs: $rhs_type) {
                        self.as_mut().$map_fn($($map_arg,)? |$($param),+| *$left $op_assign $right);
                    }
                }
            }
        }
    }
}

declare_operator_macro! {
    macro impl_vec_vec_operator
        right: rhs : Self
    => map2(rhs, |a, b| op(a, b))
}
declare_operator_macro! {
    macro impl_vec_scalar_operator where T : Clone
        right: rhs : T
    => map(|a| op(a, rhs.clone()))
}

impl_vec_vec_operator!(trait Add AddAssign fn add add_assign => + +=);
impl_vec_vec_operator!(trait Sub SubAssign fn sub sub_assign => - -=);

impl_vec_scalar_operator!(trait Add AddAssign fn add add_assign => + +=);
impl_vec_scalar_operator!(trait Sub SubAssign fn sub sub_assign => - -=);
impl_vec_scalar_operator!(trait Mul MulAssign fn mul mul_assign => * *=);
impl_vec_scalar_operator!(trait Div DivAssign fn div div_assign => / /=);

// ------ Tests ------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    pub fn test_add_left_right_in_vec2() {
        assert_eq!(F32Vec2::right() + F32Vec2::up(), F32Vec2::one());
    }
}

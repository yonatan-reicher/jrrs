pub trait Zero: Default {}

pub trait One {
    fn one() -> Self;
}

pub trait Number: Zero + One {}

// this is fucked up
macro_rules! declare_impl_trait_macro {
    (macro $macro:ident trait $trait:ident fn $fn:ident) => {
        macro_rules! $macro {
            (for $type:ty => $e:expr) => {
                impl $trait for $type {
                    fn $fn() -> Self {
                        $e
                    }
                }
            };
        }
    };
}

declare_impl_trait_macro!(macro impl_one trait One fn one );

macro_rules! impl_number {
    ( $type:ty: one $one:literal ) => {
        impl Zero for $type {}
        impl_one!(for $type => $one);
        impl Number for $type {}
    }
}

// unsigned ints
impl_number!(u8: one 1);
impl_number!(u16: one 1);
impl_number!(u32: one 1);
impl_number!(u64: one 1);
// signed ints
impl_number!(i8: one 1);
impl_number!(i16: one 1);
impl_number!(i32: one 1);
impl_number!(i64: one 1);
// floats
impl_number!(f32: one 1f32);
impl_number!(f64: one 1f64);

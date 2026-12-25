pub trait Zero: Default {}

pub trait One {
    fn one() -> Self;
}

// this is fucked up
macro_rules! declare_impl_trait_macro {
    (macro $macro:ident trait $trait:ident fn $fn:ident) => {
        macro_rules! $macro {
            (for $type:ident => $e:expr) => {
                impl $trait for $type {
                    fn $fn() -> Self {
                        $e
                    }
                }
            };
        }
    };
}

declare_impl_trait_macro!(macro impl_one  trait One  fn one );

impl Zero for f32 {}
impl Zero for i32 {}
impl_one!(for i32 => 1i32);
impl_one!(for f32 => 1f32);

pub trait Number: Zero + One {}

impl Number for i32 {}
impl Number for f32 {}

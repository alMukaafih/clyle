macro_rules! layer_on {
    ($name:tt, $self:expr, $target:expr) => {
        match ($self, $target) {
            ($name::None, target) => target,
            ($name::Unset, $name::None) => $name::None,
            ($name::Unset, _) => $name::Unset,
            (me, _) => me,
        }
    };
}

macro_rules! arrive_at {
    ($name:tt, $self:expr, $target:expr) => {
        match ($self, $target) {
            (me, target) if me == target => $name::None, // None since both `self` and `target` are equal
            ($name::None, $name::Unset) => $name::None, // None since both `self` and `target` are equivalent
            ($name::None, target) => target,
            (_, $name::None) => $name::Unset, // 
            (_, $name::Unset) => $name::Unset,
            (_, target) => target,
        }
    };
}

macro_rules! define_effect {
    (
        $idx:expr => enum $name:tt {
            set: $set:literal,
            unset: $unset:literal $(,)?
        }
    ) => {
        #[derive(Default, Debug, PartialEq)]
        pub enum $name {
            #[default]
            None,
            Set,
            Unset,
        }

        impl Effect for $name {
            const SHIFT: usize = $idx;

            const NO_OF_BITS: usize = 2;

            #[inline]
            fn into_u128(self) -> u128 {
                self as u128
            }

            #[inline]
            fn from_u128(value: u128) -> Self {
                use $name::*;

                match value {
                    0 => None,
                    1 => Set,
                    2 => Unset,
                    _ => unreachable!(),
                }
            }

            #[inline]
            fn write_into(&self, buf: &mut String) {
                use $name::*;

                match self {
                    None => {},
                    Set => buf.push_str($set),
                    Unset => buf.push_str($unset),
                }
            }

            fn layer_on(self, target: Self) -> Self {
                match (self, target) {
                    ($name::None, target) => target,
                    ($name::Set, _) => $name::Set,

                    ($name::Unset, $name::None) => $name::None,
                    ($name::Unset, _) => $name::Unset,
                }
            }
            
            fn arrive_at(self, target: Self) -> Self {
                match (self, target) {
                    ($name::None, $name::None) => $name::None,
                    ($name::None, $name::Set) => $name::Set,
                    ($name::None, $name::Unset) => $name::None,

                    ($name::Set, $name::None) => $name::Unset,
                    ($name::Set, $name::Set) => $name::None,
                    ($name::Set, $name::Unset) => $name::Unset,

                    ($name::Unset, $name::None) => $name::None,
                    ($name::Unset, $name::Set) => $name::Set,
                    ($name::Unset, $name::Unset) => $name::None,
                }
            }
        }
    };
}

macro_rules! define_color {
    (
        $idx:expr => struct $name:tt($kind:tt)
    ) => {
        #[derive(Default, Debug, PartialEq, Clone, Copy)]
        pub struct $name(pub Color);

        impl Effect for $name {
            const SHIFT: usize = $idx;

            const NO_OF_BITS: usize = 25;

            #[inline]
            fn into_u128(self) -> u128 {
                self.0.into()
            }

            #[inline]
            fn from_u128(value: u128) -> Self {
                $name(Color::from_u128(value))
            }

            #[inline]
            fn write_into(&self, buf: &mut String) {
                self.0.write_into(ColorKind::$kind, buf)
            }

            fn layer_on(self, target: Self) -> Self {
                $name(self.0.layer_on(target.0))
            }
            
            fn arrive_at(self, target: Self) -> Self {
                $name(self.0.arrive_at(target.0))
            }
        }

        impl Deref for $name {
            type Target = Color;

            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }

        impl DerefMut for $name {
            fn deref_mut(&mut self) -> &mut Self::Target {
                &mut self.0
            }
        }
    };
}


macro_rules! define_switch {
    ($idx:expr => 
        enum $name:tt {
            on: $on:literal $(,)?
        }
    ) => {
        #[derive(Default, Debug, PartialEq, Clone, Copy)]
        pub enum $name {
            #[default]
            No,
            Yes,
        }

        impl Effect for $name {
            const SHIFT: usize = $idx;

            const NO_OF_BITS: usize = 1;

            #[inline]
            fn into_u128(self) -> u128 {
                self as u128
            }

            #[inline]
            fn from_u128(value: u128) -> Self {
                use $name::*;

                match value {
                    0 => No,
                    1 => Yes,
                    _ => unreachable!(),
                }
            }

            #[inline]
            fn write_into(&self, buf: &mut String) {
                use $name::*;

                match self {
                    No => {},
                    Yes => buf.push_str($on),
                }
            }

            fn layer_on(self, target: Self) -> Self {
                match (self, target) {
                    ($name::No, target) => target,
                    ($name::Yes, _) => $name::Yes,
                }
            }
            
            fn arrive_at(self, target: Self) -> Self {
                match (self, target) {
                    ($name::No, $name::No) => $name::No,
                    ($name::No, $name::Yes) => $name::Yes,

                    ($name::Yes, $name::No) => $name::No,
                    ($name::Yes, $name::Yes) => $name::No,
                }
            }
        }
    };
}

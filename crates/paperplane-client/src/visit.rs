macro_rules! containers {
    ($trait:ident, $method:ident, $argument:ident: $context:ty) => {
        impl<T: $trait> $trait for Option<T> {
            fn $method(&mut self, $argument: $context) {
                if let Some(value) = self {
                    value.$method($argument);
                }
            }
        }

        impl<T: $trait> $trait for Vec<T> {
            fn $method(&mut self, $argument: $context) {
                for value in self {
                    value.$method($argument);
                }
            }
        }

        impl<T: $trait> $trait for Box<T> {
            fn $method(&mut self, $argument: $context) {
                self.as_mut().$method($argument);
            }
        }
    };
}

pub(crate) use containers;

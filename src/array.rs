mod iterator;
mod primitive_array;
mod string_array;

pub use iterator::ArrayIterator;
pub use primitive_array::{F32Array, I32Array};
pub use string_array::StringArray;

use crate::scalar::{Scalar, ScalarRef};

/// A collection of datatype
pub trait Array: Send + Sync + Sized + 'static
where
    for<'a> Self::OwnedItem: Scalar<RefType<'a> = Self::RefItem<'a>>,
{
    // 'static lifetime to ensure the type that contains RefItem will outlive it.
    // reference to the item in the array => cheap to copy
    type RefItem<'a>: Copy
        + std::fmt::Debug
        + ScalarRef<'a, ArrayType = Self, ScalarType = Self::OwnedItem>;

    type OwnedItem: Scalar<ArrayType = Self>;
    // constrain the Associcated Array inside the ArrayBuilder to the current type that call it.
    type Builder: ArrayBuilder<Array = Self>;

    fn get(&self, i: usize) -> Option<Self::RefItem<'_>>;
    fn len(&self) -> usize;
    fn empty(&self) -> bool {
        self.len() == 0
    }
    fn iter(&self) -> ArrayIterator<'_, Self>;
}

pub trait ArrayBuilder {
    type Array: Array<Builder = Self>;
    /// create the builder with `capacity`
    fn with_capacity(capacity: usize) -> Self;

    /// append the value to the builder
    fn push(&mut self, value: Option<<Self::Array as Array>::RefItem<'_>>);

    /// create the associated array type
    fn finish(self) -> Self::Array;
}

#[cfg(test)]
mod tests {
    use super::*;

    // These are two examples of using generics over array.
    //
    // These functions work for all kinds of array, no matter fixed-length arrays like `I32Array`,
    // or variable-length ones like `StringArray`.

    /// Build an array from a vector of data
    fn build_array_from_vec<A: Array>(items: &[Option<A::RefItem<'_>>]) -> A {
        // if not specify Array=Self in ArrayBuilder, the Array type define in trait builder does
        // not have to be of type A, but of another type that impl Array, since we need to create
        // a type A, specify Array as Self, make the type Array in the trait ArrayBuilder is the
        // type that impl Array that call the builder.
        let mut builder = A::Builder::with_capacity(items.len());
        for item in items {
            // A::RefItem
            builder.push(*item);
        }
        builder.finish()
    }

    /// Test if an array has the same content as a vector
    fn check_array_eq<'a, A: Array>(array: &'a A, vec: &[Option<A::RefItem<'a>>])
    where
        A::RefItem<'a>: PartialEq,
    {
        for (a, b) in array.iter().zip(vec.iter()) {
            assert_eq!(&a, b);
        }
    }

    #[test]
    fn test_build_int32_array() {
        let data = vec![Some(1), Some(2), Some(3), None, Some(5)];
        let array = build_array_from_vec::<I32Array>(&data[..]);
        check_array_eq(&array, &data[..]);
    }

    #[test]
    fn test_build_string_array() {
        let data = vec![Some("1"), Some("2"), Some("3"), None, Some("5"), Some("")];
        let array = build_array_from_vec::<StringArray>(&data[..]);
        check_array_eq(&array, &data[..]);
    }
}

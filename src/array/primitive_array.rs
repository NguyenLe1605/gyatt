// array implementaion for primive type like i32 or f32

use bitvec::vec::BitVec;

use crate::scalar::{Scalar, ScalarRef};

use super::{iterator::ArrayIterator, Array, ArrayBuilder};

trait PrimitiveType: Send + Sync + Copy + Default + std::fmt::Debug + 'static {}

impl PrimitiveType for i32 {}
impl PrimitiveType for f32 {}

pub type I32Array = PrimitiveArray<i32>;
pub type F32Array = PrimitiveArray<f32>;

pub struct PrimitiveArray<T> {
    data: Vec<T>,
    bitmap: BitVec,
}

pub struct PrimitiveArrayBuilder<T> {
    data: Vec<T>,
    bitmap: BitVec,
}

impl<T> Array for PrimitiveArray<T>
where
    T: PrimitiveType,
    T: Scalar<ArrayType = Self>,
    for<'a> T: ScalarRef<'a, ArrayType = Self, ScalarType = T>,
    for<'a> T: Scalar<RefType<'a> = T>,
{
    type OwnedItem = T;

    // since T is a primitve type, instead of reference just copy it
    type RefItem<'a> = T;

    type Builder = PrimitiveArrayBuilder<T>;

    fn len(&self) -> usize {
        self.data.len()
    }

    fn iter(&self) -> super::iterator::ArrayIterator<'_, Self> {
        ArrayIterator::new(self)
    }

    fn get(&self, i: usize) -> Option<Self::RefItem<'_>> {
        self.bitmap
            .get(i)
            .as_deref()
            .filter(|&&bit| bit)
            .map(|_| self.data[i])
    }
}

impl<T> ArrayBuilder for PrimitiveArrayBuilder<T>
where
    T: PrimitiveType,
    T: Scalar<ArrayType = PrimitiveArray<T>>,
    for<'a> T: ScalarRef<'a, ArrayType = PrimitiveArray<T>, ScalarType = T>,
    for<'a> T: Scalar<RefType<'a> = T>,
{
    type Array = PrimitiveArray<T>;

    fn with_capacity(capacity: usize) -> Self {
        Self {
            data: Vec::with_capacity(capacity),
            bitmap: BitVec::new(),
        }
    }

    fn push(&mut self, value: Option<<Self::Array as Array>::RefItem<'_>>) {
        match value {
            Some(value) => {
                self.data.push(value);
                self.bitmap.push(true);
            }

            None => {
                self.data.push(T::default());
                self.bitmap.push(false);
            }
        }
    }

    fn finish(self) -> Self::Array {
        PrimitiveArray::<T> {
            data: self.data,
            bitmap: self.bitmap,
        }
    }
}

// use super::{Array, ArrayBuilder};
//
// /// Array implementaiton for primitive type
// pub struct PrimitiveArray<T: Copy> {
//     inner: Vec<T>,
// }
//
// pub struct PrimitiveArrayBuilder<T: Copy> {
//     inner: Vec<T>,
// }
//
// impl<T: Copy> ArrayBuilder for PrimitiveArrayBuilder<T> {
//     type Array = PrimitiveArray<T>;
//     fn push(&mut self, value: Option<<Self::Array as Array>::RefItem<'_>>) {
//         unimplemented!()
//     }
//
//     fn finish(self) -> Self::Array {
//         unimplemented!()
//     }
//
//     fn with_capacity(len: usize) -> Self {
//         unimplemented!()
//     }
// }
//
// impl<T: Copy> Array for PrimitiveArray<T> {
//     type RefItem<'array> = &'array T where T: 'array;
//     type Builder = PrimitiveArrayBuilder<T>;
//     type ArrayIterator<'array> = std::slice::Iter<'array, T> where T:'array;
//
//     fn get(&self, i: usize) -> Option<Self::RefItem<'_>> {
//         self.inner.get(i)
//     }
//
//     fn len(&self) -> usize {
//         self.inner.len()
//     }
//
//     fn iter(&self) -> Self::ArrayIterator<'_> {
//         self.inner.iter()
//     }
// }

//! Compact implementation of array of string whhere all data stores as a `Vec` of `u8`.

use bitvec::vec::BitVec;

use super::{Array, ArrayBuilder, ArrayIterator};

pub struct StringArray {
    data: Vec<u8>,
    offsets: Vec<usize>,
    bitmap: BitVec,
}

pub struct StringArrayBuilder {
    data: Vec<u8>,
    offsets: Vec<usize>,
    bitmap: BitVec,
}

impl Array for StringArray {
    type RefItem<'a> = &'a str;
    type OwnedItem = String;
    type Builder = StringArrayBuilder;

    fn len(&self) -> usize {
        self.bitmap.len()
    }

    fn iter(&self) -> super::ArrayIterator<'_, Self> {
        ArrayIterator::new(self)
    }

    fn get(&self, i: usize) -> Option<Self::RefItem<'_>> {
        if self.bitmap[i] {
            let range = self.offsets[i]..self.offsets[i + 1];
            let s = unsafe { std::str::from_utf8_unchecked(&self.data[range]) };
            Some(s)
        } else {
            None
        }
    }
}

impl ArrayBuilder for StringArrayBuilder {
    type Array = StringArray;
    fn with_capacity(capacity: usize) -> Self {
        let mut offsets = Vec::with_capacity(capacity + 1);
        offsets.push(0);
        Self {
            data: Vec::with_capacity(capacity),
            bitmap: BitVec::with_capacity(capacity),
            offsets,
        }
    }

    fn push(&mut self, value: Option<<Self::Array as Array>::RefItem<'_>>) {
        match value {
            Some(value) => {
                self.data.extend(value.as_bytes());
                self.bitmap.push(true);
                self.offsets.push(self.data.len());
            }
            None => {
                self.bitmap.push(false);
                self.offsets.push(self.data.len());
            }
        }
    }

    fn finish(self) -> Self::Array {
        StringArray {
            data: self.data,
            offsets: self.offsets,
            bitmap: self.bitmap,
        }
    }
}

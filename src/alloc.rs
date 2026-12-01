use std::error::Error;
use std::fmt;
use std::mem::{align_of, size_of};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    size: usize,
    align: usize,
}

impl Layout {
    pub const fn from_size_align(size: usize, align: usize) -> Result<Self, LayoutError> {
        if !align.is_power_of_two() {
            return Err(LayoutError);
        }
        if size > isize::MAX as usize - (align - 1) {
            return Err(LayoutError);
        }
        Ok(Layout { size, align })
    }

    pub const fn new<T>() -> Self {
        Layout {
            size: size_of::<T>(),
            align: align_of::<T>(),
        }
    }

    pub const fn size(&self) -> usize {
        self.size
    }

    pub const fn align(&self) -> usize {
        self.align
    }

    fn to_std(self) -> std::alloc::Layout {
        unsafe { std::alloc::Layout::from_size_align_unchecked(self.size, self.align) }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayoutError;

impl fmt::Display for LayoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("invalid size or align for Layout")
    }
}

impl Error for LayoutError {}

pub unsafe fn alloc(layout: Layout) -> *mut u8 {
    unsafe { std::alloc::alloc(layout.to_std()) }
}

pub unsafe fn dealloc(ptr: *mut u8, layout: Layout) {
    unsafe { std::alloc::dealloc(ptr, layout.to_std()) }
}

pub fn handle_alloc_error(layout: Layout) -> ! {
    std::alloc::handle_alloc_error(layout.to_std())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn to_std_preserves_size_and_align() {
        let ours = Layout::from_size_align(24, 8).unwrap();
        let std = ours.to_std();
        assert_eq!((std.size(), std.align()), (24, 8));
    }
}

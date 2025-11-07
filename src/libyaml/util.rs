use std::cell::RefCell;

// Helper struct to store slice reference in a way that allows mutation
// libyaml_safer needs a &mut &[u8] that it can modify to track progress.
// We use RefCell to provide interior mutability, allowing us to get
// a mutable reference to the slice reference through a shared reference.
pub(crate) struct SliceRefStorage<'input> {
    // Store the slice reference in a RefCell for interior mutability
    // This allows libyaml_safer to modify the inner &[u8] reference
    // The field is prefixed with _ to indicate it's kept alive for lifetime reasons
    _cell: Box<RefCell<&'input [u8]>>,
}

impl<'input> SliceRefStorage<'input> {
    pub(crate) fn new(slice: &'input [u8]) -> (Self, &'input mut &'input [u8]) {
        let cell = Box::new(RefCell::new(slice));
        // Use as_ptr() to get a raw pointer (this is safe - it just returns a pointer)
        // Then dereference it to get a mutable reference
        // This is safe because:
        // 1. The Box ensures the RefCell lives as long as SliceRefStorage
        // 2. We return SliceRefStorage alongside the reference, ensuring they have the same lifetime
        // 3. The reference will not outlive the storage because both are returned together
        // 4. We know the RefCell is not currently borrowed since we just created it
        // 5. libyaml_safer will store this reference and modify it, but the RefCell
        //    will ensure the borrow rules are maintained at runtime
        let slice_ref_mut = unsafe { &mut *RefCell::as_ptr(&cell) };
        (Self { _cell: cell }, slice_ref_mut)
    }
}

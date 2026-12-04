use core::ffi::c_void;

use ash::vk;

/// A caller-provided `pNext` chain, stashed by one of the `set_next_*_chain`
/// setters until the Vulkan call that consumes it.
pub(crate) struct PnextChain(*mut vk::BaseOutStructure<'static>);

// SAFETY: The pointer is only dereferenced at the Vulkan call that consumes the
// chain. Each setter's contract keeps the chain valid and unaliased until then.
unsafe impl Send for PnextChain {}
unsafe impl Sync for PnextChain {}

impl PnextChain {
    /// Wraps the raw chain pointer that a `set_next_*_chain` setter received.
    pub(crate) fn new(chain: *mut c_void) -> Self {
        Self(chain.cast())
    }

    /// Whether the chain contains a structure of `s_type`.
    ///
    /// # Safety
    ///
    /// The chain must still be valid.
    pub(crate) unsafe fn contains(&self, s_type: vk::StructureType) -> bool {
        unsafe {
            let mut current = self.0;
            while !current.is_null() {
                let node = &*current;
                if node.s_type == s_type {
                    return true;
                }
                current = node.p_next;
            }
        }
        false
    }

    /// Splices this chain in front of `existing`, the current `p_next` of a
    /// Vulkan info struct, and returns the new chain head.
    ///
    /// # Safety
    ///
    /// The chain must still be valid, and the info struct must be passed to the
    /// Vulkan call that consumes the chain.
    pub(crate) unsafe fn splice_into(self, existing: *const c_void) -> *const c_void {
        unsafe {
            let mut tail = self.0;
            while !(*tail).p_next.is_null() {
                tail = (*tail).p_next;
            }
            (*tail).p_next = existing.cast_mut().cast();
        }
        self.0.cast()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contains_finds_structure_type() {
        let mut tail = vk::BaseOutStructure {
            s_type: vk::StructureType::SWAPCHAIN_PRESENT_SCALING_CREATE_INFO_EXT,
            p_next: core::ptr::null_mut(),
            _marker: core::marker::PhantomData,
        };
        let mut head = vk::BaseOutStructure {
            s_type: vk::StructureType::APPLICATION_INFO,
            p_next: core::ptr::addr_of_mut!(tail),
            _marker: core::marker::PhantomData,
        };
        let chain = PnextChain::new(core::ptr::addr_of_mut!(head).cast());

        // SAFETY: both structures are live and form a valid chain.
        assert!(unsafe {
            chain.contains(vk::StructureType::SWAPCHAIN_PRESENT_SCALING_CREATE_INFO_EXT)
        });
        // SAFETY: as above.
        assert!(!unsafe {
            chain.contains(vk::StructureType::SWAPCHAIN_PRESENT_MODES_CREATE_INFO_EXT)
        });
    }
}

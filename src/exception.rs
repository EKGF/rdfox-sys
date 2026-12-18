use std::{
    fmt::{Display, Formatter},
    panic::catch_unwind,
};

/// The last exception reported by RDFox on the current thread.
///
/// Since RDFox 7.5 the C API functions return `true` when an exception
/// occurred; its details are then fetched with
/// `CRDFoxServer_getLastException`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exception {
    what:               String,
    is_rdfox_exception: bool,
    name:               String,
    message:            String,
}

unsafe fn lossy_string(ptr: *const std::os::raw::c_char, len: usize) -> String {
    if ptr.is_null() || len == 0 {
        return String::new();
    }
    let bytes = unsafe { std::slice::from_raw_parts(ptr.cast::<u8>(), len) };
    String::from_utf8_lossy(bytes).into_owned()
}

impl Exception {
    /// Fetch the last exception RDFox reported on this thread.
    pub fn last() -> Self {
        let mut what = std::ptr::null();
        let mut what_length = 0usize;
        let mut is_rdfox_exception = false;
        let mut name = std::ptr::null();
        let mut name_length = 0usize;
        let mut message = std::ptr::null();
        let mut message_length = 0usize;
        unsafe {
            crate::CRDFoxServer_getLastException(
                &mut what,
                &mut what_length,
                &mut is_rdfox_exception,
                &mut name,
                &mut name_length,
                &mut message,
                &mut message_length,
            );
            Self {
                what: lossy_string(what, what_length),
                is_rdfox_exception,
                name: lossy_string(name, name_length),
                message: lossy_string(message, message_length),
            }
        }
    }

    /// Run an RDFox C API call that returns `true` on failure and turn a
    /// failure into an [`crate::Error::Exception`].
    pub fn handle<F>(action: &str, f: F) -> Result<(), crate::Error>
    where F: FnOnce() -> bool + std::panic::UnwindSafe {
        match catch_unwind(f) {
            Ok(false) => Ok(()),
            Ok(true) => {
                Err(crate::Error::Exception {
                    action:  action.to_string(),
                    message: Self::last().to_string(),
                })
            },
            Err(err) => panic!("RDFox panicked while {action}: {err:?}"),
        }
    }

    pub fn what(&self) -> &str { self.what.as_str() }

    pub fn is_rdfox_exception(&self) -> bool { self.is_rdfox_exception }

    pub fn name(&self) -> &str { self.name.as_str() }

    pub fn message(&self) -> &str { self.message.as_str() }
}

impl Display for Exception {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        if self.message.is_empty() {
            f.write_str(self.what.as_str())
        } else {
            write!(f, "{}: {}", self.name, self.message)
        }
    }
}

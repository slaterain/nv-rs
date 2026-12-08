//! TODO(scaffold) The differential tests of Gamebryo's system library natives in the C runtime family.

use engine as _;

#[path = "typed_crt_nisystem/ni_alloc.rs"]
mod ni_alloc;
#[path = "typed_crt_nisystem/ni_file.rs"]
mod ni_file;
#[path = "typed_crt_nisystem/ni_mem_stream.rs"]
mod ni_mem_stream;
#[path = "typed_crt_nisystem/ni_path.rs"]
mod ni_path;
#[path = "typed_crt_nisystem/ni_system.rs"]
mod ni_system;

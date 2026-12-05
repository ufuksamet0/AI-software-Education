use std::{io, ptr::null_mut, mem::size_of};
use windows_sys::Win32::{Security::SECURITY_CAPABILITIES,System::Threading::{InitializeProcThreadAttributeList,UpdateProcThreadAttribute,DeleteProcThreadAttributeList,LPPROC_THREAD_ATTRIBUTE_LIST,PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES}};
pub(super) struct Attributes<'a> {
    storage: Vec<usize>,
    _capabilities: &'a SECURITY_CAPABILITIES,
}
impl<'a> Attributes<'a> {
    pub(super) fn new(capabilities: &'a SECURITY_CAPABILITIES) -> io::Result<Self> {
        let mut bytes = 0usize;
        unsafe { InitializeProcThreadAttributeList(null_mut(),1,0,&mut bytes); }
        if bytes == 0 { return Err(io::Error::last_os_error()); }
        let mut storage = vec![0usize; bytes.div_ceil(size_of::<usize>())];
        let ptr = storage.as_mut_ptr() as LPPROC_THREAD_ATTRIBUTE_LIST;
        if unsafe { InitializeProcThreadAttributeList(ptr,1,0,&mut bytes) } == 0 { return Err(io::Error::last_os_error()); }
        let result = Self { storage, _capabilities: capabilities };
        if unsafe { UpdateProcThreadAttribute(result.as_ptr(),0,PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES as usize,capabilities as *const _ as *mut _,size_of::<SECURITY_CAPABILITIES>(),null_mut(),null_mut()) } == 0 { return Err(io::Error::last_os_error()); }
        Ok(result)
    }
    pub(super) fn as_ptr(&self) -> LPPROC_THREAD_ATTRIBUTE_LIST { self.storage.as_ptr() as LPPROC_THREAD_ATTRIBUTE_LIST }
}
impl Drop for Attributes<'_> {
    fn drop(&mut self) { unsafe { DeleteProcThreadAttributeList(self.as_ptr()); } }
}

#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(clippy::all)]

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

#[cfg(test)]
mod tests {
    use super::{pixFreeData, pixGetHeight, pixGetWidth, pixRead};

    #[test]
    fn image_size() {
        unsafe {
            let image = pixRead(c"test image.png".as_ptr());
            assert_eq!(pixGetWidth(image), 1000);
            assert_eq!(pixGetHeight(image), 500);
            pixFreeData(image);
        }
    }

    #[test]
    #[allow(path_statements)]
    fn defined_constants() {
        super::IFF_UNKNOWN;
        super::IFF_BMP;
    }

    #[test]
    #[allow(path_statements)]
    fn defined_functions() {
        super::boxCreateValid;
        super::boxDestroy;
        super::boxGetGeometry;
    }
}

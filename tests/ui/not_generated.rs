// The code of the generated-file tests without a marker: both lints fire.
#![warn(crushy::use_as_rename)]

use std::collections::HashMap as Map;

pub fn lookup(map: &Map<u8, u8>) -> Option<&u8> {
    map.get(&0)
}

pub mod a {
    pub mod b {
        pub mod c {
            pub mod d {
                pub fn e() {}
            }
        }
    }
}

pub fn deep() {
    a::b::c::d::e();
}

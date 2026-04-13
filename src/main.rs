const CLASS_FILE_PATH: &str = "./fixtures/Main.class";

use ruva::{
    error::RuvaError,
    parsing::{constant_pool::ConstantPool, raw::RawParser},
};
use std::fs;

fn main() -> Result<(), RuvaError> {
    let bytes = fs::read(CLASS_FILE_PATH)
        .map_err(|_| RuvaError::Message("could not read class file".into()))?;

    let mut raw = RawParser::new(&bytes);
    let class = raw.parse_class()?;
    println!("0x{:x} ;)", class.magic);
    println!("Major: {}, Minor: {}", class.major, class.minor);

    let cp = ConstantPool::new(&class.constant_pool);

    let class_name = cp.class_name(class.this_class)?;
    let super_class_name = cp.class_name(class.super_class)?;
    println!(
        "Class: {}, Super class: {}, Access Flags: {}",
        class_name, super_class_name, class.access_flags
    );

    println!("Methods:");
    for method in class.methods {
        let name = cp.utf8_string(method.name_index)?;
        let descriptor = cp.utf8_string(method.descriptor_index)?;
        println!(
            "Access Flags: {}, Name: {}, Descriptor: {}",
            method.access_flags, name, descriptor
        )
    }

    println!("Fields:");
    for field in class.fields {
        let name = cp.utf8_string(field.name_index)?;
        let descriptor = cp.utf8_string(field.descriptor_index)?;
        println!(
            "Access Flags: {}, Name: {}, Descriptor: {}",
            field.access_flags, name, descriptor
        )
    }

    println!("Attributes:");
    for attribute in class.attributes {
        let name = cp.utf8_string(attribute.attribute_name_index)?;
        println!("Name: {}, Info: {:?}", name, attribute.info);
    }

    Ok(())
}

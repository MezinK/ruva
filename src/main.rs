const CLASS_FILE_PATH: &str = "./fixtures/Main.class";

use std::fs;

use ruva::{
    error::RuvaError,
    parsing::{constant_pool::ConstantPool, raw::RawParser},
};

fn main() -> Result<(), RuvaError> {
    let bytes = fs::read(CLASS_FILE_PATH)
        .map_err(|_| RuvaError::Message("could not read class file".into()))?;

    let mut raw = RawParser::new(&bytes);
    let class = raw.parse_class()?;

    println!("{:#?}", class);

    let constant_pool = ConstantPool::new(&class.constant_pool);

    for i in 1..class.constant_pool_count {
        println!("{:#?}", constant_pool.entry(i)?)
    }

    Ok(())
}

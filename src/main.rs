const CLASS_FILE_PATH: &str = "./fixtures/Main.class";

use std::fs;

use ruva::{
    error::RuvaError,
    raw::parser::RawParser,
    runtime::{constant_pool::ConstantPool, handler::RuntimeHandler, interpreter::Interpreter},
};

fn main() -> Result<(), RuvaError> {
    let bytes = fs::read(CLASS_FILE_PATH)
        .map_err(|_| RuvaError::Message("could not read class file".into()))?;

    let mut raw = RawParser::new(&bytes);
    let class_file = raw.parse_class()?;
    let cp = ConstantPool::new(&class_file.constant_pool);

    let rh = RuntimeHandler::new(&class_file, &cp);
    let instructions = rh.get_instructions()?;

    println!("{:x?}", instructions);

    let mut interpreter = Interpreter::new(instructions, &cp);
    interpreter.run()
}

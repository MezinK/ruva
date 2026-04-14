use crate::{
    error::RuvaError,
    raw::class_file::RawClassFile,
    runtime::{
        code_attribute::CodeAttribute, constant_pool::ConstantPool, instruction::Instruction,
        parser::InstructionParser,
    },
};

pub struct RuntimeHandler<'a> {
    class_file: &'a RawClassFile,
    cp: &'a ConstantPool<'a>,
}

impl<'a> RuntimeHandler<'a> {
    pub fn new(class_file: &'a RawClassFile, cp: &'a ConstantPool) -> Self {
        RuntimeHandler { class_file, cp }
    }

    pub fn get_instructions(&self) -> Result<Vec<Vec<Instruction>>, RuvaError> {
        let methods = &self.class_file.methods;
        let mut code_attributes = Vec::new();
        for method in methods {
            for attribute in &method.attributes {
                let name = self.cp.utf8_string(attribute.name_index)?;

                if name != "Code" {
                    continue;
                }

                let code_attribute = CodeAttribute::parse(&attribute.info)?;
                code_attributes.push(code_attribute);
            }
        }

        let mut instructions = Vec::new();

        for code_attribute in code_attributes {
            let mut ip = InstructionParser::new(&code_attribute.code);
            let code_instructions = ip.parse()?;
            instructions.push(code_instructions);
        }

        Ok(instructions)
    }
}

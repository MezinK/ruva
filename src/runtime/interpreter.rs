use std::fmt;

use crate::{
    error::RuvaError,
    raw::constant_pool_info::RawConstantPoolInfo,
    runtime::{constant_pool::ConstantPool, instruction::Instruction, member_ref::MemberRef},
};

pub trait Interpretable: fmt::Debug {
    fn as_any(&self) -> &dyn std::any::Any;
}

impl Interpretable for MemberRef {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl Interpretable for String {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl Interpretable for i32 {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

pub struct Interpreter<'a> {
    instructions: Vec<Vec<Instruction>>,
    cp: &'a ConstantPool<'a>,
    stack: Vec<Box<dyn Interpretable + 'a>>,
}

impl<'a> Interpreter<'a> {
    pub fn new(instructions: Vec<Vec<Instruction>>, cp: &'a ConstantPool) -> Self {
        Interpreter {
            instructions,
            cp,
            stack: Vec::new(),
        }
    }

    pub fn run(&mut self) -> Result<(), RuvaError> {
        for instruction_set in &self.instructions {
            for instruction in instruction_set {
                match instruction {
                    Instruction::Aload0 => {
                        println!("aload_0")
                    }
                    Instruction::InvokeSpecial(method_index) => {
                        let method = self.cp.method_ref(*method_index)?;
                        println!("invokespecial: {:?}", method)
                    }
                    Instruction::InvokeVirtual(method_index) => {
                        let method = self.cp.method_ref(*method_index)?;

                        let v = self.stack.pop().ok_or(RuvaError::Message(
                            "empty stack for invokevirtual call".into(),
                        ))?;

                        let reference = self.stack.pop().ok_or(RuvaError::Message(
                            "empty stack during invokevirtual instruction".into(),
                        ))?;

                        let member_ref = reference.as_any().downcast_ref::<MemberRef>();
                        if member_ref.is_none() {
                            return Err(RuvaError::Message(
                                "expected member ref during invokrvirtual instruction".into(),
                            ));
                        }

                        let member_ref = member_ref.unwrap();
                        if member_ref.descriptor.contains(&method.class_name)
                            && method.name == "println"
                        {
                            println!("{:?}", v);
                        }
                    }
                    Instruction::GetStatic(field_index) => {
                        let field = Box::new(self.cp.field_ref(*field_index)?);
                        println!("getstatic: {:?}", field);
                        self.stack.push(field);
                    }
                    Instruction::Ldc(entry_index) => {
                        let entry = self.cp.entry(*entry_index as u16)?;
                        let interpretable: Box<dyn Interpretable> = match entry {
                            RawConstantPoolInfo::Integer { .. } => {
                                Box::new(self.cp.integer(*entry_index as u16)?)
                            }
                            RawConstantPoolInfo::Float { .. } => {
                                todo!("float not yet supported")
                            }
                            RawConstantPoolInfo::Long { .. } => {
                                todo!("long not yet supported")
                            }
                            RawConstantPoolInfo::Double { .. } => {
                                todo!("double not yet supported")
                            }
                            RawConstantPoolInfo::String { string_index } => {
                                Box::new(self.cp.utf8_string(*string_index)?)
                            }
                            other => {
                                return Err(RuvaError::UnexpectedConstantPoolType {
                                    index: *entry_index as usize,
                                    expected: "Integer, Float, Long, Double or String",
                                    actual: other.tag_name(),
                                });
                            }
                        };

                        println!("ldc: {:?}", interpretable);
                        self.stack.push(interpretable);
                    }
                    Instruction::Return => {
                        println!("return")
                    }
                }
            }
        }

        Ok(())
    }
}

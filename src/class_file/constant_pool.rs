#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RawConstantPoolInfo {
    Utf8 {
        bytes: Vec<u8>,
    },
    Integer {
        bytes: [u8; 4],
    },
    Float {
        bytes: [u8; 4],
    },
    Long {
        bytes: [u8; 8],
    },
    Double {
        bytes: [u8; 8],
    },
    Class {
        name_index: u16,
    },
    String {
        string_index: u16,
    },
    Fieldref {
        class_index: u16,
        name_and_type_index: u16,
    },
    Methodref {
        class_index: u16,
        name_and_type_index: u16,
    },
    InterfaceMethodref {
        class_index: u16,
        name_and_type_index: u16,
    },
    NameAndType {
        name_index: u16,
        descriptor_index: u16,
    },
    MethodHandle {
        reference_kind: u8,
        reference_index: u16,
    },
    MethodType {
        descriptor_index: u16,
    },
    Dynamic {
        bootstrap_method_attr_index: u16,
        name_and_type_index: u16,
    },
    InvokeDynamic {
        bootstrap_method_attr_index: u16,
        name_and_type_index: u16,
    },
    Module {
        name_index: u16,
    },
    Package {
        name_index: u16,
    },
    Unusable,
}

impl RawConstantPoolInfo {
    pub fn tag_name(&self) -> &'static str {
        match self {
            RawConstantPoolInfo::Utf8 { .. } => "Utf8",
            RawConstantPoolInfo::Integer { .. } => "Integer",
            RawConstantPoolInfo::Float { .. } => "Float",
            RawConstantPoolInfo::Long { .. } => "Long",
            RawConstantPoolInfo::Double { .. } => "Double",
            RawConstantPoolInfo::Class { .. } => "Class",
            RawConstantPoolInfo::String { .. } => "String",
            RawConstantPoolInfo::Fieldref { .. } => "Fieldref",
            RawConstantPoolInfo::Methodref { .. } => "Methodref",
            RawConstantPoolInfo::InterfaceMethodref { .. } => "InterfaceMethodref",
            RawConstantPoolInfo::NameAndType { .. } => "NameAndType",
            RawConstantPoolInfo::MethodHandle { .. } => "MethodHandle",
            RawConstantPoolInfo::MethodType { .. } => "MethodType",
            RawConstantPoolInfo::Dynamic { .. } => "Dynamic",
            RawConstantPoolInfo::InvokeDynamic { .. } => "InvokeDynamic",
            RawConstantPoolInfo::Module { .. } => "Module",
            RawConstantPoolInfo::Package { .. } => "Package",
            RawConstantPoolInfo::Unusable => "Unusable",
        }
    }
}

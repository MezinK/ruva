use core::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClassAccessFlags(u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldAccessFlags(u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MethodAccessFlags(u16);

impl ClassAccessFlags {
    pub fn new(bits: u16) -> Self {
        Self(bits)
    }

    pub fn bits(&self) -> u16 {
        self.0
    }

    pub fn is_public(&self) -> bool {
        self.0 & 0x0001 != 0
    }

    pub fn is_final(&self) -> bool {
        self.0 & 0x0010 != 0
    }

    pub fn is_super(&self) -> bool {
        self.0 & 0x0020 != 0
    }

    pub fn is_interface(&self) -> bool {
        self.0 & 0x0200 != 0
    }

    pub fn is_abstract(&self) -> bool {
        self.0 & 0x0400 != 0
    }

    pub fn is_synthetic(&self) -> bool {
        self.0 & 0x1000 != 0
    }

    pub fn is_annotation(&self) -> bool {
        self.0 & 0x2000 != 0
    }

    pub fn is_enum(&self) -> bool {
        self.0 & 0x4000 != 0
    }

    pub fn is_module(&self) -> bool {
        self.0 & 0x8000 != 0
    }
}

impl FieldAccessFlags {
    pub fn new(bits: u16) -> Self {
        Self(bits)
    }

    pub fn bits(&self) -> u16 {
        self.0
    }

    pub fn is_public(&self) -> bool {
        self.0 & 0x0001 != 0
    }

    pub fn is_private(&self) -> bool {
        self.0 & 0x0002 != 0
    }

    pub fn is_protected(&self) -> bool {
        self.0 & 0x0004 != 0
    }

    pub fn is_static(&self) -> bool {
        self.0 & 0x0008 != 0
    }

    pub fn is_final(&self) -> bool {
        self.0 & 0x0010 != 0
    }

    pub fn is_volatile(&self) -> bool {
        self.0 & 0x0040 != 0
    }

    pub fn is_transient(&self) -> bool {
        self.0 & 0x0080 != 0
    }

    pub fn is_synthetic(&self) -> bool {
        self.0 & 0x1000 != 0
    }

    pub fn is_enum(&self) -> bool {
        self.0 & 0x4000 != 0
    }
}

impl MethodAccessFlags {
    pub fn new(bits: u16) -> Self {
        Self(bits)
    }

    pub fn bits(&self) -> u16 {
        self.0
    }

    pub fn is_public(&self) -> bool {
        self.0 & 0x0001 != 0
    }

    pub fn is_private(&self) -> bool {
        self.0 & 0x0002 != 0
    }

    pub fn is_protected(&self) -> bool {
        self.0 & 0x0004 != 0
    }

    pub fn is_static(&self) -> bool {
        self.0 & 0x0008 != 0
    }

    pub fn is_final(&self) -> bool {
        self.0 & 0x0010 != 0
    }

    pub fn is_synchronized(&self) -> bool {
        self.0 & 0x0020 != 0
    }

    pub fn is_bridge(&self) -> bool {
        self.0 & 0x0040 != 0
    }

    pub fn is_varargs(&self) -> bool {
        self.0 & 0x0080 != 0
    }

    pub fn is_native(&self) -> bool {
        self.0 & 0x0100 != 0
    }

    pub fn is_abstract(&self) -> bool {
        self.0 & 0x0400 != 0
    }

    pub fn is_strict(&self) -> bool {
        self.0 & 0x0800 != 0
    }

    pub fn is_synthetic(&self) -> bool {
        self.0 & 0x1000 != 0
    }
}

fn write_flags(
    f: &mut fmt::Formatter<'_>,
    bits: u16,
    visibility: &[(u16, &str)],
    modifiers: &[(u16, &str)],
) -> fmt::Result {
    let mut first = true;
    let mut has_visibility = false;

    for (mask, name) in visibility {
        if bits & mask == 0 {
            continue;
        }

        write!(f, "{name}")?;
        first = false;
        has_visibility = true;
        break;
    }

    if !has_visibility {
        write!(f, "package-private")?;
        first = false;
    }

    for (mask, name) in modifiers {
        if bits & mask == 0 {
            continue;
        }

        if !first {
            write!(f, " ")?;
        }

        write!(f, "{name}")?;
        first = false;
    }

    Ok(())
}

impl fmt::Display for ClassAccessFlags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_flags(
            f,
            self.0,
            &[(0x0001, "public")],
            &[
                (0x0010, "final"),
                (0x0020, "super"),
                (0x0200, "interface"),
                (0x0400, "abstract"),
                (0x1000, "synthetic"),
                (0x2000, "annotation"),
                (0x4000, "enum"),
                (0x8000, "module"),
            ],
        )
    }
}

impl fmt::Display for FieldAccessFlags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_flags(
            f,
            self.0,
            &[
                (0x0001, "public"),
                (0x0002, "private"),
                (0x0004, "protected"),
            ],
            &[
                (0x0008, "static"),
                (0x0010, "final"),
                (0x0040, "volatile"),
                (0x0080, "transient"),
                (0x1000, "synthetic"),
                (0x4000, "enum"),
            ],
        )
    }
}

impl fmt::Display for MethodAccessFlags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_flags(
            f,
            self.0,
            &[
                (0x0001, "public"),
                (0x0002, "private"),
                (0x0004, "protected"),
            ],
            &[
                (0x0008, "static"),
                (0x0010, "final"),
                (0x0020, "synchronized"),
                (0x0040, "bridge"),
                (0x0080, "varargs"),
                (0x0100, "native"),
                (0x0400, "abstract"),
                (0x0800, "strict"),
                (0x1000, "synthetic"),
            ],
        )
    }
}

//! Just enough of the JVM class file format to read annotations: the constant pool, the class's annotations and each
//! method's annotations (both `RuntimeVisibleAnnotations` and `RuntimeInvisibleAnnotations`; Mixin's are invisible).

#[derive(Debug, Clone)]
pub enum Elem {
    Str(String),
    /// A class literal, as a descriptor (`Lnet/minecraft/Foo;`).
    Class(String),
    Enum(String, String),
    Const,
    Ann(Annotation),
    Array(Vec<Elem>),
}

#[derive(Debug, Clone)]
pub struct Annotation {
    /// Descriptor, e.g. `Lorg/spongepowered/asm/mixin/Mixin;`.
    pub ty: String,
    pub values: Vec<(String, Elem)>,
}

impl Annotation {
    pub fn get(&self, key: &str) -> Option<&Elem> {
        self.values.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    /// The strings of a `String` or `String[]` element.
    pub fn strings(&self, key: &str) -> Vec<String> {
        match self.get(key) {
            Some(Elem::Str(s)) => vec![s.clone()],
            Some(Elem::Array(a)) => a
                .iter()
                .filter_map(|e| {
                    if let Elem::Str(s) = e {
                        Some(s.clone())
                    } else {
                        None
                    }
                })
                .collect(),
            _ => vec![],
        }
    }

    pub fn annotations(&self, key: &str) -> Vec<&Annotation> {
        match self.get(key) {
            Some(Elem::Ann(a)) => vec![a],
            Some(Elem::Array(arr)) => arr
                .iter()
                .filter_map(|e| if let Elem::Ann(a) = e { Some(a) } else { None })
                .collect(),
            _ => vec![],
        }
    }
}

#[derive(Debug, Clone)]
pub struct Method {
    pub name: String,
    pub desc: String,
    pub annotations: Vec<Annotation>,
}

#[derive(Debug, Clone)]
pub struct ClassInfo {
    pub name: String,
    pub annotations: Vec<Annotation>,
    pub methods: Vec<Method>,
}

#[derive(Clone)]
enum Cp {
    Empty,
    Utf8(String),
    Class(u16),
    Other,
}

struct Reader<'a> {
    b: &'a [u8],
    p: usize,
}

impl<'a> Reader<'a> {
    fn u1(&mut self) -> Option<u8> {
        let v = *self.b.get(self.p)?;
        self.p += 1;
        Some(v)
    }
    fn u2(&mut self) -> Option<u16> {
        let s = self.b.get(self.p..self.p + 2)?;
        self.p += 2;
        Some(u16::from_be_bytes([s[0], s[1]]))
    }
    fn u4(&mut self) -> Option<u32> {
        let s = self.b.get(self.p..self.p + 4)?;
        self.p += 4;
        Some(u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
    }
    fn skip(&mut self, n: usize) -> Option<()> {
        if self.p + n > self.b.len() {
            return None;
        }
        self.p += n;
        Some(())
    }
    fn bytes(&mut self, n: usize) -> Option<&'a [u8]> {
        let s = self.b.get(self.p..self.p + n)?;
        self.p += n;
        Some(s)
    }
}

/// Modified UTF-8 is close enough to UTF-8 for names; lossy is fine here.
fn utf8(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

pub fn parse(bytes: &[u8]) -> Option<ClassInfo> {
    let mut r = Reader { b: bytes, p: 0 };
    if r.u4()? != 0xCAFEBABE {
        return None;
    }
    r.skip(4)?;
    let count = r.u2()? as usize;
    let mut cp = vec![Cp::Empty; count.max(1)];
    let mut i = 1;
    while i < count {
        let tag = r.u1()?;
        match tag {
            1 => {
                let len = r.u2()? as usize;
                cp[i] = Cp::Utf8(utf8(r.bytes(len)?));
            }
            7 => cp[i] = Cp::Class(r.u2()?),
            8 | 16 | 19 | 20 => {
                r.skip(2)?;
                cp[i] = Cp::Other;
            }
            3 | 4 | 9 | 10 | 11 | 12 | 17 | 18 => {
                r.skip(4)?;
                cp[i] = Cp::Other;
            }
            5 | 6 => {
                r.skip(8)?;
                cp[i] = Cp::Other;
                i += 1;
            }
            15 => {
                r.skip(3)?;
                cp[i] = Cp::Other;
            }
            _ => return None,
        }
        i += 1;
    }
    let utf = |idx: u16| -> String {
        match cp.get(idx as usize) {
            Some(Cp::Utf8(s)) => s.clone(),
            _ => String::new(),
        }
    };
    r.skip(2)?; // access
    let this = r.u2()?;
    let name = match cp.get(this as usize) {
        Some(Cp::Class(n)) => utf(*n),
        _ => String::new(),
    };
    r.skip(2)?; // super
    let ifaces = r.u2()? as usize;
    r.skip(ifaces * 2)?;
    // fields
    let fields = r.u2()?;
    for _ in 0..fields {
        r.skip(6)?;
        skip_attributes(&mut r)?;
    }
    let mut methods = Vec::new();
    let mcount = r.u2()?;
    for _ in 0..mcount {
        r.skip(2)?;
        let mname = utf(r.u2()?);
        let mdesc = utf(r.u2()?);
        let annotations = read_attributes(&mut r, &utf)?;
        methods.push(Method {
            name: mname,
            desc: mdesc,
            annotations,
        });
    }
    let annotations = read_attributes(&mut r, &utf)?;
    Some(ClassInfo {
        name,
        annotations,
        methods,
    })
}

fn skip_attributes(r: &mut Reader) -> Option<()> {
    let n = r.u2()?;
    for _ in 0..n {
        r.skip(2)?;
        let len = r.u4()? as usize;
        r.skip(len)?;
    }
    Some(())
}

fn read_attributes(r: &mut Reader, utf: &dyn Fn(u16) -> String) -> Option<Vec<Annotation>> {
    let n = r.u2()?;
    let mut out = Vec::new();
    for _ in 0..n {
        let aname = utf(r.u2()?);
        let len = r.u4()? as usize;
        let body = r.bytes(len)?;
        if aname == "RuntimeInvisibleAnnotations" || aname == "RuntimeVisibleAnnotations" {
            let mut br = Reader { b: body, p: 0 };
            if let Some(count) = br.u2() {
                for _ in 0..count {
                    match read_annotation(&mut br, utf, 0) {
                        Some(a) => out.push(a),
                        None => break,
                    }
                }
            }
        }
    }
    Some(out)
}

fn read_annotation(r: &mut Reader, utf: &dyn Fn(u16) -> String, depth: u32) -> Option<Annotation> {
    if depth > 8 {
        return None;
    }
    let ty = utf(r.u2()?);
    let pairs = r.u2()?;
    let mut values = Vec::with_capacity(pairs as usize);
    for _ in 0..pairs {
        let key = utf(r.u2()?);
        let v = read_elem(r, utf, depth)?;
        values.push((key, v));
    }
    Some(Annotation { ty, values })
}

fn read_elem(r: &mut Reader, utf: &dyn Fn(u16) -> String, depth: u32) -> Option<Elem> {
    let tag = r.u1()?;
    Some(match tag {
        b's' => Elem::Str(utf(r.u2()?)),
        b'B' | b'C' | b'D' | b'F' | b'I' | b'J' | b'S' | b'Z' => {
            r.skip(2)?;
            Elem::Const
        }
        b'e' => {
            let t = utf(r.u2()?);
            let c = utf(r.u2()?);
            Elem::Enum(t, c)
        }
        b'c' => Elem::Class(utf(r.u2()?)),
        b'@' => Elem::Ann(read_annotation(r, utf, depth + 1)?),
        b'[' => {
            let n = r.u2()?;
            let mut v = Vec::with_capacity(n as usize);
            for _ in 0..n {
                v.push(read_elem(r, utf, depth + 1)?);
            }
            Elem::Array(v)
        }
        _ => return None,
    })
}

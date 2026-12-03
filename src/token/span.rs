#[derive(Clone, Copy, Debug)]
pub struct Span {
    pub start: u32,
    pub end: u32
}

impl Span {
    fn new(start: u32, end: u32) -> Self {
        Self { start, end }
    }

    pub fn slice<'a>(&self, src: &'a str) -> &'a str {
        &src[self.start as usize .. self.end as usize]
    } 
}

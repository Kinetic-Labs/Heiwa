pub trait App {
    fn new() -> Self;
    fn run(&self);
}

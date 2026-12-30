#[derive(paperplane_macros::States)]
enum Signup<T> { Name, Data(std::marker::PhantomData<T>) }

fn main() {}

/// Everything widgets can read. Background tasks fill this in; rendering never
/// touches the network.
pub struct Data {
    pub date: String,
    pub weather: Option<Weather>,
    pub message: String,
}

#[derive(Clone)]
pub struct Weather {
    pub place: String,
    pub temp: i32,
    pub summary: String,
    pub days: Vec<Day>,
}

#[derive(Clone)]
pub struct Day {
    pub name: String,
    pub high: i32,
    pub low: i32,
}

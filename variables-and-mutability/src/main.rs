const TOUCHDOWN_POINTS: i32 = 6;

fn main() {
    let season: &str = "Winter";
    let mut _points_scored: i32 = 28;
    _points_scored = 35;
    let _event_time = "06:00";
    let event_time: i32 = 6;

    println!("{season} {1} {_points_scored} {0}", event_time, TOUCHDOWN_POINTS);
}

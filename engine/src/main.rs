/// Carp UCI Chess Engine by Andrea Sgobbi
///
/// This is a didactic chess engine for both approaching chess programming and learning to code
/// in Rust.

fn main() {
    sweep::start_signal_trigger().expect("cannot start the sweep signal trigger");

    if std::env::args().nth(1).as_deref() == Some("bench") {
        match std::env::args().nth(2).as_deref() {
            Some(arg) => engine::bench::run_benchmark(arg.parse().unwrap()),
            None => engine::bench::run_benchmark(13),
        }

        return;
    }

    if std::env::args().nth(1).as_deref() == Some("selfplay") {
        let arg = |i: usize| -> String {
            std::env::args()
                .nth(i)
                .expect("selfplay takes hash_mb, moves, and nodes")
        };
        engine::bench::run_selfplay(
            arg(2).parse().expect("hash_mb is a number"),
            arg(3).parse().expect("moves is a number"),
            arg(4).parse().expect("nodes is a number"),
        );

        return;
    }

    engine::uci::UCIReader::default().run();
}

fn main() -> anyhow::Result<()> {
    let args = std::env::args().skip(1);
    d4_downloader::Cli::run(args)
}

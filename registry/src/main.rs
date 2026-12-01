//! `cargo run`: the registry on `http://localhost:3000` (`PORT` on Heroku). With
//! `NUAGE_URL` and `NUAGE_TOKEN`, its data is kept in Nuage DB; without them, in memory.

fn main() -> std::io::Result<()> {
    rythme_registry::server::run()
}

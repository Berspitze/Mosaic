# Building
```bash
git clone git@github.com:Berspitze/Mosaic.git
cd Mosaic
cargo run --release
```










# Testing
```bash
cargo build --profile profiling
samply record ./target/profiling/my_app

# unit test
cargo test --profile profiling --lib --no-run
samply record ./target/profiling/deps/my_app-<hash> my_module::tests::my_test --exact --test-threads=1
```









# Entry Format
Supports:
- id
- Entry Type:
    - video: video length
    - image:
    - directory: stores subentry count
- Tags
- Origin: who made the media
- Date Added
- Views path 365 days
- file size

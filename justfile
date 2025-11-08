build:
        cargo build
release-build:
        cargo build --release
place: build
        cp target/debug/libmicroscope.so lua/microscope.so
place-release: release-build
        cp target/release/libmicroscope.so lua/microscope.so

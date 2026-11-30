generate_data:
    cargo run --bin data_generator -- --size 1000000 --seed 89898989

haversine_calculate:
    cargo run --bin haversine_calculate -- --coordinates data_1000000_haversine.json --answers data_1000000_answers

haversine_calculate_release:
    cargo run --release --bin haversine_calculate -- --coordinates data_1000000_haversine.json --answers data_1000000_answers

parse_json:
    cargo run --bin parse_json -- --file data_1000000_haversine.json

test:
    cargo test

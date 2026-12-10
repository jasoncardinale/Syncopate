# Syncopate

A rudimentary peer-to-peer audio streaming service for instructional use.

## Listen

```sh
cargo run -- audio receive 100.x.y.z:9001
```

## Send

```sh
# Play a three-second test tone on the listener’s computer
cargo run -- audio send 100.x.y.z:9001

# Stream your mic or audio interface until you press Ctrl+C
cargo run -- audio stream 100.x.y.z:9001
```

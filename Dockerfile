FROM alpine:edge AS figure-out-wasm-bindgen-version

RUN echo "http://cdn.alpinelinux.org/edge/testing" >> /etc/apk/repositories
RUN apk add fq
COPY Cargo.lock .
RUN fq -r '.package | grep_by(.name == "wasm-bindgen").version' Cargo.lock > /wasm-bindgen-ver

# ===

FROM alpine:edge AS wasm-bindgen

RUN apk add cargo
COPY --from=figure-out-wasm-bindgen-version /wasm-bindgen-ver /tmp/
RUN cargo install wasm-bindgen-cli --version $(cat /tmp/wasm-bindgen-ver)

# ===

FROM alpine:edge AS builder

RUN apk add --no-cache cargo openssl-dev sqlite-dev wasm-pack rust-wasm cmd:wasm-ld lld git
COPY --from=wasm-bindgen /root/.cargo/bin/wasm-bindgen /usr/bin/wasm-bindgen
WORKDIR /src

COPY Cargo.* .
COPY common/Cargo.toml common/
COPY client/Cargo.toml client/

RUN mkdir src && echo 'fn main() {}' > src/main.rs
RUN mkdir common/src && echo '' > common/src/lib.rs
RUN mkdir client/src && echo '' > client/src/lib.rs

RUN --mount=type=cache,target=/src/target/ \
    --mount=type=cache,target=/root/.cargo \
    cargo fetch

COPY . .

RUN --mount=type=cache,target=/src/target/ \
    --mount=type=cache,target=/root/.cargo \
    cd client && cargo build --release --target wasm32-unknown-unknown
RUN --mount=type=cache,target=/src/target/ \
    --mount=type=cache,target=/root/.cargo \
    cd client && wasm-pack build --target web
RUN --mount=type=cache,target=/src/target/ \
    --mount=type=cache,target=/root/.cargo \
    RUSTFLAGS="-Clink-arg=-fuse-ld=lld" \
    cargo build --release
RUN --mount=type=cache,target=/src/target/ \
    cp /src/target/release/pkpic-spotter-rust /

# ===

FROM alpine:edge

RUN apk upgrade --no-cache -Ua
RUN apk add --no-cache ca-certificates libgcc sqlite-libs tzdata

COPY --from=builder /pkpic-spotter-rust /bin/pkpic-spotter

CMD ["pkpic-spotter", "serve"]

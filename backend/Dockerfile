# this build the frontend from ../frontend for a "production" use. you can still use node on your dev environment to have hot reload.
# this dockerfile should be run by docker-compose at the root of the project to access both /backend and /frontend.

FROM node:slim as client-builder
WORKDIR /client-builder
# install dependencies in a previous layer to cache it more often
COPY ./frontend/package*.json ./
RUN npm install
# build the frontend
COPY ./frontend .
RUN npm run build


FROM rust:1.91 AS rust-builder
WORKDIR /usr/src/server
# this allow to cache rust deps build.
RUN mkdir -p  src/bin && echo "fn main() {}" > src/bin/dummy.rs
COPY ./backend/Cargo.toml .
RUN cargo build --release
RUN rm src/bin/dummy.rs

# here we copy our real code and install it in the filesystem
COPY ./backend/ .
RUN cargo install --path .

# production image
FROM debian:trixie-slim
WORKDIR /app

# dev debug deps :
RUN apt update && apt install iputils-ping nmap -y

# copy the executable we need in the debian small image, to avoid having all rust deps (2GB) in final image.
COPY --from=rust-builder /usr/local/cargo/bin/server .
COPY --from=client-builder /client-builder/build/ ./static


EXPOSE 3000
# by default we run the server, see docker-compose-rust.yaml for agent mode.
ENTRYPOINT ["/app/server"]

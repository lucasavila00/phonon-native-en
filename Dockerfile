# The image of the server, for Linux x86-64. `cargo build --release` builds the server first: this file
# compiles nothing.
FROM alpine:3.23@sha256:469c9ea410b9215eaee7976ba6c0639039b444be8e5d638f7abbada189971eb2 AS folder
RUN install -d -o 1000 -g 1000 /voices

FROM scratch
COPY --from=folder --chown=1000:1000 /voices /voices
COPY LICENSE target/x86_64-unknown-linux-musl/release/phonon-native-en /
# GitHub links the package of the image to this repository.
LABEL org.opencontainers.image.source=https://github.com/lucasavila00/phonon-native-en
USER 1000:1000
VOLUME /voices
EXPOSE 8080
ENTRYPOINT ["/phonon-native-en"]
CMD ["0.0.0.0:8080", "/voices"]

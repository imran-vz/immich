FROM ghcr.io/immich-app/base-server-dev:202612172100@sha256:b875868fe826e9259ebd17e71865b53e4853a4e956f1fe2c41c67245d23536b0 AS builder
ENV COREPACK_ENABLE_DOWNLOAD_PROMPT=0 \
  CI=1 \
  COREPACK_HOME=/tmp \
  PNPM_HOME=/buildcache/pnpm-store \
  PATH="/buildcache/pnpm-store:$PATH"

RUN npm install --global corepack@latest && \
  corepack enable pnpm && \
  pnpm config set store-dir "$PNPM_HOME"

WORKDIR /usr/src/app

COPY package.json pnpm-lock.yaml pnpm-workspace.yaml .pnpmfile.cjs ./

FROM builder AS sdk

COPY ./packages/sdk/package.json ./packages/sdk/package.json
RUN --mount=type=cache,id=pnpm,target=/buildcache/pnpm-store pnpm --filter @immich/sdk install --frozen-lockfile

COPY ./packages/sdk ./packages/sdk/
RUN --mount=type=cache,id=pnpm,target=/buildcache/pnpm-store pnpm --filter @immich/sdk build

FROM sdk AS plugin-sdk

COPY ./packages/plugin-sdk/package.json ./packages/plugin-sdk/package.json
RUN --mount=type=cache,id=pnpm,target=/buildcache/pnpm-store pnpm --filter @immich/plugin-sdk install --frozen-lockfile

COPY ./packages/plugin-sdk ./packages/plugin-sdk/
RUN --mount=type=cache,id=pnpm,target=/buildcache/pnpm-store pnpm --filter @immich/plugin-sdk build

FROM ghcr.io/immich-app/base-server-dev:202612172100@sha256:b875868fe826e9259ebd17e71865b53e4853a4e956f1fe2c41c67245d23536b0 AS rust

COPY --from=ghcr.io/jdx/mise:2026.12.10@sha256:0749d41c00102a3ae7030fd96789974dab72838b69d013541c651a77b38045ed /usr/local/bin/mise /usr/local/bin/mise
COPY ./mise.toml ./mise.lock /usr/src/app/
COPY ./native/mise.toml /usr/src/app/native/
ENV MISE_TRUSTED_CONFIG_PATHS=/usr/src/app/mise.toml:/usr/src/app/native/mise.toml \
  RUSTUP_HOME=/usr/local/rustup \
  CARGO_HOME=/usr/local/cargo
RUN mise --cd /usr/src/app/native install --locked rust conda:nasm

FROM builder AS turbojpeg

ARG LIBJPEG_TURBO_VERSION=3.2.0
ARG LIBJPEG_TURBO_SHA256=6f30092cef9fb839779646608f4ee14ae3cbac989c47fa05e841b0841f09878e

RUN mkdir -p /tmp/libjpeg-turbo && \
  wget -q -O /tmp/libjpeg-turbo.tgz "https://github.com/libjpeg-turbo/libjpeg-turbo/releases/download/${LIBJPEG_TURBO_VERSION}/libjpeg-turbo-${LIBJPEG_TURBO_VERSION}.tar.gz" && \
  echo "${LIBJPEG_TURBO_SHA256}  /tmp/libjpeg-turbo.tgz" | sha256sum -c - && \
  tar -xzf /tmp/libjpeg-turbo.tgz -C /tmp/libjpeg-turbo --strip-components=1 && \
  cmake -S /tmp/libjpeg-turbo -B /tmp/libjpeg-turbo/build -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX=/opt/turbojpeg -DCMAKE_INSTALL_LIBDIR=lib -DENABLE_STATIC=OFF && \
  cmake --build /tmp/libjpeg-turbo/build --target install -j"$(nproc)" && \
  rm -rf /opt/turbojpeg/lib/libjpeg.* /opt/turbojpeg/lib/pkgconfig/libjpeg.pc

FROM rust AS server-rs

ARG TARGETPLATFORM

COPY --from=turbojpeg /opt/turbojpeg /opt/turbojpeg
ENV PATH=/usr/local/cargo/bin:$PATH \
  TURBOJPEG_SOURCE=pkg-config \
  PKG_CONFIG_PATH=/opt/turbojpeg/lib/pkgconfig:/usr/local/lib/pkgconfig
WORKDIR /usr/src/app

COPY ./open-api/immich-openapi-specs.json ./open-api/immich-openapi-specs.json
COPY ./server/src/schema/migrations/ORDER ./server/src/schema/migrations/ORDER
COPY ./server/helmet.json ./server/helmet.json
COPY ./native ./native/
COPY ./server-rs ./server-rs/

RUN --mount=type=cache,id=cargo-registry,target=/usr/local/cargo/registry \
  --mount=type=cache,id=cargo-git,target=/usr/local/cargo/git \
  --mount=type=cache,id=server-rs-target-${TARGETPLATFORM},target=/usr/src/app/server-rs/target \
  cd server-rs && \
  cargo build --release --locked -p immich-cli && \
  cp target/release/immich /output-immich

FROM builder AS onnxruntime

ARG TARGETPLATFORM
ARG ONNXRUNTIME_VERSION=1.31.1

RUN case "${TARGETPLATFORM}" in \
    linux/arm64) arch=aarch64 && sha=5317505e2da99be65f8e2775ba3c2afd6d2961fd78aba1bd8f56159f48820c78 ;; \
    *) arch=x64 && sha=c849e36a1ef3e22d4ff217b9d1ce4a3cf5b9467b975610913ae959ad5b16bdc9 ;; \
  esac && \
  wget -q -O /tmp/onnxruntime.tgz "https://github.com/microsoft/onnxruntime/releases/download/v${ONNXRUNTIME_VERSION}/onnxruntime-linux-${arch}-${ONNXRUNTIME_VERSION}.tgz" && \
  echo "${sha}  /tmp/onnxruntime.tgz" | sha256sum -c - && \
  tar -xzf /tmp/onnxruntime.tgz -C /tmp && \
  mkdir -p /output-onnxruntime && \
  cp -a /tmp/onnxruntime-linux-${arch}-${ONNXRUNTIME_VERSION}/lib/libonnxruntime.so* /output-onnxruntime/

FROM builder AS exiftool

RUN version="$(grep -m1 -oE '^  exiftool-vendored\.pl@[0-9.]+:' pnpm-lock.yaml | sed -E 's/.*@([0-9.]+):/\1/')" && \
  test -n "$version" && \
  mkdir -p /tmp/exiftool && cd /tmp/exiftool && \
  npm pack --silent "exiftool-vendored.pl@${version}" && \
  tar -xzf exiftool-vendored.pl-*.tgz && \
  mv package/bin /output-exiftool && \
  geotz="$(grep -m1 -oE '^  geo-tz@[0-9.]+:' /usr/src/app/pnpm-lock.yaml | sed -E 's/.*@([0-9.]+):/\1/')" && \
  test -n "$geotz" && \
  mkdir -p /tmp/geotz && cd /tmp/geotz && \
  npm pack --silent "geo-tz@${geotz}" && \
  tar -xzf geo-tz-*.tgz && \
  mkdir -p /output-geotz && \
  cp package/data/timezones-1970.geojson.geo.dat package/data/timezones-1970.geojson.index.json /output-geotz/

FROM sdk AS web

COPY ./web/package.json ./web/package.json
RUN --mount=type=cache,id=pnpm,target=/buildcache/pnpm-store pnpm --filter immich-web install --frozen-lockfile

COPY ./i18n ./i18n/
COPY ./web ./web/

ARG BUILD_ID
ENV IMMICH_BUILD=${BUILD_ID}

RUN --mount=type=cache,id=pnpm,target=/buildcache/pnpm-store pnpm --filter immich-web build

FROM sdk AS cli

COPY ./packages/cli/package.json ./packages/cli/package.json
RUN --mount=type=cache,id=pnpm,target=/buildcache/pnpm-store pnpm --filter @immich/cli install --frozen-lockfile

COPY ./packages/cli ./packages/cli/
RUN --mount=type=cache,id=pnpm,target=/buildcache/pnpm-store \
  pnpm --filter @immich/cli build && \
  pnpm --filter @immich/cli --prod --no-optional deploy /output/cli-pruned

FROM plugin-sdk AS plugins

ARG TARGETPLATFORM

COPY --from=ghcr.io/jdx/mise:2026.12.10@sha256:0749d41c00102a3ae7030fd96789974dab72838b69d013541c651a77b38045ed /usr/local/bin/mise /usr/local/bin/mise

COPY ./mise.toml ./mise.toml
COPY ./mise.lock ./mise.lock
COPY ./.mise ./.mise
COPY ./packages/plugin-core/mise.toml ./packages/plugin-core/
ENV MISE_TRUSTED_CONFIG_PATHS=/usr/src/app/mise.toml
ENV MISE_DATA_DIR=/buildcache/mise
ENV MISE_DISABLE_TOOLS=flutter,rust
RUN --mount=type=cache,id=mise-tools-${TARGETPLATFORM},target=/buildcache/mise \
  mise install --locked
COPY ./packages/plugin-core ./packages/plugin-core/

RUN --mount=type=cache,id=pnpm,target=/buildcache/pnpm-store \
  --mount=type=cache,id=mise-tools-${TARGETPLATFORM},target=/buildcache/mise \
  mise //:plugins

FROM ghcr.io/immich-app/base-server-prod:202612172100@sha256:f3542eadee2f9e1d3dfc5358c4493b87339409d71d781ccaceadfbc3528dc4e1

WORKDIR /usr/src/app
ENV NVIDIA_DRIVER_CAPABILITIES=all \
  NVIDIA_VISIBLE_DEVICES=all \
  IMMICH_ML_EMBEDDED=false \
  ORT_DYLIB_PATH=/usr/local/lib/onnxruntime/libonnxruntime.so

COPY --from=exiftool /output-exiftool /usr/local/lib/exiftool
COPY --from=exiftool /output-geotz /build/geo-tz
RUN ln -s /usr/local/lib/exiftool/exiftool /usr/local/bin/exiftool
COPY --from=server-rs /output-immich /usr/local/bin/immich
COPY --from=onnxruntime /output-onnxruntime/ /usr/local/lib/onnxruntime/
COPY --from=turbojpeg /opt/turbojpeg/lib/ /usr/local/lib/
RUN ldconfig
COPY --from=web /usr/src/app/web/build /build/www
COPY --from=cli /output/cli-pruned ./cli
COPY --from=plugins /usr/src/app/packages/plugin-core/dist /build/plugins/immich-plugin-core/dist
COPY --from=plugins /usr/src/app/packages/plugin-core/manifest.json /build/plugins/immich-plugin-core/manifest.json
COPY ./open-api/immich-openapi-specs.json /usr/src/app/open-api/immich-openapi-specs.json
COPY ./server/src/schema/migrations/ORDER /usr/src/app/server/src/schema/migrations/ORDER
COPY ./server/helmet.json /usr/src/app/server/helmet.json
COPY ./server-rs/docker/bin/ /usr/src/app/server/bin/
COPY LICENSE /licenses/LICENSE.txt
COPY LICENSE /LICENSE

ENV PATH="${PATH}:/usr/src/app/server/bin"

ARG BUILD_ID
ARG BUILD_IMAGE
ARG BUILD_SOURCE_REF
ARG BUILD_SOURCE_COMMIT

ENV IMMICH_BUILD=${BUILD_ID}
ENV IMMICH_BUILD_URL=https://github.com/immich-app/immich/actions/runs/${BUILD_ID}
ENV IMMICH_BUILD_IMAGE=${BUILD_IMAGE}
ENV IMMICH_BUILD_IMAGE_URL=https://github.com/immich-app/immich/pkgs/container/immich-server
ENV IMMICH_REPOSITORY=immich-app/immich
ENV IMMICH_REPOSITORY_URL=https://github.com/immich-app/immich
ENV IMMICH_SOURCE_REF=${BUILD_SOURCE_REF}
ENV IMMICH_SOURCE_COMMIT=${BUILD_SOURCE_COMMIT}
ENV IMMICH_SOURCE_URL=https://github.com/immich-app/immich/commit/${BUILD_SOURCE_COMMIT}


VOLUME /data
EXPOSE 2283
ENTRYPOINT ["tini", "--", "/bin/bash", "-c"]
CMD ["start.sh"]

HEALTHCHECK CMD immich-healthcheck

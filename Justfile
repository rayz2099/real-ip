set positional-arguments
set dotenv-load := true

image_name := "real-ip"
repo_url := "docker-registry.internal.linran.top"
local_image := image_name + ":local"

help:
  @just --list --unsorted

clean:
  cargo clean

build-release:
  cargo build --release

build: build-release

build-image:
  docker build -t {{local_image}} .

publish-image:
  # 为什么版本只从 Cargo.toml 解析:
  # 镜像 tag 必须和 crate 版本一致, 避免手工传参造成发布物不可追溯。
  version="$(cargo metadata --no-deps --format-version 1 | python3 -c 'import json, sys; data=json.load(sys.stdin); print(data["packages"][0]["version"])')" && \
    remote_image="{{repo_url}}/{{image_name}}:${version}" && \
    docker tag {{local_image}} "${remote_image}" && \
    docker push "${remote_image}"

alias b := build

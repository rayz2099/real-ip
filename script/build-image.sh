#!/usr/bin/env bash
set -euo pipefail

readonly ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

# 为什么把镜像目标收敛到脚本常量:
# 发布入口需要和 Cargo.toml 版本绑定, 避免本地 tag 与远端 repository 漂移。
readonly LOCAL_IMAGE="real-ip:local"
readonly REMOTE_IMAGE_REPOSITORY="docker-registry.internal.linran.top/real-ip"

resolve_version() {
  cargo metadata \
    --manifest-path "${ROOT_DIR}/Cargo.toml" \
    --no-deps \
    --format-version 1 |
    python3 -c 'import json, sys; data=json.load(sys.stdin); print(data["packages"][0]["version"])'
}

main() {
  local version
  local remote_image

  version="$(resolve_version)"
  remote_image="${REMOTE_IMAGE_REPOSITORY}:${version}"

  printf '[build-image] version=%s\n' "${version}"
  printf '[build-image] local_image=%s\n' "${LOCAL_IMAGE}"
  printf '[build-image] remote_image=%s\n' "${remote_image}"

  cd "${ROOT_DIR}"

  docker build -t "${LOCAL_IMAGE}" .
  docker tag "${LOCAL_IMAGE}" "${remote_image}"
  docker push "${remote_image}"
}

main "$@"

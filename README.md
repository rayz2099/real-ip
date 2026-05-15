# real-ip

`real-ip` 是一个极简 HTTP 服务, 用来返回访问者 IP, 行为类似:

```bash
curl http://127.0.0.1:3000/
```

默认优先级:

```text
CF-Connecting-IP > TCP peer_addr > X-Real-IP > X-Forwarded-For
```

## Cloudflared 说明

部署在 Cloudflared 后面时, Rust 服务无法从 TCP 握手拿到真实访问者 IP。原因是 origin 侧看到的是 `cloudflared` 进程到本地服务的连接, 类似后端服务只看到反向代理的 TCP peer。

HTTP 场景下真实访问者 IP 应使用 Cloudflare 注入的 `CF-Connecting-IP`。因此本服务把 `CF-Connecting-IP` 放在最高优先级。

## 本地运行

```bash
cargo run
```

```bash
curl http://127.0.0.1:3000/
curl http://127.0.0.1:3000/json
curl -H 'CF-Connecting-IP: 1.2.3.4' http://127.0.0.1:3000/
```

浏览器访问 `/` 返回 HTML 页面。CLI 或 `Accept: */*` 访问 `/` 返回纯文本 IP。

可用端点:

```text
/
/ip
/ua
/lang
/encoding
/mime
/forwarded
/all
/all.json
/json
/health
```

可选配置:

```bash
HOST=0.0.0.0 PORT=3000 cargo run
```

## Docker

本地构建运行:

```bash
docker compose up --build
```

镜像使用 musl 静态编译, runtime 基于 `scratch`, 只包含服务 binary 和 healthcheck binary。

构建并推送远端镜像:

```bash
bash script/build-image.sh
```

远端镜像 repository 固定为:

```text
docker-registry.internal.linran.top/real-ip
```

镜像 tag 来自 `Cargo.toml` 的 `package.version`。

## 安全边界

`CF-Connecting-IP` 是 HTTP header。服务公网直连时, 普通客户端可以伪造该 header。

生产部署建议只通过 Cloudflared 暴露 origin, 或在上游网络层限制只有可信代理能访问该服务。

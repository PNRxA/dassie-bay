# Hosting a bay

`dassie-server` is one program and one save file. Get it in one of these ways:
- `scripts/server.sh --release` builds and runs it from a checkout. The program ends up at `target/release/dassie-server`.
- Published releases carry it for Linux, Windows and macOS, once there are any.
- The `Dockerfile` makes an image (below).

Hosting from inside the game needs none of this.

## Options
| Option | Variable | Default | |
|---|---|---|---|
| `--name` | `DASSIE_NAME` | `Dassie Bay` | Name of the bay |
| `--password` | `DASSIE_PASSWORD` | none | Players need it to join. Prefer the variable: other users of the computer can see command lines |
| `--host` | `DASSIE_HOST` | `0.0.0.0` | Address to listen on; `::` for IPv6 |
| `--port`, `-p` | `DASSIE_PORT` | `7345` | TCP port |
| `--db` | `DASSIE_DB` | `dassie-bay.db` | The save file, made if missing |
| `--max-players` | `DASSIE_MAX_PLAYERS` | `16` | 1 to 200 |
| `--never-pause` | `DASSIE_NEVER_PAUSE=true` | off | Let time pass while nobody is online |

`RUST_LOG=debug` logs more. Ctrl-C or SIGTERM saves and closes.

## Docker
```sh
docker build -t dassie-server .
docker run -d --name bay --restart unless-stopped -p 7345:7345 -v dassie-bay:/data \
  -e DASSIE_NAME="Our Bay" -e DASSIE_PASSWORD="a good password" dassie-server
```
The save lives in the `/data` volume. The server runs as user 10001 without privileges; if you mount a folder instead of a named volume,
make it writable for that user (`chown 10001 folder`). The health check connects to the port every 30 seconds.

A tagged release also publishes an image for amd64 and arm64, as `ghcr.io/<owner>/<repository>-server`.

## On the internet: wss:// through a reverse proxy
Plain `ws://` sends the bay password and each player's key unencrypted. That key is what identifies a player in every bay, so use TLS
outside a home network. The server speaks no TLS itself. Put it behind a proxy, and keep its own port private with `--host 127.0.0.1`
(or `-p 127.0.0.1:7345:7345` for Docker).

The certificate must come from a public authority such as Let's Encrypt; the game does not accept self-signed ones.

Caddy fetches the certificate by itself:
```
bay.example.org {
	reverse_proxy 127.0.0.1:7345
}
```

nginx, inside a `server` block that already has its certificate:
```nginx
location / {
    proxy_pass http://127.0.0.1:7345;
    proxy_http_version 1.1;
    proxy_set_header Upgrade $http_upgrade;
    proxy_set_header Connection "upgrade";
    proxy_set_header Host $host;
}
```
Players then join `wss://bay.example.org`. The scheme matters: a bare name means unencrypted `ws://` on port 7345.

## systemd
```ini
[Unit]
Description=Dassie Bay
After=network-online.target
Wants=network-online.target

[Service]
ExecStart=/usr/local/bin/dassie-server --host 127.0.0.1 --name "Our Bay"
EnvironmentFile=-/etc/dassie-bay.env
DynamicUser=yes
StateDirectory=dassie-bay
WorkingDirectory=/var/lib/dassie-bay
Restart=on-failure

[Install]
WantedBy=multi-user.target
```
Put `DASSIE_PASSWORD=...` in `/etc/dassie-bay.env`, readable by root only.

## Saves and backups
The bay saves every minute and when it closes. The save is an SQLite database that the server holds locked while it runs, with recent
changes in `dassie-bay.db-wal` beside it. To back up, stop the server, copy the file, and start it again. With Docker:
```sh
docker stop bay
docker run --rm -v dassie-bay:/data -v "$PWD":/backup alpine cp /data/dassie-bay.db /backup/
docker start bay
```

To move a bay you hosted from the game to a server, copy its file from the game's `saves` folder: on Linux
`~/.local/share/dassie-bay/saves`, on Windows `%APPDATA%\dassie-bay\saves`, on macOS `~/Library/Application Support/dassie-bay/saves`.
`profile.json` in the folder above holds your player key. Keep it private, and take it along when you change computers: without it a bay
sees a new player.

## Updating
Stop the server, back up, replace the program or image, start it. Players whose game speaks a different version of the network protocol are
told so when they join.

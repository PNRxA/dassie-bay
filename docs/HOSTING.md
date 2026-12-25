# Hosting a bay

`dassie-server` is one program and one save file. Get it in one of these ways:
- `scripts/server.sh --release` builds and runs it from a checkout. The program ends up at `target/release/dassie-server`.
- Published releases carry it for Linux, Windows and macOS 11 or later, once there are any.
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
| `--never-pause` | `DASSIE_NEVER_PAUSE=1` | off | Let time pass while nobody is online |
| `--max-per-address` | `DASSIE_MAX_PER_ADDRESS` | `8` | Players from one internet address at a time |
| `--trusted-proxy` | `DASSIE_TRUSTED_PROXY` | none | Addresses of your reverse proxy, see [below](#who-may-come-in) |
| `--lilypad-server` | `LILYPAD_SERVER` | none | Lets friends join with a code, see [below](#joining-with-a-code) |
| `--lilypad-identity` | `LILYPAD_IDENTITY` | `<save file>.lilypad.key` | The key file that keeps the code the same, made if missing |
| `--no-port-mapping` | `LILYPAD_NO_PORT_MAPPING=1` | off | Never ask the router for a port for those friends, see [below](#joining-with-a-code) |
| `--list-players` | | | Show who has a save here, and exit |
| `--remove-player <name>` | | | Delete someone's save for good, and exit |

The two variables with `=1` are switches: `0`, `no`, `off`, `false` or nothing leave them off, anything else turns them on.

`RUST_LOG=debug` logs more. Ctrl-C, SIGTERM, closing the terminal window or logging off saves and closes.

## Docker
```sh
docker build -t dassie-server .
docker run -d --name bay --restart unless-stopped -p 7345:7345 -v dassie-bay:/data \
  -e DASSIE_NAME="Our Bay" -e DASSIE_PASSWORD="a good password" dassie-server
```
The save lives in the `/data` volume. The server runs as user 10001 without privileges; if you mount a folder instead of a named volume,
make it writable for that user (`chown 10001 folder`). The health check connects to the port every 30 seconds.

A tagged release also publishes an image for amd64 and arm64, as `ghcr.io/<owner>/<repository>-server`.

## Joining with a code
With a [Lilypad](https://github.com/PNRxA/lilypad) server, friends join with a short code such as `7K3M-QX9D`. You forward no
port and need no certificate, and the way between the two computers is encrypted. Somebody has to run that server; its operator gives you an
address, which you pass on to the bay:
```sh
LILYPAD_SERVER='<the address you were given>' dassie-server --name "Our Bay"
```
The log then says the code. It stays the same for as long as you keep the key file, `dassie-bay.db.lilypad.key` beside the save. Whoever
has a copy of that file can answer under your code, so keep it as private as the save, and never use one file for two running servers.

- This comes on top of the normal port, which works as always, also while the Lilypad server cannot be reached: the bay doesn't wait for
  it, keeps trying, and says in the log how it goes. To take in friends by code only, add `--host 127.0.0.1`.
- Friends need a game that was built with the address of the same Lilypad server, or `LILYPAD_SERVER` in the environment when they start
  it. Without one the game says that playing online with a code is not set up.
- Lilypad connects the two computers directly if it can and passes everything through its server if not. The game shows which.
- To connect directly more often, the bay asks the router to open a UDP port for Lilypad (UPnP, NAT-PMP or PCP), also with
  `--host 127.0.0.1`. Nobody gets into the bay by it who couldn't with the code. `--no-port-mapping` leaves the router alone; some friends
  then go by way of the Lilypad server, which is slower. The players' games ask their routers as well, unless they hide their address.
- Guests with a code are told apart, and [limited](#who-may-come-in), one by one, for as long as they are connected. Being carried in by a program on the bay's own computer
  gives them none of the rights of someone who sits there, and `--trusted-proxy` does not count for them.
- The two computers learn each other's internet addresses, those of their home networks included. Players can hide
  theirs with the switch *Hide my IP address (slower)* below the field for the code, before they join, and then go by way of the Lilypad
  server. A bay from the list where theirs was hidden stays that way with the switch off, until they type its code. Whoever hosts from the
  game has the same switch for hosting, which hides everybody's address, the guests' too. It takes a Lilypad server of version 0.1.5 or
  later: with an older one there is no code while the switch is on. There is no such switch for a server.
- Games older than 0.2.3 cannot join a server or a friend of 0.2.3 or later with a code, and are told to update. The other way round
  works, so let your friends update first and the server last. Joining by address works between all versions 0.2.
- The Lilypad server itself sees everybody's address in any case.
- Use the option, not Lilypad's own `lilypad host`, for this server: with that, everybody with a code would look like
  someone at the bay's own computer, so the bay refuses them.
- The code of a server can't be changed while it runs. To keep someone out, set a password, and a long one: whoever knows
  the code can go on guessing. For another code, stop the server and move the key file away.
- A password, if there is one, is asked for as well.

## On the internet: wss:// through a reverse proxy
Plain `ws://` sends the bay password and everything players write unencrypted, and somebody on the way could take over a connection, so use
TLS outside a home network. (Players' own keys are safe either way: only signatures travel.) The server speaks no TLS itself. Put it behind a proxy, and keep its own port private with `--host 127.0.0.1`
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
    proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
}
```
Start the server with `--trusted-proxy 127.0.0.1`, so that it can tell players behind the proxy apart. In Docker the proxy's address is
usually that of the bridge, such as `172.17.0.1`; the server's log names it when the first player arrives.

Players then join `wss://bay.example.org`. The scheme matters: a bare name means unencrypted `ws://` on port 7345.

## Who may come in
**Players are keys.** Each game makes an Ed25519 key pair on its first start and signs a fresh challenge from the bay to come in. The save
file holds only public halves, so nobody can use it, or a bay of their own, to play as somebody else elsewhere.

**Bays have an id** in their save file, made on first start. Games remember which bay they met at which address and ask the player when
another one answers there, or when a known bay turns up at a new address. The question matters: it stops a stranger from passing
your friend's bay on to you and going in there as you. With a code it isn't needed, because what a player signs is good only at the
computer they have reached. If you move your bay, keep the save file and tell your friends that they will be asked once. Two servers from copies of one save file have the same id.

**Limits** keep one visitor from spoiling it for the others:
- Connections that have not signed in share 64 places. When these run out, the address with the most of them loses its oldest.
- One internet address gets `--max-per-address` players and about 15 visits a minute after a first dozen. An IPv6 /64 counts as one address.
- New players may move in at 6 a minute for the whole bay, after a first 60; from one internet address at 2 a minute, after a first 20.
- Guests with a code seem to come from another address each time, so leaving and coming back resets what is counted by address, and one
  person can take more seats than `--max-per-address`. That is why all of them together get no more wrong passwords than one internet address
  gets visits (players of the bay have a dozen of their own), and have an allowance for new players apart from everyone else's. Those who only
  hold a connection with the code, without coming in, make room for others when it gets tight, after 45 seconds, or 5 minutes for
  the one a player was last in the bay with. While there is room, only those go whose game hasn't called at the bay within 5 minutes.
- Someone who comes and goes without doing anything leaves no save behind.
- A full bay lets a returning player in if someone else has lost their connection, or is new and hasn't done anything yet.

Addresses of private networks (`192.168.x.x`, `10.x.x.x`, `127.0.0.1`, Tailscale and so on) are not limited one by one, because a whole
household or a reverse proxy may be behind one. `--trusted-proxy` takes addresses and ranges, separated by commas, such as
`127.0.0.1,172.16.0.0/12`. Only connections from these are believed when they say, in `X-Forwarded-For`, whom they speak for. Name your
own proxies only: whoever is on the list can claim any address.

**Showing someone the door.** Set a password, or change it. To delete a save, with that player's outdoor furniture and fields, stop the server:
```sh
dassie-server --db dassie-bay.db --list-players
dassie-server --db dassie-bay.db --remove-player "Newcomer 12"      # or its number: "#12"
```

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
The bay saves every minute and when it closes. If it can't, for instance because the disk is full, the log says so, players are told in the
game, and it tries again every 15 seconds. The save is an SQLite database that the server holds locked while it runs, with recent
changes in `dassie-bay.db-wal` beside it. To back up, stop the server, copy the file, and start it again. If friends join with a code, copy
`dassie-bay.db.lilypad.key` too, and take it along when the bay moves to another computer: without it the code is another one, for good. With Docker:
```sh
docker stop bay
docker run --rm -v dassie-bay:/data -v "$PWD":/backup alpine sh -c 'cp /data/dassie-bay.db* /backup/'
docker start bay
```

To move a bay you hosted from the game to a server, copy its file from the game's `saves` folder: on Linux
`~/.local/share/dassie-bay/saves`, on Windows `%APPDATA%\dassie-bay\saves`, on macOS `~/Library/Application Support/dassie-bay/saves`.
`profile.json` in the folder above holds your player key. Keep it private, and take it along when you change computers: without it a bay
sees a new player.

Bays from before players had keys (network protocol 3 and older) open as usual. A save in one gets its player's key when that player next
comes in on the computer that the bay runs on, as you do in your own bay. Everybody else starts anew there.

## Updating
Stop the server, back up, replace the program or image, start it. Players need the same version of the game: one with another network
protocol or with other maps and items is turned away with a word about which side to update.

**There is no way back with the same save file.** A save carries the version of its layout. When a newer server or game opens an older
file, it first puts a copy beside it, named after the old version (`dassie-bay.db.v2.bak`), and then raises the version. From then on
older programs refuse the file with "this bay was saved by a newer version of the game" and leave it alone, because they would lose what
they don't know about: ranches, for instance. Versions 0.1.0 and 0.2.0 write layout 4, and 0.3.0 writes layout 5. To go back, stop the server and put the copy in the place of the save file, without the
newer `-wal` and `-shm` files if there are any. What happened since the update is not in it. Copies are never deleted for you.

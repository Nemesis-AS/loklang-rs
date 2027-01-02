# Loklang

Loklang streams audio files from the server's music folder to signed-in users.

## First run

Launch Loklang and open the URL printed in the console. Enter the console setup code and create an admin account. If the code expires before you finish, relaunch Loklang to get a new one.

Choose an absolute folder on the server, set the rescan and deleted-track retention intervals, and select **Start scan**. You can open the library while Loklang indexes the files. Later changes are saved when you confirm **Save and restart** on the admin settings page.

Loklang creates `./data/db.sqlite3` relative to the working directory. Launch it from the same working directory each time to keep the same library and admin account.

## Admin settings

Open **Settings → General Config** to change the music folder or scan intervals. **Settings → User Management** lets admins add users and manage existing accounts without restarting Loklang.

Select **Add user**, enter a username and password, and choose Member or Admin. Open the **•••** actions beside a username to edit the account, sign it out everywhere, disable or re-enable it, or permanently remove it. Disabling blocks sign-in until you re-enable the account. Removing an account leaves the shared music library and playlists intact.

Changing a password or role signs that user out on all devices. Leave the password blank when editing to keep the existing one. You can change your own username and password, but you cannot demote, disable, or remove yourself.

## Startup configuration

The default URL is `http://127.0.0.1:8080`. Use `loklang --port 8090` for a one-off launch or copy `config.example.ini` to `config.ini` beside the executable for persistent settings. Loklang checks `--port`, `LOKLANG_PORT`, and then the file.

For access from another device, serve Loklang behind an HTTPS reverse proxy and set `public_origin` to its browser-facing origin, such as `https://music.example.com`. Leave `bind` on loopback when the proxy runs on the same host.

For per-client login limits behind a proxy, set `trusted_proxy` to its exact source IP and configure it to overwrite `X-Real-IP` with the client IP on every request. Only trust an address reserved for that proxy. Otherwise Loklang uses the connection IP, so clients behind a proxy share a limit.

Set `browse_roots` in the file to enable the admin folder picker. Admins can also enter an absolute server path directly.

## Development

1. Clone this repo
```shell
git clone git@github.com:Nemesis-AS/loklang-rs.git
```
2. In one PowerShell terminal, run the Rust backend with the Vite origin.
   ```powershell
   $env:LOKLANG_PUBLIC_ORIGIN = 'http://localhost:5173'
   cargo run
   ```
3. In another terminal, run `npm install` and `npm run dev` from `client`, then open `http://localhost:5173`. If you change the backend port, set `LOKLANG_DEV_TARGET` for Vite to the new backend URL.

## Building

1. Clone this repo
```shell
git clone git@github.com:Nemesis-AS/loklang-rs.git
```
2. Run cargo build
```shell
cargo build --release
```

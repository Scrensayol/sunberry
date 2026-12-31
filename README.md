<p align="center"><img src="assets/sunberry.svg" alt="" width="128"></p>

# Sunberry

A Luau decompiler that puts accuracy first. It turns Roblox bytecode back into source that does the same thing as the original and reads like someone wrote it.

This is real output, from bytecode compiled without local names:

```lua
function Tracker:Add(p1)
	if #self.joined >= self.limit then
		warn(`{p1.Name} is over the limit of {self.limit}`)
		return false
	end
	table.insert(self.joined, p1)
	return true
end
function Tracker:Start()
	Players.PlayerAdded:Connect(function(player)
		self:Add(player)
	end)
	for _, player in Players:GetPlayers() do
		self:Add(player)
	end
end
```

## Accuracy

Sunberry's core is written from scratch and works by undoing what Luau's compiler does, step by step.

- **Checked on real scripts.** All 21,149 scripts in a Roblox dump decompile to code that compiles. Compiled again, at the optimization level that fits each script best, 89,883 of their 92,255 functions (97.4%) give the same instructions, down to the registers (only line numbers and table sizes aren't compared). The rest were compared with the original call by call and branch by branch, and all but 25 are proven to do the same thing. Those 25, in 12 scripts, couldn't be proven either way.
- **Tested by running it.** [Rosetta](https://github.com/Scrensayol/rosetta) compiles generated programs, decompiles them, and runs both versions to compare what they do. Results for Sunberry and other decompilers are on [rosetta.wtf](https://rosetta.wtf).
- **It says when it can't.** If the new core can't handle a script, you get the original core's output under a comment saying it may not be exact. Bytecode that Luau itself couldn't run gets an error.

## Readable output

- Locals are named after what they hold: services, required modules, instances, and parameters of common Roblox events. Original names are used when the bytecode still has them.
- Methods print as `function Class:Method()` with `self`, and modules are named after their script.
- Local variables are where the source had them, even ones it could have done without. So are `local a, b = f()`, `if` expressions and `x and y`.
- Small functions that the compiler copied into their callers at `-O2` turn back into calls.
- `if`, `else` and `x = x or y` are written the way the source had them, where the bytecode tells.
- `x += 1` and `` `{name} joined` `` print that way, instead of `x = x + 1` and a `format` call.

The same bytecode always gives the same text. It's fast too: a 1.8 MB script takes about 1 second on a Raspberry Pi 5.

## Usage

Download a build from [Releases](https://github.com/Scrensayol/sunberry/releases). There's one file and nothing to install. On an ARM machine, use `linux-arm64-rpi5` for a Raspberry Pi 5 and `linux-arm64-universal` for anything else.

```bash
sunberry decompile Script.luauc                # writes Script.lua next to it
sunberry decompile Script.luauc -o out.lua     # or wherever you like, `-o -` prints it
sunberry decompile Scripts                     # a folder, with the ones inside, to Scripts-decompiled
sunberry disasm Script.luauc                   # show the instructions
sunberry serve --port 3000                     # decompile over HTTP
sunberry game MyGame.sbgame -o MyGame          # a whole game, see below
```

It takes bytecode from Roblox and from `luau-compile`, raw or as base64, and finds the encode key by itself. Without `-o`, a file that's there already isn't replaced.

Useful options for `decompile`:

| Option | What it does |
| --- | --- |
| `--name <name>` | The script's name, used for the module it returns. Defaults to the file name |
| `--strict` | Stop with an error instead of falling back to the original core |
| `--core old` | Use the original core from shiny and medal |
| `--rename <model>` | Name the leftover `v1`, `p2` variables with an AI model on your machine, see below |
| `--ai <provider>` | The same with a provider's model and your API key |

### Whole games

Run [`scripts/dump.luau`](scripts/dump.luau) in your executor while you're in a game. It saves every script with its place in the game to one file, in the folder `sunberry` of the executor's workspace. With a [dashboard](#a-dashboard), copy the script from its Games page instead: that one sends the game straight to the server, and only makes a file when the server can't take it. Your name and other players' characters are left out. The developer console (F9) shows how far it is, drawn over a line there like [RealConsole](https://github.com/malice-nz/RealConsole) by malice.nz does (`CARD = false` at the top turns that off). Then:

```bash
sunberry game 12345-v67.sbgame -o MyGame                      # a folder with all of it
sunberry changes 12345-v67.sbgame 12345-v70.sbgame            # what an update changed
sunberry changes 12345-v67.sbgame 12345-v70.sbgame -o up.diff # and the changed lines
sunberry find 12345-v67.sbgame BuyItem                        # who uses it
```

- **`game`** puts each script where it is in the game. Open the folder in VS Code with the [Luau Language Server](https://marketplace.visualstudio.com/items?itemName=JohnnyMorganz.luau-lsp) extension to jump from a `require` to its module.
- **`changes`** lists new, gone, moved and changed scripts, the functions that changed in them, and new and gone remotes. It compares what the code does: a variable that only got another name doesn't count.
- **`find`** says who fires or listens to a remote, who loads a module and who calls its functions, then every other line with that word. It takes a name, the end of a path (`Remotes/BuyItem`) or a module's function (`Shop.Buy`).

An executor only sees what the game sends to players, so server scripts aren't in there. The dashboard does the same on its Games page.

### From an executor

Start `sunberry serve`, then run this. It replaces `decompile` and saves the game's scripts:

```lua
local SERVER = "http://localhost:3000"

getgenv().decompile = function(script_instance)
  local bytecode = getscriptbytecode(script_instance)
  local name = game:GetService("HttpService"):UrlEncode(script_instance.Name)
  return request({
    Url = SERVER .. "/api/decompile?name=" .. name,
    Method = "POST",
    Body = crypt.base64encode(bytecode),
  }).Body
end

loadstring(game:HttpGet("https://raw.githubusercontent.com/luau/SynSaveInstance/main/saveinstance.luau"))()({
  mode = "scripts",
  NilInstances = true,
})
```

Change `SERVER` if Sunberry runs somewhere else:

- **Another machine on your network:** that machine's address, such as `http://192.168.1.50:3000`. `serve` listens on all interfaces, so set a key (below) if others are on that network.
- **Android emulator:** `http://10.0.2.2:3000`, which is how the emulator reaches your computer. If it can't connect, turn off the emulator's WiFi proxy or allow LAN connections in your VPN.

<details>
<summary>Keep it running on a Raspberry Pi or Linux server</summary>

```bash
mkdir -p ~/sunberry ~/.config/systemd/user
install -m 755 sunberry-linux-arm64-rpi5 ~/sunberry/sunberry   # or the file you downloaded
cat > ~/.config/systemd/user/sunberry.service << 'EOF'
[Unit]
Description=Sunberry decompile server

[Service]
ExecStart=%h/sunberry/sunberry serve --port 3000
Restart=on-failure

[Install]
WantedBy=default.target
EOF
systemctl --user enable --now sunberry
sudo loginctl enable-linger "$USER"   # keep it running while you're logged out
```

</details>

The server decompiles in separate processes, so a broken or hostile script can't take it down. It gives up on a script after 60 seconds (`--longest`) or when it needs more than a quarter of the computer's memory (`--most-memory`, in MB, only on Linux).

### Names from an AI model

Compiled scripts don't keep the names of local variables. Sunberry names what it can work out, and the rest stay `v1` or `p2`. An AI model can guess those, either one on your machine or one from a provider.

The model only suggests names. Sunberry puts them in itself, so what the script does can't change. They are still guesses, and a line at the top of the script says how many there are.

**On your machine:** [Fae](https://huggingface.co/mspaint-oss) is a small open model made for this, and your scripts stay with you.

1. Get the `fae` program from [its releases](https://github.com/mspaint-cc/oss/releases), or build it from source.
2. Download a model: `fae-2.snm` from [Fae-2](https://huggingface.co/mspaint-oss/Fae-2) (59 MB), or Fae-1, which is bigger and a bit more accurate. Both are free for non-commercial use.
3. Point sunberry at them. `serve` takes the same options, and `?rename=false` skips it for one request.

```bash
sunberry decompile --rename fae-2.snm --fae ./fae Script.luauc
```

`--min-confidence` (0.2 by default) sets how sure Fae has to be.

Fae is slow without a fast CPU: on a Raspberry Pi 5, 300 lines take 7 seconds and 6,000 lines take 5 minutes. `serve --rename-when-asked` leaves scripts as they are until someone presses "Name variables" on a script's page or sends `?rename=true`, and only takes scripts up to 1,000 lines (`--rename-when-asked 300` for another limit).

**From a provider:** use your own API key. This sends the script to that provider, and they bill you for it.

```bash
export OPENROUTER_API_KEY=...
sunberry decompile --ai openrouter --ai-model <model> Script.luauc
```

| `--ai` | Key is read from |
| --- | --- |
| `anthropic` | `ANTHROPIC_API_KEY` |
| `openai` | `OPENAI_API_KEY` |
| `openrouter` | `OPENROUTER_API_KEY` |
| `gemini` | `GEMINI_API_KEY` |

`--ai-key-file <file>` reads the key from a file instead. `--ai-model` picks the model. Only `anthropic` has a default, `claude-opus-5-6`. For Ollama, LM Studio and other servers that take OpenAI's requests, use `--ai openai --ai-url http://localhost:11434/v1`. On `serve`, `--ai` also needs `--key-file`, so strangers can't spend your credits.

### A dashboard

```bash
sunberry serve --dashboard
```

The first time, this asks in the terminal whether people sign in with a username and password or with just a key, and makes your master account or master key. Then open `http://localhost:3000/dashboard` to see what's been decompiled, search and read the scripts, or drop new ones on the page.

From then on, only people you let in can use the server. A master makes a link to sign up with (or, without passwords, a key for each person) on the People page, or does it in the terminal:

```bash
sunberry users invite mila
sunberry users list
sunberry users remove mila
sunberry users reset mila      # a new password or key, also for a master
sunberry users promote mila    # make them a master too, demote undoes it
```

A script's page lists what it has to do with the rest of the game: remotes it fires and listens to, modules it loads, web requests, purchases and teleports, each with its lines.

Everyone sees their own scripts, and masters see all of them. There can be as many masters as you like, and there's always at least one. For the executor, make an API key on the Account page and copy the script that comes with it.

Everyone has their own options for how their scripts come out: how variables are named, `x += 1` or `x = x + 1`, tabs or spaces, the longest line, short tables on one line, big numbers as hex, the original line numbers as comments and so on. Parameters can get types from how they're used, like `amount: number` when it's compared with 5. None of them change what a script does. `sunberry decompile --options options.json` takes the file the Options page saves. People can also add their own AI provider key there, to name variables with.

The Settings page is only for masters and applies to everyone: whether script names are logged, how long the log is kept, pausing the server, and how many scripts each person can send a day, a minute and at the same time. The People page can give someone limits of their own. Masters have none.

Masters also see how the server is doing on the Server page: processor, memory, temperature (on Linux), what's running and what was refused. The same page makes links for standby screens, which show the totals full screen on an old tablet or a spare monitor. Such a link can't open anything else, and you can remove it.

With "Public stats" on in the settings, `GET /api/stats` gives anyone the totals as JSON, without names of people or scripts. It's off by default.

The Appearance page has themes, one you can make yourself, and can switch them by the time of day or with your system. Each device remembers its own.

If the server runs in the background, run `sunberry setup` in a terminal first. Accounts and history are kept in `~/.local/share/sunberry` on Linux, or wherever `--data` says. The log has the newest 20,000 scripts, with the ones in games. Source is only kept in memory (the newest 32 MB) and is gone when the server stops.

Whole games are in memory too, until a master turns on "Keep games on the disk" in the settings. Then they stay after a restart, in the folder `games` next to the accounts. There are limits for how many games a day each person can send, how many of theirs are kept and how much space those take, for everyone or for one person, and one for all games together (2 GB unless you change it). When something is full, the oldest games go first.

#### On the internet, through Cloudflare

With a [Cloudflare Tunnel](https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/) on the same machine, no port has to be open:

```bash
sunberry serve --dashboard --cloudflare --captcha captcha.keys
```

`--cloudflare` limits how much each visitor can ask for. `--captcha` adds a [Turnstile](https://developers.cloudflare.com/turnstile/) captcha to signing in: put its site key on the first line of the file and its secret key on the second. People on your own network, who don't come through the tunnel, get neither.

### Just a key, no dashboard

```bash
sunberry key --output sunberry.key
sunberry serve --key-file sunberry.key
```

The server then only answers people who have the key. On the executor's side, use [`scripts/client.luau`](scripts/client.luau) with the key pasted in.

### How it's encrypted

With a key or a dashboard, everything both ways is encrypted with ChaCha20 and signed with HMAC-SHA256. Requests that were changed on the way or sent a second time are refused. API keys are 256 bits and never sent. Signing in to the dashboard agrees on a new key each time with ML-KEM-768, and your password is only sent under that. None of these are known to be breakable by a quantum computer.

- Passwords are stored as Argon2id hashes. API keys are stored as they are, because the server needs them to decrypt, so keep the data folder private.
- Over plain `http`, someone who can change your network traffic could replace the dashboard page itself and read what you type. Someone who only listens can't. Put the server behind `https` if you open it to the internet.
- If an API key leaks, whoever recorded earlier messages made with it can read them. Remove it and make a new one.

## Building

You need nightly Rust (rustup picks it up from `rust-toolchain`) and a C compiler.

```bash
cargo build --release -p sunberry
cargo test --release -p sunberry -p sunberry-core -p luau-lifter
```

If a change is meant to alter the output, run the tests with `UPDATE_SNAPSHOTS=1` and review the diff. `scripts/regress.sh <old build> <new build> <bytecode folder>` compares two builds on real scripts.

## License

The [original license](https://github.com/shrimp-nz/medal/blob/main/LICENSE.txt) for medal is retained, but the license for this fork has been changed to stop people from profiting from open source work for free.

## Credits

Sunberry is forked from [shiny](https://github.com/ActualMasterOogway/shiny), which is forked from [medal](https://github.com/shrimp-nz/medal).

All credits to the medal project goes to in honor and memory of

- Jujhar Singh (KowalskiFX)
- Mathias Pedersen (Customality)

Keep the Singh and Pedersen family in your guys' prayers, we love you both.

<p align="center"><img src="assets/sunberry.svg" alt="" width="128"></p>

# Sunberry

A Luau decompiler that puts accuracy first. It turns Roblox bytecode back into source that does the same thing as the original and reads like someone wrote it.

This is real output, from bytecode compiled without local names:

```lua
function Tracker:Add(p2)
	if #self.joined >= self.limit then
		warn(`{p2.Name} is over the limit of {self.limit}`)
		return false
	end
	table.insert(self.joined, p2)
	return true
end
function Tracker:Start()
	Players.PlayerAdded:Connect(function(player)
		self:Add(player)
	end)
	for _, player2 in Players:GetPlayers() do
		self:Add(player2)
	end
end
```

## Accuracy

Sunberry's core is written from scratch and works by undoing what Luau's compiler does, step by step.

- **Checked on real scripts.** All 21,149 scripts in a Roblox dump decompile to code that compiles. Sunberry's output was then compiled again and compared with the original bytecode, call by call and branch by branch. That worked for 21,006 of the scripts, and 99.5% of their 88,705 functions are proven to do the same thing. The rest couldn't be proven either way.
- **Tested by running it.** [Rosetta](https://github.com/Scrensayol/rosetta) compiles generated programs, decompiles them, and runs both versions to compare what they do. Results for Sunberry and other decompilers are on [rosetta.wtf](https://rosetta.wtf).
- **It says when it can't.** If the new core can't handle a script, you get the original core's output under a comment saying it may not be exact. Bytecode that Luau itself couldn't run gets an error.

## Readable output

- Locals are named after what they hold: services, required modules, instances, and parameters of common Roblox events. Original names are used when the bytecode still has them.
- Methods print as `function Class:Method()` with `self`, and modules are named after their script.
- Small functions that the compiler copied into their callers at `-O2` turn back into calls.
- `x += 1` and `` `{name} joined` `` print that way, instead of `x = x + 1` and a `format` call.

The same bytecode always gives the same text. It's fast too: a 1.8 MB script takes about 1 second on a Raspberry Pi 5.

## Usage

Download a build from [Releases](https://github.com/Scrensayol/sunberry/releases). There's one file and nothing to install. On an ARM machine, use `linux-arm64-rpi5` for a Raspberry Pi 5 and `linux-arm64-universal` for anything else.

```bash
sunberry decompile -i Script.luauc -o Script.lua     # Roblox bytecode
sunberry decompile -e 1 -i vanilla.luauc -o out.lua  # bytecode from luau-compile
sunberry disasm -i Script.luauc                      # show the instructions
sunberry serve --port 3000                           # decompile over HTTP
```

Useful options for `decompile`:

| Option | What it does |
| --- | --- |
| `--name <name>` | The script's name, used for the module it returns. Defaults to the file name |
| `--strict` | Stop with an error instead of falling back to the original core |
| `--core old` | Use the original core from shiny and medal |

### From an executor

Start `sunberry serve`, then run this. It replaces `decompile` and saves the game's scripts:

```lua
local SERVER = "http://localhost:3000"

getgenv().decompile = function(script_instance)
  local bytecode = getscriptbytecode(script_instance)
  local name = game:GetService("HttpService"):UrlEncode(script_instance.Name)
  return request({
    Url = SERVER .. "/luau/decompile?name=" .. name,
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

- **Another machine on your network:** that machine's address, such as `http://192.168.1.50:3000`. `serve` listens on all interfaces and has no password, so keep it on a network you trust.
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

## Building

You need nightly Rust (rustup picks it up from `rust-toolchain`) and a C compiler.

```bash
cargo build --release -p sunberry
cargo test --release -p sunberry-core -p luau-lifter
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

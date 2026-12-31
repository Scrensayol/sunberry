-- Sends every script of the game you're in, with where it sits in the game, to the dashboard of a
-- sunberry server while it reads them. Run it in an executor. Without a key below, or when the server
-- can't take it, it all goes in one file for `sunberry game` instead: that lands in the executor's
-- workspace, in the folder "sunberry".
-- Player names are left out: you become "LocalPlayer", and other players' characters are skipped.
-- The dashboard's Games page copies this with your server and a key already in it.

local SERVER = "http://localhost:3000"
local KEY = "sb1_..."
-- a card in the developer console (F9) that shows how it's going
local CARD = true

-- (from here to the next line like this, the same as in scripts/client.luau)
local EncodingService = game:GetService("EncodingService")
local HttpService = game:GetService("HttpService")

local function sha256(text: string): string
	return EncodingService:ComputeStringHash(text, Enum.HashAlgorithm.Sha256)
end

local function encode64(text: string): string
	return buffer.tostring(EncodingService:Base64Encode(buffer.fromstring(text)))
end

local function decode64(text: string): string
	return buffer.tostring(EncodingService:Base64Decode(buffer.fromstring(text)))
end

local function xorBytes(text: string, value: number): string
	return (string.gsub(text, ".", function(c)
		return string.char(bit32.bxor(string.byte(c), value))
	end))
end

-- keys here are always 32 bytes
local function hmac(key: string, text: string): string
	local padded = key .. string.rep("\0", 64 - #key)
	return sha256(xorBytes(padded, 0x5c) .. sha256(xorBytes(padded, 0x36) .. text))
end

-- ChaCha20 (RFC 8439) from block 0 with a zero nonce: every message has a key of its own
local function chacha20(key: string, text: string): string
	local rotate, xor = bit32.lrotate, bit32.bxor
	local k = { string.unpack("<I4I4I4I4I4I4I4I4", key) }
	local k1, k2, k3, k4, k5, k6, k7, k8 = k[1], k[2], k[3], k[4], k[5], k[6], k[7], k[8]
	local size = #text
	-- room for a whole last block
	local data = buffer.create(math.ceil(size / 64) * 64)
	buffer.writestring(data, 0, text)
	local rest = os.clock()
	for block = 0, buffer.len(data) / 64 - 1 do
		local a1, a2, a3, a4 = 0x61707865, 0x3320646e, 0x79622d32, 0x6b206574
		local b1, b2, b3, b4 = k1, k2, k3, k4
		local c1, c2, c3, c4 = k5, k6, k7, k8
		local d1, d2, d3, d4 = block, 0, 0, 0
		for _ = 1, 10 do
			a1 = (a1 + b1) % 4294967296; d1 = rotate(xor(d1, a1), 16)
			c1 = (c1 + d1) % 4294967296; b1 = rotate(xor(b1, c1), 12)
			a1 = (a1 + b1) % 4294967296; d1 = rotate(xor(d1, a1), 8)
			c1 = (c1 + d1) % 4294967296; b1 = rotate(xor(b1, c1), 7)
			a2 = (a2 + b2) % 4294967296; d2 = rotate(xor(d2, a2), 16)
			c2 = (c2 + d2) % 4294967296; b2 = rotate(xor(b2, c2), 12)
			a2 = (a2 + b2) % 4294967296; d2 = rotate(xor(d2, a2), 8)
			c2 = (c2 + d2) % 4294967296; b2 = rotate(xor(b2, c2), 7)
			a3 = (a3 + b3) % 4294967296; d3 = rotate(xor(d3, a3), 16)
			c3 = (c3 + d3) % 4294967296; b3 = rotate(xor(b3, c3), 12)
			a3 = (a3 + b3) % 4294967296; d3 = rotate(xor(d3, a3), 8)
			c3 = (c3 + d3) % 4294967296; b3 = rotate(xor(b3, c3), 7)
			a4 = (a4 + b4) % 4294967296; d4 = rotate(xor(d4, a4), 16)
			c4 = (c4 + d4) % 4294967296; b4 = rotate(xor(b4, c4), 12)
			a4 = (a4 + b4) % 4294967296; d4 = rotate(xor(d4, a4), 8)
			c4 = (c4 + d4) % 4294967296; b4 = rotate(xor(b4, c4), 7)

			a1 = (a1 + b2) % 4294967296; d4 = rotate(xor(d4, a1), 16)
			c3 = (c3 + d4) % 4294967296; b2 = rotate(xor(b2, c3), 12)
			a1 = (a1 + b2) % 4294967296; d4 = rotate(xor(d4, a1), 8)
			c3 = (c3 + d4) % 4294967296; b2 = rotate(xor(b2, c3), 7)
			a2 = (a2 + b3) % 4294967296; d1 = rotate(xor(d1, a2), 16)
			c4 = (c4 + d1) % 4294967296; b3 = rotate(xor(b3, c4), 12)
			a2 = (a2 + b3) % 4294967296; d1 = rotate(xor(d1, a2), 8)
			c4 = (c4 + d1) % 4294967296; b3 = rotate(xor(b3, c4), 7)
			a3 = (a3 + b4) % 4294967296; d2 = rotate(xor(d2, a3), 16)
			c1 = (c1 + d2) % 4294967296; b4 = rotate(xor(b4, c1), 12)
			a3 = (a3 + b4) % 4294967296; d2 = rotate(xor(d2, a3), 8)
			c1 = (c1 + d2) % 4294967296; b4 = rotate(xor(b4, c1), 7)
			a4 = (a4 + b1) % 4294967296; d3 = rotate(xor(d3, a4), 16)
			c2 = (c2 + d3) % 4294967296; b1 = rotate(xor(b1, c2), 12)
			a4 = (a4 + b1) % 4294967296; d3 = rotate(xor(d3, a4), 8)
			c2 = (c2 + d3) % 4294967296; b1 = rotate(xor(b1, c2), 7)
		end
		local at = block * 64
		local function mix(offset: number, value: number)
			buffer.writeu32(data, at + offset, xor(buffer.readu32(data, at + offset), value % 4294967296))
		end
		mix(0, a1 + 0x61707865); mix(4, a2 + 0x3320646e); mix(8, a3 + 0x79622d32); mix(12, a4 + 0x6b206574)
		mix(16, b1 + k1); mix(20, b2 + k2); mix(24, b3 + k3); mix(28, b4 + k4)
		mix(32, c1 + k5); mix(36, c2 + k6); mix(40, c3 + k7); mix(44, c4 + k8)
		mix(48, d1 + block); mix(52, d2); mix(56, d3); mix(60, d4)
		-- a big script takes a moment: let the game draw
		if os.clock() - rest > 0.01 then
			task.wait()
			rest = os.clock()
		end
	end
	return buffer.readstring(data, 0, size)
end

local key = string.gsub(string.gsub(string.match(KEY, "^%s*sb1_([%w%-_]+)%s*$") or "", "%-", "+"), "_", "/")
key = if #key == 43 then decode64(key .. "=") else ""
-- (says which key it is, and nothing about the key)
local keyId = string.sub(sha256("sunberry 1 key" .. key), 1, 8)

local function derive(way: string, what: string, salts: string): string
	return hmac(key, `sunberry 1 {way} {what}` .. salts)
end

local function sameText(a: string, b: string): boolean
	local different = bit32.bxor(#a, #b)
	for i = 1, math.min(#a, #b) do
		different = bit32.bor(different, bit32.bxor(string.byte(a, i), string.byte(b, i)))
	end
	return different == 0
end

-- What the server says to something, or false and why there's no answer that can be trusted
local function ask(path: string, options: { [string]: any }, body: string): (boolean, string)
	local query = {}
	for name, value in options do
		table.insert(query, `{name}={HttpService:UrlEncode(tostring(value))}`)
	end
	-- (only has to be different every time, and isn't secret)
	local salt = string.sub(sha256(HttpService:GenerateGUID() .. HttpService:GenerateGUID() .. os.clock()), 1, 16)
	local message = "\1" .. keyId .. string.pack("<I8", os.time()) .. salt
		.. chacha20(derive("request", "encrypt", salt), table.concat(query, "&") .. "\n" .. body)
	local answer = request({
		Url = SERVER .. path,
		Method = "POST",
		Body = encode64(message .. hmac(derive("request", "sign", salt), message)),
	}).Body
	-- refusals the server can't encrypt (a wrong key, say) come as a comment. Anyone on the way could
	-- have written one, so it's only let through as a single line, which can't hold any code
	local refusal = string.match(answer, "^%-%- sunberry: [^%c]+\n?$")
	if refusal and #refusal < 300 then
		return false, refusal
	end
	-- (what isn't base64 at all makes this throw)
	local read, sealed = pcall(decode64, answer)
	sealed = if read then sealed else ""
	local answerSalt = string.sub(sealed, 2, 17)
	local signed, sign = string.sub(sealed, 1, -33), string.sub(sealed, -32)
	if #sealed < 49 or not sameText(hmac(derive("answer", "sign", salt .. answerSalt), signed), sign) then
		return false, "-- sunberry: an answer that isn't from the server, or was changed on the way\n"
	end
	return true, chacha20(derive("answer", "encrypt", salt .. answerSalt), string.sub(signed, 18))
end

-- A card in the developer console (F9) that shows how it's going. Drawing over a line of the console
-- is an idea from RealConsole by malice.nz: https://github.com/malice-nz/RealConsole
-- The line itself is ordinary text, which is all there is where an executor can't do this
local function newCard(line: string)
	local card = { shown = false }
	local mark = `{line} ({string.sub(string.gsub(HttpService:GenerateGUID(false), "%W", ""), 1, 4)})`
	local setIdentity = setthreadidentity or setidentity or setthreadcontext
	local getIdentity = getthreadidentity or getidentity or getthreadcontext
	-- the console belongs to Roblox, so only its own scripts and executors get to it
	local function above(work: () -> ())
		local before = if getIdentity then getIdentity() else 2
		if setIdentity then
			pcall(setIdentity, 8)
		end
		local fine = pcall(work)
		if setIdentity then
			pcall(setIdentity, before)
		end
		return fine
	end

	local TONES = {
		busy = { Color3.fromRGB(255, 201, 77), Color3.fromRGB(255, 106, 138) },
		done = { Color3.fromRGB(141, 224, 141), Color3.fromRGB(66, 190, 101) },
		bad = { Color3.fromRGB(255, 131, 137), Color3.fromRGB(218, 30, 40) },
	}
	local status, share, tone = "", 0, "busy"
	local drawn: { [Instance]: any } = {}

	local function make(class: string, parent: Instance, with: { [string]: any })
		local made = Instance.new(class)
		for name, value in with do
			(made :: any)[name] = value
		end
		made.Parent = parent
		return made :: any
	end
	local function gradient(parent: Instance, turned: number)
		return make("UIGradient", parent, { Color = ColorSequence.new(TONES.busy[1], TONES.busy[2]), Rotation = turned })
	end
	local function round(parent: Instance)
		make("UICorner", parent, { CornerRadius = UDim.new(1, 0) })
	end

	local function refresh(parts: any)
		parts.status.Text = status
		parts.bar.Size = UDim2.fromScale(math.clamp(share, 0, 1), 1)
		parts.colour.Color = ColorSequence.new(TONES[tone][1], TONES[tone][2])
		if tone ~= "busy" and parts.turning then
			parts.turning:Cancel()
			parts.turning = nil
		end
	end

	local function draw(message: any)
		local row = message.Parent
		message.TextTransparency = 1
		local icon = row:FindFirstChild("image")
		if icon then
			icon.ImageTransparency = 1
		end
		local box = make("Frame", row, { Name = "sunberry", BackgroundTransparency = 1, Position = UDim2.fromOffset(20, 4), Size = UDim2.new(1, -28, 0, 56) })
		-- the sun, out of nothing but round frames
		local rays = make("Frame", box, { BackgroundTransparency = 1, Position = UDim2.fromOffset(4, 4), Size = UDim2.fromOffset(48, 48) })
		for i = 0, 7 do
			local angle = i * math.pi / 4
			local ray = make("Frame", rays, {
				AnchorPoint = Vector2.new(0.5, 0.5), BorderSizePixel = 0, BackgroundColor3 = TONES.busy[1]:Lerp(TONES.busy[2], (1 - math.cos(angle - 2.4)) / 2),
				Position = UDim2.fromScale(0.5 + 0.41 * math.sin(angle), 0.5 - 0.41 * math.cos(angle)), Size = UDim2.fromOffset(5, 9), Rotation = i * 45,
			})
			round(ray)
		end
		local core = make("Frame", box, { AnchorPoint = Vector2.new(0.5, 0.5), BorderSizePixel = 0, BackgroundColor3 = Color3.new(1, 1, 1), Position = UDim2.fromOffset(28, 28), Size = UDim2.fromOffset(24, 24) })
		round(core)
		gradient(core, 45)
		make("TextLabel", box, {
			BackgroundTransparency = 1, Position = UDim2.fromOffset(64, 2), Size = UDim2.new(1, -64, 0, 22), Font = Enum.Font.GothamBold, Text = "sunberry",
			TextColor3 = Color3.new(1, 1, 1), TextSize = 18, TextXAlignment = Enum.TextXAlignment.Left,
		})
		local label = make("TextLabel", box, {
			BackgroundTransparency = 1, Position = UDim2.fromOffset(64, 24), Size = UDim2.new(1, -64, 0, 18), Font = Enum.Font.Gotham,
			TextColor3 = Color3.fromRGB(198, 198, 198), TextSize = 13, TextTruncate = Enum.TextTruncate.AtEnd, TextXAlignment = Enum.TextXAlignment.Left,
		})
		local track = make("Frame", box, { BorderSizePixel = 0, BackgroundColor3 = Color3.fromRGB(60, 60, 60), Position = UDim2.fromOffset(64, 46), Size = UDim2.new(1, -64, 0, 4) })
		round(track)
		make("UISizeConstraint", track, { MaxSize = Vector2.new(320, 4) })
		local bar = make("Frame", track, { BorderSizePixel = 0, BackgroundColor3 = Color3.new(1, 1, 1), Size = UDim2.fromScale(0, 1) })
		round(bar)
		local parts = { box = box, status = label, bar = bar, colour = gradient(bar, 0), turning = nil :: any }
		if tone == "busy" then
			parts.turning = game:GetService("TweenService"):Create(rays, TweenInfo.new(8, Enum.EasingStyle.Linear, Enum.EasingDirection.Out, -1), { Rotation = 360 })
			parts.turning:Play()
		end
		drawn[message] = parts
		refresh(parts)
		card.shown = true
	end

	-- (the console only has the rows that are in view, and makes them again)
	local function watch(message: any)
		if message.Name ~= "msg" or not message:IsA("TextLabel") or not string.find(message.Text, mark, 1, true) then
			return
		end
		above(function()
			draw(message)
			message.Destroying:Connect(function()
				drawn[message] = nil
			end)
		end)
	end
	above(function()
		local console: any = game:GetService("CoreGui")
		console = if cloneref then cloneref(console) else console
		console.DescendantAdded:Connect(watch)
		local master = console:FindFirstChild("DevConsoleMaster")
		for _, message in if master then master:GetDescendants() else {} do
			watch(message)
		end
	end)

	-- (as high as the card)
	print(mark .. string.rep("\n", 3))

	function card.say(text: string, done: number?, how: string?)
		status, share, tone = text, done or share, how or tone
		above(function()
			for _, parts in drawn do
				refresh(parts)
			end
		end)
	end
	return card
end
-- (to here)

local MarketplaceService = game:GetService("MarketplaceService")
local Players = game:GetService("Players")

-- Roblox's own scripts, the same in every game
local SKIP = { CoreGui = true, CorePackages = true, RobloxReplicatedStorage = true, RobloxPluginGuiService = true, ScriptContext = true }
-- what scripts look for besides other scripts
local WANTED = { "LuaSourceContainer", "RemoteEvent", "RemoteFunction", "UnreliableRemoteEvent", "BindableEvent", "BindableFunction", "ObjectValue" }

local bytecodeOf = getscriptbytecode
local nilInstances = getnilinstances or function() return {} end
local online = KEY ~= "sb1_" .. "..."
assert(not online or #key == 32, "sunberry: KEY has to be an API key from the dashboard")
assert(bytecodeOf and (writefile or online), "sunberry: this executor has no getscriptbytecode or writefile")

-- the bytecode goes to the server in pieces while the rest is still being read
local PIECE = 2 * 1024 * 1024
local sending = string.gsub(HttpService:GenerateGUID(false), "%W", "")
local part = 0
local pending: { string } = {}
local pendingSize = 0
local sent = 0
-- why it goes in a file after all
local failed: string? = nil

local function sendPiece(body: string, last: boolean)
	if failed then
		return
	end
	for try = 1, 4 do
		local reached, trusted, answer = pcall(ask, "/api/game", { send = sending, part = part, last = last }, body)
		if reached and trusted then
			local fine, said = pcall(HttpService.JSONDecode, HttpService, answer)
			if not fine or type(said) ~= "table" then
				failed = answer
			elseif said.error then
				failed = tostring(said.error)
			end
			part += 1
			sent += #body
			return
		elseif reached and string.find(answer, "wrong key", 1, true) then
			failed = "the server doesn't know this key"
			return
		elseif try == 4 then
			failed = if reached then string.gsub(answer, "^%-%- sunberry: ", "") else "the server can't be reached"
			return
		end
		task.wait(2 ^ (try - 1))
	end
end

local function send(code: string)
	local from = 1
	while from <= #code do
		local fits = string.sub(code, from, from + PIECE - pendingSize - 1)
		table.insert(pending, fits)
		pendingSize += #fits
		from += #fits
		if pendingSize == PIECE then
			sendPiece(table.concat(pending), false)
			table.clear(pending)
			pendingSize = 0
		end
	end
end

local card = if CARD then newCard("sunberry is reading this game") else nil
local function say(text: string, share: number, how: string?)
	if card then
		card.say(text, share, how)
	end
end
say("Looking for scripts", 0)

local rest = os.clock()
local function breathe()
	if os.clock() - rest > 0.015 then
		pcall(task.wait)
		rest = os.clock()
	end
end

local own = Players.LocalPlayer
-- (asked each time: people join while this runs)
local strangers: { [Instance]: boolean } = {}
local function isStranger(instance: Instance): boolean
	if strangers[instance] == nil then
		local player = if instance:IsA("Player") then instance elseif instance:IsA("Model") then Players:GetPlayerFromCharacter(instance) else nil
		strangers[instance] = player ~= nil and player ~= own
	end
	return strangers[instance]
end

local function nameOf(instance: Instance): string
	if own and (instance == own or instance == own.Character) then
		return "LocalPlayer"
	end
	local name = instance.Name
	if utf8.len(name) then
		return name
	end
	-- (JSON has no room for bytes that aren't text)
	return (string.gsub(name, "[\128-\255]", "?"))
end

-- [parent's number or 0, class, name, number of its bytecode or 0]
local tree: { any } = {}
local numbers: { [Instance]: number } = {}
-- where each was when it was found: it can be gone a moment later
local parents: { [Instance]: Instance } = {}
local unread = 0

-- the instance's number, or nil when it belongs to another player
local function add(instance: Instance): number?
	local number = numbers[instance]
	if number then
		return number
	end
	if isStranger(instance) then
		return nil
	end
	local parent = parents[instance] or instance.Parent
	local above = 0
	if parent and parent ~= game then
		local found = add(parent)
		if not found then
			strangers[instance] = true
			return nil
		end
		above = found
	elseif not parent then
		above = -1
	end
	-- (one that can't be read still has others inside)
	local class = instance.ClassName
	local fine, name = pcall(nameOf, instance)
	if not fine then
		unread += 1
	end
	table.insert(tree, { above, class, if fine then name else class, 0 })
	numbers[instance] = #tree
	return #tree
end

local found: { Instance } = {}
local seen: { [Instance]: boolean } = {}
local function look(instance: Instance)
	if seen[instance] then
		return
	end
	for _, class in WANTED do
		if instance:IsA(class) then
			seen[instance] = true
			table.insert(found, instance)
			return
		end
	end
end

for _, service in game:GetChildren() do
	local named, class = pcall(function() return service.ClassName end)
	if named and not SKIP[class] then
		pcall(look, service)
		local fine, all = pcall(function()
			local all = service:GetDescendants()
			for _, instance in all do
				parents[instance] = instance.Parent
			end
			return all
		end)
		if not fine then
			unread += 1
		end
		for _, instance in if fine then all else {} do
			if not pcall(look, instance) then
				unread += 1
			end
			breathe()
		end
	elseif not named then
		unread += 1
	end
end
local someNil, outside = pcall(nilInstances)
for _, instance in if someNil then outside else {} do
	-- (scripts that took themselves out of the game)
	pcall(function()
		if instance:IsA("LuaSourceContainer") and not instance:FindFirstAncestorWhichIsA("DataModel") then
			look(instance)
		end
	end)
	breathe()
end

local codes: { string } = {}
local codeNumbers: { [string]: number } = {}
local sizes: { number } = {}
local values = {}
-- where Scripts run that say so themselves: [number, RunContext]
local contexts: { any } = {}
local scripts, missing = 0, 0
local looked, said = 0, 0
for _, instance in found do
	looked += 1
	if os.clock() - said > 0.1 then
		said = os.clock()
		local so_far = if sent > 0 then string.format(", %.1f MB sent", sent / 1e6) else ""
		say(`Reading {scripts} script{if scripts == 1 then "" else "s"}{so_far}`, looked / #found * 0.95)
	end
	local fine, number = pcall(add, instance)
	if not fine then
		unread += 1
	elseif number then
		if instance:IsA("ObjectValue") then
			local got, value = pcall(function()
				return (instance :: ObjectValue).Value
			end)
			if got and value then
				table.insert(values, { number, value })
			end
		elseif instance:IsA("LuaSourceContainer") then
			local context = "Legacy"
			pcall(function()
				context = (instance :: any).RunContext.Name
			end)
			if context ~= "Legacy" then
				table.insert(contexts, { number, context })
			end
			local got, code = pcall(bytecodeOf, instance)
			if got and type(code) == "string" and #code > 0 then
				scripts += 1
				if not codeNumbers[code] then
					table.insert(codes, code)
					table.insert(sizes, #code)
					codeNumbers[code] = #codes
					if online and not failed then
						send(code)
					end
				end
				tree[number][4] = codeNumbers[code]
			elseif instance.ClassName ~= "Script" or context == "Client" then
				-- (any other Script's code stays on the server)
				missing += 1
			end
		end
	end
	breathe()
end
-- what ObjectValues point at, when that's in the file too
local points = {}
for _, value in values do
	local target = numbers[value[2]]
	if target then
		table.insert(points, { value[1], target })
	end
	breathe()
end

local title = "Game"
pcall(function()
	title = MarketplaceService:GetProductInfo(game.PlaceId).Name
end)
local index = HttpService:JSONEncode({
	title = if type(title) == "string" and utf8.len(title) then title else "Game",
	place = game.PlaceId,
	version = game.PlaceVersion,
	time = os.time(),
	tree = tree,
	points = points,
	contexts = contexts,
	sizes = sizes,
})
local what = `{scripts} scripts ({#codes} different ones)`
local without = if missing > 0 then `, {missing} had no bytecode` else ""
if online then
	-- (also when there's nothing in it: the server knows a game by its first piece)
	if pendingSize > 0 or part == 0 then
		sendPiece(table.concat(pending), false)
	end
	say(`Sending the last of {scripts} scripts`, 0.95)
	sendPiece(index, true)
end
if online and not failed then
	say(`{what} sent, on the Games page{without}`, 1, "done")
	-- (without the server's address: the game's own scripts can read what's printed)
	if not (card and card.shown) then
		print(`sunberry: sent {what}, on the Games page{without}`)
	end
else
	if failed then
		warn(`sunberry: the server didn't take this game: {failed}`)
	end
	assert(writefile, "sunberry: and this executor has no writefile to save it with")
	local name = `{game.PlaceId}-v{game.PlaceVersion}.sbgame`
	local data = "SBGAME1\n" .. string.pack("<I4", #index) .. index .. table.concat(codes)
	local there, isThere = pcall(isfolder or error, "sunberry")
	if not (there and isThere) then
		pcall(makefolder or error, "sunberry")
	end
	local file = `sunberry/{name}`
	if not pcall(writefile, file, data) then
		-- (an executor without folders)
		file = name
		writefile(file, data)
	end
	say(`{if failed then `Not sent: {string.gsub(failed, "[%s.]+$", "")}. S` else "S"}aved {what} to {file}{without}`, 1, if failed then "bad" else "done")
	if not (card and card.shown) then
		print(`sunberry: saved {what} to {file}{without}`)
	end
end
if unread > 0 then
	warn(`sunberry: not everything in this game could be read ({unread} missing or without a name)`)
end

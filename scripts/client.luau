-- Makes an executor's `decompile` use a sunberry server that needs a key (`sunberry serve
-- --dashboard` or `--key-file`). Everything sent and received is encrypted, and the key itself is never sent.
-- Paste the key below, or put it in a file and read it with readfile("sunberry.key").

local SERVER = "http://localhost:3000"
local KEY = "sb1_..."
-- a card in the developer console (F9) that shows how it's going
local CARD = true

-- (from here to the next line like this, the same as in scripts/dump.luau)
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
assert(#key == 32, "sunberry: KEY has to be a key made with `sunberry key` or from the dashboard")

local card: any = nil
local asked, answered = 0, 0

getgenv().decompile = function(script_instance)
	-- (not before it's used: whatever is printed, the game's own scripts can read)
	card = card or CARD and newCard("sunberry is decompiling")
	asked += 1
	local name = script_instance.Name
	if card then
		card.say(`Decompiling {name}`, answered / asked, "busy")
	end
	-- (options: name, core, encode_key, rename)
	local reached, trusted, source = pcall(ask, "/api/decompile", { name = name }, getscriptbytecode(script_instance))
	answered += 1
	if card and not (reached and trusted) then
		card.say(if reached then string.gsub(source, "^%-%- sunberry: ", "") else "The server can't be reached", answered / asked, "bad")
	elseif card and answered == asked then
		card.say(`{answered} script{if answered == 1 then "" else "s"} decompiled, the last one was {name}`, 1, "done")
	end
	if not reached then
		error(trusted, 0)
	end
	return source
end

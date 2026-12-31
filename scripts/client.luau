-- Makes an executor's `decompile` use a sunberry server that needs a key (`sunberry serve
-- --dashboard` or `--key-file`). Everything sent and received is encrypted, and the key itself is never sent.
-- Paste the key below, or put it in a file and read it with readfile("sunberry.key").

local SERVER = "http://localhost:3000"
local KEY = "sb1_..."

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
-- (to here)
assert(#key == 32, "sunberry: KEY has to be a key made with `sunberry key` or from the dashboard")

getgenv().decompile = function(script_instance)
	-- (options: name, core, encode_key, rename)
	local _, source = ask("/api/decompile", { name = script_instance.Name }, getscriptbytecode(script_instance))
	return source
end

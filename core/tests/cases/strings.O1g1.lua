local v1, v2 = "luna", 3
local args = {n = 1, list = {}}
print(`hello luna, you have {v2} new {if v2 == 1 then "message" else "messages"}`)
print("literal {braces} and 100% and a ` backtick")
print(`nested inner luna and math {v2 * 2 + 1}`)
print(`table len {#{1, 2, 3}} first {({10, 20})[1]}`)
print(("luna"):upper(), (`{v2}`):rep(2))
local function pair()
	return "a", "b"
end
print(`only first: {pair()}`)
print(("%s and %d"):format("old", 7), ("%*|%*"):format(pair()))
local v3 = "x"
for i = 1, 3 do
	v3 ..= i
	v3 = v3 .. "-" .. i
	args.n += i
	args.n *= 2
	args.list[i] = i
	args.list[i] ^= 2
	v2 -= 1
end
local v4 = 0
local function bump()
	v4 += 1
	return v4
end
args.n //= 3
args.n %= 7
print(v3, args.n, args.list[3], v2, bump(), bump())

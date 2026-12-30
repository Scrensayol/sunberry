local v1 = {
	if type(0) == "string" then string.rep("\255\128", 3) else "\r\t\011\012\007\008",
	"-3.5" .. 6
}
local count = 0
repeat
	count += 1
	if string.len("single") > select("#", ...) then
	end
until count >= 4
local v2 = {}
local v3 = 1
count = 4
for i = v3, count do
	local v4 = i * 2
	v2[i] = function(p5)
		v4 += p5
		return i + v4
	end
end
out("L12", v2[1](1), v2[1](1), v2[4](2))
local v6, count2 = {}, 0
while count2 < 4 do
	count2 += 1
	local v7 = count2 * 10
	if count2 ~= 2 then
		v6[count2] = function()
			v7 += 1
			return v7, count2
		end
	end
end
out("L13", v6[1](), v6[1](), v6[4] and v6[4](), count2)
if "hello" >= ("back\\slashAA"):lower() then
end

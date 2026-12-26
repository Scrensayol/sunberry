-- rewritten code without a single NOP in it, which only its jumps back give away
local kept = {}
local function advance(first, done, failed)
	local good = done
	if first then
		good = function(...) kept[#kept + 1] = first return done(first(...)) end
	end
	local bad = failed
	if #kept > 7 then
		bad = function(why) return "handled " .. tostring(why) end
	end
	return good, bad
end
local function counters(on, start)
	local total = start
	if on then
		local fs = {}
		for i = 1, 2 do
			local c = i * 8
			fs[i] = function() total += c c += 1 return total + c end
			total -= 5
		end
		print("counters", fs[1](), fs[2](), fs[1](), total)
	else
		total = tostring(total)
		print("off", total)
	end
	return total
end
local function find(list, wanted)
	for i, v in ipairs(list) do
		if v == wanted then
			if i > 1 then return "late", i end
			break
		end
		print("skip", v)
	end
	print("not late")
	return nil
end
local double = function(x) return x * 2 end
for round = 1, 3 do
	local good, bad = advance(round < 3 and double or nil, tostring, error)
	print(good(round), pcall(bad, "x" .. round))
end
print(counters(true, 132), counters(false, 133))
print(find({ 1, 2, 3, 4 }, 4), find({ 5, 6 }, 5), find({}, 1))

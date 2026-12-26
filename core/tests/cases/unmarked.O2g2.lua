local kept = {}
local function advance(first, done, failed)
	local good = done
	if first then
		good = function(...)
			kept[#kept + 1] = first
			return done(first(...))
		end
	end
	local bad = failed
	if #kept > 7 then
		bad = function(why)
			return "handled " .. tostring(why)
		end
	end
	return good, bad
end
local function counters(on, start)
	local total = start
	if on then
		local fs = {}
		for i = 1, 2 do
			local c = i * 8
			fs[i] = function()
				total += c
				c += 1
				return total + c
			end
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
	for i2, v in ipairs(list) do
		if v == wanted then
			if not (i2 > 1) then
				break
			end
			return "late", i2
		end
		print("skip", v)
	end
	print("not late")
	return nil
end
local double = function(x)
	return x * 2
end
for round = 1, 3 do
	local good2, bad2 = advance(round < 3 and double or nil, tostring, error)
	print(good2(round), pcall(bad2, "x" .. round))
end
print(counters(true, 132), counters(nil, 133))
print(find({1, 2, 3, 4}, 4), find({5, 6}, 5), find({}, 1))
